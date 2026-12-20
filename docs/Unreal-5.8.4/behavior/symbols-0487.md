# Записи 486001–487000

[По модулям](README.md) · [Предыдущий том](symbols-0486.md) · [Следующий том](symbols-0488.md)

<a id="sym-486001"></a>

## DiffScalar::HasJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 31 · function

```
bool DiffScalar::HasJacobian() const
```

AST · строки 31–31

```
31 Возвращает (m_jacobian.size() > 0)
```

<a id="sym-486002"></a>

## DiffScalar::Jacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 32 · function

```
const Eigen::SparseVector<T> & DiffScalar::Jacobian() const
```

Границы Ctags · строки 32–32

```
32 Возвращает m_jacobian
```

<a id="sym-486003"></a>

## ExtractScalar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 41 · function

```
DiffScalar<T> ExtractScalar(const DiffData<T> & diffData,int index)
```

AST · строки 41–48

```
43 Если (diffData.HasJacobian())
44   Возвращает DiffScalar<T>(diffData.Value()[index], diffData.Jacobian().Row(index))
45 Иначе
46   Возвращает DiffScalar<T>(diffData.Value()[index])
```

<a id="sym-486004"></a>

## AssembleDiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 53 · function

```
DiffData<T> AssembleDiffData(const std::vector<DiffScalar<T>> & diffScalars)
```

AST · строки 53–95

```
55 Объявляет — const int rows = int(diffScalars.size());
56 Объявляет — int startCol = std::numeric_limits<int>::max();
57 Объявляет — int endCol = 0;
58 Объявляет — int numNonZeros = 0;
59 Объявляет — Vector<T> values(rows);
61 Цикл — for (size_t i = 0; i < diffScalars.size(); ++i)
62   Объявляет — const DiffScalar<T>& diffScalar = diffScalars[i];
63   Если (diffScalar.Jacobian().size() > 0)
64     Записывает в startCol значение std::min<int>(startCol, diffScalar.Jacobian().innerIndexPtr()[0])
65     Записывает в endCol значение std::max<int>(endCol, static_cast<int>(diffScalar.Jacobian().size()))
67   Обновляет numNonZeros операцией += с static_cast<int>(diffScalar.Jacobian().nonZeros())
68   Записывает в values[i] значение diffScalar.Value()
71 Объявляет — SparseMatrixPtr<T> sparseMatrix;
73 Если (numNonZeros > 0)
74   Записывает в sparseMatrix значение std::make_shared<SparseMatrix<T>>(rows, endCol)
75   Вызывает sparseMatrix->resizeNonZeros(numNonZeros)
77   Объявляет — int* outputRowIndices = sparseMatrix->outerIndexPtr();
78   Объявляет — int* outputColIndices = sparseMatrix->innerIndexPtr();
79   Объявляет — T* outputValues = sparseMatrix->valuePtr();
80   Объявляет — int outputCurrIndex = 0;
82   Цикл — for (int r = 0; r < rows; r++)
83     Записывает в outputRowIndices[r] значение outputCurrIndex
84     Объявляет — typename Eigen::SparseVector<T>::InnerIterator it(diffScalars[r].Jacobian());
85     Цикл — for (; it; ++it)
86       Записывает в outputColIndices[outputCurrIndex] значение it.index()
87       Записывает в outputValues[outputCurrIndex] значение it.value()
88       Операция — ++outputCurrIndex
91   Записывает в outputRowIndices[rows] значение outputCurrIndex
94 Возвращает DiffData<T>(std::move(values), sparseMatrix ? std::make_shared<SparseJacobian<T>>(sparseMatrix, startCol) : nullptr)
```

<a id="sym-486005"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 100 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f)
```

AST · строки 100–102

```
101 Возвращает f
```

<a id="sym-486006"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 106 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f)
```

AST · строки 106–108

```
107 Возвращает DiffScalar<T>(-f.Value(), -f.Jacobian())
```

<a id="sym-486007"></a>

## AutoResizeAdd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 111 · function

```
Eigen::SparseVector<T> AutoResizeAdd(const Eigen::SparseVector<T> & a,const Eigen::SparseVector<T> & b)
```

AST · строки 111–142

```
113 Если (a.size() && b.size())
114   Объявляет — const typename Eigen::SparseVector<T>::Index size = std::max<typename Eigen::SparseVector<T>::Index>(a.size(), b.size());
115   Объявляет — const typename Eigen::SparseVector<T>::Index maxNonZeros = std::min<typename Eigen::SparseVector<T>::Index>(size, a.nonZeros() + b.nonZeros());
116   Объявляет — Eigen::SparseVector<T> vec(size);
117   Вызывает vec.reserve(maxNonZeros)
118   Объявляет — typename Eigen::SparseVector<T>::InnerIterator ita(a);
119   Объявляет — typename Eigen::SparseVector<T>::InnerIterator itb(b);
120   Цикл с условием — while (true)
121     Если (ita && itb && (ita.index() == itb.index()))
122       Записывает в vec.insertBack(ita.index()) значение ita.value() + itb.value()
123       Операция — ++ita
124       Операция — ++itb
125     Иначе
125       Если (ita && (!itb || (ita.index() < itb.index())))
126         Записывает в vec.insertBack(ita.index()) значение ita.value()
127         Операция — ++ita
128       Иначе
128         Если (itb && (!ita || (itb.index() < ita.index())))
129           Записывает в vec.insertBack(itb.index()) значение itb.value()
130           Операция — ++itb
132         Иначе
133           Выходит из ближайшего цикла или switch — break;
136   Возвращает vec
137 Иначе
137   Если (a.size())
138     Возвращает a
139   Иначе
140     Возвращает b
```

<a id="sym-486008"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 146 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 146–148

```
147 Возвращает DiffScalar<T>(f.Value() + g.Value(), AutoResizeAdd<T>(f.Jacobian(), g.Jacobian()))
```

<a id="sym-486009"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 152 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f,T s)
```

AST · строки 152–154

```
153 Возвращает DiffScalar<T>(f.Value() + s, f.Jacobian())
```

<a id="sym-486010"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 158 · function

```
DiffScalar<T> operator +(T s,const DiffScalar<T> & f)
```

AST · строки 158–160

```
159 Возвращает DiffScalar<T>(f.Value() + s, f.Jacobian())
```

<a id="sym-486011"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 164 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 164–166

```
165 Возвращает f + (-g)
```

<a id="sym-486012"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 170 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f,T s)
```

AST · строки 170–172

```
171 Возвращает DiffScalar<T>(f.Value() - s, f.Jacobian())
```

<a id="sym-486013"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 176 · function

```
DiffScalar<T> operator -(T s,const DiffScalar<T> & f)
```

AST · строки 176–178

```
177 Возвращает DiffScalar<T>(s - f.Value() , -f.Jacobian())
```

<a id="sym-486014"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 182 · function

```
DiffScalar<T> operator *(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 182–184

```
183 Возвращает DiffScalar<T>(f.Value() * g.Value(), AutoResizeAdd<T>(f.Value() * g.Jacobian(), f.Jacobian() * g.Value()))
```

<a id="sym-486015"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 188 · function

```
DiffScalar<T> operator *(const DiffScalar<T> & f,T s)
```

AST · строки 188–190

```
189 Возвращает DiffScalar<T>(f.Value() * s, f.Jacobian() * s)
```

<a id="sym-486016"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 194 · function

```
DiffScalar<T> operator *(T s,const DiffScalar<T> & f)
```

AST · строки 194–196

```
195 Возвращает DiffScalar<T>(f.Value() * s, f.Jacobian() * s)
```

<a id="sym-486017"></a>

## operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 200 · function

```
DiffScalar<T> operator /(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 200–204

```
201 Объявляет — const T invG = T(1) / g.Value();
202 Объявляет — const T fdivG = f.Value() * invG;
203 Возвращает DiffScalar<T>(fdivG, AutoResizeAdd<T>(f.Jacobian(), - fdivG * g.Jacobian()) * invG)
```

<a id="sym-486018"></a>

## operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 208 · function

```
DiffScalar<T> operator /(const DiffScalar<T> & f,T s)
```

AST · строки 208–211

```
209 Объявляет — const T invS = T(1) / s;
210 Возвращает DiffScalar<T>(f.Value() * invS, f.Jacobian() * invS)
```

<a id="sym-486019"></a>

## operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 215 · function

```
DiffScalar<T> operator /(T s,const DiffScalar<T> & f)
```

AST · строки 215–218

```
216 Объявляет — const T invF = T(1) / f.Value();
217 Возвращает DiffScalar<T>(s * invF, - invF * invF * s * f.Jacobian())
```

<a id="sym-486020"></a>

## max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 222 · function

```
DiffScalar<T> max(const DiffScalar<T> f,const DiffScalar<T> & g)
```

AST · строки 222–230

```
223 Если (f.Value() > g.Value())
224   Возвращает DiffScalar<T>(f.Value(), f.Jacobian())
225 Иначе
225   Если (f.Value() < g.Value())
226     Возвращает DiffScalar<T>(g.Value(), g.Jacobian())
227   Иначе
228     Возвращает DiffScalar<T>(f.Value(), T(0.5) * (f.Jacobian() + g.Jacobian()))
```

<a id="sym-486021"></a>

## max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 233 · function

```
DiffScalar<T> max(T s,const DiffScalar<T> & f)
```

AST · строки 233–239

```
234 Если (s > f.Value())
235   Возвращает DiffScalar<T>(s)
236 Иначе
237   Возвращает DiffScalar<T>(f.Value(), f.Jacobian())
```

<a id="sym-486022"></a>

## max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 242 · function

```
DiffScalar<T> max(const DiffScalar<T> & f,T s)
```

Возвращает результат max с аргументами s, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает max(s, f)
```

<a id="sym-486023"></a>

## min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 246 · function

```
DiffScalar<T> min(const DiffScalar<T> f,const DiffScalar<T> & g)
```

AST · строки 246–254

```
247 Если (f.Value() < g.Value())
248   Возвращает DiffScalar<T>(f.Value(), f.Jacobian())
249 Иначе
249   Если (f.Value() > g.Value())
250     Возвращает DiffScalar<T>(g.Value(), g.Jacobian())
251   Иначе
252     Возвращает DiffScalar<T>(f.Value(), T(0.5) * (f.Jacobian() + g.Jacobian()))
```

<a id="sym-486024"></a>

## min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 257 · function

```
DiffScalar<T> min(T s,const DiffScalar<T> & f)
```

AST · строки 257–263

```
258 Если (s < f.Value())
259   Возвращает DiffScalar<T>(s)
260 Иначе
261   Возвращает DiffScalar<T>(f.Value(), f.Jacobian())
```

<a id="sym-486025"></a>

## min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 266 · function

```
DiffScalar<T> min(const DiffScalar<T> & f,T s)
```

Возвращает результат min с аргументами s, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает min(s, f)
```

<a id="sym-486026"></a>

## clamp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 270 · function

```
DiffScalar<T> clamp(const DiffScalar<T> & f,T a,T b)
```

AST · строки 270–272

```
271 Возвращает max<T>(a, min<T>(b, f))
```

<a id="sym-486027"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 30 · function

```
MatrixVariable::MatrixVariable(typename std::enable_if<std::is_same<U,T>::value && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 30–31

```
31 Инициализирует — : MatrixVariable(/*updateDimension=*/R* C)
31 Пустое тело функции.
```

<a id="sym-486028"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 35 · function

```
MatrixVariable::MatrixVariable(int rows,int cols,typename std::enable_if<std::is_same<U,T>::value &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 35–36

```
36 Инициализирует — : MatrixVariable(rows, cols, /*updateDimension=*/rows* cols)
36 Пустое тело функции.
```

<a id="sym-486029"></a>

## MatrixVariable::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 38 · function

```
int MatrixVariable::Rows() const
```

Возвращает результат dimInfo.Rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает dimInfo.Rows()
```

<a id="sym-486030"></a>

## MatrixVariable::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 39 · function

```
int MatrixVariable::Cols() const
```

Возвращает результат dimInfo.Cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает dimInfo.Cols()
```

<a id="sym-486031"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 42 · function

```
void MatrixVariable::SetMatrix(const Eigen::Matrix<T,R,C> & M)
```

Передаёт управление SetMatrix с аргументами M, /*projectToManifold*/true. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает SetMatrix(M, /*projectToManifold*/true)
```

<a id="sym-486032"></a>

## MatrixVariable::Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 48 · function

```
Eigen::Map<const Eigen::Matrix<T,R,C>> MatrixVariable::Matrix() const
```

AST · строки 48–51

```
50 Возвращает Eigen::Map<const Eigen::Matrix<T, R, C>>(this->Value().data(), Rows(), Cols())
```

<a id="sym-486033"></a>

## MatrixVariable::EvaluateMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 54 · function

```
DiffDataMatrix<T,R,C> MatrixVariable::EvaluateMatrix(Context<T> * context=nullptr)
```

AST · строки 54–54

```
54 Возвращает DiffDataMatrix<T, R, C>(Rows(), Cols(), this->Evaluate(context))
```

<a id="sym-486034"></a>

## MatrixVariable::SetIdentity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 57 · function

```
void MatrixVariable::SetIdentity()
```

AST · строки 57–57

```
57 Вызывает SetMatrix(Eigen::Matrix<T, R, C>::Identity(Rows(), Cols()))
```

<a id="sym-486035"></a>

## MatrixVariable::SetRandom

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 60 · function

```
void MatrixVariable::SetRandom()
```

AST · строки 60–60

```
60 Вызывает SetMatrix(Eigen::Matrix<T, R, C>::Random(Rows(), Cols()))
```

<a id="sym-486036"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 65 · function

```
MatrixVariable::MatrixVariable(int updateDimension,typename std::enable_if<std::is_same<U,T>::value && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 65–66

```
66 Инициализирует — : VectorVariable<T>(R * C, updateDimension), dimInfo(R, C)
66 Пустое тело функции.
```

<a id="sym-486037"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 70 · function

```
MatrixVariable::MatrixVariable(int rows,int cols,int updateDimension,typename std::enable_if<std::is_same<U,T>::value &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 70–71

```
71 Инициализирует — : VectorVariable<T>(rows * cols, updateDimension), dimInfo(rows, cols)
71 Пустое тело функции.
```

<a id="sym-486038"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 77 · function

```
void MatrixVariable::SetMatrix(const Eigen::Matrix<T,R,C> & M,bool projectToManifold)
```

AST · строки 77–77

```
77 Вызывает this->SetValue(M.data(), M.size(), projectToManifold)
```

<a id="sym-486039"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 80 · function

```
void MatrixVariable::SetMatrix(const Eigen::Map<const Eigen::Matrix<T,R,C>> & M,bool projectToManifold)
```

AST · строки 80–80

```
80 Вызывает this->SetValue(M.data(), M.size(), projectToManifold)
```

<a id="sym-486040"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 95 · function

```
internal::DimInfo::DimInfo(int,int)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-486041"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 96 · function

```
int internal::DimInfo::Rows()
```

AST · строки 96–96

```
96 Возвращает R
```

<a id="sym-486042"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 97 · function

```
int internal::DimInfo::Cols()
```

AST · строки 97–97

```
97 Возвращает C
```

<a id="sym-486043"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 104 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 104–108

```
104 Инициализирует — : cols(cols)
106 Вызывает CARBON_PRECONDITION(rows == R, "invalid row size {}", rows)
107 Вызывает CARBON_PRECONDITION(cols >= 0, "invalid column size {}", cols)
```

<a id="sym-486044"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 110 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 110–110

```
110 Возвращает R
```

<a id="sym-486045"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 111 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 111–111

```
111 Возвращает cols
```

<a id="sym-486046"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 121 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 121–125

```
121 Инициализирует — : rows(rows)
123 Вызывает CARBON_PRECONDITION(rows >= 0, "invalid row size {}", rows)
124 Вызывает CARBON_PRECONDITION(cols == C, "invalid column size {}", cols)
```

<a id="sym-486047"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 127 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 127–127

```
127 Возвращает rows
```

<a id="sym-486048"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 128 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 128–128

```
128 Возвращает C
```

<a id="sym-486049"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 138 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 138–141

```
138 Инициализирует — : rows(rows), cols(cols)
140 Вызывает CARBON_PRECONDITION(rows >= 0 && cols >= 0, "invalid row and column sizes {}x{}", rows, cols)
```

<a id="sym-486050"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 143 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 143–143

```
143 Возвращает rows
```

<a id="sym-486051"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/MatrixVariable.h, строка 144 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 144–144

```
144 Возвращает cols
```

<a id="sym-486052"></a>

## PatternCheck::checkAndUpdatePattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/PatternCheck.h, строка 18 · function

```
bool PatternCheck::checkAndUpdatePattern(const Eigen::SparseMatrix<T,Options> & mat)
```

AST · строки 18–42

```
20 Если ((mat.rows() != rows) || (mat.cols() != cols) || (mat.nonZeros() != numNonZeros) || (Options != options))
25   Записывает в rows значение mat.rows()
26   Записывает в cols значение mat.cols()
27   Записывает в numNonZeros значение mat.nonZeros()
28   Записывает в options значение Options
29   Вызывает jtjPattern.resize(numNonZeros)
30   Вызывает memcpy(jtjPattern.data(), mat.innerIndexPtr(), numNonZeros * sizeof(int))
32 Иначе
34   Если (memcmp(jtjPattern.data(), mat.innerIndexPtr(), numNonZeros * sizeof(int)) == 0)
37     Возвращает false
39   Вызывает memcpy(jtjPattern.data(), mat.innerIndexPtr(), numNonZeros * sizeof(int))
41 Возвращает true
```

<a id="sym-486053"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/RobustLoss.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–47

```
22 Объявляет — int noRows = int(sparseMat->rows());
23 Объявляет — int noCols = int(sparseMat->cols());
24 Объявляет — int size = int(diagValues.size());
26 Если ((noRows == 0) && (noCols == 0))
28   Вызывает sparseMat->resize(size, size)
30 Иначе
32   Вызывает sparseMat->setZero()
35 Если ((noRows != size) || (noCols != size))
37   Вызывает CARBON_CRITICAL("Sizes do not match")
40 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
41 Вызывает triplets.reserve(size)
42 Цикл — for (int idx = 0; idx < size; idx++)
44   Вызывает triplets.push_back(Eigen::Triplet<T>(idx, idx, diagValues(idx)))
46 Вызывает sparseMat->setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-486054"></a>

## smoothL1

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/RobustLoss.h, строка 80 · function

```
DiffData<T> smoothL1(const DiffData<T> & diffData,T beta,bool calcSqrt=true)
```

AST · строки 80–152

```
83 Объявляет — int size = int(diffData.Value().size());
84 Объявляет — Vector<T> lossTerms(size);
85 Цикл — for (int idx = 0; idx < size; idx++)
87   Если (std::abs(diffData.Value()(idx)) < beta)
89     Если (calcSqrt)
91       Записывает в lossTerms(idx) значение std::sqrt(T(0.5)) * diffData.Value()(idx) / std::sqrt(beta)
93     Иначе
95       Записывает в lossTerms(idx) значение T(0.5) * std::pow(diffData.Value()(idx), T(2)) / beta
98   Иначе
100     Записывает в lossTerms(idx) значение std::abs(diffData.Value()(idx)) - T(0.5) * beta
101     Если (calcSqrt)
103       Записывает в lossTerms(idx) значение std::sqrt(lossTerms(idx))
108 Если (diffData.HasJacobian())
111   Объявляет — Vector<T> gradTerms(size);
112   Цикл — for (int idx = 0; idx < size; idx++)
114     Если (std::abs(diffData.Value()(idx)) < beta)
116       Если (calcSqrt)
118         Записывает в gradTerms(idx) значение std::sqrt(T(0.5) / beta)
120       Иначе
122         Записывает в gradTerms(idx) значение diffData.Value()(idx) / beta
125     Иначе
127       Объявляет — T sign = (diffData.Value()(idx) >= 0) ? T(1) : -T(1);
128       Если (calcSqrt)
130         Записывает в gradTerms(idx) значение T(0.5) * sign / lossTerms(idx)
132       Иначе
134         Записывает в gradTerms(idx) значение sign
140   Объявляет — SparseMatrix<T> dzdy(size, size);
141   Вызывает makeDiag(&dzdy, gradTerms)
144   Объявляет — JacobianConstPtr<T> jacobian = diffData.Jacobian().Premultiply(dzdy);
146   Возвращает DiffData<T>(lossTerms, jacobian)
148 Иначе
150   Возвращает DiffData<T>(lossTerms)
```

<a id="sym-486055"></a>

## generalizedCharbonnier

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/RobustLoss.h, строка 163 · function

```
DiffData<T> generalizedCharbonnier(const DiffData<T> & diffData,T alpha,T eps,bool calcSqrt=true,bool zeroMin=true,T smallEps=T (1e-07))
```

AST · строки 163–217

```
166 Объявляет — Vector<T> valSquared = Eigen::pow(diffData.Value().array(), T(2));
167 Объявляет — T epsSquared = std::pow(eps, T(2));
168 Объявляет — Vector<T> lossTerms = Eigen::pow(valSquared.array() + epsSquared, alpha / T(2));
170 Объявляет — T minVal = T(0);
171 Если (zeroMin)
173   Записывает в minVal значение std::pow(epsSquared, alpha / T(2))
174   Записывает в lossTerms значение lossTerms.array() - minVal
178 Если (calcSqrt)
180   Записывает в lossTerms значение Eigen::sqrt(lossTerms.array() + smallEps)
183 Если (diffData.HasJacobian())
186   Объявляет — int size = int(diffData.Value().size());
187   Объявляет — Vector<T> gradTerms(size);
188   Если (calcSqrt)
190     Если (zeroMin)
192       Записывает в gradTerms значение T(0.5) * alpha * diffData.Value().array() * Eigen::pow(valSquared.array() + epsSquared, (alpha / T(2)) - T(1)) / lossTerms.array()
194     Иначе
196       Записывает в gradTerms значение T(0.5) * alpha * diffData.Value().array() * Eigen::pow(valSquared.array() + epsSquared, (alpha / T(4)) - T(1))
199   Иначе
201     Записывает в gradTerms значение alpha * diffData.Value().array() * Eigen::pow(valSquared.array() + epsSquared, (alpha / T(2)) - T(1))
205   Объявляет — SparseMatrix<T> dzdy(size, size);
206   Вызывает makeDiag(&dzdy, gradTerms)
209   Объявляет — JacobianConstPtr<T> jacobian = diffData.Jacobian().Premultiply(dzdy);
211   Возвращает DiffData<T>(lossTerms, jacobian)
213 Иначе
215   Возвращает DiffData<T>(lossTerms)
```

<a id="sym-486056"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 19 · function

```
Variable::Variable(const Vector<T> & vector)
```

AST · строки 19–25

```
20 Инициализирует — : m_outputDimension(int(vector.size())) , m_updateDimension(int(vector.size())) , m_constant(false) , m_value(vector) , m_cachedLocalJacobian()
25 Пустое тело функции.
```

<a id="sym-486057"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 27 · function

```
Variable::Variable(int outputDimension,int updateDimension)
```

AST · строки 27–33

```
28 Инициализирует — : m_outputDimension(outputDimension) , m_updateDimension(updateDimension) , m_constant(false) , m_value(Vector<T>::Zero(m_outputDimension)) , m_cachedLocalJacobian()
33 Пустое тело функции.
```

<a id="sym-486058"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 35 · function

```
Variable::Variable(int outputDimension)
```

AST · строки 35–37

```
36 Инициализирует — : Variable(outputDimension, outputDimension)
37 Пустое тело функции.
```

<a id="sym-486059"></a>

## Variable::~Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 39 · prototype

```
Variable::~Variable()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486060"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 42 · prototype

```
Variable::Variable(Variable &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486061"></a>

## Variable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 43 · prototype

```
Variable & Variable::operator =(Variable &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486062"></a>

## Variable::OutputDimension

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 45 · function

```
int Variable::OutputDimension() const
```

AST · строки 45–45

```
45 Возвращает m_outputDimension
```

<a id="sym-486063"></a>

## Variable::UpdateDimension

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 46 · function

```
int Variable::UpdateDimension() const
```

AST · строки 46–46

```
46 Возвращает m_updateDimension
```

<a id="sym-486064"></a>

## Variable::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 47 · function

```
int Variable::Size() const
```

Возвращает результат OutputDimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает OutputDimension()
```

<a id="sym-486065"></a>

## Variable::MakeConstant

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 49 · function

```
void Variable::MakeConstant()
```

Выполняет присваивание m_constant из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в m_constant значение true
```

<a id="sym-486066"></a>

## Variable::MakeMutable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 51 · function

```
void Variable::MakeMutable()
```

Выполняет присваивание m_constant из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в m_constant значение false
```

<a id="sym-486067"></a>

## Variable::IsConstant

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 53 · function

```
bool Variable::IsConstant() const
```

AST · строки 53–53

```
53 Возвращает m_constant
```

<a id="sym-486068"></a>

## Variable::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 55 · function

```
const Vector<T> & Variable::Value() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_value
```

<a id="sym-486069"></a>

## Variable::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 57 · function

```
DiffData<T> Variable::Evaluate(Context<T> * context=nullptr)
```

AST · строки 57–67

```
59 Если (context && !IsConstant())
61   Возвращает DiffData<T>(m_value, GlobalJacobianMatrixPtr(context))
63 Иначе
65   Возвращает DiffData<T>(m_value)
```

<a id="sym-486070"></a>

## Variable::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 75 · prototype

```
void Variable::Set(const Vector<T> & value)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-486071"></a>

## Variable::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 78 · prototype

```
void Variable::Update(const Vector<T> & dx)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-486072"></a>

## Variable::RealJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 81 · prototype

```
bool Variable::RealJacobian()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-486073"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 84 · function

```
void Variable::SetValue(const VectorConstPtr<T> & valuePtr,bool projectToManifold)
```

AST · строки 84–96

```
86 Вызывает CARBON_PRECONDITION(valuePtr, "ptr needs to be valid")
87 Вызывает CARBON_PRECONDITION(valuePtr->size() == OutputDimension(), "size of vector needs to match the output dimension of the variable")
88 Если (projectToManifold)
90   Вызывает SetValue(valuePtr->data(), valuePtr->size(), projectToManifold)
92 Иначе
94   Вызывает SetValue(*valuePtr)
```

<a id="sym-486074"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 98 · function

```
void Variable::SetValue(const T * data,int64_t size,bool projectToManifold)
```

AST · строки 98–108

```
100 Вызывает CARBON_PRECONDITION(data || size == 0, "ptr needs to be valid or size of variable needs to be zero")
101 Вызывает CARBON_PRECONDITION(int(size) == OutputDimension(), "size of vector needs to match the output dimension of the variable")
102 Объявляет — Vector<T> newValue = Eigen::Map<const Vector<T>>(data, size);
103 Если (projectToManifold)
105   Вызывает ProjectToManifold(newValue)
107 Вызывает SetValue(newValue)
```

<a id="sym-486075"></a>

## Variable::InvalidateCachedJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 110 · function

```
void Variable::InvalidateCachedJacobian()
```

Передаёт управление m_cachedLocalJacobian.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-486076"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 112 · function

```
Variable::Variable(const Variable & other)
```

AST · строки 112–118

```
113 Инициализирует — : m_outputDimension(other.m_outputDimension) , m_updateDimension(other.m_updateDimension) , m_constant(other.m_constant) , m_value(other.m_value) , m_cachedLocalJacobian()
118 Пустое тело функции.
```

<a id="sym-486077"></a>

## Variable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 120 · function

```
Variable & Variable::operator =(const Variable & other)
```

Границы Ctags · строки 120–131

```
122 Если (&other != this)
124   Записывает в m_outputDimension значение other.m_outputDimension
125   Записывает в m_updateDimension значение other.m_updateDimension
126   Записывает в m_constant значение other.m_constant
127   Записывает в m_value значение other.m_value
128   Вызывает m_cachedLocalJacobian.reset()
130 Возвращает *this
```

<a id="sym-486078"></a>

## Variable::GlobalJacobianMatrixPtr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 134 · function

```
JacobianConstPtr<T> Variable::GlobalJacobianMatrixPtr(Context<T> * context)
```

AST · строки 134–152

```
136 Вызывает CARBON_PRECONDITION(context, "context needs to be valid")
139 Объявляет — SparseMatrixConstPtr<T> localJacobian = LocalJacobianMatrixPtr();
140 Вызывает CARBON_PRECONDITION(localJacobian, "local jacobian needs to be valid")
141 Вызывает CARBON_PRECONDITION(localJacobian->rows() == OutputDimension(), "number of rows of the local jacobian needs to match the output dimensions")
142 Вызывает CARBON_PRECONDITION(localJacobian->cols() == UpdateDimension(), "number of columns of the local jacobian needs to match the update dimensions")
145 Объявляет — JacobianConstPtr<T> globalJacobian = context->Map(this, localJacobian);
146 Вызывает CARBON_POSTCONDITION(globalJacobian, "global jacobian needs to be valid")
147 Вызывает CARBON_POSTCONDITION(globalJacobian->Rows() == OutputDimension(), "number of rows of the global jacobian needs to match the output dimensions")
148 Вызывает CARBON_POSTCONDITION(globalJacobian->Cols() >= UpdateDimension(), "number of columns of the global jacobian needs to be largger or equal the update dimensions")
151 Возвращает globalJacobian
```

<a id="sym-486079"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 154 · function

```
void Variable::SetValue(Vector<T> && value)
```

AST · строки 154–159

```
156 Вызывает CARBON_PRECONDITION(value.size() == OutputDimension(), "size of vector needs to match the output dimension of the variable")
157 Записывает в m_value значение std::move(value)
158 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-486080"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 161 · function

```
void Variable::SetValue(const Vector<T> & value)
```

AST · строки 161–166

```
163 Вызывает CARBON_PRECONDITION(value.size() == OutputDimension(), "size of vector needs to match the output dimension of the variable")
164 Записывает в m_value значение value
165 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-486081"></a>

## Variable::LocalJacobianMatrixPtr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 168 · function

```
SparseMatrixConstPtr<T> Variable::LocalJacobianMatrixPtr()
```

AST · строки 168–176

```
170 Вызывает CARBON_PRECONDITION(!IsConstant(), "variable should not be constant when querying the jacobian")
171 Если (!m_cachedLocalJacobian)
173   Записывает в m_cachedLocalJacobian значение CalculateLocalJacobianMatrix()
175 Возвращает m_cachedLocalJacobian
```

<a id="sym-486082"></a>

## Variable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 178 · prototype

```
SparseMatrixConstPtr<T> Variable::CalculateLocalJacobianMatrix()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-486083"></a>

## Variable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Variable.h, строка 181 · prototype

```
void Variable::ProjectToManifold(Vector<T> & value)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-486084"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 15 · function

```
VectorVariable::VectorVariable(int size)
```

AST · строки 15–15

```
15 Инициализирует — : Variable<T>(size)
15 Пустое тело функции.
```

<a id="sym-486085"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 16 · function

```
VectorVariable::VectorVariable(const Vector<T> & vector)
```

AST · строки 16–16

```
16 Инициализирует — : Variable<T>(vector)
16 Пустое тело функции.
```

<a id="sym-486086"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 17 · prototype

```
VectorVariable::VectorVariable(VectorVariable && other)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486087"></a>

## VectorVariable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 18 · prototype

```
VectorVariable & VectorVariable::operator =(VectorVariable && other)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486088"></a>

## VectorVariable::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 20 · function

```
void VectorVariable::SetZero()
```

AST · строки 20–20

```
20 Вызывает this->Set(Vector<T>::Zero(this->OutputDimension()))
```

<a id="sym-486089"></a>

## VectorVariable::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 22 · function

```
void VectorVariable::Set(const Vector<T> & value)
```

AST · строки 22–27

```
24 Вызывает CARBON_PRECONDITION(value.size() == this->OutputDimension(), "size of x needs to match the output dimension of the VectorVariable")
26 Вызывает this->SetValue(value.data(), value.size(), /*projectToManifold*/true)
```

<a id="sym-486090"></a>

## VectorVariable::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 29 · function

```
void VectorVariable::Update(const Vector<T> & dx)
```

AST · строки 29–33

```
31 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "size of dx needs to match the update dimension of the VectorVariable")
32 Вызывает Set(this->Value() + dx)
```

<a id="sym-486091"></a>

## VectorVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 35 · function

```
bool VectorVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-486092"></a>

## VectorVariable::MakeMutable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 41 · function

```
void VectorVariable::MakeMutable()
```

AST · строки 41–45

```
43 Вызывает Variable<T>::MakeMutable()
44 Вызывает m_constantIndices.clear()
```

<a id="sym-486093"></a>

## VectorVariable::MakeIndividualIndicesConstant

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 48 · function

```
void VectorVariable::MakeIndividualIndicesConstant(const std::vector<int> & constantIndices)
```

AST · строки 48–59

```
50 Перебор — for (int index : constantIndices)
52   Если ((index < 0) || (index >= this->UpdateDimension()))
54     Вызывает CARBON_CRITICAL("constant index out of bounds")
57 Записывает в m_constantIndices значение constantIndices
58 Вызывает this->InvalidateCachedJacobian()
```

<a id="sym-486094"></a>

## VectorVariable::ConstantIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 62 · function

```
const std::vector<int> & VectorVariable::ConstantIndices() const
```

Границы Ctags · строки 62–62

```
62 Возвращает m_constantIndices
```

<a id="sym-486095"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 66 · function

```
VectorVariable::VectorVariable(int size,int updateDimension)
```

AST · строки 66–66

```
66 Инициализирует — : Variable<T>(size, updateDimension)
66 Пустое тело функции.
```

<a id="sym-486096"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 68 · prototype

```
VectorVariable::VectorVariable(const VectorVariable & other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486097"></a>

## VectorVariable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 69 · prototype

```
VectorVariable & VectorVariable::operator =(const VectorVariable &)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486098"></a>

## VectorVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 72 · function

```
SparseMatrixConstPtr<T> VectorVariable::CalculateLocalJacobianMatrix()
```

AST · строки 72–100

```
74 Объявляет — const int Rows = this->OutputDimension();
75 Объявляет — const int Cols = this->UpdateDimension();
76 Вызывает CARBON_PRECONDITION(Rows == Cols, "local jacobian calculation inside VectorVariable needs to have the same update and output dimension, otherwise the subclass needs to implement the method")
78 Объявляет — SparseMatrixPtr<T> jacobianMatrix = std::make_shared<SparseMatrix<T>>(Rows, Cols);
79 Если (m_constantIndices.size() > 0)
81   Объявляет — std::vector<bool> mutableVector(Rows, true);
82   Перебор — for (int index : m_constantIndices)
84     Записывает в mutableVector[index] значение false
86   Цикл — for (int i = 0; i < Cols; i++)
88     Если (mutableVector[i])
90       Записывает в jacobianMatrix->insert(i, i) значение T(1)
93   Вызывает jacobianMatrix->makeCompressed()
95 Иначе
97   Вызывает jacobianMatrix->setIdentity()
99 Возвращает jacobianMatrix
```

<a id="sym-486099"></a>

## VectorVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VectorVariable.h, строка 103 · function

```
void VectorVariable::ProjectToManifold(Vector<T> &)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-486100"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 18 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 18–56

```
28 Вызывает CARBON_PRECONDITION(rows <= (int)A.rows(), "Number of rows ({}) to multiply is larger than size of matrix ({})", rows, A.rows())
29 Вызывает CARBON_PRECONDITION(rows * C == out.size(), "Number of rows ({}) does not match size of output ({})", rows, out.size())
30 Вызывает CARBON_PRECONDITION(cols * C == x.size(), "Number of columns of A ({}) does not match size of x ({}).", cols * C, x.size())
32 Объявляет — auto func = [&](int start, int end) { const int* rowIndices = A.outerIndexPtr(); const int* colIndices = A.innerIndexPtr(); const T* values = A.valuePtr(); for (int i = start; i < end; ++i) { Eigen::Vector<T, C> result = Eigen::Vector<T, C>::Zero(); for (int k = rowIndices[i]; k < rowIndices[i + 1]; ++k) { result += values[k] * x.segment(C * colIndices[k], C); } out.segment(C * i, C) = result; } };
47 Объявляет — std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> globalThreadPool = TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/false);
48 Если (globalThreadPool && (rows > 1000))
50   Вызывает globalThreadPool->AddTaskRangeAndWait(rows, func, 8)
52 Иначе
54   Вызывает func(0, rows)
```

<a id="sym-486101"></a>

## CARBON_NAMESPACE_BEGIN::__anonbd9af2770102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 32 · function

```
CARBON_NAMESPACE_BEGIN::__anonbd9af2770102(int start, int end)
```

Лямбда AST · строки 32–45

```
32 Захват лямбды — [&]
33 Объявляет — const int* rowIndices = A.outerIndexPtr();
34 Объявляет — const int* colIndices = A.innerIndexPtr();
35 Объявляет — const T* values = A.valuePtr();
36 Цикл — for (int i = start; i < end; ++i)
38   Объявляет — Eigen::Vector<T, C> result = Eigen::Vector<T, C>::Zero();
39   Цикл — for (int k = rowIndices[i]; k < rowIndices[i + 1]; ++k)
41     Обновляет result операцией += с values[k] * x.segment(C * colIndices[k], C)
43   Записывает в out.segment(C * i, C) значение result
```

<a id="sym-486102"></a>

## VertexOptimization::NumUnknowns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 84 · function

```
int VertexOptimization::NumUnknowns() const
```

AST · строки 84–84

```
84 Возвращает (int)Jtb.size()
```

<a id="sym-486103"></a>

## VertexOptimization::NumVariableVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 85 · function

```
int VertexOptimization::NumVariableVertices() const
```

AST · строки 85–85

```
85 Возвращает NumUnknowns() / 3
```

<a id="sym-486104"></a>

## VertexOptimization::NumVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 86 · function

```
int VertexOptimization::NumVertices() const
```

AST · строки 86–86

```
86 Возвращает numVertices
```

<a id="sym-486105"></a>

## VertexOptimization::HasFixedVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 87 · function

```
bool VertexOptimization::HasFixedVertices() const
```

AST · строки 87–87

```
87 Возвращает (NumVariableVertices() != NumVertices())
```

<a id="sym-486106"></a>

## VertexOptimization::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 89 · function

```
void VertexOptimization::SetTopology(const Mesh<T> & mesh)
```

AST · строки 89–107

```
91 Объявляет — const Eigen::SparseMatrix<T, Eigen::RowMajor> vertexLaplacian = VertexLaplacian<T>::LaplacianMatrix(mesh, VertexLaplacian<T>::Type::MEANVALUE, /*dim=*/1);
93 Записывает в baseLtL значение vertexLaplacian.transpose() * vertexLaplacian
94 Вызывает baseLtL.makeCompressed()
95 Записывает в tmpLtL значение baseLtL
96 Записывает в LtL значение baseLtL
97 Записывает в numVertices значение mesh.NumVertices()
98 Вызывает diagonalBlocks.resize(numVertices)
99 Записывает в validDiagonal значение std::vector<bool>(numVertices, false)
100 Записывает в vertexMap значение std::vector<int>(numVertices)
101 Вызывает std::iota(vertexMap.begin(), vertexMap.end(), 0)
102 Вызывает offDiagonalBlocks.clear()
103 Вызывает offDiagonalIndices.clear()
104 Записывает в Jtb значение Eigen::VectorX<T>::Zero(numVertices * 3)
106 Записывает в threadPool значение TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true)
```

<a id="sym-486107"></a>

## VertexOptimization::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 109 · function

```
void VertexOptimization::Clear(const std::vector<int> & fixVertices={})
```

AST · строки 109–151

```
111 Вызывает std::fill(validDiagonal.begin(), validDiagonal.end(), false)
112 Вызывает offDiagonalBlocks.clear()
113 Вызывает offDiagonalIndices.clear()
114 Если (fixVertices.size() > 0)
116   Объявляет — std::vector<bool> isFixed(NumVertices(), false);
117   Перебор — for (int vID : fixVertices)
119     Записывает в isFixed[vID] значение true
121   Объявляет — int mappedID = 0;
122   Цикл — for (size_t i = 0; i < isFixed.size(); ++i)
124     Если (isFixed[i])
126       Записывает в vertexMap[i] значение -1
128     Иначе
130       Записывает в vertexMap[i] значение mappedID++
133   Записывает в Jtb значение Eigen::VectorX<T>::Zero(mappedID * 3)
134   Если (NumVariableVertices() != mappedID)
136     Вызывает CARBON_CRITICAL("logic error in vertex problem")
139 Иначе
141   Если ((int)Jtb.size() == numVertices * 3)
143     Вызывает Jtb.setZero()
145   Иначе
147     Вызывает std::iota(vertexMap.begin(), vertexMap.end(), 0)
148     Записывает в Jtb значение Eigen::VectorX<T>::Zero(numVertices * 3)
```

<a id="sym-486108"></a>

## VertexOptimization::Setup

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 153 · function

```
void VertexOptimization::Setup(const Eigen::Matrix<T,3,-1> & vertexOffsets,T laplacianRegularization,T offsetRegularization,T updateRegularization)
```

AST · строки 153–269

```
155 Объявляет — Eigen::VectorX<T> res(NumUnknowns());
156 Если (HasFixedVertices())
162   Объявляет — const int* rowIndices = baseLtL.outerIndexPtr();
163   Объявляет — const int* colIndices = baseLtL.innerIndexPtr();
164   Объявляет — const T* values = baseLtL.valuePtr();
165   Объявляет — int* modRowIndices = tmpLtL.outerIndexPtr();
166   Объявляет — int* modColIndices = tmpLtL.innerIndexPtr();
167   Объявляет — T* modValues = tmpLtL.valuePtr();
168   Объявляет — int outIdx = 0;
169   Объявляет — int lastvID = -1;
170   Цикл — for (int i = 0; i < NumVertices(); ++i)
172     Объявляет — const int vID = vertexMap[i];
173     Если (vID >= 0)
175       Если (vID != lastvID + 1)
177         Вызывает CARBON_CRITICAL("vids not matching")
179       Записывает в modRowIndices[vID] значение outIdx
180       Цикл — for (int inIdx = rowIndices[i]; inIdx < rowIndices[i + 1]; ++inIdx)
182         Записывает в modColIndices[outIdx] значение colIndices[inIdx]
183         Записывает в modValues[outIdx] значение laplacianRegularization * values[inIdx]
184         Если (colIndices[inIdx] == i)
188           Обновляет modValues[outIdx] операцией += с offsetRegularization
190         Операция — outIdx++
192       Записывает в modRowIndices[vID + 1] значение outIdx
193       Записывает в lastvID значение vID
197   Вызывает LaplacianMultiplication<T, 3>(res, tmpLtL, Eigen::Map<const Eigen::VectorX<T>>(vertexOffsets.data(), vertexOffsets.size()), NumVariableVertices(), NumVertices())
200   Объявляет — const int* rowIndices = tmpLtL.outerIndexPtr();
201   Объявляет — const int* colIndices = tmpLtL.innerIndexPtr();
202   Объявляет — const T* values = tmpLtL.valuePtr();
203   Объявляет — int* modRowIndices = LtL.outerIndexPtr();
204   Объявляет — int* modColIndices = LtL.innerIndexPtr();
205   Объявляет — T* modValues = LtL.valuePtr();
206   Объявляет — int outIdx = 0;
207   Цикл — for (int i = 0; i < NumVariableVertices(); ++i)
209     Записывает в modRowIndices[i] значение outIdx
210     Цикл — for (int inIdx = rowIndices[i]; inIdx < rowIndices[i + 1]; ++inIdx)
212       Объявляет — const int loc = vertexMap[colIndices[inIdx]];
213       Если (loc >= 0)
215         Записывает в modColIndices[outIdx] значение loc
216         Записывает в modValues[outIdx] значение values[inIdx]
217         Операция — outIdx++
220     Записывает в modRowIndices[i + 1] значение outIdx
224 Иначе
227   Объявляет — const int* rowIndices = baseLtL.outerIndexPtr();
228   Объявляет — const int* colIndices = baseLtL.innerIndexPtr();
229   Объявляет — const T* values = baseLtL.valuePtr();
230   Объявляет — T* modValues = LtL.valuePtr();
231   Цикл — for (int i = 0; i < NumVertices(); ++i)
233     Цикл — for (int j = rowIndices[i]; j < rowIndices[i + 1]; ++j)
235       Записывает в modValues[j] значение laplacianRegularization * values[j]
236       Если (colIndices[j] == i)
240         Обновляет modValues[j] операцией += с offsetRegularization
244   Вызывает LaplacianMultiplication<T, 3>(res, LtL, Eigen::Map<const Eigen::VectorX<T>>(vertexOffsets.data(), vertexOffsets.size()), (int)LtL.rows(), NumVertices())
247 Обновляет Jtb операцией -= с res
251 Цикл — for (int i = 0; i < NumVariableVertices(); ++i)
253   Цикл — for (typename Eigen::SparseMatrix<T, Eigen::RowMajor>::InnerIterator it(LtL, i); it; ++it)
255     Если (it.col() == i)
257       Обновляет it.valueRef() операцией += с updateRegularization
```

<a id="sym-486109"></a>

## VertexOptimization::AddConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 272 · function

```
void VertexOptimization::AddConstraints(const VertexConstraints<T,ResidualSize,NumConstraintVertices> & vertexConstraints)
```

AST · строки 272–311

```
274 Цикл — for (int i = 0; i < vertexConstraints.NumberOfConstraints(); ++i)
276   Объявляет — const auto& j = vertexConstraints.Jacobians()[i];
277   Объявляет — const auto& weights = vertexConstraints.WeightsPerVertex()[i];
278   Объявляет — const auto& vIDs = vertexConstraints.VertexIDs()[i];
279   Объявляет — const Eigen::Matrix<T, 3, 3> jtj = j.transpose() * j;
280   Цикл — for (int e = 0; e < NumConstraintVertices; ++e)
282     Объявляет — const int vID = vIDs[e];
283     Объявляет — const int loc = vertexMap[vID];
284     Если (loc < 0)
284       Переходит к следующей итерации — continue;
285     Объявляет — const T weightSquared = weights[e] * weights[e];
286     Если (validDiagonal[loc])
288       Обновляет diagonalBlocks[loc] операцией += с weightSquared * jtj
290     Иначе
292       Записывает в diagonalBlocks[loc] значение weightSquared * jtj
293       Записывает в validDiagonal[loc] значение true
295     Обновляет Jtb.segment(3 * loc, 3) операцией += с -weights[e] * j.transpose() * vertexConstraints.Residual().segment(ResidualSize * i, ResidualSize)
298   Цикл — for (int e1 = 0; e1 < NumConstraintVertices; ++e1)
300     Объявляет — const int loc1 = vertexMap[vIDs[e1]];
301     Если (loc1 < 0)
301       Переходит к следующей итерации — continue;
302     Цикл — for (int e2 = e1 + 1; e2 < NumConstraintVertices; ++e2)
304       Объявляет — const int loc2 = vertexMap[vIDs[e2]];
305       Если (loc2 < 0)
305         Переходит к следующей итерации — continue;
306       Вызывает offDiagonalBlocks.push_back(weights[e1] * weights[e2] * jtj)
307       Вызывает offDiagonalIndices.push_back({ loc1, loc2 })
```

<a id="sym-486110"></a>

## VertexOptimization::Rhs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 313 · function

```
const Eigen::VectorX<T> & VertexOptimization::Rhs() const
```

Границы Ctags · строки 313–313

```
313 Возвращает Jtb
```

<a id="sym-486111"></a>

## VertexOptimization::DiagonalPreconditioner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 315 · function

```
Eigen::VectorX<T> VertexOptimization::DiagonalPreconditioner() const
```

AST · строки 315–348

```
317 Объявляет — Eigen::VectorX<T> diag = Eigen::VectorX<T>::Ones(NumUnknowns());
318 Объявляет — const int* rowIndices = LtL.outerIndexPtr();
319 Объявляет — const int* colIndices = LtL.innerIndexPtr();
320 Объявляет — const T* values = LtL.valuePtr();
321 Цикл — for (int i = 0; i < NumVariableVertices(); ++i)
323   Цикл — for (int j = rowIndices[i]; j < rowIndices[i + 1]; ++j)
325     Если (colIndices[j] == i)
327       Вызывает diag.segment(3 * i, 3).fill(values[j])
332 Цикл — for (int i = 0; i < NumVariableVertices(); ++i)
334   Если (validDiagonal[i])
336     Обновляет diag.segment(3 * i, 3) операцией += с diagonalBlocks[i].diagonal()
340 Цикл — for (int i = 0; i < (int)diag.size(); ++i)
342   Если (diag[i] != 0)
344     Записывает в diag[i] значение T(1) / diag[i]
347 Возвращает diag
```

<a id="sym-486112"></a>

## VertexOptimization::NumSegments

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 350 · function

```
int VertexOptimization::NumSegments() const
```

AST · строки 350–350

```
350 Возвращает 2
```

<a id="sym-486113"></a>

## VertexOptimization::MatrixMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 352 · function

```
void VertexOptimization::MatrixMultiply(Eigen::Ref<Eigen::VectorX<T>> out,int segmentId,Eigen::Ref<const Eigen::VectorX<T>> x) const
```

AST · строки 352–376

```
354 Если (segmentId == 0)
356   Вызывает out.setZero()
357   Цикл — for (int i = 0; i < NumVariableVertices(); ++i)
359     Если (validDiagonal[i])
361       Обновляет out.segment(3 * i, 3) операцией += с diagonalBlocks[i] * x.segment(3 * i, 3)
364   Цикл — for (size_t i = 0; i < offDiagonalBlocks.size(); ++i)
366     Объявляет — const int vID1 = offDiagonalIndices[i].first;
367     Объявляет — const int vID2 = offDiagonalIndices[i].second;
368     Обновляет out.segment(3 * vID2, 3) операцией += с offDiagonalBlocks[i] * x.segment(3 * vID1, 3)
369     Обновляет out.segment(3 * vID1, 3) операцией += с offDiagonalBlocks[i] * x.segment(3 * vID2, 3)
372 Иначе
374   Вызывает LaplacianMultiplication<T, 3>(out, LtL, x, NumVariableVertices(), NumVariableVertices())
```

<a id="sym-486114"></a>

## VertexOptimization::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/VertexOptimization.h, строка 378 · function

```
Eigen::Matrix<T,3,-1> VertexOptimization::Solve(int cgIterations) const
```

AST · строки 378–401

```
380 Объявляет — ParallelPCG<VertexOptimization<T>> solver(threadPool);
381 Объявляет — const Eigen::VectorX<T> dx = solver.Solve(cgIterations, *this);
382 Если (HasFixedVertices())
385   Объявляет — Eigen::Matrix<T, 3, -1> result = Eigen::Matrix<T, 3, -1>::Zero(3, NumVertices());
386   Цикл — for (int vID = 0; vID < NumVertices(); ++vID)
388     Объявляет — const int loc = vertexMap[vID];
389     Если (loc >= 0)
391       Записывает в result.col(vID) значение dx.segment(3 * loc, 3)
394   Возвращает result
396 Иначе
399   Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>(dx.data(), 3, dx.size() / 3)
```

<a id="sym-486115"></a>

## AddFunction::AddFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AddFunction.h, строка 19 · function

```
AddFunction::AddFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-486116"></a>

## AddFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AddFunction.h, строка 21 · function

```
DiffData<T> AddFunction::Evaluate(const DiffData<T> & a,const DiffData<T> & b) const
```

AST · строки 21–40

```
23 Вызывает CARBON_PRECONDITION(a.Value().size() == b.Value().size(), "dimensions need to match for DiffData addition")
25 Объявляет — JacobianConstPtr<T> Jacobian;
26 Если (a.HasJacobian() && b.HasJacobian())
29   Записывает в Jacobian значение a.Jacobian().Add(b.JacobianPtr())
31 Иначе
31   Если (a.HasJacobian())
33     Записывает в Jacobian значение a.JacobianPtr()
35   Иначе
35     Если (b.HasJacobian())
37       Записывает в Jacobian значение b.JacobianPtr()
39 Возвращает DiffData<T>(a.Value() + b.Value(), Jacobian)
```

<a id="sym-486117"></a>

## AddFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AddFunction.h, строка 43 · function

```
DiffDataMatrix<T,R,C> AddFunction::Evaluate(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b) const
```

AST · строки 43–48

```
45 Вызывает CARBON_PRECONDITION(a.Rows() == b.Rows(), "dimensions need to match for DiffData addition")
46 Вызывает CARBON_PRECONDITION(a.Cols() == b.Cols(), "dimensions need to match for DiffData addition")
47 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), Evaluate((const DiffData<T>&)a, (const DiffData<T>&)b))
```

<a id="sym-486118"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AddFunction.h, строка 52 · function

```
DiffData<T> operator +(const DiffData<T> & a,const DiffData<T> & b)
```

AST · строки 52–52

```
52 Возвращает AddFunction<T>().Evaluate(a, b)
```

<a id="sym-486119"></a>

## operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AddFunction.h, строка 55 · function

```
DiffDataMatrix<T,R,C> operator +(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b)
```

AST · строки 55–55

```
55 Возвращает AddFunction<T>().Evaluate(a, b)
```

<a id="sym-486120"></a>

## AxisConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/AxisConstraintFunction.h, строка 18 · function

```
DiffData<T> AxisConstraintFunction::Evaluate(const DiffDataMatrix<T,3,-1> & v,const int axis,const int minIndex,const int maxIndex,const T targetLength,const T weight)
```

AST · строки 18–47

```
22 Объявляет — const T minValue = v.Matrix().col(minIndex)[axis];
23 Объявляет — const T maxValue = v.Matrix().col(maxIndex)[axis];
24 Объявляет — const T length = maxValue - minValue;
26 Объявляет — const T sqrtWeight = std::sqrt(weight);
28 Объявляет — Vector<T> residual(1);
29 Записывает в residual[0] значение (length - targetLength) * sqrtWeight
31 Объявляет — JacobianConstPtr<T> Jacobian;
32 Если (v.HasJacobian())
35   Объявляет — std::vector<Eigen::Triplet<float>> triplets;
36   Вызывает triplets.reserve(2)
37   Вызывает triplets.push_back(Eigen::Triplet<T>(0, 3 * minIndex + axis, -sqrtWeight))
38   Вызывает triplets.push_back(Eigen::Triplet<T>(0, 3 * maxIndex + axis, sqrtWeight))
41   Объявляет — SparseMatrix<T> J(1, v.Size());
42   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
43   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
46 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486121"></a>

## BarycentricCoordinatesFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 26 · function

```
DiffDataMatrix<T,R,-1> BarycentricCoordinatesFunction::Evaluate(const DiffDataMatrix<T,R,-1> & vertices,const std::vector<BarycentricCoordinates<T,C>> & barycentricCoordinates)
```

AST · строки 26–63

```
28 Объявляет — const int numElements = int(barycentricCoordinates.size());
30 Объявляет — Vector<T> result(numElements * R);
31 Цикл — for (int i = 0; i < numElements; ++i)
33   Записывает в result.segment(i * R, R) значение barycentricCoordinates[i].template Evaluate<R>(vertices.Matrix())
36 Объявляет — JacobianConstPtr<T> Jacobian;
37 Если (vertices.HasJacobian() && (vertices.Jacobian().NonZeros() > 0))
39   Объявляет — SparseMatrix<T> localJacobian(R * numElements, vertices.Size());
40   Вызывает localJacobian.reserve(numElements * C * R)
41   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
42   Цикл — for (int i = 0; i < numElements; ++i)
44     Цикл — for (int k = 0; k < R; ++k)
46       Вызывает localJacobian.startVec(i * R + k)
47       Цикл — for (int j = 0; j < C; ++j)
49         Объявляет — const T w = barycentricCoordinates[i].Weight(j);
50         Объявляет — const int vID = barycentricCoordinates[i].Index(j);
51         Если (w != T(0.0))
53           Записывает в localJacobian.insertBackByOuterInnerUnordered(i * R + k, vID * R + k) значение w
58   Вызывает localJacobian.finalize()
59   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
62 Возвращает DiffDataMatrix<T, R, -1>(R, numElements, DiffData<T>(std::move(result), Jacobian))
```

<a id="sym-486122"></a>

## BarycentricCoordinatesFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 66 · function

```
DiffDataMatrix<T,R,-1> BarycentricCoordinatesFunction::Evaluate(const DiffDataMatrix<T,R,-1> & vertices,const std::vector<BarycentricCoordinatesExt<T,C>> & barycentricCoordinates)
```

AST · строки 66–103

```
68 Объявляет — const int numElements = int(barycentricCoordinates.size());
70 Объявляет — Vector<T> result(numElements * R);
71 Цикл — for (int i = 0; i < numElements; ++i)
73   Записывает в result.segment(i * R, R) значение barycentricCoordinates[i].template Evaluate<R>(vertices.Matrix())
76 Объявляет — JacobianConstPtr<T> Jacobian;
77 Если (vertices.HasJacobian() && (vertices.Jacobian().NonZeros() > 0))
79   Объявляет — SparseMatrix<T> localJacobian(R * numElements, vertices.Size());
80   Вызывает localJacobian.reserve(numElements * C * R)
81   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
82   Цикл — for (int i = 0; i < numElements; ++i)
84     Цикл — for (int k = 0; k < R; ++k)
86       Вызывает localJacobian.startVec(i * R + k)
87       Цикл — for (int j = 0; j < C; ++j)
89         Объявляет — const T w = barycentricCoordinates[i].Weight(j);
90         Объявляет — const int vID = barycentricCoordinates[i].Index(j);
91         Если (w != T(0.0))
93           Записывает в localJacobian.insertBackByOuterInner(i * R + k, vID * R + k) значение w
98   Вызывает localJacobian.finalize()
99   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
102 Возвращает DiffDataMatrix<T, R, -1>(R, numElements, DiffData<T>(std::move(result), Jacobian))
```

<a id="sym-486123"></a>

## BarycentricCoordinatesFunctionExt::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 118 · function

```
DiffDataMatrix<T,3,-1> BarycentricCoordinatesFunctionExt::Evaluate(const DiffDataMatrix<T,2,-1> & barycentricUVNew,const Eigen::Matrix<T,3,-1> & vertices,const std::vector<BarycentricCoordinatesExt<T,3>> & barycentricCoordinatesOld)
```

AST · строки 118–155

```
121 Объявляет — const int numElements = int(barycentricCoordinatesOld.size());
123 Объявляет — Vector<T> result(numElements * 3);
124 Цикл — for (int i = 0; i < numElements; ++i)
126   Записывает в result.segment(i * 3, 3) значение vertices.col(barycentricCoordinatesOld[i].Indices()[0]) * barycentricUVNew.Matrix()(0, i) + vertices.col(barycentricCoordinatesOld[i].Indices()[1]) * barycentricUVNew.Matrix()(1, i) + vertices.col(barycentricCoordinatesOld[i].Indices()[2]) * (T(1) - barycentricUVNew.Matrix()(0, i) - barycentricUVNew.Matrix()(1, i))
131 Объявляет — JacobianConstPtr<T> Jacobian;
132 Если (barycentricUVNew.HasJacobian())
134   Объявляет — SparseMatrix<T> localJacobian(3 * numElements, numElements * 2);
135   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
136   Вызывает triplets.reserve(numElements * 2 * 3)
137   Цикл — for (int i = 0; i < numElements; ++i)
139     Объявляет — Eigen::Matrix<T, 3, 2> Ji;
140     Записывает в Ji.col(0) значение vertices.col(barycentricCoordinatesOld[i].Indices()[0]) - vertices.col(barycentricCoordinatesOld[i].Indices()[2])
141     Записывает в Ji.col(1) значение vertices.col(barycentricCoordinatesOld[i].Indices()[1]) - vertices.col(barycentricCoordinatesOld[i].Indices()[2])
142     Цикл — for (int k = 0; k < 3; ++k)
144       Цикл — for (int j = 0; j < 2; ++j)
146         Вызывает triplets.push_back(Eigen::Triplet<T>(i * 3 + k, 2 * i + j, Ji(k, j)))
150   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
151   Записывает в Jacobian значение barycentricUVNew.Jacobian().Premultiply(localJacobian)
154 Возвращает DiffDataMatrix<T, 3, -1>(3, numElements, DiffData<T>(std::move(result), Jacobian))
```

<a id="sym-486124"></a>

## BarycentricPointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/BarycentricPointPointConstraintFunction.h, строка 20 · function

```
DiffData<T> BarycentricPointPointConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const std::vector<BarycentricCoordinates<T,3>> & barycentricCoordinates,const Eigen::Matrix<T,C,-1> & targets,const Vector<T> & weights,const T wPoint2Point)
```

AST · строки 20–66

```
26 Объявляет — const int numConstraints = int(barycentricCoordinates.size());
28 Если (numConstraints != int(targets.cols()))
29   Вызывает CARBON_CRITICAL("barycentric point point constraint: number of vertices and targets not matching")
31 Если (numConstraints != int(weights.size()))
32   Вызывает CARBON_CRITICAL("barycentric point point constraint: number of vertices and weights not matching")
35 Объявляет — const T sqrtwPoint2Point = std::sqrt(wPoint2Point);
37 Объявляет — Vector<T> residual(C * numConstraints);
38 Цикл — for (int i = 0; i < numConstraints; i++)
39   Записывает в residual.template segment<C>(C * i) значение sqrtwPoint2Point * weights[i] * (barycentricCoordinates[i].template Evaluate<C>(v.Matrix()) - targets.col(i))
42 Объявляет — JacobianConstPtr<T> Jacobian;
43 Если (v.HasJacobian())
44   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
45   Вызывает triplets.reserve(C * numConstraints)
46   Цикл — for (int i = 0; i < numConstraints; i++)
47     Цикл — for (int k = 0; k < C; k++)
48       Объявляет — const T val = sqrtwPoint2Point * weights[i];
49       Цикл — for (int j = 0; j < 3; j++)
50         Объявляет — const T w = barycentricCoordinates[i].Weight(j);
51         Объявляет — const int vID = barycentricCoordinates[i].Index(j);
52         Если (w != T(0.0))
53           Вызывает triplets.emplace_back(C * i + k, vID * C + k, w * val)
59   Объявляет — SparseMatrix<T> J(C * numConstraints, C * numConstraints);
60   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
62   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
65 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486125"></a>

## ColwiseAddFunction::ColwiseAddFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ColwiseAddFunction.h, строка 18 · function

```
ColwiseAddFunction::ColwiseAddFunction()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-486126"></a>

## ColwiseAddFunction::colwiseAddFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ColwiseAddFunction.h, строка 21 · function

```
DiffDataMatrix<T,R,C> ColwiseAddFunction::colwiseAddFunction(const DiffDataMatrix<T,R,C> & matA,const DiffDataMatrix<T,R,1> & vecB) const
```

AST · строки 21–48

```
23 Вызывает CARBON_PRECONDITION(matA.Rows() == vecB.Size(), "row size needs to match the vector size that is added per column")
25 Объявляет — Vector<T> output(matA.Size());
26 Записывает в Eigen::Map<Eigen::MatrixX<T>>(output.data(), matA.Rows(), matA.Cols()) значение matA.Matrix().colwise() + vecB.Value()
28 Объявляет — JacobianConstPtr<T> outputJacobian = matA.JacobianPtr();
30 Если (vecB.HasJacobian() && (vecB.Jacobian().NonZeros() > 0))
34   Объявляет — JacobianConstPtr<T> repeatedJacobian = vecB.Jacobian().Repeat(matA.Cols());
36   Если (outputJacobian)
39     Записывает в outputJacobian значение outputJacobian->Add(repeatedJacobian)
41   Иначе
43     Записывает в outputJacobian значение repeatedJacobian
47 Возвращает DiffDataMatrix<T, R, C>(matA.Rows(), matA.Cols(), DiffData<T>(std::move(output), outputJacobian))
```

<a id="sym-486127"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–100

```
16 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
18 Объявляет — const Vector<T> p = dq.Value().block(0, 0, 4, 1);
19 Объявляет — const Vector<T> q = dq.Value().block(4, 0, 4, 1);
21 Объявляет — const T pNormSquare = p[0] * p[0] + p[1] * p[1] + p[2] * p[2] + p[3] * p[3];
22 Объявляет — const T pNorm = std::sqrt(pNormSquare);
23 Объявляет — const T pNormCube = pNorm * pNormSquare;
24 Объявляет — const T pNormFifth = pNormSquare * pNormCube;
25 Объявляет — const T oneOverPNorm = T(1) / pNorm;
26 Объявляет — const T oneOverPNormCube = T(1) / pNormCube;
27 Объявляет — const T oneOverPNormFifth = T(1) / pNormFifth;
28 Объявляет — const T pDotQ = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] + p[3] * q[3];
30 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
31 Вызывает triplets.reserve(64)
34 Цикл — for (int i = 0; i < 4; ++i)
36   Цикл — for (int j = 0; j < 4; ++j)
38     Объявляет — T value;
39     Если (i == j)
41       Записывает в value значение (pNormSquare - p[i] * p[i]) * oneOverPNormCube
43     Иначе
45       Записывает в value значение -p[i] * p[j] * oneOverPNormCube
47     Вызывает triplets.push_back(Eigen::Triplet<T>(i, j, value))
52 Цикл — for (int i = 0; i < 4; ++i)
54   Цикл — for (int j = 4; j < 8; ++j)
56     Вызывает triplets.push_back(Eigen::Triplet<T>(i, j, T(0)))
61 Цикл — for (int i = 0; i < 4; ++i)
63   Цикл — for (int j = 0; j < 4; ++j)
65     Объявляет — T value;
66     Если (i == j)
68       Записывает в value значение -(T(2) * p[i] * q[i] + pDotQ) * oneOverPNormCube + T(3) * p[i] * p[i] * pDotQ * oneOverPNormFifth
70     Иначе
72       Записывает в value значение -(p[i] * q[j] + p[j] * q[i]) * oneOverPNormCube + T(3) * p[i] * p[j] * pDotQ * oneOverPNormFifth
74     Вызывает triplets.push_back(Eigen::Triplet<T>(i + 4, j, value))
79 Цикл — for (int i = 0; i < 4; ++i)
81   Цикл — for (int j = 0; j < 4; ++j)
83     Объявляет — T value;
84     Если (i == j)
86       Записывает в value значение oneOverPNorm - p[i] * p[i] * oneOverPNormCube
88     Иначе
90       Записывает в value значение -p[i] * p[j] * oneOverPNormCube
92     Вызывает triplets.push_back(Eigen::Triplet<T>(i + 4, j + 4, value))
96 Объявляет — SparseMatrix<T> normalizationJacobian(8, 8);
97 Вызывает normalizationJacobian.setFromTriplets(triplets.begin(), triplets.end())
99 Возвращает normalizationJacobian
```

<a id="sym-486128"></a>

## DualQuaternionNormalizeDiff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 103 · function

```
DiffData<T> DualQuaternionNormalizeDiff(const DiffData<T> & dq)
```

AST · строки 103–137

```
105 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
107 Объявляет — const Vector<T> p = dq.Value().block(0, 0, 4, 1);
108 Объявляет — const Vector<T> q = dq.Value().block(4, 0, 4, 1);
110 Объявляет — const T pNormSquare = p[0] * p[0] + p[1] * p[1] + p[2] * p[2] + p[3] * p[3];
111 Объявляет — const T pNorm = std::sqrt(pNormSquare);
112 Объявляет — const T pNormCube = pNorm * pNormSquare;
114 Объявляет — const T oneOverPNorm = T(1) / pNorm;
115 Объявляет — const T oneOverPNormCube = T(1) / pNormCube;
117 Объявляет — const T pDotQ = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] + p[3] * q[3];
119 Объявляет — Vector<T> result(8);
120 Записывает в result[0] значение p[0] * oneOverPNorm
121 Записывает в result[1] значение p[1] * oneOverPNorm
122 Записывает в result[2] значение p[2] * oneOverPNorm
123 Записывает в result[3] значение p[3] * oneOverPNorm
124 Записывает в result[4] значение q[0] * oneOverPNorm - p[0] * pDotQ * oneOverPNormCube
125 Записывает в result[5] значение q[1] * oneOverPNorm - p[1] * pDotQ * oneOverPNormCube
126 Записывает в result[6] значение q[2] * oneOverPNorm - p[2] * pDotQ * oneOverPNormCube
127 Записывает в result[7] значение q[3] * oneOverPNorm - p[3] * pDotQ * oneOverPNormCube
129 Объявляет — JacobianConstPtr<T> jacobian;
130 Если (dq.HasJacobian() && (dq.Jacobian().NonZeros() > 0))
132   Объявляет — SparseMatrix<T> normalizationJacobian = DualQuaternionNormalizationJacobian(dq);
133   Записывает в jacobian значение dq.Jacobian().Premultiply(normalizationJacobian)
136 Возвращает DiffData<T>(std::move(result), jacobian)
```

<a id="sym-486129"></a>

## DualQuaternionVectorTransformDiff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 140 · function

```
DiffData<T> DualQuaternionVectorTransformDiff(const DiffData<T> & dq,const Eigen::Vector3<T> & v)
```

AST · строки 140–163

```
142 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
143 Объявляет — Vector<T> v2 = DualQuaternionVectorTransform<T, false>(v, dq.Value());
145 Объявляет — JacobianConstPtr<T> jacobian;
146 Если (dq.HasJacobian() && (dq.Jacobian().NonZeros() > 0))
148   Объявляет — const Vector<T> dq_conj = DualQuaternionDualQuatConjugate<T, false>(dq.Value());
149   Объявляет — const Vector<T> v_ext = Eigen::Matrix<T, 8, 1> { T(0), T(0), T(0), T(1), v[0], v[1], v[2], T(0) };
150   Объявляет — const Vector<T> dq_v = DualQuaternionMultiplication<T, false>(dq.Value(), v_ext);
151   Объявляет — const Vector<T> v_dq_conj = DualQuaternionMultiplication<T, false>(v_ext, dq_conj);
153   Объявляет — const Eigen::Matrix<T, 8, 8> I = Eigen::DiagonalMatrix<T, 8, 8>({ T(-1), T(-1), T(-1), T(1), T(1), T(1), T(1), T(-1) });
154   Объявляет — const Eigen::Matrix<T, 8, 8> S_dq_v = MatrixOfDualQuaternionPreMultiplication(dq_v);
155   Объявляет — const Eigen::Matrix<T, 8, 8> S_v_dq_conj_post = MatrixOfDualQuaternionPostMultiplication(v_dq_conj);
156   Объявляет — const Eigen::Matrix<T, 8, 8> full_jacobian = (S_dq_v * I + S_v_dq_conj_post);
158   Объявляет — const SparseMatrix<T> operation_jacobian = full_jacobian.block(4, 0, 3, 8).sparseView();
160   Записывает в jacobian значение dq.Jacobian().Premultiply(operation_jacobian)
162 Возвращает DiffData<T>(std::move(v2), jacobian)
```

<a id="sym-486130"></a>

## DualQuaternionVectorTransformDiff_2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 166 · function

```
DiffData<T> DualQuaternionVectorTransformDiff_2(const DiffData<T> & dq,const Eigen::Vector3<T> & v)
```

AST · строки 166–221

```
168 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
170 Объявляет — const Eigen::Vector4<T> p = dq.Value().block(0, 0, 4, 1);
171 Объявляет — const Eigen::Vector4<T> q = dq.Value().block(4, 0, 4, 1);
173 Объявляет — const T t0 = p(3) * v(0) - p(2) * v(1) + p(1) * v(2) + q(0);
174 Объявляет — const T t1 = p(2) * v(0) + p(3) * v(1) - p(0) * v(2) + q(1);
175 Объявляет — const T t2 = -p(1) * v(0) + p(0) * v(1) + p(3) * v(2) + q(2);
176 Объявляет — const T t3 = -p(0) * v(0) - p(1) * v(1) - p(2) * v(2) + q(3);
177 Объявляет — Eigen::Vector3<T> v2;
178 Записывает в v2(0) значение p(3) * q(0) - p(2) * q(1) + p(1) * q(2) - p(0) * q(3) - p(0) * t3 + p(1) * t2 - p(2) * t1 + p(3) * t0
179 Записывает в v2(1) значение p(2) * q(0) + p(3) * q(1) - p(0) * q(2) - p(1) * q(3) - p(0) * t2 - p(1) * t3 + p(2) * t0 + p(3) * t1
180 Записывает в v2(2) значение -p(1) * q(0) + p(0) * q(1) + p(3) * q(2) - p(2) * q(3) + p(0) * t1 - p(1) * t0 - p(2) * t3 + p(3) * t2
182 Объявляет — JacobianConstPtr<T> jacobian;
183 Если (dq.HasJacobian() && (dq.Jacobian().NonZeros() > 0))
185   Объявляет — Eigen::Matrix<T, 3, 8> jj;
186   Вызывает jj.setZero()
187   Записывает в jj(0, 0) значение T(2) * (p(0) * v(0) + p(1) * v(1) + p(2) * v(2) - q(3))
188   Записывает в jj(0, 1) значение T(2) * (-p(1) * v(0) + p(0) * v(1) + p(3) * v(2) + q(2))
189   Записывает в jj(0, 2) значение T(2) * (-p(2) * v(0) + p(0) * v(2) - p(3) * v(1) - q(1))
190   Записывает в jj(0, 3) значение T(2) * (p(3) * v(0) - p(2) * v(1) + p(1) * v(2) + q(0))
191   Записывает в jj(0, 4) значение T(2) * p(3)
192   Записывает в jj(0, 5) значение -T(2) * p(2)
193   Записывает в jj(0, 6) значение T(2) * p(1)
194   Записывает в jj(0, 7) значение -T(2) * p(0)
196   Записывает в jj(1, 0) значение T(2) * (-p(0) * v(1) - p(3) * v(2) + p(1) * v(0) - q(2))
197   Записывает в jj(1, 1) значение T(2) * (p(1) * v(1) + p(0) * v(0) + p(2) * v(2) - q(3))
198   Записывает в jj(1, 2) значение T(2) * (-p(2) * v(1) + p(1) * v(2) + p(3) * v(0) + q(0))
199   Записывает в jj(1, 3) значение T(2) * (-p(0) * v(2) + p(2) * v(0) + p(3) * v(1) + q(1))
200   Записывает в jj(1, 4) значение T(2) * p(2)
201   Записывает в jj(1, 5) значение T(2) * p(3)
202   Записывает в jj(1, 6) значение -T(2) * p(0)
203   Записывает в jj(1, 7) значение -T(2) * p(1)
205   Записывает в jj(2, 0) значение T(2) * (-p(0) * v(2) + p(2) * v(0) + p(3) * v(1) + q(1))
206   Записывает в jj(2, 1) значение T(2) * (-p(1) * v(2) + p(2) * v(1) - p(3) * v(0) - q(0))
207   Записывает в jj(2, 2) значение T(2) * (p(0) * v(0) + p(1) * v(1) + p(2) * v(2) - q(3))
208   Записывает в jj(2, 3) значение T(2) * (p(0) * v(1) - p(1) * v(0) + p(3) * v(2) + q(2))
209   Записывает в jj(2, 4) значение -T(2) * p(1)
210   Записывает в jj(2, 5) значение T(2) * p(0)
211   Записывает в jj(2, 6) значение T(2) * p(3)
212   Записывает в jj(2, 7) значение -T(2) * p(2)
218   Записывает в jacobian значение dq.Jacobian().Premultiply(jj.sparseView())
220 Возвращает DiffData<T>(v2, jacobian)
```

<a id="sym-486131"></a>

## DualQuaternionShapeTransformDiff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 224 · function

```
DiffDataMatrix<T,3,-1> DualQuaternionShapeTransformDiff(const DiffData<T> & dq,const Eigen::Matrix<T,3,-1> & v)
```

AST · строки 224–290

```
226 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
227 Объявляет — const int nVertices = static_cast<int>(v.cols());
229 Объявляет — const Eigen::Vector4<T> p = dq.Value().block(0, 0, 4, 1);
230 Объявляет — const Eigen::Vector4<T> q = dq.Value().block(4, 0, 4, 1);
232 Объявляет — Vector<T> v2(3 * nVertices);
234 Цикл — for (int i = 0; i < nVertices; ++i)
236   Объявляет — const T t0 = p(3) * v(0, i) - p(2) * v(1, i) + p(1) * v(2, i) + q(0);
237   Объявляет — const T t1 = p(2) * v(0, i) + p(3) * v(1, i) - p(0) * v(2, i) + q(1);
238   Объявляет — const T t2 = -p(1) * v(0, i) + p(0) * v(1, i) + p(3) * v(2, i) + q(2);
239   Объявляет — const T t3 = -p(0) * v(0, i) - p(1) * v(1, i) - p(2) * v(2, i) + q(3);
241   Записывает в v2(3 * i) значение p(3) * q(0) - p(2) * q(1) + p(1) * q(2) - p(0) * q(3) - p(0) * t3 + p(1) * t2 - p(2) * t1 + p(3) * t0
242   Записывает в v2(3 * i + 1) значение p(2) * q(0) + p(3) * q(1) - p(0) * q(2) - p(1) * q(3) - p(0) * t2 - p(1) * t3 + p(2) * t0 + p(3) * t1
243   Записывает в v2(3 * i + 2) значение -p(1) * q(0) + p(0) * q(1) + p(3) * q(2) - p(2) * q(3) + p(0) * t1 - p(1) * t0 - p(2) * t3 + p(3) * t2
248 Объявляет — JacobianConstPtr<T> jacobian;
249 Если (dq.HasJacobian() && (dq.Jacobian().NonZeros() > 0))
251   Объявляет — Eigen::Matrix<T, -1, 8> jj(3 * nVertices, 8);
252   Вызывает jj.setZero()
253   Цикл — for (int i = 0; i < nVertices; ++i)
255     Записывает в jj(3 * i, 0) значение T(2) * (p(0) * v(0, i) + p(1) * v(1, i) + p(2) * v(2, i) - q(3))
256     Записывает в jj(3 * i, 1) значение T(2) * (-p(1) * v(0, i) + p(0) * v(1, i) + p(3) * v(2, i) + q(2))
257     Записывает в jj(3 * i, 2) значение T(2) * (-p(2) * v(0, i) + p(0) * v(2, i) - p(3) * v(1, i) - q(1))
258     Записывает в jj(3 * i, 3) значение T(2) * (p(3) * v(0, i) - p(2) * v(1, i) + p(1) * v(2, i) + q(0))
259     Записывает в jj(3 * i, 4) значение T(2) * p(3)
260     Записывает в jj(3 * i, 5) значение -T(2) * p(2)
261     Записывает в jj(3 * i, 6) значение T(2) * p(1)
262     Записывает в jj(3 * i, 7) значение -T(2) * p(0)
264     Записывает в jj(3 * i + 1, 0) значение T(2) * (-p(0) * v(1, i) - p(3) * v(2, i) + p(1) * v(0, i) - q(2))
265     Записывает в jj(3 * i + 1, 1) значение T(2) * (p(1) * v(1, i) + p(0) * v(0, i) + p(2) * v(2, i) - q(3))
266     Записывает в jj(3 * i + 1, 2) значение T(2) * (-p(2) * v(1, i) + p(1) * v(2, i) + p(3) * v(0, i) + q(0))
267     Записывает в jj(3 * i + 1, 3) значение T(2) * (-p(0) * v(2, i) + p(2) * v(0, i) + p(3) * v(1, i) + q(1))
268     Записывает в jj(3 * i + 1, 4) значение T(2) * p(2)
269     Записывает в jj(3 * i + 1, 5) значение T(2) * p(3)
270     Записывает в jj(3 * i + 1, 6) значение -T(2) * p(0)
271     Записывает в jj(3 * i + 1, 7) значение -T(2) * p(1)
273     Записывает в jj(3 * i + 2, 0) значение T(2) * (-p(0) * v(2, i) + p(2) * v(0, i) + p(3) * v(1, i) + q(1))
274     Записывает в jj(3 * i + 2, 1) значение T(2) * (-p(1) * v(2, i) + p(2) * v(1, i) - p(3) * v(0, i) - q(0))
275     Записывает в jj(3 * i + 2, 2) значение T(2) * (p(0) * v(0, i) + p(1) * v(1, i) + p(2) * v(2, i) - q(3))
276     Записывает в jj(3 * i + 2, 3) значение T(2) * (p(0) * v(1, i) - p(1) * v(0, i) + p(3) * v(2, i) + q(2))
277     Записывает в jj(3 * i + 2, 4) значение -T(2) * p(1)
278     Записывает в jj(3 * i + 2, 5) значение T(2) * p(0)
279     Записывает в jj(3 * i + 2, 6) значение T(2) * p(3)
280     Записывает в jj(3 * i + 2, 7) значение -T(2) * p(2)
284   Записывает в jacobian значение dq.Jacobian().Premultiply(jj.sparseView())
289 Возвращает DiffDataMatrix<T, 3, -1>(3, nVertices, DiffData<T>(std::move(v2), jacobian))
```

<a id="sym-486132"></a>

## DualQuaternionQuatConjugateDiff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 293 · function

```
DiffData<T> DualQuaternionQuatConjugateDiff(const DiffData<T> & dq)
```

AST · строки 293–317

```
295 Вызывает CARBON_ASSERT(dq.Size() == 8, "Size of dual quaternion must be 8")
297 Объявляет — Vector<T> value(8);
298 Объявляет — const Vector<T>& dqv = dq.Value();
299 Операция — value << -dqv[0], -dqv[1], -dqv[2], dqv[3], -dqv[4], -dqv[5], -dqv[6], dqv[7]
301 Объявляет — JacobianConstPtr<T> jacobian;
302 Если (dq.HasJacobian() && (dq.Jacobian().NonZeros() > 0))
304   Объявляет — Eigen::Matrix<T, 8, 8> jj;
305   Вызывает jj.setZero()
306   Записывает в jj(0, 0) значение -T(1)
307   Записывает в jj(1, 1) значение -T(1)
308   Записывает в jj(2, 2) значение -T(1)
309   Записывает в jj(3, 3) значение T(1)
310   Записывает в jj(4, 4) значение -T(1)
311   Записывает в jj(5, 5) значение -T(1)
312   Записывает в jj(6, 6) значение -T(1)
313   Записывает в jj(7, 7) значение T(1)
314   Записывает в jacobian значение dq.Jacobian().Premultiply(jj.sparseView())
316 Возвращает DiffData<T>(std::move(value), jacobian)
```

<a id="sym-486133"></a>

## GatherFunction::GatherFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/GatherFunction.h, строка 21 · function

```
GatherFunction::GatherFunction()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-486134"></a>

## GatherFunction::Gather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/GatherFunction.h, строка 23 · function

```
DiffData<T> GatherFunction::Gather(const DiffData<T> & a,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 23–46

```
25 Объявляет — const int numElements = int(blockIndices.size()) * blockSize;
26 Объявляет — Vector<T> result(numElements);
27 Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
29   Объявляет — const int blockIdx = blockIndices[i];
30   Цикл — for (int k = 0; k < blockSize; k++)
32     Объявляет — const int idx = blockIdx * blockSize + k;
33     Записывает в result[i * blockSize + k] значение a.Value()[idx]
37 Объявляет — JacobianConstPtr<T> Jacobian;
38 Если (a.HasJacobian() && (a.Jacobian().NonZeros() > 0))
40   Записывает в Jacobian значение a.Jacobian().RowGather(blockIndices, blockSize)
41   Вызывает CARBON_ASSERT(Jacobian->Rows() == numElements, "jacobian row size needs to match the number of elements that are gathered")
42   Вызывает CARBON_ASSERT(Jacobian->Cols() == a.Jacobian().Cols(), "jacobian column size needs to match the number of column of the input DiffData")
45 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-486135"></a>

## GatherFunction::GatherColumns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/GatherFunction.h, строка 49 · function

```
DiffDataMatrix<T,R,C1> GatherFunction::GatherColumns(const DiffDataMatrix<T,R,C2> & a,const Eigen::VectorX<int> & colIndices)
```

AST · строки 49–56

```
51 Если (C1 > 0)
53   Вызывает CARBON_PRECONDITION(int(colIndices.size()) == C1, "for a fixed size of output columns the input indices need to match")
55 Возвращает DiffDataMatrix<T, R, C1>(a.Rows(), int(colIndices.size()), Gather(a, colIndices, a.Rows()))
```

<a id="sym-486136"></a>

## GatherFunction::GatherColumns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/GatherFunction.h, строка 59 · function

```
DiffDataMatrix<T,R,C1> GatherFunction::GatherColumns(const DiffDataMatrix<T,R,C2> & a,const std::vector<int> & colIndices)
```

AST · строки 59–62

```
61 Возвращает GatherColumns<R, C1, C2>(a, Eigen::Map<const Eigen::VectorXi>(colIndices.data(), colIndices.size()))
```

<a id="sym-486137"></a>

## LengthConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/LengthConstraintFunction.h, строка 20 · function

```
DiffData<T> LengthConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const std::vector<std::vector<int>> & lines,const Vector<T> & target_lengths,const T wLength)
```

AST · строки 20–83

```
22 Объявляет — const int numConstraints = int(lines.size());
24 Если (numConstraints != int(target_lengths.size()))
26   Вызывает CARBON_CRITICAL("length constraint: number of lines and target lengths not matching")
29 Объявляет — const T sqrtwLength = std::sqrt(wLength);
30 Объявляет — Vector<T> residual(numConstraints);
32 Объявляет — JacobianConstPtr<T> Jacobian;
33 Если (v.HasJacobian())
36   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
37   Вызывает triplets.reserve(numConstraints * 20 * 6)
38   Цикл — for (int i = 0; i < numConstraints; i++)
40     Записывает в residual[i] значение T(0.0)
41     Цикл — for (size_t j = 0; j < lines[i].size() - 1; j++)
43       Объявляет — const int& index0 = lines[i][j];
44       Объявляет — const int& index1 = lines[i][j + 1];
45       Объявляет — const Eigen::Vector3<T> segment = (v.Matrix().col(index1) - v.Matrix().col(index0));
46       Объявляет — const T segmentLength = segment.norm();
47       Объявляет — const T segmentWeight = sqrtwLength / segmentLength;
48       Обновляет residual[i] операцией += с segmentLength
50       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index0 + 0, segmentWeight * -segment[0]))
51       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index0 + 1, segmentWeight * -segment[1]))
52       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index0 + 2, segmentWeight * -segment[2]))
53       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index1 + 0, segmentWeight * segment[0]))
54       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index1 + 1, segmentWeight * segment[1]))
55       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * index1 + 2, segmentWeight * segment[2]))
57     Обновляет residual[i] операцией -= с target_lengths[i]
58     Обновляет residual[i] операцией *= с sqrtwLength
62   Объявляет — SparseMatrix<T> J(numConstraints, v.Size());
63   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
64   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
66 Иначе
69   Цикл — for (int i = 0; i < numConstraints; i++)
71     Записывает в residual[i] значение T(0.0)
72     Цикл — for (size_t j = 0; j < lines[i].size() - 1; j++)
74       Объявляет — const int& index0 = lines[i][j];
75       Объявляет — const int& index1 = lines[i][j + 1];
76       Обновляет residual[i] операцией += с (v.Matrix().col(index1) - v.Matrix().col(index0)).norm()
78     Обновляет residual[i] операцией -= с target_lengths[i]
82 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486138"></a>

## LengthConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/LengthConstraintFunction.h, строка 85 · function

```
DiffData<T> LengthConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const std::vector<std::vector<BarycentricCoordinates<T,C>>> & lines,const Vector<T> & target_lengths,const T wLength)
```

AST · строки 85–140

```
86 Объявляет — const int numConstraints = int(lines.size());
88 Если (numConstraints != int(target_lengths.size()))
89   Вызывает CARBON_CRITICAL("length constraint: number of lines and target lengths not matching")
92 Объявляет — const T sqrtwLength = std::sqrt(wLength);
93 Объявляет — Vector<T> residual(numConstraints);
95 Объявляет — JacobianConstPtr<T> Jacobian;
96 Если (v.HasJacobian())
98   Объявляет — std::vector<Eigen::Triplet<float>> triplets;
99   Вызывает triplets.reserve(numConstraints * 20 * 6)
100   Цикл — for (int i = 0; i < numConstraints; i++)
101     Записывает в residual[i] значение T(0.0)
102     Цикл — for (int j = 0; j < (int)lines[i].size() - 1; j++)
103       Объявляет — const BarycentricCoordinates<T, C>& b0 = lines[i][j];
104       Объявляет — const BarycentricCoordinates<T, C>& b1 = lines[i][j + 1];
105       Объявляет — const Eigen::Vector3<T> segment = (b1.template Evaluate<C>(v.Matrix()) - b0.template Evaluate<C>(v.Matrix()));
106       Объявляет — const T segmentLength = segment.norm();
107       Объявляет — const T segmentWeight = sqrtwLength / segmentLength;
108       Обновляет residual[i] операцией += с segmentLength
110       Цикл — for (int d = 0; d < C; d++)
111         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b0.Index(d) + 0, segmentWeight * -segment[0] * b0.Weight(d)))
112         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b0.Index(d) + 1, segmentWeight * -segment[1] * b0.Weight(d)))
113         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b0.Index(d) + 2, segmentWeight * -segment[2] * b0.Weight(d)))
114         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b1.Index(d) + 0, segmentWeight * segment[0] * b1.Weight(d)))
115         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b1.Index(d) + 1, segmentWeight * segment[1] * b1.Weight(d)))
116         Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * b1.Index(d) + 2, segmentWeight * segment[2] * b1.Weight(d)))
119     Обновляет residual[i] операцией -= с target_lengths[i]
120     Обновляет residual[i] операцией *= с sqrtwLength
124   Объявляет — SparseMatrix<T> J(numConstraints, v.Size());
125   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
126   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
128 Иначе
130   Цикл — for (int i = 0; i < numConstraints; i++)
131     Записывает в residual[i] значение T(0.0)
132     Цикл — for (size_t j = 0; j < lines[i].size() - 1; j++)
133       Обновляет residual[i] операцией += с (lines[i][j+1].template Evaluate<C>(v.Matrix()) - lines[i][j].template Evaluate<C>(v.Matrix())).norm()
135     Обновляет residual[i] операцией -= с target_lengths[i]
139 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486139"></a>

## MatrixMultiplyFunction::MatrixMultiplyFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 20 · function

```
MatrixMultiplyFunction::MatrixMultiplyFunction()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-486140"></a>

## MatrixMultiplyFunction::DenseMatrixMatrixMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 23 · function

```
DiffDataMatrix<T,R1,C2> MatrixMultiplyFunction::DenseMatrixMatrixMultiply(const DiffDataMatrix<T,R1,C1> & matA,const DiffDataMatrix<T,R2,C2> & matB)
```

AST · строки 23–93

```
25 Вызывает CARBON_PRECONDITION(matA.Cols() == matB.Rows(), "for matrix multiplication the number of columns of A needs to match the number of rows of B")
27 Объявляет — const int rows = matA.Rows();
28 Объявляет — const int innerDim = matA.Cols();
29 Объявляет — const int cols = matB.Cols();
30 Объявляет — Vector<T> output(rows * cols);
33 Записывает в Eigen::Map<Eigen::MatrixX<T>>(output.data(), rows, cols) значение matA.Matrix() * matB.Matrix()
35 Объявляет — JacobianConstPtr<T> mergedJacobian;
38 Если (matB.HasJacobian() && (matB.Jacobian().NonZeros() > 0))
42   Объявляет — SparseMatrix<T> dCdB(rows * cols, matB.Rows() * matB.Cols());
43   Вызывает dCdB.reserve(rows * cols * innerDim)
44   Цикл — for (int j = 0; j < cols; j++)
46     Цикл — for (int i = 0; i < rows; i++)
48       Вызывает dCdB.startVec(rows * j + i)
49       Цикл — for (int k = 0; k < innerDim; k++)
52         Записывает в dCdB.insertBackByOuterInner(rows * j + i, innerDim * j + k) значение matA.Matrix().coeff(i, k)
56   Вызывает dCdB.finalize()
57   Объявляет — JacobianConstPtr<T> dCdx = matB.Jacobian().Premultiply(dCdB);
58   Записывает в mergedJacobian значение dCdx
61 Если (matA.HasJacobian() && (matA.Jacobian().NonZeros() > 0))
65   Объявляет — SparseMatrix<T> dCdA(rows * cols, matA.Rows() * matA.Cols());
66   Вызывает dCdA.reserve(rows * cols * innerDim)
67   Цикл — for (int j = 0; j < cols; j++)
69     Цикл — for (int i = 0; i < rows; i++)
71       Вызывает dCdA.startVec(rows * j + i)
72       Цикл — for (int k = 0; k < innerDim; k++)
75         Записывает в dCdA.insertBackByOuterInner(rows * j + i, rows * k + i) значение matB.Matrix().coeff(k, j)
79   Вызывает dCdA.finalize()
80   Объявляет — JacobianConstPtr<T> dCdx = matA.Jacobian().Premultiply(dCdA);
82   Если (!mergedJacobian)
84     Записывает в mergedJacobian значение dCdx
86   Иначе
88     Записывает в mergedJacobian значение mergedJacobian->Add(dCdx)
92 Возвращает DiffDataMatrix<T, R1, C2>(rows, cols, DiffData<T>(std::move(output), mergedJacobian))
```

<a id="sym-486141"></a>

## MatrixMultiplyFunction::DenseMatrixVectorMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 96 · function

```
DiffData<T> MatrixMultiplyFunction::DenseMatrixVectorMultiply(const DiffDataMatrix<T,R,C> & mat,const DiffData<T> & vec)
```

AST · строки 96–105

```
98 Вызывает CARBON_PRECONDITION(mat.Cols() == vec.Size(), "for matrix-vector multiplication the number of columns of A needs to match the size of x")
100 Объявляет — const int cols = mat.Cols();
102 Объявляет — DiffDataMatrix<T, C, 1> vecAsMat(std::move(Eigen::Map<const Eigen::MatrixX<T>>(vec.Value().data(), cols, 1)), vec.JacobianPtr());
103 Объявляет — DiffDataMatrix<T, R, 1> output = DenseMatrixMatrixMultiply(mat, vecAsMat);
104 Возвращает DiffData<T>(std::move(output.Value()), output.JacobianPtr())
```

<a id="sym-486142"></a>

## MatrixMultiplyFunction::SparseMatrixVectorMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 108 · function

```
DiffData<T> MatrixMultiplyFunction::SparseMatrixVectorMultiply(const DiffDataSparseMatrix<T,R,C> & mat,const DiffData<T> & vec)
```

AST · строки 108–161

```
110 Вызывает CARBON_PRECONDITION(mat.Cols() == vec.Size(), "for matrix-vector multiplication the number of columns of A needs to match the size of b")
112 Объявляет — SparseMatrix<T> matMatrix = mat.Matrix();
114 Объявляет — const int rows = mat.Rows();
115 Объявляет — const int nonZeros = static_cast<int>(matMatrix.nonZeros());
118 Объявляет — Eigen::VectorX<T> output = mat.Matrix() * vec.Value();
120 Объявляет — JacobianConstPtr<T> mergedJacobian;
123 Если (vec.HasJacobian() && (vec.Jacobian().NonZeros() > 0))
127   Объявляет — JacobianConstPtr<T> dcdx = vec.Jacobian().Premultiply(mat.Matrix());
128   Записывает в mergedJacobian значение dcdx
131 Если (mat.HasJacobian() && (mat.Jacobian().NonZeros() > 0))
135   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
136   Вызывает triplets.reserve(nonZeros)
137   Объявляет — int nonZeroIdx = 0;
138   Цикл — for (int k = 0; k < matMatrix.outerSize(); ++k)
139     Цикл — for (typename SparseMatrix<T>::InnerIterator it(matMatrix, k); it; ++it)
141       Вызывает triplets.emplace_back(static_cast<int>(it.row()), nonZeroIdx, vec.Value().coeff(it.col()))
142       Операция — nonZeroIdx++
145   Объявляет — SparseMatrix<T> dcdNonZeros(rows, mat.Jacobian().Rows());
146   Вызывает dcdNonZeros.setFromTriplets(triplets.begin(), triplets.end())
148   Объявляет — JacobianConstPtr<T> dcdx = mat.Jacobian().Premultiply(dcdNonZeros);
150   Если (!mergedJacobian)
152     Записывает в mergedJacobian значение dcdx
154   Иначе
156     Записывает в mergedJacobian значение mergedJacobian->Add(dcdx)
160 Возвращает DiffData<T>(std::move(output), mergedJacobian)
```

<a id="sym-486143"></a>

## PointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointPointConstraintFunction.h, строка 19 · function

```
DiffData<T> PointPointConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const Eigen::Matrix<T,C,-1> & targets,const Vector<T> & weights,const T wPoint2Point)
```

AST · строки 19–61

```
21 Если (v.Cols() != int(targets.cols()))
23   Вызывает CARBON_CRITICAL("point point constraint: number of vertices and targets not matching")
25 Если (v.Cols() != int(weights.size()))
27   Вызывает CARBON_CRITICAL("point point constraint: number of vertices and weights not matching")
30 Объявляет — const T sqrtwPoint2Point = std::sqrt(wPoint2Point);
32 Объявляет — const int numConstraints = v.Cols();
33 Объявляет — Vector<T> residual(C * numConstraints);
34 Цикл — for (int i = 0; i < numConstraints; i++)
36   Цикл — for (int k = 0; k < C; k++)
38     Записывает в residual[C * i + k] значение sqrtwPoint2Point * weights[i] * (v.Matrix()(k, i) - targets(k, i))
42 Объявляет — JacobianConstPtr<T> Jacobian;
43 Если (v.HasJacobian())
45   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
46   Вызывает triplets.reserve(C * numConstraints)
47   Цикл — for (int i = 0; i < numConstraints; i++)
49     Цикл — for (int k = 0; k < C; k++)
51       Вызывает triplets.push_back(Eigen::Triplet<T>(C * i + k, C * i + k, sqrtwPoint2Point * weights[i]))
55   Объявляет — SparseMatrix<T> J(C * numConstraints, C * numConstraints);
56   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
57   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
60 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486144"></a>

## PointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointPointConstraintFunction.h, строка 69 · function

```
DiffData<T> PointPointConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const Eigen::VectorXi & indices,const Eigen::Matrix<T,C,-1> & targets,const Vector<T> & weights,const T wPoint2Point)
```

AST · строки 69–116

```
75 Объявляет — const int numConstraints = int(indices.size());
77 Если (numConstraints != int(targets.cols()))
79   Вызывает CARBON_CRITICAL("point point constraint: number of vertices and targets not matching")
81 Если (numConstraints != int(weights.size()))
83   Вызывает CARBON_CRITICAL("point point constraint: number of vertices and weights not matching")
86 Объявляет — const T sqrtwPoint2Point = std::sqrt(wPoint2Point);
88 Объявляет — Vector<T> residual(C * numConstraints);
89 Цикл — for (int i = 0; i < numConstraints; i++)
91   Цикл — for (int k = 0; k < C; k++)
93     Записывает в residual[C * i + k] значение sqrtwPoint2Point * weights[i] * (v.Matrix()(k, indices[i]) - targets(k, i))
97 Объявляет — JacobianConstPtr<T> Jacobian;
98 Если (v.HasJacobian())
100   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
101   Вызывает triplets.reserve(C * numConstraints)
102   Цикл — for (int i = 0; i < numConstraints; i++)
104     Цикл — for (int k = 0; k < C; k++)
106       Вызывает triplets.push_back(Eigen::Triplet<T>(C * i + k, C * indices[i] + k, sqrtwPoint2Point * weights[i]))
110   Объявляет — SparseMatrix<T> J(C * numConstraints, v.Size());
111   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
112   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
115 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486145"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 18 · function

```
DiffData<T> PointSurfaceConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const Eigen::Vector<T,C> * targets,const Eigen::Vector<T,C> * normals,const T * weights,const T wNormal)
```

AST · строки 18–53

```
24 Объявляет — const T sqrtwNormal = std::sqrt(wNormal);
26 Объявляет — const int numConstraints = v.Cols();
28 Объявляет — Vector<T> residual(v.Cols());
29 Цикл — for (int i = 0; i < numConstraints; i++)
31   Записывает в residual[i] значение sqrtwNormal * weights[i] * normals[i].dot(v.Matrix().col(i) - targets[i])
34 Объявляет — JacobianConstPtr<T> Jacobian;
35 Если (v.HasJacobian())
37   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
38   Вызывает triplets.reserve(C * numConstraints)
39   Цикл — for (int i = 0; i < numConstraints; i++)
41     Цикл — for (int k = 0; k < C; k++)
43       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * i + k, sqrtwNormal * weights[i] * normals[i][k]))
46   Объявляет — SparseMatrix<T> J(numConstraints, C * numConstraints);
47   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
48   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
51 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486146"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 55 · function

```
DiffData<T> PointSurfaceConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const Eigen::Matrix<T,C,-1> & targets,const Eigen::Matrix<T,C,-1> & normals,const Vector<T> & weights,const T wNormal)
```

AST · строки 55–72

```
58 Если (v.Cols() != int(targets.cols()))
60   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and targets not matching")
62 Если (v.Cols() != int(normals.cols()))
64   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and target normals not matching")
66 Если (v.Cols() != int(weights.size()))
68   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and weights not matching")
71 Возвращает Evaluate(v, (const Eigen::Vector<T, C>*)targets.data(), (const Eigen::Vector<T, C>*)normals.data(), weights.data(), wNormal)
```

<a id="sym-486147"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 74 · function

```
DiffData<T> PointSurfaceConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const int * indices,const Eigen::Vector<T,C> * targets,const Eigen::Vector<T,C> * normals,const T * weights,const int numConstraints,const T wNormal)
```

AST · строки 74–109

```
82 Объявляет — const T sqrtwNormal = std::sqrt(wNormal);
84 Объявляет — Vector<T> residual(numConstraints);
85 Цикл — for (int i = 0; i < numConstraints; i++)
87   Записывает в residual[i] значение sqrtwNormal * weights[i] * normals[i].dot(v.Matrix().col(indices[i]) - targets[i])
90 Объявляет — JacobianConstPtr<T> Jacobian;
91 Если (v.HasJacobian())
93   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
94   Вызывает triplets.reserve(C * numConstraints)
95   Цикл — for (int i = 0; i < numConstraints; i++)
97     Цикл — for (int k = 0; k < C; k++)
99       Вызывает triplets.push_back(Eigen::Triplet<T>(i, C * indices[i] + k, sqrtwNormal * weights[i] * normals[i][k]))
102   Объявляет — SparseMatrix<T> J(numConstraints, v.Size());
103   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
104   Записывает в Jacobian значение v.Jacobian().Premultiply(J)
107 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486148"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 111 · function

```
DiffData<T> PointSurfaceConstraintFunction::Evaluate(const DiffDataMatrix<T,C,-1> & v,const Eigen::VectorXi & indices,const Eigen::Matrix<T,C,-1> & targets,const Eigen::Matrix<T,C,-1> & normals,const Vector<T> & weights,const T wNormal)
```

AST · строки 111–129

```
114 Если (int(indices.size()) != int(targets.cols()))
116   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and targets not matching")
118 Если (int(indices.size()) != int(normals.cols()))
120   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and target normals not matching")
122 Если (int(indices.size()) != int(weights.size()))
124   Вызывает CARBON_CRITICAL("point surface constraint: number of vertices and weights not matching")
127 Возвращает Evaluate(v, indices.data(), (const Eigen::Vector<T, C>*)targets.data(), (const Eigen::Vector<T, C>*)normals.data(), weights.data(), int(indices.size()), wNormal)
```

<a id="sym-486149"></a>

## ProjectionConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ProjectionConstraintFunction.h, строка 18 · function

```
DiffData<T> ProjectionConstraintFunction::Evaluate(const DiffData<T> & inputVector,const std::vector<Vector<T>> & projectionVectors,const Vector<T> & targetValues,const T weight)
```

AST · строки 18–58

```
24 Объявляет — const T sqrtw = std::sqrt(weight);
25 Объявляет — Vector<T> residual(targetValues.size());
27 Объявляет — JacobianConstPtr<T> Jacobian;
28 Если (inputVector.HasJacobian())
30   Объявляет — std::vector<Eigen::Triplet<float>> triplets;
31   Вызывает triplets.reserve(inputVector.Size() * projectionVectors.size())
33   Цикл — for (int i = 0; i < projectionVectors.size(); i++)
34     Объявляет — const T proj = inputVector.Value().head(projectionVectors[i].size()).dot(projectionVectors[i]);
36     Цикл — for (int j = 0; j < projectionVectors[i].size(); j++)
37       Вызывает triplets.push_back(Eigen::Triplet<T>(i, j, (projectionVectors[i][j]) * sqrtw))
39     Записывает в residual[i] значение (proj - targetValues[i]) * sqrtw
43   Объявляет — SparseMatrix<T> J(projectionVectors.size(), inputVector.Size());
44   Вызывает J.setFromTriplets(triplets.begin(), triplets.end())
46   Записывает в Jacobian значение inputVector.Jacobian().Premultiply(J)
48 Иначе
50   Цикл — for (int i = 0; i < projectionVectors.size(); i++)
51     Объявляет — const T dot = inputVector.Value().dot(projectionVectors[i]);
52     Объявляет — const T proj = dot / projectionVectors[i].squaredNorm();
53     Записывает в residual[i] значение (proj - targetValues[i]) * sqrtw
57 Возвращает DiffData<T>(std::move(residual), Jacobian)
```

<a id="sym-486150"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/RigidityConstraintFunction.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–81

```
17 Объявляет — const Eigen::Matrix<T, R, C> linearTransform = mat.Matrix();
18 Объявляет — constexpr int numConstraintsOrthogonal = C * (C - 1) / 2;
19 Объявляет — constexpr int numConstraintsUnitLength = C;
20 Объявляет — const int numConstraintsTotal = numConstraintsOrthogonal + numConstraintsUnitLength;
21 Объявляет — Vector<T> result(numConstraintsTotal);
23 Объявляет — int index = 0;
24 Цикл — for (int i = 0; i < C; i++)
26   Цикл — for (int j = i + 1; j < C; j++)
29     Записывает в result[index++] значение weight * linearTransform.col(i).dot(linearTransform.col(j))
32 Цикл — for (int i = 0; i < C; i++)
35   Записывает в result[index++] значение weight * (1 - linearTransform.col(i).squaredNorm())
37 Вызывает CARBON_ASSERT(index == numConstraintsTotal, "total index increments do not match total number of constraints")
39 Объявляет — JacobianConstPtr<T> Jacobian;
40 Если (mat.HasJacobian() && (mat.Jacobian().NonZeros() > 0))
45   Записывает в index значение 0
46   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
47   Вызывает triplets.reserve(numConstraintsOrthogonal * R * 2 + numConstraintsUnitLength * R)
49   Цикл — for (int i = 0; i < C; i++)
51     Цикл — for (int j = i + 1; j < C; j++)
53       Цикл — for (int k = 0; k < R; k++)
55         Вызывает triplets.push_back(Eigen::Triplet<T>(index, R * i + k, weight * linearTransform.coeff(k, j)))
57       Цикл — for (int k = 0; k < R; k++)
59         Вызывает triplets.push_back(Eigen::Triplet<T>(index, R * j + k, weight * linearTransform.coeff(k, i)))
61       Операция — index++
64   Цикл — for (int i = 0; i < C; i++)
66     Цикл — for (int k = 0; k < R; k++)
68       Вызывает triplets.push_back(Eigen::Triplet<T>(index, R * i + k, -weight * 2 * linearTransform.coeff(k, i)))
70     Операция — index++
72   Вызывает CARBON_ASSERT(index == numConstraintsTotal, "total index increments do not match total number of constraints")
74   Объявляет — SparseMatrix<T> dRigiditydM(numConstraintsTotal, R * C);
76   Вызывает dRigiditydM.setFromTriplets(triplets.begin(), triplets.end())
77   Записывает в Jacobian значение mat.Jacobian().Premultiply(dRigiditydM)
80 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-486151"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–23

```
15 Если (a.HasJacobian())
17   Возвращает DiffData<T>(scale * a.Value(), a.Jacobian().Scale(scale))
19 Иначе
21   Возвращает DiffData<T>(scale * a.Value())
```

<a id="sym-486152"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 26 · function

```
DiffData<T> operator *(const T scale,const DiffData<T> & a)
```

AST · строки 26–26

```
26 Возвращает a * scale
```

<a id="sym-486153"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 29 · function

```
DiffDataMatrix<T,R,C> operator *(const DiffDataMatrix<T,R,C> & a,const T scale)
```

AST · строки 29–32

```
31 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), ((DiffData<T>)a) * scale)
```

<a id="sym-486154"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 35 · function

```
DiffDataMatrix<T,R,C> operator *(const T scale,const DiffDataMatrix<T,R,C> & a)
```

AST · строки 35–35

```
35 Возвращает a * scale
```

<a id="sym-486155"></a>

## ScatterFunction::ScatterFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 19 · function

```
ScatterFunction::ScatterFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-486156"></a>

## ScatterFunction::Scatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 21 · function

```
DiffData<T> ScatterFunction::Scatter(const DiffData<T> & a,int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 21–43

```
23 Объявляет — Vector<T> result = Vector<T>::Zero(outputSize);
24 Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
26   Объявляет — const int blockIdx = blockIndices[i];
27   Цикл — for (int k = 0; k < blockSize; k++)
29     Объявляет — const int idx = blockIdx * blockSize + k;
30     Записывает в result[idx] значение a.Value()[i * blockSize + k]
34 Объявляет — JacobianConstPtr<T> Jacobian;
35 Если (a.HasJacobian() && (a.Jacobian().NonZeros() > 0))
37   Записывает в Jacobian значение a.Jacobian().RowScatter(outputSize, blockIndices, blockSize)
38   Вызывает CARBON_ASSERT(Jacobian->Rows() == outputSize, "scatter jacobian needs to have as many rows as the number of scattered outputs")
39   Вызывает CARBON_ASSERT(Jacobian->Cols() == a.Jacobian().Cols(), "scatter jacobian needs to have same number of output columns as the input data")
42 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-486157"></a>

## ScatterFunction::ScatterColumns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 46 · function

```
DiffDataMatrix<T,R,C1> ScatterFunction::ScatterColumns(const DiffDataMatrix<T,R,C2> & a,int outputCols,const Eigen::VectorX<int> & colIndices)
```

AST · строки 46–53

```
48 Если (C1 > 0)
50   Вызывает CARBON_PRECONDITION(outputCols == C1, "for fixed size scatter output the number of outputs needs to match the number of scatter indices")
52 Возвращает DiffDataMatrix<T, R, C1>(a.Rows(), outputCols, Scatter(a, a.Rows() * outputCols, colIndices, a.Rows()))
```

<a id="sym-486158"></a>

## SubtractFunction::SubtractFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 19 · function

```
SubtractFunction::SubtractFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-486159"></a>

## SubtractFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 21 · function

```
DiffData<T> SubtractFunction::Evaluate(const DiffData<T> & a,const DiffData<T> & b) const
```

AST · строки 21–41

```
23 Вызывает CARBON_PRECONDITION(a.Value().size() == b.Value().size(), "dimensions need to match for DiffData subtraction")
25 Объявляет — JacobianConstPtr<T> Jacobian;
26 Если (a.HasJacobian() && b.HasJacobian())
29   Записывает в Jacobian значение a.Jacobian().Subtract(b.JacobianPtr())
31 Иначе
31   Если (a.HasJacobian())
33     Записывает в Jacobian значение a.JacobianPtr()
35   Иначе
35     Если (b.HasJacobian())
38       Записывает в Jacobian значение b.Jacobian().Scale(T(-1))
40 Возвращает DiffData<T>(a.Value() - b.Value(), Jacobian)
```

<a id="sym-486160"></a>

## SubtractFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 44 · function

```
DiffDataMatrix<T,R,C> SubtractFunction::Evaluate(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b) const
```

AST · строки 44–49

```
46 Вызывает CARBON_PRECONDITION(a.Rows() == b.Rows(), "dimensions need to match for DiffData subtraction")
47 Вызывает CARBON_PRECONDITION(a.Cols() == b.Cols(), "dimensions need to match for DiffData subtraction")
48 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), Evaluate((const DiffData<T>&)a, (const DiffData<T>&)(b)))
```

<a id="sym-486161"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 54 · function

```
DiffData<T> operator -(const DiffData<T> & a,const DiffData<T> & b)
```

AST · строки 54–54

```
54 Возвращает SubtractFunction<T>().Evaluate(a, b)
```

<a id="sym-486162"></a>

## operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 57 · function

```
DiffDataMatrix<T,R,C> operator -(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b)
```

AST · строки 57–57

```
57 Возвращает SubtractFunction<T>().Evaluate(a, b)
```

<a id="sym-486163"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/VertexConstraintsFunction.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–32

```
24 Объявляет — Vector<T> output = vertexConstraints.EvaluateResidual(vertices.Matrix(), baseVertices);
26 Объявляет — JacobianConstPtr<T> jacobian;
27 Если (vertices.HasJacobian())
29   Записывает в jacobian значение vertices.Jacobian().Premultiply(vertexConstraints.SparseJacobian(vertices.Cols()))
31 Возвращает DiffData<T>(std::move(output), jacobian)
```

<a id="sym-486164"></a>

## WeightedSumFunction::WeightedSumFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/WeightedSumFunction.h, строка 18 · function

```
WeightedSumFunction::WeightedSumFunction()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-486165"></a>

## WeightedSumFunction::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/functions/WeightedSumFunction.h, строка 20 · function

```
DiffData<T> WeightedSumFunction::Evaluate(const std::vector<std::reference_wrapper<const DiffData<T>>> & inputs,const std::vector<T> & weights) const
```

AST · строки 20–81

```
22 Вызывает CARBON_PRECONDITION(inputs.size() == weights.size(), "number of inputs need to match the number weights")
24 Если (inputs.size() == 0)
26   Возвращает DiffData<T>(Vector<T>())
29 Если (inputs.size() == 1)
31   Если (inputs[0].get().HasJacobian())
33     Возвращает DiffData<T>(weights[0] * inputs[0].get().Value(), inputs[0].get().Jacobian().Scale(weights[0]))
35   Иначе
37     Возвращает DiffData<T>(weights[0] * inputs[0].get().Value())
41 Объявляет — const int rows = int(inputs.front().get().Value().size());
42 Объявляет — bool anyJacobian = false;
43 Объявляет — int maxCols = 0;
44 Перебор — for (const DiffData<T>& diffData : inputs)
46   Вызывает CARBON_PRECONDITION(int(diffData.Value().size()) == rows, "all inputs need to match in size")
47   Если (diffData.HasJacobian())
49     Записывает в anyJacobian значение true
50     Записывает в maxCols значение std::max<int>(maxCols, diffData.Jacobian().Cols())
54 Объявляет — Vector<T> result = weights[0] * inputs[0].get().Value();
55 Цикл — for (int i = 1; i < int(inputs.size()); i++)
57   Обновляет result операцией += с weights[i] * inputs[i].get().Value()
60 Объявляет — JacobianConstPtr<T> Jacobian;
61 Если (anyJacobian)
63   Цикл — for (int i = 0; i < int(inputs.size()); i++)
65     Если (inputs[i].get().HasJacobian())
67       Если (Jacobian)
70         Записывает в Jacobian значение Jacobian->Add(inputs[i].get().Jacobian().Scale(weights[i]))
72       Иначе
74         Записывает в Jacobian значение inputs[i].get().Jacobian().Scale(weights[i])
80 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-486166"></a>

## Affine::Affine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 37 · function

```
Affine::Affine()
```

Передаёт управление m_affineMatrix.setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает m_affineMatrix.setIdentity()
```

<a id="sym-486167"></a>

## Affine::Affine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 42 · function

```
Affine::Affine(const Eigen::Matrix<T,R+1,C+1> & mat)
```

AST · строки 42–43

```
42 Инициализирует — : m_affineMatrix(mat)
43 Пустое тело функции.
```

<a id="sym-486168"></a>

## Affine::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 45 · function

```
Affine & Affine::operator =(const Eigen::Matrix<T,R+1,C+1> & mat)
```

Границы Ctags · строки 45–49

```
47 Записывает в m_affineMatrix значение mat
48 Возвращает *this
```

<a id="sym-486169"></a>

## Affine::SetLinear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 51 · function

```
void Affine::SetLinear(const Eigen::Matrix<T,R,C> & linear)
```

AST · строки 51–51

```
51 Записывает в m_affineMatrix.template topLeftCorner<R, C>() значение linear
```

<a id="sym-486170"></a>

## Affine::Linear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 52 · function

```
Eigen::Matrix<T,R,C> Affine::Linear() const
```

AST · строки 52–52

```
52 Возвращает m_affineMatrix.template topLeftCorner<R, C>()
```

<a id="sym-486171"></a>

## Affine::SetTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 54 · function

```
void Affine::SetTranslation(const Eigen::Vector<T,R> & translation)
```

AST · строки 54–54

```
54 Записывает в m_affineMatrix.template topRightCorner<R, 1>() значение translation
```

<a id="sym-486172"></a>

## Affine::Translation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 55 · function

```
Eigen::Vector<T,R> Affine::Translation() const
```

AST · строки 55–55

```
55 Возвращает m_affineMatrix.template topRightCorner<R, 1>()
```

<a id="sym-486173"></a>

## Affine::Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 57 · function

```
const Eigen::Matrix<T,R+1,C+1> & Affine::Matrix() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_affineMatrix
```

<a id="sym-486174"></a>

## Affine::SetMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 59 · function

```
void Affine::SetMatrix(const Eigen::Matrix<T,R+1,C+1> & mat)
```

Выполняет присваивание m_affineMatrix из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в m_affineMatrix значение mat
```

<a id="sym-486175"></a>

## Affine::FromTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 61 · function

```
Affine Affine::FromTranslation(const Eigen::Vector<T,R> & translation)
```

AST · строки 61–66

```
63 Объявляет — Affine aff;
64 Вызывает aff.SetTranslation(translation)
65 Возвращает aff
```

<a id="sym-486176"></a>

## Affine::FromLinear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 68 · function

```
Affine Affine::FromLinear(const Eigen::Matrix<T,R,C> & linear)
```

AST · строки 68–73

```
70 Объявляет — Affine aff;
71 Вызывает aff.SetLinear(linear)
72 Возвращает aff
```

<a id="sym-486177"></a>

## Affine::FromEulerXYZ

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 75 · function

```
Affine Affine::FromEulerXYZ(const Eigen::Vector3f & eulerXYZ,const Eigen::Vector3f & translation,bool radians=true)
```

AST · строки 75–88

```
77 Объявляет — Affine<float, 3, 3> aff;
78 Если (radians)
80   Вызывает aff.SetLinear(EulerXYZ(eulerXYZ[0], eulerXYZ[1], eulerXYZ[2]))
82 Иначе
84   Вызывает aff.SetLinear(EulerXYZ(degree2rad(eulerXYZ[0]), degree2rad(eulerXYZ[1]), degree2rad(eulerXYZ[2])))
86 Вызывает aff.SetTranslation(translation)
87 Возвращает aff
```

<a id="sym-486178"></a>

## Affine::Transform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 90 · function

```
Eigen::Matrix<T,R,-1> Affine::Transform(const Eigen::Matrix<T,C,-1> & vertices) const
```

AST · строки 90–100

```
92 Объявляет — const Eigen::Matrix<T, R, C> r = Linear();
93 Объявляет — const Eigen::Vector<T, R> t = Translation();
94 Объявляет — Eigen::Matrix<T, R, -1> output(R, vertices.cols());
95 Цикл — for (int i = 0; i < vertices.cols(); i++)
97   Записывает в output.col(i) значение r * vertices.col(i) + t
99 Возвращает output
```

<a id="sym-486179"></a>

## Affine::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 102 · function

```
Affine Affine::operator *(const Affine & aff) const
```

AST · строки 102–105

```
104 Возвращает Affine(Matrix() * aff.Matrix())
```

<a id="sym-486180"></a>

## Affine::SetIdentity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 107 · function

```
void Affine::SetIdentity()
```

Передаёт управление m_affineMatrix.setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает m_affineMatrix.setIdentity()
```

<a id="sym-486181"></a>

## Affine::Inverse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 109 · function

```
Affine Affine::Inverse() const
```

AST · строки 109–116

```
111 Объявляет — const Eigen::Matrix<T, R, C> rInv = Linear().inverse();
112 Объявляет — Affine affInverse;
113 Вызывает affInverse.SetLinear(rInv)
114 Вызывает affInverse.SetTranslation(rInv * (-Translation()))
115 Возвращает affInverse
```

<a id="sym-486182"></a>

## Affine::HasScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Affine.h, строка 119 · function

```
bool Affine::HasScaling(const T eps=T (1e-4)) const
```

AST · строки 119–122

```
121 Возвращает (fabs(Linear().norm() - std::sqrt(T(3))) > eps)
```

<a id="sym-486183"></a>

## AffineVariable::AffineVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 27 · function

```
AffineVariable::AffineVariable()
```

AST · строки 27–31

```
29 Вызывает m_linearTransformationVariable.SetIdentity()
30 Вызывает m_translationVariable.SetZero()
```

<a id="sym-486184"></a>

## AffineVariable::EvaluateAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 33 · function

```
DiffDataAffine<T,R,C> AffineVariable::EvaluateAffine(Context<T> * context)
```

AST · строки 33–39

```
36 Объявляет — DiffDataMatrix<T, R, C> rot = m_linearTransformationVariable.EvaluateMatrix(context);
37 Объявляет — DiffDataMatrix<T, R, 1> t = m_translationVariable.EvaluateMatrix(context);
38 Возвращает DiffDataAffine<T, R, C>(std::move(rot), std::move(t))
```

<a id="sym-486185"></a>

## AffineVariable::SetAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 41 · function

```
void AffineVariable::SetAffine(const::TITAN_NAMESPACE::Affine<T,R,C> & A)
```

AST · строки 41–45

```
43 Вызывает m_linearTransformationVariable.SetMatrix(A.Linear())
44 Вызывает m_translationVariable.SetMatrix(A.Translation())
```

<a id="sym-486186"></a>

## AffineVariable::Affine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 47 · function

```
TITAN_NAMESPACE::Affine<T,R,C> AffineVariable::Affine() const
```

AST · строки 47–53

```
49 Объявляет — ::TITAN_NAMESPACE::Affine<T, R, C> A;
50 Вызывает A.SetLinear(m_linearTransformationVariable.Matrix())
51 Вызывает A.SetTranslation(m_translationVariable.Matrix())
52 Возвращает A
```

<a id="sym-486187"></a>

## AffineVariable::Random

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 59 · function

```
::TITAN_NAMESPACE::Affine<T,R,C> AffineVariable::Random()
```

AST · строки 59–67

```
61 Объявляет — ::TITAN_NAMESPACE::Affine<T, R, C> aff;
62 Вызывает aff.SetLinear(Eigen::Matrix<T, R, C>::Random())
63 Вызывает aff.SetTranslation(Eigen::Vector<T, R>::Random())
64 Объявляет — AffineVariable<LinearTransformationVariable> var;
65 Вызывает var.SetAffine(aff)
66 Возвращает var.Affine()
```

<a id="sym-486188"></a>

## AffineVariable::MakeConstant

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 69 · function

```
void AffineVariable::MakeConstant(bool makeLinearConstant,bool makeTranslationConstant)
```

AST · строки 69–88

```
71 Если (makeLinearConstant)
73   Вызывает m_linearTransformationVariable.MakeConstant()
75 Иначе
77   Вызывает m_linearTransformationVariable.MakeMutable()
80 Если (makeTranslationConstant)
82   Вызывает m_translationVariable.MakeConstant()
84 Иначе
86   Вызывает m_translationVariable.MakeMutable()
```

<a id="sym-486189"></a>

## AffineVariable::LinearVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 90 · function

```
LinearTransformationVariable & AffineVariable::LinearVariable()
```

Границы Ctags · строки 90–90

```
90 Возвращает m_linearTransformationVariable
```

<a id="sym-486190"></a>

## AffineVariable::TranslationVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 91 · function

```
MatrixVariable<T,R,1> & AffineVariable::TranslationVariable()
```

Границы Ctags · строки 91–91

```
91 Возвращает m_translationVariable
```

<a id="sym-486191"></a>

## BarycentricCoordinates::BarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 25 · function

```
BarycentricCoordinates::BarycentricCoordinates()
```

AST · строки 25–29

```
27 Вызывает m_indices.setZero()
28 Вызывает m_weights.setZero()
```

<a id="sym-486192"></a>

## BarycentricCoordinates::BarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 31 · function

```
BarycentricCoordinates::BarycentricCoordinates(const Eigen::Vector<int,C> & indices,const Eigen::Vector<T,C> & weights)
```

AST · строки 31–34

```
32 Инициализирует — : m_indices(indices) , m_weights(weights)
34 Пустое тело функции.
```

<a id="sym-486193"></a>

## BarycentricCoordinates::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 37 · function

```
Eigen::Vector<T,R> BarycentricCoordinates::Evaluate(const Eigen::Ref<const Eigen::Matrix<T,R,-1>> & vertices) const
```

AST · строки 37–45

```
39 Объявляет — Eigen::Vector<T, R> res = Weight(0) * vertices.col(Index(0));
40 Цикл — for (int i = 1; i < C; i++)
42   Обновляет res операцией += с Weight(i) * vertices.col(Index(i))
44 Возвращает res
```

<a id="sym-486194"></a>

## BarycentricCoordinates::Index

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 47 · function

```
int BarycentricCoordinates::Index(int i) const
```

Возвращает результат индексирования m_indices значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_indices.

AST · строки 47–50

```
49 Возвращает m_indices[i]
```

<a id="sym-486195"></a>

## BarycentricCoordinates::Weight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 52 · function

```
T BarycentricCoordinates::Weight(int i) const
```

Возвращает результат индексирования m_weights значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_weights.

AST · строки 52–55

```
54 Возвращает m_weights[i]
```

<a id="sym-486196"></a>

## BarycentricCoordinates::Indices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 57 · function

```
const Eigen::Vector<int,C> & BarycentricCoordinates::Indices() const
```

Границы Ctags · строки 57–60

```
59 Возвращает m_indices
```

<a id="sym-486197"></a>

## BarycentricCoordinates::Weights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 62 · function

```
const Eigen::Vector<T,C> & BarycentricCoordinates::Weights() const
```

Границы Ctags · строки 62–65

```
64 Возвращает m_weights
```

<a id="sym-486198"></a>

## BarycentricCoordinates::SingleVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 67 · function

```
BarycentricCoordinates BarycentricCoordinates::SingleVertex(int vID)
```

AST · строки 67–79

```
69 Объявляет — Eigen::Vector<int, C> indices;
70 Цикл — for (int i = 0; i < C; i++)
72   Записывает в indices[i] значение vID
75 Объявляет — Eigen::Vector<T, C> weights = Eigen::Vector<T, C>::Zero();
76 Записывает в weights[0] значение T(1.0)
78 Возвращает BarycentricCoordinates(indices, weights)
```

<a id="sym-486199"></a>

## BarycentricCoordinates::operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 81 · function

```
bool BarycentricCoordinates::operator ==(const BarycentricCoordinates & other) const
```

AST · строки 81–84

```
83 Возвращает (m_indices == other.m_indices) && (m_weights == other.m_weights)
```

<a id="sym-486200"></a>

## BarycentricCoordinates::ComputeBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 87 · prototype

```
Eigen::Vector<T,C> BarycentricCoordinates::ComputeBarycentricCoordinates(const Eigen::Vector<T,3> & p,const Eigen::Vector<int,C> & indices,const Eigen::Matrix<T,3,-1> & vertices)
```

Комментарий исходника

```
! Computes barycentric coordinates of point 'p' w.r.t. a triangle/tet:
```

<a id="sym-486201"></a>

## BarycentricCoordinates::Nonnegative

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 91 · function

```
bool BarycentricCoordinates::Nonnegative() const
```

AST · строки 91–97

```
93 Цикл — for (int i = 0; i < C; i++)
95   Если (m_weights[i] < T(0.0))
95     Возвращает false
96 Возвращает true
```

<a id="sym-486202"></a>

## BarycentricCoordinatesExt::BarycentricCoordinatesExt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 117 · function

```
BarycentricCoordinatesExt::BarycentricCoordinatesExt()
```

AST · строки 117–120

```
117 Инициализирует — : BarycentricCoordinates<T, C>()
119 Записывает в m_triangle значение 0
```

<a id="sym-486203"></a>

## BarycentricCoordinatesExt::BarycentricCoordinatesExt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 122 · function

```
BarycentricCoordinatesExt::BarycentricCoordinatesExt(const Eigen::Vector<int,C> & indices,const Eigen::Vector<T,C> & weights,const int triangle)
```

AST · строки 122–125

```
122 Инициализирует — : BarycentricCoordinates<T, C>(indices, weights)
124 Записывает в m_triangle значение triangle
```

<a id="sym-486204"></a>

## BarycentricCoordinatesExt::Triangle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 127 · function

```
int BarycentricCoordinatesExt::Triangle() const
```

AST · строки 127–129

```
128 Возвращает m_triangle
```

<a id="sym-486205"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 137 · function

```
bool ToBinaryFile(FILE * pFile,const BarycentricCoordinates<T,C> & bcs)
```

AST · строки 137–144

```
139 Объявляет — bool success = true;
140 Обновляет success операцией &= с io::ToBinaryFile<int32_t>(pFile, bcs.m_version)
141 Обновляет success операцией &= с io::ToBinaryFile(pFile, bcs.m_indices)
142 Обновляет success операцией &= с io::ToBinaryFile(pFile, bcs.m_weights)
143 Возвращает success
```

<a id="sym-486206"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 147 · function

```
bool FromBinaryFile(FILE * pFile,BarycentricCoordinates<T,C> & bcs)
```

AST · строки 147–162

```
149 Объявляет — bool success = true;
150 Объявляет — int32_t version;
151 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
152 Если (success && version == 1)
154   Обновляет success операцией &= с io::FromBinaryFile(pFile, bcs.m_indices)
155   Обновляет success операцией &= с io::FromBinaryFile(pFile, bcs.m_weights)
157 Иначе
159   Записывает в success значение false
161 Возвращает success
```

<a id="sym-486207"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 165 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,BarycentricCoordinates<T,C> & bcs)
```

AST · строки 165–188

```
167 Если (!stream)
169   Возвращает false
172 Объявляет — bool success = true;
173 Объявляет — int32_t version;
175 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
177 Если (success && version == 1)
179   Обновляет success операцией &= с io::FromBinaryFile(stream, bcs.m_indices)
180   Обновляет success операцией &= с io::FromBinaryFile(stream, bcs.m_weights)
182 Иначе
184   Записывает в success значение false
187 Возвращает success
```

<a id="sym-486208"></a>

## BarycentricEmbedding::BarycentricEmbedding

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 25 · prototype

```
BarycentricEmbedding::BarycentricEmbedding()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486209"></a>

## BarycentricEmbedding::BarycentricEmbedding

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 26 · prototype

```
BarycentricEmbedding::BarycentricEmbedding(const BarycentricEmbedding & o)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486210"></a>

## BarycentricEmbedding::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 27 · prototype

```
BarycentricEmbedding & BarycentricEmbedding::operator =(const BarycentricEmbedding & o)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486211"></a>

## BarycentricEmbedding::GetBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 29 · function

```
const std::vector<BarycentricCoordinates<T,4>> & BarycentricEmbedding::GetBarycentricCoordinates() const
```

Границы Ctags · строки 29–32

```
31 Возвращает m_barycentricCoordinates
```

<a id="sym-486212"></a>

## BarycentricEmbedding::SetBarycentricEmbedding

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 35 · prototype

```
void BarycentricEmbedding::SetBarycentricEmbedding(const Eigen::Matrix<T,3,-1> & points,const TetMesh<T> & tetMesh)
```

Комментарий исходника

```
! Computes and sets embedding of 'points' in a 'tetMesh':
```

<a id="sym-486213"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 38 · prototype

```
void BarycentricEmbedding::Serialize(std::string fname) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487082)

Комментарий исходника

```
! Saves m_barycentricCoordinates to a file:
```

<a id="sym-486214"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 39 · prototype

```
void BarycentricEmbedding::Serialize(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487083)

<a id="sym-486215"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 42 · prototype

```
void BarycentricEmbedding::Deserialize(std::string fname)
```

[Разбор связанной реализации](symbols-0488.md#sym-487084)

Комментарий исходника

```
! Sets m_barycentricCoordinates loaded from a file:
```

<a id="sym-486216"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 43 · prototype

```
void BarycentricEmbedding::Deserialize(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0488.md#sym-487085)

<a id="sym-486217"></a>

## BarycentricEmbedding::allAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 46 · function

```
bool BarycentricEmbedding::allAffine() const
```

AST · строки 46–53

```
48 Перебор — for (auto& bc : m_barycentricCoordinates)
50   Если (fabs(bc.Weights().sum() - T(1.0)) > 1e-3)
50     Возвращает false
52 Возвращает true
```

<a id="sym-486218"></a>

## BarycentricEmbedding::minimalBarycentricCoordinate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 55 · function

```
T BarycentricEmbedding::minimalBarycentricCoordinate() const
```

AST · строки 55–64

```
57 Если (!m_barycentricCoordinates.size())
57   Вызывает CARBON_CRITICAL("m_barycentricCoordinates empty")
58 Объявляет — T minc = m_barycentricCoordinates[0].Weights().minCoeff();
59 Цикл — for (size_t i = 1; i < m_barycentricCoordinates.size(); i++)
61   Записывает в minc значение std::min(minc, m_barycentricCoordinates[i].Weights().minCoeff())
63 Возвращает minc
```

<a id="sym-486219"></a>

## Camera::Camera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 37 · function

```
Camera::Camera()
```

AST · строки 37–42

```
38 Инициализирует — : m_intrinsics(Eigen::Matrix<T, 3, 3>::Identity()) , m_extrinsics() , m_width(0) , m_height(0)
42 Пустое тело функции.
```

<a id="sym-486220"></a>

## Camera::~Camera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 44 · prototype

```
Camera::~Camera()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486221"></a>

## Camera::Width

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 46 · function

```
int Camera::Width() const
```

AST · строки 46–46

```
46 Возвращает m_width
```

<a id="sym-486222"></a>

## Camera::SetWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 47 · function

```
void Camera::SetWidth(int width)
```

Выполняет присваивание m_width из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в m_width значение width
```

<a id="sym-486223"></a>

## Camera::Height

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 49 · function

```
int Camera::Height() const
```

AST · строки 49–49

```
49 Возвращает m_height
```

<a id="sym-486224"></a>

## Camera::SetHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 50 · function

```
void Camera::SetHeight(int height)
```

Выполняет присваивание m_height из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в m_height значение height
```

<a id="sym-486225"></a>

## Camera::Label

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 52 · function

```
const std::string & Camera::Label() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_label
```

<a id="sym-486226"></a>

## Camera::SetLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 53 · function

```
void Camera::SetLabel(const std::string & label)
```

Выполняет присваивание m_label из label. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в m_label значение label
```

<a id="sym-486227"></a>

## Camera::Intrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 55 · function

```
const Eigen::Matrix<T,3,3> & Camera::Intrinsics() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_intrinsics
```

<a id="sym-486228"></a>

## Camera::SetIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 56 · function

```
void Camera::SetIntrinsics(const Eigen::Matrix<T,3,3> & intrinsics)
```

AST · строки 56–63

```
58 Если ((intrinsics(1, 0) != 0) || (intrinsics(2, 0) != 0) || (intrinsics(2, 1) != 0) || (intrinsics(2, 2) != 1))
60   Вызывает CARBON_CRITICAL("invalid intrinsics - needs to be an upper triangular matrix with m(2,2) == 1")
62 Записывает в m_intrinsics значение intrinsics
```

<a id="sym-486229"></a>

## Camera::Extrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 65 · function

```
const Affine<T,3,3> & Camera::Extrinsics() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_extrinsics
```

<a id="sym-486230"></a>

## Camera::SetExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 66 · function

```
void Camera::SetExtrinsics(const Affine<T,3,3> & extrinsics)
```

Выполняет присваивание m_extrinsics из extrinsics. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в m_extrinsics значение extrinsics
```

<a id="sym-486231"></a>

## Camera::Origin

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 69 · function

```
const Eigen::Vector3<T> Camera::Origin() const
```

AST · строки 69–69

```
69 Возвращает -m_extrinsics.Linear().transpose() * m_extrinsics.Translation()
```

<a id="sym-486232"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 72 · function

```
Eigen::Vector2<T> Camera::Project(const Eigen::Vector3<T> & pt,bool withExtrinsics) const
```

AST · строки 72–88

```
74 Объявляет — Eigen::Vector3<T> projected;
75 Если (withExtrinsics)
77   Записывает в projected значение m_intrinsics * m_extrinsics.Transform(pt)
79 Иначе
81   Записывает в projected значение m_intrinsics * pt
83 Если (projected[2] != 0)
85   Обновляет projected операцией /= с projected[2]
87 Возвращает Eigen::Vector2<T>(projected[0], projected[1])
```

<a id="sym-486233"></a>

## Camera::ToImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 91 · function

```
Eigen::Vector3<T> Camera::ToImagePlane(const Eigen::Vector2<T> & pix) const
```

AST · строки 91–96

```
93 Объявляет — const T y = (pix[1] - m_intrinsics(1, 2)) / m_intrinsics(1, 1);
94 Объявляет — const T x = (pix[0] - m_intrinsics(0, 2) - y * m_intrinsics(0, 1)) / m_intrinsics(0, 0);
95 Возвращает Eigen::Vector3<T>(x, y, 1)
```

<a id="sym-486234"></a>

## Camera::Unproject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 99 · function

```
Eigen::Vector3<T> Camera::Unproject(const Eigen::Vector2<T> & pix,T depth,bool withExtrinsics) const
```

AST · строки 99–110

```
101 Объявляет — Eigen::Vector3<T> posInCamera = Intrinsics().inverse() * Eigen::Vector3<T>(pix[0], pix[1], 1) * depth;
102 Если (withExtrinsics)
104   Возвращает Extrinsics().Inverse().Transform(posInCamera)
106 Иначе
108   Возвращает posInCamera
```

<a id="sym-486235"></a>

## Camera::Scale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 113 · function

```
void Camera::Scale(const T scale)
```

AST · строки 113–119

```
115 Записывает в m_width значение int(scale * m_width)
116 Записывает в m_height значение int(scale * m_height)
117 Обновляет m_intrinsics.row(0) операцией *= с scale
118 Обновляет m_intrinsics.row(1) операцией *= с scale
```

<a id="sym-486236"></a>

## Camera::RenderingProjectionMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 147 · function

```
Eigen::Matrix<T,4,4> Camera::RenderingProjectionMatrix(const T depthNear,const T depthFar) const
```

AST · строки 147–159

```
149 Объявляет — Eigen::Matrix<T, 4, 4> m = Eigen::Matrix<T, 4, 4>::Zero();
150 Записывает в m(0, 0) значение T(2) / T(m_width) * m_intrinsics(0, 0)
151 Записывает в m(0, 1) значение T(2) / T(m_width) * m_intrinsics(0, 1)
152 Записывает в m(0, 2) значение T(2) / T(m_width) * m_intrinsics(0, 2) - T(1)
153 Записывает в m(1, 1) значение T(2) / T(m_height) * m_intrinsics(1, 1)
154 Записывает в m(1, 2) значение T(2) / T(m_height) * m_intrinsics(1, 2) - T(1)
155 Записывает в m(2, 2) значение -depthNear / (depthFar - depthNear)
156 Записывает в m(2, 3) значение depthNear * depthFar / (depthFar - depthNear)
157 Записывает в m(3, 2) значение 1
158 Возвращает m
```

<a id="sym-486237"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 168 · function

```
DiffDataMatrix<T,2,-1> Camera::Project(const DiffDataMatrix<T,3,-1> & pts) const
```

AST · строки 168–218

```
170 Если (withExtrinsics)
172   Возвращает Project<false>(DiffDataAffine<T, 3, 3>(Extrinsics()).Transform(pts))
174 Иначе
176   Объявляет — const int numPts = pts.Cols();
177   Объявляет — JacobianConstPtr<T> Jacobian;
178   Объявляет — Vector<T> values(numPts * 2);
179   Объявляет — Eigen::Map<Eigen::Matrix<T, 2, -1>> pixs(values.data(), 2, numPts);
181   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
183   Объявляет — const auto& fx = Intrinsics()(0, 0);
184   Объявляет — const auto& skew = Intrinsics()(0, 1);
185   Объявляет — const auto& cx = Intrinsics()(0, 2);
186   Объявляет — const auto& fy = Intrinsics()(1, 1);
187   Объявляет — const auto& cy = Intrinsics()(1, 2);
189   Цикл — for (int i = 0; i < numPts; i++)
191     Объявляет — const T x = pts.Matrix()(0, i);
192     Объявляет — const T y = pts.Matrix()(1, i);
193     Объявляет — const T z = pts.Matrix()(2, i);
194     Объявляет — const T invZ = T(1) / z;
195     Объявляет — const T xn = x * invZ;
196     Объявляет — const T yn = y * invZ;
197     Записывает в pixs(0, i) значение fx * xn + skew * yn + cx
198     Записывает в pixs(1, i) значение fy * yn + cy
199     Если (pts.HasJacobian())
201       Вызывает triplets.push_back(Eigen::Triplet<T>(2 * i + 0, 3 * i + 0, fx * invZ))
202       Вызывает triplets.push_back(Eigen::Triplet<T>(2 * i + 0, 3 * i + 1, skew * invZ))
203       Вызывает triplets.push_back(Eigen::Triplet<T>(2 * i + 0, 3 * i + 2, (-fx * xn - skew * yn) * invZ))
204       Вызывает triplets.push_back(Eigen::Triplet<T>(2 * i + 1, 3 * i + 1, fy * invZ))
205       Вызывает triplets.push_back(Eigen::Triplet<T>(2 * i + 1, 3 * i + 2, -fy * yn * invZ))
209   Если (pts.HasJacobian())
211     Объявляет — SparseMatrix<T> localJacobian(2 * numPts, 3 * numPts);
212     Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
213     Записывает в Jacobian значение pts.Jacobian().Premultiply(localJacobian)
216   Возвращает DiffDataMatrix<T, 2, -1>(2, numPts, DiffData<T>(std::move(values), Jacobian))
```

<a id="sym-486238"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 220 · function

```
DiffDataMatrix<T,2,-1> Camera::Project(const DiffDataMatrix<T,3,-1> & pts,bool withExtrinsics) const
```

AST · строки 220–230

```
222 Если (withExtrinsics)
224   Возвращает Project<true>(pts)
226 Иначе
228   Возвращает Project<false>(pts)
```

<a id="sym-486239"></a>

## Camera::serialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 232 · function

```
std::vector<T> Camera::serialize() const
```

AST · строки 232–242

```
234 Объявляет — std::vector<T> data(27);
236 Записывает в data[0] значение (T)m_width
237 Записывает в data[1] значение (T)m_height
238 Вызывает memcpy(&data[2], m_intrinsics.data(), 9 * sizeof(T))
239 Вызывает memcpy(&data[11], m_extrinsics.Matrix().data(), 16 * sizeof(T))
241 Возвращает data
```

<a id="sym-486240"></a>

## Camera::deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 244 · function

```
bool Camera::deserialize(const T * data)
```

AST · строки 244–256

```
246 Записывает в m_width значение (int)data[0]
247 Записывает в m_height значение (int)data[1]
249 Вызывает memcpy(m_intrinsics.data(), &data[2], 9 * sizeof(T))
251 Объявляет — Eigen::Matrix<T, 4, 4> extrinsics;
252 Вызывает memcpy(extrinsics.data(), &data[11], 16 * sizeof(T))
253 Записывает в m_extrinsics значение extrinsics
255 Возвращает true
```

<a id="sym-486241"></a>

## Camera::deserialize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Camera.h, строка 258 · function

```
bool Camera::deserialize(const std::vector<T> & data)
```

AST · строки 258–266

```
260 Если (data.size() != 27)
262   Возвращает false
265 Возвращает deserialize(data.data())
```

<a id="sym-486242"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–31

```
19 Объявляет — Camera<T> camera;
20 Вызывает camera.SetWidth(width)
21 Вызывает camera.SetHeight(height)
22 Объявляет — const T tanHalfFovy = T(tan(angleInRadians / 2.0));
23 Объявляет — const T aspect = T(width) / T(height);
24 Объявляет — Eigen::Matrix3f intrinsics = Eigen::Matrix3f::Identity();
25 Записывает в intrinsics(0, 0) значение T(width / 2.0 / (tanHalfFovy * aspect))
26 Записывает в intrinsics(0, 2) значение T(width / 2.0)
27 Записывает в intrinsics(1, 1) значение T(height / 2.0 / tanHalfFovy)
28 Записывает в intrinsics(1, 2) значение T(height / 2.0)
29 Вызывает camera.SetIntrinsics(intrinsics)
30 Возвращает camera
```

<a id="sym-486243"></a>

## CameraFromHorizontalFOV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 37 · function

```
Camera<T> CameraFromHorizontalFOV(const T angleInRadians,int width,int height)
```

AST · строки 37–51

```
39 Объявляет — Camera<T> camera;
40 Вызывает camera.SetWidth(width)
41 Вызывает camera.SetHeight(height)
42 Объявляет — const T tanHalfFovx = T(tan(angleInRadians / 2.0));
43 Объявляет — const T aspect = T(width) / T(height);
44 Объявляет — Eigen::Matrix3f intrinsics = Eigen::Matrix3f::Identity();
45 Записывает в intrinsics(0, 0) значение T(width / 2.0 / tanHalfFovx)
46 Записывает в intrinsics(0, 2) значение T(width / 2.0)
47 Записывает в intrinsics(1, 1) значение T(height / 2.0 / (tanHalfFovx / aspect))
48 Записывает в intrinsics(1, 2) значение T(height / 2.0)
49 Вызывает camera.SetIntrinsics(intrinsics)
50 Возвращает camera
```

<a id="sym-486244"></a>

## LookAt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 59 · function

```
Affine<T,3,3> LookAt(const Eigen::Vector3<T> & eye,const Eigen::Vector3<T> & center,const Eigen::Vector3<T> & down)
```

AST · строки 59–73

```
61 Объявляет — Eigen::Vector3<T> zDir = (center - eye).normalized();
62 Объявляет — Eigen::Vector3<T> yDir = down;
63 Объявляет — Eigen::Vector3<T> xDir = yDir.cross(zDir).normalized();
64 Записывает в yDir значение zDir.cross(xDir).normalized()
65 Объявляет — Eigen::Matrix3<T> rot;
66 Записывает в rot.row(0) значение xDir
67 Записывает в rot.row(1) значение yDir
68 Записывает в rot.row(2) значение zDir
69 Объявляет — Affine<T, 3, 3> aff;
70 Вызывает aff.SetLinear(rot)
71 Вызывает aff.SetTranslation(-rot * eye)
72 Возвращает aff
```

<a id="sym-486245"></a>

## CreateImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 83 · function

```
Mesh<T> CreateImagePlane(const Camera<T> & camera,const T distance,bool withExtrinsics)
```

AST · строки 83–102

```
85 Объявляет — Eigen::Matrix<float, 3, -1> quadVertices(3, 4);
86 Записывает в quadVertices.col(0) значение camera.Unproject(Eigen::Vector2f(0, 0), distance, withExtrinsics)
87 Записывает в quadVertices.col(1) значение camera.Unproject(Eigen::Vector2f(0, camera.Height()), distance, withExtrinsics)
88 Записывает в quadVertices.col(2) значение camera.Unproject(Eigen::Vector2f(camera.Width(), camera.Height()), distance, withExtrinsics)
89 Записывает в quadVertices.col(3) значение camera.Unproject(Eigen::Vector2f(camera.Width(), 0), distance, withExtrinsics)
90 Объявляет — Eigen::Matrix<float, 2, -1> quadTexcoords(2, 4);
91 Записывает в quadTexcoords.col(0) значение Eigen::Vector2f(0, 0)
92 Записывает в quadTexcoords.col(1) значение Eigen::Vector2f(0, 1)
93 Записывает в quadTexcoords.col(2) значение Eigen::Vector2f(1, 1)
94 Записывает в quadTexcoords.col(3) значение Eigen::Vector2f(1, 0)
95 Объявляет — Eigen::Vector4i quad(0, 1, 2, 3);
96 Объявляет — Mesh<float> quadMesh;
97 Вызывает quadMesh.SetVertices(quadVertices)
98 Вызывает quadMesh.SetTexcoords(quadTexcoords)
99 Вызывает quadMesh.SetQuads(quad)
100 Вызывает quadMesh.SetTexQuads(quad)
101 Возвращает quadMesh
```

<a id="sym-486246"></a>

## CatmullRom::CatmullRom

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 17 · prototype

```
CatmullRom::CatmullRom()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486247"></a>

## CatmullRom::CatmullRom

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 18 · function

```
CatmullRom::CatmullRom(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

Передаёт управление Set с аргументами controlPoints, pointsPerSegment, closed. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Set(controlPoints, pointsPerSegment, closed)
```

<a id="sym-486248"></a>

## CatmullRom::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 24 · prototype

```
void CatmullRom::Set(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

[Разбор связанной реализации](symbols-0488.md#sym-487089)

Комментарий исходника

```
! Sets the control points of the catmull rom curve.
```

<a id="sym-486249"></a>

## CatmullRom::ControlPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 26 · function

```
const Polyline<T,D> & CatmullRom::ControlPoints() const
```

Границы Ctags · строки 26–26

```
26 Возвращает m_controlPoints
```

<a id="sym-486250"></a>

## CatmullRom::SampledPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 27 · function

```
const Polyline<T,D> & CatmullRom::SampledPoints() const
```

Границы Ctags · строки 27–27

```
27 Возвращает m_sampledPoints
```

<a id="sym-486251"></a>

## CatmullRom::LinearResampling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 30 · prototype

```
Eigen::Vector<T,-1> CatmullRom::LinearResampling(const Eigen::Vector<T,-1> & values) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487090)

Комментарий исходника

```
! Method to resample values at the sample points linearly based on the values at the control points.
```

<a id="sym-486252"></a>

## CatmullRom::IsClosed

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 32 · function

```
bool CatmullRom::IsClosed() const
```

AST · строки 32–32

```
32 Возвращает m_closed
```

<a id="sym-486253"></a>

## CatmullRom::PointsPerSegment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 33 · function

```
int CatmullRom::PointsPerSegment() const
```

AST · строки 33–33

```
33 Возвращает m_pointsPerSegment
```

<a id="sym-486254"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 19 · function

```
ClosestPointData::ClosestPointData()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-486255"></a>

## ClosestPointData::CalculateTransformedPoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 27 · prototype

```
Eigen::Vector<T,3> ClosestPointData::CalculateTransformedPoint(const Eigen::Matrix<T,3,-1> & inTransformedMeshVertices,T normalOffset=0) const
```

Комментарий исходника

```
! calculate the transformed point in the local coordinate frame; also allows an offset along the normal if we want to offset the results
```

<a id="sym-486256"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 29 · prototype

```
ClosestPointData::ClosestPointData(const Eigen::Matrix<T,3,-1> & inMeshVertices,const Eigen::Vector<T,3> & inPoint,const BarycentricCoordinates<T> & inBcs,const T & inWeight)
```

[Разбор связанной реализации](symbols-0488.md#sym-487092)

<a id="sym-486257"></a>

## ClosestPointData::CalculateLocalCoordSystem

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 33 · prototype

```
void ClosestPointData::CalculateLocalCoordSystem(const Eigen::Matrix<T,3,-1> & inMeshVertices,Eigen::Vector<T,3> & outTangent,Eigen::Vector<T,3> & outBitangent,Eigen::Vector<T,3> & outNormal) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487093)

<a id="sym-486258"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 38 · prototype

```
bool ToBinaryFile(FILE * pFile,const ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0488.md#sym-487094)

<a id="sym-486259"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 41 · prototype

```
bool FromBinaryFile(FILE * pFile,ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0488.md#sym-487095)

<a id="sym-486260"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 44 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0488.md#sym-487096)

<a id="sym-486261"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 18 · prototype

```
void DepthmapData::Create(const Camera<T> & cam)
```

Реализация для этой записи пока не установлена.

<a id="sym-486262"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 19 · prototype

```
void DepthmapData::Create(const Camera<T> & cam,const T * depthPtr,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0488.md#sym-487098)

<a id="sym-486263"></a>

## DepthmapData::ApplyScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 21 · prototype

```
void DepthmapData::ApplyScale(T scale,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0488.md#sym-487101)

<a id="sym-486264"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 24 · function

```
DiffDataAffine::DiffDataAffine()
```

AST · строки 24–27

```
25 Инициализирует — : m_A(Eigen::Matrix<T, R, C>::Identity()) , m_b(Eigen::Vector<T, R>::Zero())
27 Пустое тело функции.
```

<a id="sym-486265"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 29 · function

```
DiffDataAffine::DiffDataAffine(const Eigen::Matrix<T,R+1,C+1> & mat)
```

AST · строки 29–32

```
30 Инициализирует — : m_A(mat.template topLeftCorner<R, C>()) , m_b(mat.template topRightCorner<R, 1>())
32 Пустое тело функции.
```

<a id="sym-486266"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 34 · function

```
DiffDataAffine::DiffDataAffine(const DiffDataMatrix<T,R,C> & A,const DiffDataMatrix<T,R,1> & b)
```

AST · строки 34–37

```
35 Инициализирует — : m_A(A) , m_b(b)
37 Пустое тело функции.
```

<a id="sym-486267"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 39 · function

```
DiffDataAffine::DiffDataAffine(DiffDataMatrix<T,R,C> && A,DiffDataMatrix<T,R,1> && b)
```

AST · строки 39–42

```
40 Инициализирует — : m_A(std::move(A)) , m_b(std::move(b))
42 Пустое тело функции.
```

<a id="sym-486268"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 44 · function

```
DiffDataAffine::DiffDataAffine(const Affine<T,R,C> & aff)
```

AST · строки 44–46

```
45 Инициализирует — : DiffDataAffine(aff.Matrix())
46 Пустое тело функции.
```

<a id="sym-486269"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 48 · prototype

```
DiffDataAffine::DiffDataAffine(const DiffDataAffine & aff)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486270"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 49 · prototype

```
DiffDataAffine::DiffDataAffine(DiffDataAffine && aff)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486271"></a>

## DiffDataAffine::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 50 · prototype

```
DiffDataAffine & DiffDataAffine::operator =(const DiffDataAffine & aff)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486272"></a>

## DiffDataAffine::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 51 · prototype

```
DiffDataAffine & DiffDataAffine::operator =(DiffDataAffine && aff)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486273"></a>

## DiffDataAffine::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 54 · function

```
DiffDataAffine DiffDataAffine::Clone() const
```

AST · строки 54–54

```
54 Возвращает DiffDataAffine(m_A.Clone(), m_b.Clone())
```

<a id="sym-486274"></a>

## DiffDataAffine::Multiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 58 · function

```
DiffDataAffine DiffDataAffine::Multiply(const DiffDataAffine & other) const
```

AST · строки 58–67

```
60 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
63 Объявляет — DiffDataMatrix<T, R, C> newA = multiplyFunction.DenseMatrixMatrixMultiply(m_A, other.m_A);
65 Объявляет — DiffDataMatrix<T, R, 1> newb = multiplyFunction.DenseMatrixMatrixMultiply(m_A, other.m_b) + m_b;
66 Возвращает DiffDataAffine(std::move(newA), std::move(newb))
```

<a id="sym-486275"></a>

## DiffDataAffine::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 69 · function

```
DiffDataAffine DiffDataAffine::operator *(const DiffDataAffine & aff) const
```

Возвращает результат Multiply с аргументами aff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Multiply(aff)
```

<a id="sym-486276"></a>

## DiffDataAffine::FromTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 74 · function

```
DiffDataAffine DiffDataAffine::FromTranslation(const DiffDataMatrix<T,R,1> & translation)
```

AST · строки 74–80

```
76 Объявляет — DiffDataMatrix<T, R, C> linear(Eigen::Matrix<T, R, C>::Identity());
77 Объявляет — DiffDataMatrix<T, R, 1> translationMatrix(R, 1, DiffData<T>(std::move(translation.Value()), translation.JacobianPtr()));
79 Возвращает DiffDataAffine(std::move(linear), std::move(translationMatrix))
```

<a id="sym-486277"></a>

## DiffDataAffine::Transform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 83 · function

```
DiffDataMatrix<T,R,-1> DiffDataAffine::Transform(const DiffDataMatrix<T,C,-1> & matX) const
```

AST · строки 83–91

```
85 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
86 Объявляет — ColwiseAddFunction<T> colwiseAddFunction;
88 Объявляет — DiffDataMatrix<T, R, -1> matY = multiplyFunction.DenseMatrixMatrixMultiply(m_A, matX);
90 Возвращает colwiseAddFunction.colwiseAddFunction(matY, m_b)
```

<a id="sym-486278"></a>

## DiffDataAffine::Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 94 · function

```
Eigen::Matrix<T,R+1,C+1> DiffDataAffine::Matrix() const
```

AST · строки 94–102

```
96 Объявляет — Eigen::Matrix<T, R + 1, C + 1> mat;
97 Записывает в mat.template topLeftCorner<R, C>() значение m_A.Matrix()
98 Записывает в mat.template topRightCorner<R, 1>() значение m_b.Matrix()
99 Вызывает mat.bottomRows(1).setZero()
100 Записывает в mat(R, C) значение T(1.0)
101 Возвращает mat
```

<a id="sym-486279"></a>

## DiffDataAffine::Affine

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 104 · function

```
TITAN_NAMESPACE::Affine<T,R,C> DiffDataAffine::Affine() const
```

AST · строки 104–111

```
106 Объявляет — TITAN_NAMESPACE::Affine<T, R, C> aff;
107 Вызывает aff.SetLinear(m_A.Matrix())
108 Вызывает aff.SetTranslation(m_b.Matrix())
110 Возвращает aff
```

<a id="sym-486280"></a>

## DiffDataAffine::HasJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 113 · function

```
bool DiffDataAffine::HasJacobian() const
```

AST · строки 113–116

```
115 Возвращает m_A.HasJacobian() || m_b.HasJacobian()
```

<a id="sym-486281"></a>

## DiffDataAffine::Linear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 118 · function

```
const DiffDataMatrix<T,R,C> & DiffDataAffine::Linear() const
```

Границы Ctags · строки 118–118

```
118 Возвращает m_A
```

<a id="sym-486282"></a>

## DiffDataAffine::Linear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 119 · function

```
DiffDataMatrix<T,R,C> & DiffDataAffine::Linear()
```

Границы Ctags · строки 119–119

```
119 Возвращает m_A
```

<a id="sym-486283"></a>

## DiffDataAffine::Translation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 120 · function

```
const DiffDataMatrix<T,R,1> & DiffDataAffine::Translation() const
```

Границы Ctags · строки 120–120

```
120 Возвращает m_b
```

<a id="sym-486284"></a>

## DiffDataAffine::Translation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 121 · function

```
DiffDataMatrix<T,R,1> & DiffDataAffine::Translation()
```

Границы Ctags · строки 121–121

```
121 Возвращает m_b
```

<a id="sym-486285"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–41

```
29 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
30 Объявляет — const std::vector<T> abses { std::abs(dq[0]), std::abs(dq[1]), std::abs(dq[2]), std::abs(dq[3]) };
31 Объявляет — const size_t max_i = std::max_element(abses.cbegin(), abses.cend()) - abses.cbegin();
32 Объявляет — const T max = dq[max_i];
33 Если (max > 0)
35   Возвращает dq
37 Иначе
39   Возвращает -dq
```

<a id="sym-486286"></a>

## IdentityDq

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 44 · function

```
Vector<T> IdentityDq()
```

AST · строки 44–50

```
46 Объявляет — Vector<T> dq(8);
47 Вызывает dq.setZero()
48 Записывает в dq(3) значение T(1)
49 Возвращает dq
```

<a id="sym-486287"></a>

## MatrixOfQuaternionPreMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 53 · function

```
Eigen::Matrix4<T> MatrixOfQuaternionPreMultiplication(const Eigen::Vector4<T> & q)
```

AST · строки 53–61

```
55 Объявляет — Eigen::Matrix4<T> Q;
56 Операция — Q << q[3], -q[2], q[1], q[0], q[2], q[3], -q[0], q[1], -q[1], q[0], q[3], q[2], -q[0], -q[1], -q[2], q[3]
60 Возвращает Q
```

<a id="sym-486288"></a>

## MatrixOfQuaternionPostMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 64 · function

```
Eigen::Matrix4<T> MatrixOfQuaternionPostMultiplication(const Eigen::Vector4<T> & q)
```

AST · строки 64–72

```
66 Объявляет — Eigen::Matrix4<T> Q;
67 Операция — Q << q[3], q[2], -q[1], q[0], -q[2], q[3], q[0], q[1], q[1], -q[0], q[3], q[2], -q[0], -q[1], -q[2], q[3]
71 Возвращает Q
```

<a id="sym-486289"></a>

## MatrixOfDualQuaternionPreMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 75 · function

```
Eigen::Matrix<T,8,8> MatrixOfDualQuaternionPreMultiplication(const Vector<T> & dq)
```

AST · строки 75–88

```
77 Вызывает CARBON_ASSERT(dq.rows() == 8, "Size of dual quaternion must be 8")
78 Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
79 Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
80 Объявляет — const Eigen::Matrix4<T> Q_p = MatrixOfQuaternionPreMultiplication(p);
81 Объявляет — const Eigen::Matrix4<T> Q_q = MatrixOfQuaternionPreMultiplication(q);
82 Объявляет — Eigen::Matrix<T, 8, 8> S;
83 Записывает в S.block(0, 0, 4, 4) значение Q_p
84 Вызывает S.block(0, 4, 4, 4).setZero()
85 Записывает в S.block(4, 0, 4, 4) значение Q_q
86 Записывает в S.block(4, 4, 4, 4) значение Q_p
87 Возвращает S
```

<a id="sym-486290"></a>

## MatrixOfDualQuaternionPostMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 91 · function

```
Eigen::Matrix<T,8,8> MatrixOfDualQuaternionPostMultiplication(const Vector<T> & dq)
```

AST · строки 91–104

```
93 Вызывает CARBON_ASSERT(dq.rows() == 8, "Size of dual quaternion must be 8")
94 Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
95 Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
96 Объявляет — const Eigen::Matrix4<T> Q_p = MatrixOfQuaternionPostMultiplication(p);
97 Объявляет — const Eigen::Matrix4<T> Q_q = MatrixOfQuaternionPostMultiplication(q);
98 Объявляет — Eigen::Matrix<T, 8, 8> S;
99 Записывает в S.block(0, 0, 4, 4) значение Q_p
100 Вызывает S.block(0, 4, 4, 4).setZero()
101 Записывает в S.block(4, 0, 4, 4) значение Q_q
102 Записывает в S.block(4, 4, 4, 4) значение Q_p
103 Возвращает S
```

<a id="sym-486291"></a>

## DualQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 107 · function

```
Eigen::Matrix3<T> DualQuaternionToRotationMatrix(const Vector<T> & dq)
```

AST · строки 107–120

```
109 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
111 Если (NORMALIZE)
113   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
114   Возвращает QuaternionToRotationMatrix<T, false>(Vector<T>(dqN.block(0, 0, 4, 1)))
116 Иначе
118   Возвращает QuaternionToRotationMatrix<T, false>(Vector<T>(dq.block(0, 0, 4, 1)))
```

<a id="sym-486292"></a>

## DualQuaternionToTranslationVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 123 · function

```
Eigen::Vector3<T> DualQuaternionToTranslationVector(const Vector<T> & dq)
```

AST · строки 123–142

```
125 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
127 Если (NORMALIZE)
129   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
130   Объявляет — const Eigen::Vector4<T> p = dqN.block(0, 0, 4, 1);
131   Объявляет — const Eigen::Vector4<T> q = dqN.block(4, 0, 4, 1);
132   Объявляет — const Eigen::Vector4<T> result = T(2) * QuaternionMultiplication<T, false>(q, QuaternionInverse<T, false>(p));
133   Возвращает Eigen::Vector3<T>(result[0], result[1], result[2])
135 Иначе
137   Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
138   Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
139   Объявляет — const Eigen::Vector4<T> result = T(2) * QuaternionMultiplication<T, false>(q, QuaternionInverse<T, false>(p));
140   Возвращает Eigen::Vector3<T>(result[0], result[1], result[2])
```

<a id="sym-486293"></a>

## RotationMatrixTranslationVectorToDualQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 145 · function

```
Vector<T> RotationMatrixTranslationVectorToDualQuaternion(const Eigen::Matrix3<T> & R,const Eigen::Vector3<T> & t)
```

AST · строки 145–154

```
147 Объявляет — const Eigen::Vector4<T> tExt(t[0], t[1], t[2], T(0));
148 Объявляет — Vector<T> result(8, 1);
149 Объявляет — const Eigen::Vector4<T> p = Eigen::Quaternion<T>(R).coeffs();
150 Объявляет — const Eigen::Vector4<T> q = T(0.5) * QuaternionMultiplication<T, false>(tExt, p);
151 Записывает в result.block(0, 0, 4, 1) значение p
152 Записывает в result.block(4, 0, 4, 1) значение q
153 Возвращает result
```

<a id="sym-486294"></a>

## TranslationVectorToDualQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 157 · function

```
Vector<T> TranslationVectorToDualQuaternion(const Eigen::Vector3<T> & t)
```

AST · строки 157–161

```
159 Объявляет — Eigen::Matrix3<T> R = Eigen::Matrix3<T>::Identity();
160 Возвращает RotationMatrixTranslationVectorToDualQuaternion<T>(R, t)
```

<a id="sym-486295"></a>

## DualQuaternionNorm

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 164 · function

```
Eigen::Vector2<T> DualQuaternionNorm(const Vector<T> & dq)
```

AST · строки 164–181

```
166 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
168 Объявляет — const T px = dq(0);
169 Объявляет — const T py = dq(1);
170 Объявляет — const T pz = dq(2);
171 Объявляет — const T pw = dq(3);
172 Объявляет — const T qx = dq(4);
173 Объявляет — const T qy = dq(5);
174 Объявляет — const T qz = dq(6);
175 Объявляет — const T qw = dq(7);
177 Объявляет — const T pNorm = std::sqrt(px * px + py * py + pz * pz + pw * pw);
178 Объявляет — const T dual = (px * qx + py * qy + pz * qz + pw * qw) / pNorm;
180 Возвращает Eigen::Vector2<T>(pNorm, dual)
```

<a id="sym-486296"></a>

## DualQuaternionNormalize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 185 · function

```
Vector<T> DualQuaternionNormalize(const Vector<T> & dq)
```

AST · строки 185–214

```
187 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
189 Объявляет — const T px = dq(0);
190 Объявляет — const T py = dq(1);
191 Объявляет — const T pz = dq(2);
192 Объявляет — const T pw = dq(3);
193 Объявляет — const T qx = dq(4);
194 Объявляет — const T qy = dq(5);
195 Объявляет — const T qz = dq(6);
196 Объявляет — const T qw = dq(7);
198 Объявляет — const T oneOverNormP = T(1) / std::sqrt(px * px + py * py + pz * pz + pw * pw);
199 Объявляет — const T pDotQOverNormP3 = (px * qx + py * qy + pz * qz + pw * qw) * oneOverNormP * oneOverNormP * oneOverNormP;
201 Объявляет — Vector<T> normalized(8, 1);
203 Записывает в normalized.coeffRef(0) значение px * oneOverNormP
204 Записывает в normalized.coeffRef(1) значение py * oneOverNormP
205 Записывает в normalized.coeffRef(2) значение pz * oneOverNormP
206 Записывает в normalized.coeffRef(3) значение pw * oneOverNormP
208 Записывает в normalized.coeffRef(4) значение qx * oneOverNormP - px * pDotQOverNormP3
209 Записывает в normalized.coeffRef(5) значение qy * oneOverNormP - py * pDotQOverNormP3
210 Записывает в normalized.coeffRef(6) значение qz * oneOverNormP - pz * pDotQOverNormP3
211 Записывает в normalized.coeffRef(7) значение qw * oneOverNormP - pw * pDotQOverNormP3
213 Возвращает normalized
```

<a id="sym-486297"></a>

## DualQuaternionQuatConjugate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 217 · function

```
Vector<T> DualQuaternionQuatConjugate(const Vector<T> & dq)
```

AST · строки 217–230

```
219 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
221 Объявляет — Vector<T> result(8);
222 Операция — result << -dq[0], -dq[1], -dq[2], dq[3], -dq[4], -dq[5], -dq[6], dq[7]
224 Если (NORMALIZE)
226   Записывает в result значение DualQuaternionNormalize(result)
229 Возвращает result
```

<a id="sym-486298"></a>

## DualQuaternionDualQuatConjugate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 233 · function

```
Vector<T> DualQuaternionDualQuatConjugate(const Vector<T> & dq)
```

AST · строки 233–246

```
235 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
237 Объявляет — Vector<T> result(8);
238 Операция — result << -dq[0], -dq[1], -dq[2], dq[3], dq[4], dq[5], dq[6], -dq[7]
240 Если (NORMALIZE)
242   Возвращает DualQuaternionNormalize(Vector<T>(result))
245 Возвращает result
```

<a id="sym-486299"></a>

## DualQuaternionMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 249 · function

```
Vector<T> DualQuaternionMultiplication(const Vector<T> & dq1,const Vector<T> & dq2)
```

AST · строки 249–278

```
251 Вызывает CARBON_PRECONDITION(dq1.rows() == 8, "dual quaternion must be a vector of size 8")
252 Вызывает CARBON_PRECONDITION(dq2.rows() == 8, "dual quaternion must be a vector of size 8")
254 Объявляет — Eigen::Vector4<T> p1, p2, q1, q2;
256 Если (NORMALIZE)
258   Объявляет — const Vector<T> dq1N = DualQuaternionNormalize(dq1);
259   Объявляет — const Vector<T> dq2N = DualQuaternionNormalize(dq2);
261   Записывает в p1 значение dq1N.block(0, 0, 4, 1)
262   Записывает в p2 значение dq2N.block(0, 0, 4, 1)
263   Записывает в q1 значение dq1N.block(4, 0, 4, 1)
264   Записывает в q2 значение dq2N.block(4, 0, 4, 1)
266 Иначе
268   Записывает в p1 значение dq1.block(0, 0, 4, 1)
269   Записывает в p2 значение dq2.block(0, 0, 4, 1)
270   Записывает в q1 значение dq1.block(4, 0, 4, 1)
271   Записывает в q2 значение dq2.block(4, 0, 4, 1)
274 Объявляет — Vector<T> result(8, 1);
275 Записывает в result.block(0, 0, 4, 1) значение QuaternionMultiplication<T, false>(p1, p2)
276 Записывает в result.block(4, 0, 4, 1) значение QuaternionMultiplication<T, false>(p1, q2) + QuaternionMultiplication<T, false>(q1, p2)
277 Возвращает result
```

<a id="sym-486300"></a>

## DualQuaternionVectorTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 281 · function

```
Eigen::Vector3<T> DualQuaternionVectorTransform(const Eigen::Vector3<T> & p,const Vector<T> & dq)
```

AST · строки 281–302

```
283 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
285 Объявляет — const Vector<T> pExt = Eigen::Matrix<T, 8, 1>{ T(0), T(0), T(0), T(1), p[0], p[1], p[2], T(0) };
286 Объявляет — Vector<T> result(8, 1);
288 Если (NORMALIZE)
290   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
291   Объявляет — const Vector<T> dqNConj = DualQuaternionDualQuatConjugate<T, false>(dqN);
292   Записывает в result значение DualQuaternionMultiplication<T, false>(dqN, DualQuaternionMultiplication<T, false>(pExt, dqNConj))
294 Иначе
296   Объявляет — const Vector<T> dqConj = DualQuaternionDualQuatConjugate<T, false>(dq);
297   Записывает в result значение DualQuaternionMultiplication<T, false>(dq, DualQuaternionMultiplication<T, false>(pExt, dqConj))
300 Вызывает ASSERT_VALID_DQ_RESULT(dq, result)
301 Возвращает Eigen::Vector3<T>(result[4], result[5], result[6])
```

<a id="sym-486301"></a>

## DualQuaternionShapeTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 305 · function

```
Eigen::Matrix<T,3,-1> DualQuaternionShapeTransform(const Eigen::Matrix<T,3,-1> & shape,const Vector<T> & dq)
```

AST · строки 305–316

```
307 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
309 Объявляет — const int nVertices = static_cast<int>(shape.cols());
310 Объявляет — Eigen::Matrix<T, 3, -1> result(3, nVertices);
311 Цикл — for (int i = 0; i < nVertices; ++i)
313   Записывает в result.col(i) значение DualQuaternionVectorTransform<T, false>(shape.col(i), dq)
315 Возвращает result
```

<a id="sym-486302"></a>

## DualQuaternionToAffineMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 319 · function

```
Eigen::Matrix<T,4,4> DualQuaternionToAffineMatrix(const Vector<T> & dq)
```

AST · строки 319–329

```
321 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
323 Объявляет — Eigen::Matrix<T, 4, 4> m;
324 Вызывает m.setZero()
325 Записывает в m.block(0, 0, 3, 3) значение DualQuaternionToRotationMatrix<T, false>(dq)
326 Записывает в m.block(0, 3, 3, 1) значение DualQuaternionToTranslationVector<T, false>(dq)
327 Записывает в m(3, 3) значение T(1)
328 Возвращает m
```

<a id="sym-486303"></a>

## AffineMatrixToDualQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 332 · function

```
Vector<T> AffineMatrixToDualQuaternion(const Eigen::Matrix<T,4,4> & m)
```

AST · строки 332–337

```
334 Объявляет — const Eigen::Matrix<T, 3, 3> R = m.block(0, 0, 3, 3);
335 Объявляет — const Eigen::Vector3<T> t = m.block(0, 3, 3, 1);
336 Возвращает RotationMatrixTranslationVectorToDualQuaternion<T>(R, t)
```

<a id="sym-486304"></a>

## DualQuaternionVariable::DualQuaternionVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 24 · function

```
DualQuaternionVariable::DualQuaternionVariable()
```

AST · строки 24–26

```
25 Инициализирует — : VectorVariable<T>(/*size=*/8)
26 Пустое тело функции.
```

<a id="sym-486305"></a>

## DualQuaternionVariable::DualQuaternionVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 28 · function

```
DualQuaternionVariable::DualQuaternionVariable(const Vector<T> & value)
```

AST · строки 28–33

```
29 Инициализирует — : VectorVariable<T>(/*size=*/8)
31 Вызывает CARBON_ASSERT(value.rows() == 8, "Dual quaternion must have 8 elements")
32 Вызывает this->Set(value)
```

<a id="sym-486306"></a>

## DualQuaternionVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 35 · function

```
bool DualQuaternionVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-486307"></a>

## DualQuaternionVariable::SetIdentity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 40 · function

```
void DualQuaternionVariable::SetIdentity()
```

AST · строки 40–45

```
42 Объявляет — Vector<T> value(8);
43 Операция — value << T(0), T(0), T(0), T(1), T(0), T(0), T(0), T(0)
44 Вызывает Set(value)
```

<a id="sym-486308"></a>

## DualQuaternionVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 48 · function

```
SparseMatrixConstPtr<T> DualQuaternionVariable::CalculateLocalJacobianMatrix()
```

AST · строки 48–61

```
50 Если (this->ConstantIndices().size() > 0)
52   Вызывает CARBON_CRITICAL("DualQuaternionVariable does not support partial contant indices")
55 Объявляет — const int Rows = this->OutputDimension();
56 Объявляет — const int Cols = this->UpdateDimension();
57 Вызывает CARBON_ASSERT(Rows == 8, "invalid jacobian row size")
58 Вызывает CARBON_ASSERT(Cols == 8, "invalid jacobian column size")
60 Возвращает std::make_shared<SparseMatrix<T>>(DualQuaternionNormalizationJacobian<T>(this->Value()))
```

<a id="sym-486309"></a>

## DualQuaternionVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 63 · function

```
void DualQuaternionVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 63–66

```
65 Записывает в value значение DualQuaternionNormalize(value)
```

<a id="sym-486310"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–27

```
14 Объявляет — const T c = cos(angleInRadians);
15 Объявляет — const T s = sin(angleInRadians);
16 Объявляет — Eigen::Matrix<T, 3, 3> R;
17 Записывает в R.coeffRef(0, 0) значение 1
18 Записывает в R.coeffRef(1, 0) значение 0
19 Записывает в R.coeffRef(2, 0) значение 0
20 Записывает в R.coeffRef(0, 1) значение 0
21 Записывает в R.coeffRef(1, 1) значение c
22 Записывает в R.coeffRef(2, 1) значение s
23 Записывает в R.coeffRef(0, 2) значение 0
24 Записывает в R.coeffRef(1, 2) значение -s
25 Записывает в R.coeffRef(2, 2) значение c
26 Возвращает R
```

<a id="sym-486311"></a>

## EulerY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 30 · function

```
Eigen::Matrix<T,3,3> EulerY(const T angleInRadians)
```

AST · строки 30–45

```
32 Объявляет — const T c = cos(angleInRadians);
33 Объявляет — const T s = sin(angleInRadians);
34 Объявляет — Eigen::Matrix<T, 3, 3> R;
35 Записывает в R.coeffRef(0, 0) значение c
36 Записывает в R.coeffRef(1, 0) значение 0
37 Записывает в R.coeffRef(2, 0) значение -s
38 Записывает в R.coeffRef(0, 1) значение 0
39 Записывает в R.coeffRef(1, 1) значение 1
40 Записывает в R.coeffRef(2, 1) значение 0
41 Записывает в R.coeffRef(0, 2) значение s
42 Записывает в R.coeffRef(1, 2) значение 0
43 Записывает в R.coeffRef(2, 2) значение c
44 Возвращает R
```

<a id="sym-486312"></a>

## EulerZ

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 48 · function

```
Eigen::Matrix<T,3,3> EulerZ(const T angleInRadians)
```

AST · строки 48–63

```
50 Объявляет — const T c = cos(angleInRadians);
51 Объявляет — const T s = sin(angleInRadians);
52 Объявляет — Eigen::Matrix<T, 3, 3> R;
53 Записывает в R.coeffRef(0, 0) значение c
54 Записывает в R.coeffRef(1, 0) значение s
55 Записывает в R.coeffRef(2, 0) значение 0
56 Записывает в R.coeffRef(0, 1) значение -s
57 Записывает в R.coeffRef(1, 1) значение c
58 Записывает в R.coeffRef(2, 1) значение 0
59 Записывает в R.coeffRef(0, 2) значение 0
60 Записывает в R.coeffRef(1, 2) значение 0
61 Записывает в R.coeffRef(2, 2) значение 1
62 Возвращает R
```

<a id="sym-486313"></a>

## RotationMatrixToEulerXYZ

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 67 · function

```
Eigen::Vector3<T> RotationMatrixToEulerXYZ(const Eigen::Matrix<T,3,3> & R)
```

AST · строки 67–89

```
69 Объявляет — Eigen::Vector3<T> angles = R.eulerAngles(2, 1, 0);
71 Объявляет — auto wrapToPi = [](T angle) { return std::remainder(angle, T(2 * CARBON_PI)); };
74 Если (angles[1] != T(0))
76   Объявляет — const T sign = angles[1] > T(0) ? T(1) : T(-1);
77   Объявляет — Eigen::Vector3<T> alt;
78   Записывает в alt[0] значение wrapToPi(angles[0] - T(CARBON_PI))
79   Записывает в alt[1] значение sign * T(CARBON_PI) - angles[1]
80   Записывает в alt[2] значение wrapToPi(angles[2] - T(CARBON_PI))
81   Если (alt.cwiseAbs().sum() < angles.cwiseAbs().sum())
83     Записывает в angles значение alt
88 Возвращает Eigen::Vector3<T>(angles[2], angles[1], angles[0])
```

<a id="sym-486314"></a>

## RotationMatrixToEulerXYZ::__anoncb0400040102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 71 · function

```
RotationMatrixToEulerXYZ::__anoncb0400040102(T angle)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает std::remainder(angle, T(2 * CARBON_PI))
```

<a id="sym-486315"></a>

## EulerXYZ

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 96 · function

```
Eigen::Matrix<T,3,3> EulerXYZ(const T rx,const T ry,const T rz)
```

AST · строки 96–120

```
98 Объявляет — Eigen::Matrix<T, 3, 3> m;
100 Объявляет — const T srx = sin(rx);
101 Объявляет — const T crx = cos(rx);
102 Объявляет — const T sry = sin(ry);
103 Объявляет — const T cry = cos(ry);
104 Объявляет — const T srz = sin(rz);
105 Объявляет — const T crz = cos(rz);
107 Записывает в m(0, 0) значение cry * crz
108 Записывает в m(1, 0) значение cry * srz
109 Записывает в m(2, 0) значение -sry
111 Записывает в m(0, 1) значение (srx * sry * crz - crx * srz)
112 Записывает в m(1, 1) значение (crx * crz + srx * sry * srz)
113 Записывает в m(2, 1) значение srx * cry
115 Записывает в m(0, 2) значение (srx * srz + crx * sry * crz)
116 Записывает в m(1, 2) значение (crx * sry * srz - srx * crz)
117 Записывает в m(2, 2) значение crx * cry
119 Возвращает m
```

<a id="sym-486316"></a>

## EulerXYZ

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 123 · function

```
Eigen::Matrix<T,3,3> EulerXYZ(const Eigen::Vector3<T> & angles)
```

AST · строки 123–126

```
125 Возвращает EulerXYZ<T>(angles[0], angles[1], angles[2])
```

<a id="sym-486317"></a>

## EulerXYZJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 131 · function

```
SparseMatrix<T> EulerXYZJacobian(const T rx,const T ry,const T rz)
```

AST · строки 131–181

```
133 Объявляет — SparseMatrix<T> J;
134 Вызывает J.resize(9, 3)
136 Объявляет — const int irx = 0;
137 Объявляет — const int iry = 1;
138 Объявляет — const int irz = 2;
140 Объявляет — const T srx = sin(rx);
141 Объявляет — const T crx = cos(rx);
142 Объявляет — const T sry = sin(ry);
143 Объявляет — const T cry = cos(ry);
144 Объявляет — const T srz = sin(rz);
145 Объявляет — const T crz = cos(rz);
148 Записывает в J.insert(0, iry) значение (-sry * crz)
149 Записывает в J.insert(0, irz) значение (-cry * srz)
151 Записывает в J.insert(1, iry) значение (-sry * srz)
152 Записывает в J.insert(1, irz) значение (cry * crz)
154 Записывает в J.insert(2, iry) значение (-cry)
156 Записывает в J.insert(3, irx) значение (crx * sry * crz + srx * srz)
157 Записывает в J.insert(3, iry) значение (srx * cry * crz)
158 Записывает в J.insert(3, irz) значение (-srx * sry * srz - crx * crz)
160 Записывает в J.insert(4, irx) значение (-srx * crz + crx * sry * srz)
161 Записывает в J.insert(4, iry) значение (srx * cry * srz)
162 Записывает в J.insert(4, irz) значение (-crx * srz + srx * sry * crz)
164 Записывает в J.insert(5, irx) значение (crx * cry)
165 Записывает в J.insert(5, iry) значение (-srx * sry)
167 Записывает в J.insert(6, irx) значение (crx * srz - srx * sry * crz)
168 Записывает в J.insert(6, iry) значение (crx * cry * crz)
169 Записывает в J.insert(6, irz) значение (srx * crz - crx * sry * srz)
171 Записывает в J.insert(7, irx) значение (-srx * sry * srz - crx * crz)
172 Записывает в J.insert(7, iry) значение (crx * cry * srz)
173 Записывает в J.insert(7, irz) значение (crx * sry * crz + srx * srz)
175 Записывает в J.insert(8, irx) значение (-srx * cry)
176 Записывает в J.insert(8, iry) значение (-crx * sry)
178 Вызывает J.makeCompressed()
180 Возвращает J
```

<a id="sym-486318"></a>

## EulerXYZJacobianDense

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 185 · function

```
Eigen::Matrix<T,9,3,Eigen::RowMajor> EulerXYZJacobianDense(const T rx,const T ry,const T rz)
```

AST · строки 185–232

```
187 Объявляет — Eigen::Matrix<T, 9, 3, Eigen::RowMajor> J = Eigen::Matrix<T, 9, 3, Eigen::RowMajor>::Zero();
189 Объявляет — const int irx = 0;
190 Объявляет — const int iry = 1;
191 Объявляет — const int irz = 2;
193 Объявляет — const T srx = sin(rx);
194 Объявляет — const T crx = cos(rx);
195 Объявляет — const T sry = sin(ry);
196 Объявляет — const T cry = cos(ry);
197 Объявляет — const T srz = sin(rz);
198 Объявляет — const T crz = cos(rz);
201 Записывает в J(0, iry) значение (-sry * crz)
202 Записывает в J(0, irz) значение (-cry * srz)
204 Записывает в J(1, iry) значение (-sry * srz)
205 Записывает в J(1, irz) значение (cry * crz)
207 Записывает в J(2, iry) значение (-cry)
209 Записывает в J(3, irx) значение (crx * sry * crz + srx * srz)
210 Записывает в J(3, iry) значение (srx * cry * crz)
211 Записывает в J(3, irz) значение (-srx * sry * srz - crx * crz)
213 Записывает в J(4, irx) значение (-srx * crz + crx * sry * srz)
214 Записывает в J(4, iry) значение (srx * cry * srz)
215 Записывает в J(4, irz) значение (-crx * srz + srx * sry * crz)
217 Записывает в J(5, irx) значение (crx * cry)
218 Записывает в J(5, iry) значение (-srx * sry)
220 Записывает в J(6, irx) значение (crx * srz - srx * sry * crz)
221 Записывает в J(6, iry) значение (crx * cry * crz)
222 Записывает в J(6, irz) значение (srx * crz - crx * sry * srz)
224 Записывает в J(7, irx) значение (-srx * sry * srz - crx * crz)
225 Записывает в J(7, iry) значение (crx * cry * srz)
226 Записывает в J(7, irz) значение (crx * sry * crz + srx * srz)
228 Записывает в J(8, irx) значение (-srx * cry)
229 Записывает в J(8, iry) значение (-crx * sry)
231 Возвращает J
```

<a id="sym-486319"></a>

## EulerXYZAndScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 241 · function

```
Eigen::Matrix<T,3,3> EulerXYZAndScale(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 241–265

```
243 Объявляет — Eigen::Matrix<T, 3, 3> m;
245 Объявляет — const T srx = sin(rx);
246 Объявляет — const T crx = cos(rx);
247 Объявляет — const T sry = sin(ry);
248 Объявляет — const T cry = cos(ry);
249 Объявляет — const T srz = sin(rz);
250 Объявляет — const T crz = cos(rz);
252 Записывает в m(0, 0) значение (cry * crz) * sx
253 Записывает в m(1, 0) значение (cry * srz) * sx
254 Записывает в m(2, 0) значение (-sry) * sx
256 Записывает в m(0, 1) значение (srx * sry * crz - crx * srz) * sy
257 Записывает в m(1, 1) значение (crx * crz + srx * sry * srz) * sy
258 Записывает в m(2, 1) значение (srx * cry) * sy
260 Записывает в m(0, 2) значение (srx * srz + crx * sry * crz) * sz
261 Записывает в m(1, 2) значение (crx * sry * srz - srx * crz) * sz
262 Записывает в m(2, 2) значение (crx * cry) * sz
264 Возвращает m
```

<a id="sym-486320"></a>

## EulerXYZAndScaleJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 269 · function

```
SparseMatrix<T> EulerXYZAndScaleJacobian(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 269–331

```
271 Объявляет — SparseMatrix<T> J;
272 Вызывает J.resize(9, 6)
274 Объявляет — const int irx = 0;
275 Объявляет — const int iry = 1;
276 Объявляет — const int irz = 2;
277 Объявляет — const int isx = 3;
278 Объявляет — const int isy = 4;
279 Объявляет — const int isz = 5;
281 Объявляет — const T srx = sin(rx);
282 Объявляет — const T crx = cos(rx);
283 Объявляет — const T sry = sin(ry);
284 Объявляет — const T cry = cos(ry);
285 Объявляет — const T srz = sin(rz);
286 Объявляет — const T crz = cos(rz);
289 Записывает в J.insert(0, iry) значение (-sry * crz) * sx
290 Записывает в J.insert(0, irz) значение (-cry * srz) * sx
291 Записывает в J.insert(0, isx) значение (cry * crz)
293 Записывает в J.insert(1, iry) значение (-sry * srz) * sx
294 Записывает в J.insert(1, irz) значение (cry * crz) * sx
295 Записывает в J.insert(1, isx) значение (cry * srz)
297 Записывает в J.insert(2, iry) значение (-cry) * sx
298 Записывает в J.insert(2, isx) значение (-sry)
300 Записывает в J.insert(3, irx) значение (crx * sry * crz + srx * srz) * sy
301 Записывает в J.insert(3, iry) значение (srx * cry * crz) * sy
302 Записывает в J.insert(3, irz) значение (-srx * sry * srz - crx * crz) * sy
303 Записывает в J.insert(3, isy) значение (srx * sry * crz - crx * srz)
305 Записывает в J.insert(4, irx) значение (-srx * crz + crx * sry * srz) * sy
306 Записывает в J.insert(4, iry) значение (srx * cry * srz) * sy
307 Записывает в J.insert(4, irz) значение (-crx * srz + srx * sry * crz) * sy
308 Записывает в J.insert(4, isy) значение (crx * crz + srx * sry * srz)
310 Записывает в J.insert(5, irx) значение (crx * cry) * sy
311 Записывает в J.insert(5, iry) значение (-srx * sry) * sy
312 Записывает в J.insert(5, isy) значение (srx * cry)
314 Записывает в J.insert(6, irx) значение (crx * srz - srx * sry * crz) * sz
315 Записывает в J.insert(6, iry) значение (crx * cry * crz) * sz
316 Записывает в J.insert(6, irz) значение (srx * crz - crx * sry * srz) * sz
317 Записывает в J.insert(6, isz) значение (srx * srz + crx * sry * crz)
319 Записывает в J.insert(7, irx) значение (-srx * sry * srz - crx * crz) * sz
320 Записывает в J.insert(7, iry) значение (crx * cry * srz) * sz
321 Записывает в J.insert(7, irz) значение (crx * sry * crz + srx * srz) * sz
322 Записывает в J.insert(7, isz) значение (crx * sry * srz - srx * crz)
324 Записывает в J.insert(8, irx) значение (-srx * cry) * sz
325 Записывает в J.insert(8, iry) значение (-crx * sry) * sz
326 Записывает в J.insert(8, isz) значение (crx * cry)
328 Вызывает J.makeCompressed()
330 Возвращает J
```

<a id="sym-486321"></a>

## EulerXYZAndScaleJacobianDense

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 335 · function

```
Eigen::Matrix<T,9,6,Eigen::RowMajor> EulerXYZAndScaleJacobianDense(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 335–394

```
337 Объявляет — Eigen::Matrix<T, 9, 6, Eigen::RowMajor> J = Eigen::Matrix<T, 9, 6, Eigen::RowMajor>::Zero();
339 Объявляет — const int irx = 0;
340 Объявляет — const int iry = 1;
341 Объявляет — const int irz = 2;
342 Объявляет — const int isx = 3;
343 Объявляет — const int isy = 4;
344 Объявляет — const int isz = 5;
346 Объявляет — const T srx = sin(rx);
347 Объявляет — const T crx = cos(rx);
348 Объявляет — const T sry = sin(ry);
349 Объявляет — const T cry = cos(ry);
350 Объявляет — const T srz = sin(rz);
351 Объявляет — const T crz = cos(rz);
354 Записывает в J(0, iry) значение (-sry * crz) * sx
355 Записывает в J(0, irz) значение (-cry * srz) * sx
356 Записывает в J(0, isx) значение (cry * crz)
358 Записывает в J(1, iry) значение (-sry * srz) * sx
359 Записывает в J(1, irz) значение (cry * crz) * sx
360 Записывает в J(1, isx) значение (cry * srz)
362 Записывает в J(2, iry) значение (-cry) * sx
363 Записывает в J(2, isx) значение (-sry)
365 Записывает в J(3, irx) значение (crx * sry * crz + srx * srz) * sy
366 Записывает в J(3, iry) значение (srx * cry * crz) * sy
367 Записывает в J(3, irz) значение (-srx * sry * srz - crx * crz) * sy
368 Записывает в J(3, isy) значение (srx * sry * crz - crx * srz)
370 Записывает в J(4, irx) значение (-srx * crz + crx * sry * srz) * sy
371 Записывает в J(4, iry) значение (srx * cry * srz) * sy
372 Записывает в J(4, irz) значение (-crx * srz + srx * sry * crz) * sy
373 Записывает в J(4, isy) значение (crx * crz + srx * sry * srz)
375 Записывает в J(5, irx) значение (crx * cry) * sy
376 Записывает в J(5, iry) значение (-srx * sry) * sy
377 Записывает в J(5, isy) значение (srx * cry)
379 Записывает в J(6, irx) значение (crx * srz - srx * sry * crz) * sz
380 Записывает в J(6, iry) значение (crx * cry * crz) * sz
381 Записывает в J(6, irz) значение (srx * crz - crx * sry * srz) * sz
382 Записывает в J(6, isz) значение (srx * srz + crx * sry * crz)
384 Записывает в J(7, irx) значение (-srx * sry * srz - crx * crz) * sz
385 Записывает в J(7, iry) значение (crx * cry * srz) * sz
386 Записывает в J(7, irz) значение (crx * sry * crz + srx * srz) * sz
387 Записывает в J(7, isz) значение (crx * sry * srz - srx * crz)
389 Записывает в J(8, irx) значение (-srx * cry) * sz
390 Записывает в J(8, iry) значение (-crx * sry) * sz
391 Записывает в J(8, isz) значение (crx * cry)
393 Возвращает J
```

<a id="sym-486322"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::geoutils)
```

[Разбор связанной реализации](symbols-0488.md#sym-487103)

<a id="sym-486323"></a>

## TriangleAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 30 · prototype

```
void TriangleAdjacency(const Eigen::Matrix<int,3,-1> & triangles,Eigen::Matrix<int,3,-1> & adjacency,Eigen::Matrix<int,3,-1> & outerTriangleEdges)
```

[Разбор связанной реализации](symbols-0488.md#sym-487104)

Комментарий исходника

```
Find the neighboring triangles of each mesh triangle.

@param triangles is the input topology
@param adjacency (result) contains the neighbors ordered ordered according to the i-th traingle edges.
Edge 0: {triangles(0, i), triangles(1, i)};
edge 1: {triangles(1, i), triangles(2, i)};
edge 2: {triangles(2, i), triangles(0, i)};
@param outerTriangleEdges (result) contains for each i-th triangle the id of the edge of the j-th triangle
that is shared by (i, j).
```

<a id="sym-486324"></a>

## QuadAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 47 · prototype

```
void QuadAdjacency(const Eigen::Matrix<int,4,-1> & quads,Eigen::Matrix<int,4,-1> & adjacency,Eigen::Matrix<int,4,-1> & outerQuadEdges)
```

[Разбор связанной реализации](symbols-0488.md#sym-487105)

Комментарий исходника

```
Find the neighboring quads of each mesh triangle.

@param quads is the input topology
@param adjacency (result) contains the neighbors ordered ordered according to the i-th traingle edges.
Edge 0: {quads(0, i), quads(1, i)};
edge 1: {quads(1, i), quads(2, i)};
edge 2: {quads(2, i), quads(3, i)};
edge 3: {quads(3, i), quads(0, i)};
@param outerTriangleEdges (result) contains for each i-th quad the id of the edge of the j-th quad
that is shared by (i, j).
```

<a id="sym-486325"></a>

## VertexAdjacency

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 55 · prototype

```
std::vector<std::vector<int>> VertexAdjacency(const Eigen::Matrix<int,4,-1> & Tets)
```

[Разбор связанной реализации](symbols-0488.md#sym-487106)

Комментарий исходника

```
Calculate vertex adjacency for a given tet mesh
```

<a id="sym-486326"></a>

## CreatePyramid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 61 · function

```
TITAN_NAMESPACE::Mesh<T> CreatePyramid(const Eigen::Matrix<T,3,1> & origin,const Eigen::Matrix<T,3,1> & node,T baseDistance)
```

AST · строки 61–98

```
63 Объявляет — const Eigen::Matrix<T, 3, 1> direction = node - origin;
64 Объявляет — const Eigen::Matrix<T, 3, 1> normal = direction.normalized();
66 Объявляет — const Eigen::Matrix<T, 3, 1> basisVector1 = Eigen::Matrix<T, 3, 1>(-normal[1], normal[0], T(0)).normalized();
68 Объявляет — const Eigen::Matrix<T, 3, 1> basisVector2 = Eigen::Matrix<T, 3, 1>(normal[1] * basisVector1[2] - normal[2] * basisVector1[1], normal[2] * basisVector1[0] - normal[0] * basisVector1[2], normal[0] * basisVector1[1] - normal[1] * basisVector1[0]).normalized();
74 Объявляет — const Eigen::Matrix<T, 3, 1> p1 = origin + baseDistance * basisVector1;
75 Объявляет — const Eigen::Matrix<T, 3, 1> p2 = origin - baseDistance * basisVector1;
76 Объявляет — const Eigen::Matrix<T, 3, 1> p3 = origin + baseDistance * basisVector2;
77 Объявляет — const Eigen::Matrix<T, 3, 1> p4 = origin - baseDistance * basisVector2;
79 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 5);
80 Записывает в vertices.col(0) значение node
81 Записывает в vertices.col(1) значение p1
82 Записывает в vertices.col(2) значение p2
83 Записывает в vertices.col(3) значение p3
84 Записывает в vertices.col(4) значение p4
86 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, 6);
87 Записывает в tris.col(0) значение Eigen::Vector3i(2, 4, 0)
88 Записывает в tris.col(1) значение Eigen::Vector3i(3, 2, 0)
89 Записывает в tris.col(2) значение Eigen::Vector3i(1, 3, 0)
90 Записывает в tris.col(3) значение Eigen::Vector3i(4, 1, 0)
91 Записывает в tris.col(4) значение Eigen::Vector3i(4, 3, 1)
92 Записывает в tris.col(5) значение Eigen::Vector3i(3, 4, 2)
94 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
95 Вызывает mesh.SetTriangles(tris)
96 Вызывает mesh.SetVertices(vertices)
97 Возвращает mesh
```

<a id="sym-486327"></a>

## CreateCylinder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 104 · function

```
TITAN_NAMESPACE::Mesh<T> CreateCylinder(const T radius,const T height,const int numSamplesCircle,const int numSamplesHeight)
```

AST · строки 104–186

```
111 Объявляет — Mesh<T> mesh;
112 Объявляет — const T dTheta = 2 * CARBON_PI / ( (T) numSamplesCircle );
113 Объявляет — const T dheight = height / ( (T) numSamplesHeight - 1);
114 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numSamplesCircle * numSamplesHeight);
117 Объявляет — Eigen::Matrix<T, 3, -1> circleVertices(3, numSamplesCircle);
118 Объявляет — T theta = CARBON_PI * T(0.5);
119 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
120   Записывает в circleVertices(0, i) значение radius * cos(theta)
121   Записывает в circleVertices(1, i) значение radius * sin(theta)
122   Записывает в circleVertices(2, i) значение T(0)
123   Обновляет theta операцией += с dTheta
127 Объявляет — const int NumCylinderVertices = numSamplesCircle * numSamplesHeight + 2;
128 Объявляет — Eigen::Matrix<T, 3, -1> cylinderVertices(3, NumCylinderVertices);
129 Объявляет — T h = T(0);
130 Цикл — for (int i = 0; i < numSamplesHeight; ++i)
132   Записывает в cylinderVertices.block(0, i * circleVertices.cols(), 3, circleVertices.cols()) значение circleVertices
134   Обновляет cylinderVertices.block(0, i * circleVertices.cols(), 3, circleVertices.cols()).row(2).array() операцией += с h
136   Обновляет h операцией += с dheight
140 Вызывает cylinderVertices.block(0, cylinderVertices.cols() - 2, 3, 2).setZero()
141 Записывает в cylinderVertices(2, cylinderVertices.cols() - 1) значение height
144 Объявляет — Eigen::Matrix<int, 3, -1> LStencil(3, numSamplesCircle * 2);
145 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
147   Операция — LStencil.col(2 * i) << numSamplesCircle + i, i, (i + 1) % numSamplesCircle
151   Операция — LStencil.col(2 * i + 1) << numSamplesCircle + i, (i + 1) % numSamplesCircle, numSamplesCircle + (i + 1) % numSamplesCircle
157 Объявляет — const int NumCylinderTriangles = int(LStencil.cols()) * (numSamplesHeight - 1) + numSamplesCircle * 2;
158 Объявляет — Eigen::Matrix<int, 3, -1> cylinderTriangles(3, NumCylinderTriangles);
161 Цикл — for (int i = 0; i < numSamplesHeight - 1; ++i)
163   Записывает в cylinderTriangles.block(0, i * LStencil.cols(), 3, LStencil.cols()) значение LStencil.array() + i * numSamplesCircle
168 Объявляет — const int offsetTriangles1 = NumCylinderTriangles - numSamplesCircle * 2;
169 Объявляет — const int offsetTriangles2 = NumCylinderTriangles - numSamplesCircle;
170 Объявляет — const int verticesOffset = NumCylinderVertices - numSamplesCircle - 2;
171 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
173   Операция — cylinderTriangles.col(offsetTriangles1 + i) << (i + 1) % numSamplesCircle, i, NumCylinderVertices - 2
177   Операция — cylinderTriangles.col(offsetTriangles2 + i) << verticesOffset + i, verticesOffset + (i + 1) % numSamplesCircle, NumCylinderVertices - 1
183 Вызывает mesh.SetVertices(cylinderVertices)
184 Вызывает mesh.SetTriangles(cylinderTriangles)
185 Возвращает mesh
```

<a id="sym-486328"></a>

## CreateTorus

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 192 · function

```
TITAN_NAMESPACE::Mesh<T> CreateTorus(const Eigen::Vector<T,2> & radiuses,const Eigen::Vector2i & numSamplesPhiTheta,bool triangulate=false)
```

AST · строки 192–326

```
198 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
200 Объявляет — const T innerRadius = radiuses[0];
201 Объявляет — const T outerRadius = radiuses[1];
202 Объявляет — const T circleRadius = T(0.5) * (outerRadius - innerRadius);
204 Объявляет — const T dPhi = 2 * T(CARBON_PI) / T(numSamplesPhiTheta[0]);
205 Объявляет — const T dTheta = 2 * T(CARBON_PI) / T(numSamplesPhiTheta[1]);
207 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
211 Объявляет — Eigen::Matrix<T, 3, -1> circleVertices(3, numSamplesPhiTheta[0]);
212 Объявляет — T phi = CARBON_PI * T(0.5);
213 Цикл — for(int i = 0; i < numSamplesPhiTheta[0]; ++i)
214   Записывает в circleVertices(0, i) значение circleRadius * cos(phi) + innerRadius + circleRadius
215   Записывает в circleVertices(1, i) значение circleRadius * sin(phi)
216   Записывает в circleVertices(2, i) значение T(0)
217   Обновляет phi операцией += с dPhi
221 Объявляет — Eigen::Matrix<T, 3, 3> rotation = Eigen::Matrix<T, 3, 3>::Zero();
222 Объявляет — T theta = T(0);
223 Цикл — for(int i = 0; i < numSamplesPhiTheta[1]; ++i)
224   Записывает в rotation(0, 0) значение cos(theta)
225   Записывает в rotation(0, 2) значение sin(theta)
226   Записывает в rotation(1, 1) значение T(1)
227   Записывает в rotation(2, 0) значение - sin(theta)
228   Записывает в rotation(2, 2) значение cos(theta)
230   Записывает в vertices.block(0, numSamplesPhiTheta[0] * i, 3, numSamplesPhiTheta[0]) значение rotation * circleVertices
231   Обновляет theta операцией += с dTheta
234 Вызывает mesh.SetVertices(vertices)
236 Если (triangulate)
239   Объявляет — Eigen::Matrix<int, 3, -1> triangles(3, 2 * numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
240   Объявляет — int offset = numSamplesPhiTheta[0] * numSamplesPhiTheta[1];
241   Объявляет — int i = 0;
242   Цикл — for(; i < numSamplesPhiTheta[1] - 1; ++i)
244     Объявляет — int j = 0;
245     Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
247       Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
248       Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
249       Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
251       Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
252       Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
253       Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j + 1
256     Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
257     Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
258     Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
260     Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
261     Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
262     Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0]
265   Объявляет — int j = 0;
266   Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
268     Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
269     Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
270     Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение j
272     Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
273     Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение j
274     Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение j + 1
277   Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
278   Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
279   Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение j
281   Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
282   Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение j
283   Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение 0
285   Вызывает mesh.SetTriangles(triangles)
287 Иначе
289   Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
290   Объявляет — int i = 0;
291   Цикл — for(; i < numSamplesPhiTheta[1] - 1; ++i)
293     Объявляет — int j = 0;
294     Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
296       Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
297       Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
298       Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
299       Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j + 1
302     Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
303     Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
304     Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
305     Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0]
308   Объявляет — int j = 0;
309   Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
311     Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
312     Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
313     Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение j
314     Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение j + 1
317   Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
318   Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
319   Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение j
320   Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение 0
322   Вызывает mesh.SetQuads(quads)
325 Возвращает mesh
```

<a id="sym-486329"></a>

## CreateSphere

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 332 · function

```
TITAN_NAMESPACE::Mesh<T> CreateSphere(int subdivLevels)
```

AST · строки 332–403

```
334 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, 8);
335 Записывает в tris.col(0) значение Eigen::Vector3i(0, 1, 4)
336 Записывает в tris.col(1) значение Eigen::Vector3i(1, 2, 4)
337 Записывает в tris.col(2) значение Eigen::Vector3i(2, 3, 4)
338 Записывает в tris.col(3) значение Eigen::Vector3i(3, 0, 4)
339 Записывает в tris.col(4) значение Eigen::Vector3i(0, 5, 1)
340 Записывает в tris.col(5) значение Eigen::Vector3i(1, 5, 2)
341 Записывает в tris.col(6) значение Eigen::Vector3i(2, 5, 3)
342 Записывает в tris.col(7) значение Eigen::Vector3i(3, 5, 0)
343 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 6);
344 Записывает в vertices.col(0) значение Eigen::Matrix<T, 3, 1>(0, 0, 1)
345 Записывает в vertices.col(1) значение Eigen::Matrix<T, 3, 1>(1, 0, 0)
346 Записывает в vertices.col(2) значение Eigen::Matrix<T, 3, 1>(0, 0, -1)
347 Записывает в vertices.col(3) значение Eigen::Matrix<T, 3, 1>(-1, 0, 0)
348 Записывает в vertices.col(4) значение Eigen::Matrix<T, 3, 1>(0, 1, 0)
349 Записывает в vertices.col(5) значение Eigen::Matrix<T, 3, 1>(0, -1, 0)
351 Цикл — for (int i = 0; i < subdivLevels; i++)
353   Объявляет — std::set<std::pair<int, int>> edges;
354   Объявляет — auto makeEdge = [](int vID0, int vID1) { if (vID0 < vID1) { return std::pair<int, int>(vID0, vID1); } else { return std::pair<int, int>(vID1, vID0); } };
364   Цикл — for (int j = 0; j < int(tris.cols()); j++)
366     Вызывает edges.insert(makeEdge(tris(0, j), tris(1, j)))
367     Вызывает edges.insert(makeEdge(tris(1, j), tris(2, j)))
368     Вызывает edges.insert(makeEdge(tris(2, j), tris(0, j)))
370   Объявляет — std::map<std::pair<int, int>, int> edgesToNewVIDs;
371   Объявляет — int newVerticesSize = int(vertices.cols());
372   Перебор — for (const std::pair<int, int>& edge : edges)
374     Записывает в edgesToNewVIDs[edge] значение newVerticesSize++
376   Объявляет — Eigen::Matrix<T, 3, -1> newVertices(3, newVerticesSize);
377   Записывает в newVertices.leftCols(vertices.cols()) значение vertices
378   Перебор — for (const std::pair<int, int>& edge : edges)
380     Объявляет — int index = edgesToNewVIDs[edge];
381     Записывает в newVertices.col(index) значение (vertices.col(edge.first) + vertices.col(edge.second)).normalized()
383   Вызывает vertices.swap(newVertices)
385   Объявляет — Eigen::Matrix<int, 3, -1> newTris(3, tris.cols() * 4);
386   Цикл — for (int j = 0; j < int(tris.cols()); j++)
388     Объявляет — const std::pair<int, int> e0 = makeEdge(tris(0, j), tris(1, j));
389     Объявляет — const std::pair<int, int> e1 = makeEdge(tris(1, j), tris(2, j));
390     Объявляет — const std::pair<int, int> e2 = makeEdge(tris(2, j), tris(0, j));
391     Записывает в newTris.col(4 * j + 0) значение Eigen::Vector3i(tris(0, j), edgesToNewVIDs[e0], edgesToNewVIDs[e2])
392     Записывает в newTris.col(4 * j + 1) значение Eigen::Vector3i(edgesToNewVIDs[e0], tris(1, j), edgesToNewVIDs[e1])
393     Записывает в newTris.col(4 * j + 2) значение Eigen::Vector3i(edgesToNewVIDs[e2], edgesToNewVIDs[e0], edgesToNewVIDs[e1])
394     Записывает в newTris.col(4 * j + 3) значение Eigen::Vector3i(edgesToNewVIDs[e2], edgesToNewVIDs[e1], tris(2, j))
396   Вызывает tris.swap(newTris)
399 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
400 Вызывает mesh.SetTriangles(tris)
401 Вызывает mesh.SetVertices(vertices)
402 Возвращает mesh
```

<a id="sym-486330"></a>

## CreateSphere::__anon08061bac0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 354 · function

```
CreateSphere::__anon08061bac0102(int vID0, int vID1)
```

Лямбда AST · строки 354–363

```
354 Захват лямбды — []
355 Если (vID0 < vID1)
357   Возвращает std::pair<int, int>(vID0, vID1)
359 Иначе
361   Возвращает std::pair<int, int>(vID1, vID0)
```

<a id="sym-486331"></a>

## CreateGrid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 409 · function

```
TITAN_NAMESPACE::Mesh<T> CreateGrid(const T extentX,const T extentY,const int subdivX,const int subdivY)
```

AST · строки 409–450

```
416 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, subdivX * subdivY);
417 Объявляет — int count = 0;
418 Цикл — for (int y = 0; y < subdivY; y++)
419   Цикл — for (int x = 0; x < subdivX; x++)
420     Записывает в quads.col(count++) значение Eigen::Vector4i( y * (subdivX + 1) + x, y * (subdivX + 1) + x + 1, (y + 1) * (subdivX + 1) + x + 1, (y + 1) * (subdivX + 1) + x)
428 Объявляет — const T centerX = extentX * 0.5f;
429 Объявляет — const T centerY = extentY * 0.5f;
430 Объявляет — const T sizeX = extentX / T(subdivX);
431 Объявляет — const T sizeY = extentY / T(subdivY);
432 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, (subdivX + 1) * (subdivY + 1));
433 Объявляет — Eigen::Matrix<T, 3, -1> normals(3, (subdivX + 1) * (subdivY + 1));
434 Записывает в count значение 0
435 Цикл — for (int y = 0; y < subdivY + 1; y++)
436   Цикл — for (int x = 0; x < subdivX + 1; x++)
437     Записывает в normals.col(count) значение Eigen::Vector3f::UnitZ()
438     Записывает в vertices.col(count++) значение Eigen::Vector3f( T(x) * sizeX - centerX, T(y) * sizeY - centerY, 0.0)
445 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
446 Вызывает mesh.SetQuads(quads)
447 Вызывает mesh.SetVertices(vertices)
448 Вызывает mesh.SetVertexNormals(normals)
449 Возвращает mesh
```

<a id="sym-486332"></a>

## ConstructMeshFromDepthStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 453 · function

```
const Mesh<T> ConstructMeshFromDepthStream(const Camera<T> & camera,const T * depthPtr,T distThresh)
```

AST · строки 453–512

```
455 Объявляет — const auto width = camera.Width();
456 Объявляет — const auto height = camera.Height();
458 Объявляет — std::vector<Eigen::Matrix<T, 3, 1>> vertices;
459 Объявляет — Eigen::Matrix<int, -1, -1> vertexIndices = Eigen::Matrix<int, -1, -1>::Constant(width, height, -1);
460 Цикл — for (int y = 0; y < height; ++y)
462   Цикл — for (int x = 0; x < width; ++x)
464     Объявляет — const T depth = depthPtr[y * width + x];
465     Если ((depth > T(0)) && (depth < distThresh))
467       Записывает в vertexIndices(x, y) значение static_cast<int>(vertices.size())
468       Вызывает vertices.push_back(camera.Unproject(Eigen::Vector2<T>(x + T(0.5), y + T(0.5)), depth, /*withExtrinsics=*/true))
472 Объявляет — std::vector<Eigen::Vector4i> quads;
473 Объявляет — std::vector<Eigen::Vector3i> tris;
474 Цикл — for (int y = 0; y < height - 1; ++y)
476   Цикл — for (int x = 0; x < width - 1; ++x)
478     Объявляет — const int vID00 = vertexIndices(x + 0, y + 0);
479     Объявляет — const int vID10 = vertexIndices(x + 1, y + 0);
480     Объявляет — const int vID01 = vertexIndices(x + 0, y + 1);
481     Объявляет — const int vID11 = vertexIndices(x + 1, y + 1);
482     Если ((vID00 >= 0) && (vID10 >= 0) && (vID01 >= 0) && (vID11 >= 0))
484       Вызывает quads.push_back(Eigen::Vector4i(vID00, vID01, vID11, vID10))
486     Иначе
486       Если ((vID00 >= 0) && (vID10 >= 0) && (vID01 >= 0))
488         Вызывает tris.push_back(Eigen::Vector3i(vID00, vID01, vID10))
490       Иначе
490         Если ((vID00 >= 0) && (vID10 >= 0) && (vID11 >= 0))
492           Вызывает tris.push_back(Eigen::Vector3i(vID00, vID11, vID10))
494         Иначе
494           Если ((vID00 >= 0) && (vID01 >= 0) && (vID11 >= 0))
496             Вызывает tris.push_back(Eigen::Vector3i(vID00, vID01, vID11))
498           Иначе
498             Если ((vID10 >= 0) && (vID01 >= 0) && (vID11 >= 0))
500               Вызывает tris.push_back(Eigen::Vector3i(vID10, vID01, vID11))
504 Объявляет — Mesh<T> mesh;
505 Вызывает mesh.SetVertices(Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)vertices.data(), 3, vertices.size()))
506 Вызывает mesh.SetQuads(Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)quads.data(), 4, quads.size()))
507 Вызывает mesh.SetTriangles(Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)tris.data(), 3, tris.size()))
508 Вызывает mesh.Triangulate()
509 Вызывает mesh.CalculateVertexNormals()
511 Возвращает mesh
```

<a id="sym-486333"></a>

## ConstructMeshFromMeshStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 515 · function

```
const Mesh<T> ConstructMeshFromMeshStream(const int numTriangles,const int * trianglesPtr,const int numVertices,const T * verticesPtr)
```

AST · строки 515–561

```
517 Объявляет — Eigen::Matrix3Xf verticesMap = Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)verticesPtr, 3, numVertices);
522 Объявляет — Eigen::Matrix3Xi trianglesMap = Eigen::Map<const Eigen::Matrix<int, 3, -1, Eigen::ColMajor>>( (const int*)trianglesPtr, 3, numTriangles);
528 Объявляет — int numInvalidVertices = 0;
529 Цикл — for (int i = 0; i < 3 * numVertices; ++i)
531   Если (!std::isfinite(verticesPtr[i]))
533     Операция — numInvalidVertices++
536 Если (numInvalidVertices > 0)
538   Вызывает CARBON_CRITICAL("mesh contains {} vertices", numInvalidVertices)
542 Объявляет — int numInvalidTriangles = 0;
543 Цикл — for (int i = 0; i < 3 * numTriangles; ++i)
545   Если ((trianglesPtr[i] < 0) || (trianglesPtr[i] >= numVertices))
547     Операция — numInvalidTriangles++
550 Если (numInvalidTriangles > 0)
552   Вызывает CARBON_CRITICAL("mesh contains triangles with invalid vertex IDs (total {} invalid vertex IDs", numInvalidTriangles)
555 Объявляет — Mesh<float> mesh;
556 Вызывает mesh.SetVertices(verticesMap)
557 Вызывает mesh.SetTriangles(trianglesMap)
558 Вызывает mesh.CalculateVertexNormals()
560 Возвращает mesh
```

<a id="sym-486334"></a>

## CalculateMaskBasedOnMeshTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 564 · function

```
const Eigen::VectorX<T> CalculateMaskBasedOnMeshTopology(const Mesh<T> & inputMesh,bool & bInvalidMeshTopology,T edgeRatioThreshold=T (10))
```

AST · строки 564–620

```
566 Записывает в bInvalidMeshTopology значение false
567 Объявляет — Eigen::VectorX<T> scanMask = Eigen::VectorX<T>::Ones(inputMesh.NumVertices());
568 Объявляет — const std::vector<int> borderVertices = inputMesh.CalculateBorderVertices();
569 Перебор — for (int vID : borderVertices)
571   Записывает в scanMask[vID] значение T(0.0)
575 Объявляет — int outlierCounter = 0;
576 Цикл — for (int i = 0; i < inputMesh.NumVertices(); ++i)
578   Если (inputMesh.VertexNormals().col(i).squaredNorm() < T(0.05))
580     Записывает в scanMask[i] значение T(0.0)
581     Операция — outlierCounter++
585 Цикл — for (int i = 0; i < inputMesh.NumTriangles(); ++i)
587   Объявляет — const int vID1 = inputMesh.Triangles().col(i)[0];
588   Объявляет — const int vID2 = inputMesh.Triangles().col(i)[1];
589   Объявляет — const int vID3 = inputMesh.Triangles().col(i)[2];
591   Объявляет — const Eigen::Matrix<T, 3, 1> v1 = inputMesh.Vertices().col(vID1);
592   Объявляет — const Eigen::Matrix<T, 3, 1> v2 = inputMesh.Vertices().col(vID2);
593   Объявляет — const Eigen::Matrix<T, 3, 1> v3 = inputMesh.Vertices().col(vID3);
595   Объявляет — const Eigen::Matrix<T, 3, 1> a = v1 - v2;
596   Объявляет — const Eigen::Matrix<T, 3, 1> b = v2 - v3;
597   Объявляет — const Eigen::Matrix<T, 3, 1> c = v3 - v1;
599   Объявляет — const T ratio1 = a.norm() / b.norm();
600   Объявляет — const T ratio2 = a.norm() / c.norm();
601   Объявляет — const T ratio3 = b.norm() / c.norm();
603   Если ((T(1) / edgeRatioThreshold > ratio1) || (ratio1 > edgeRatioThreshold) || (T(1) / edgeRatioThreshold > ratio2) || (ratio2 > edgeRatioThreshold) || (T(1) / edgeRatioThreshold > ratio3) || (ratio3 > edgeRatioThreshold))
606     Записывает в scanMask[vID1] значение T(0.0)
607     Записывает в scanMask[vID2] значение T(0.0)
608     Записывает в scanMask[vID3] значение T(0.0)
610     Обновляет outlierCounter операцией += с 3
614 Если ((int(borderVertices.size()) == inputMesh.NumVertices()) || (outlierCounter == inputMesh.NumVertices()))
616   Записывает в bInvalidMeshTopology значение true
619 Возвращает scanMask
```

<a id="sym-486335"></a>

## ComputeTemplateCoverageMask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 623 · function

```
Eigen::VectorX<T> ComputeTemplateCoverageMask(const Mesh<T> & templateMesh,const Mesh<T> & scanMesh,const Eigen::VectorX<T> & scanQualityMask,T maxCoverageDistance)
```

AST · строки 623–663

```
629 Объявляет — const int numTemplateVerts = templateMesh.NumVertices();
630 Объявляет — const int numScanVerts = scanMesh.NumVertices();
632 Если (scanQualityMask.size() != numScanVerts)
634   Возвращает Eigen::VectorX<T>::Ones(numTemplateVerts)
637 Объявляет — Eigen::VectorX<T> coverageMask(numTemplateVerts);
638 Объявляет — const T maxDistSq = maxCoverageDistance * maxCoverageDistance;
640 Цикл — for (int ti = 0; ti < numTemplateVerts; ++ti)
642   Объявляет — const Eigen::Matrix<T, 3, 1> tv = templateMesh.Vertices().col(ti);
643   Объявляет — T bestDistSq = std::numeric_limits<T>::max();
644   Объявляет — int bestIdx = -1;
645   Цикл — for (int si = 0; si < numScanVerts; ++si)
647     Если (scanQualityMask[si] < T(0.5))
648       Переходит к следующей итерации — continue;
649     Объявляет — const T dSq = (tv - scanMesh.Vertices().col(si)).squaredNorm();
650     Если (dSq < bestDistSq)
652       Записывает в bestDistSq значение dSq
653       Записывает в bestIdx значение si
656   Если (bestIdx < 0 || bestDistSq > maxDistSq)
657     Записывает в coverageMask[ti] значение T(0)
658   Иначе
659     Записывает в coverageMask[ti] значение T(1)
662 Возвращает coverageMask
```

<a id="sym-486336"></a>

## FitEllipse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 666 · function

```
Eigen::VectorX<T> FitEllipse(const Eigen::Matrix2X<T> & points2d)
```

AST · строки 666–692

```
668 Объявляет — const int numParams = 5;
669 Объявляет — const int numObs = static_cast<int>(points2d.cols());
671 Объявляет — Eigen::MatrixX<T> A = Eigen::MatrixX<T>(numObs, numParams);
672 Объявляет — Eigen::VectorX<T> b = Eigen::VectorX<T>::Ones(numObs);
674 Цикл — for (int i = 0; i < numObs; ++i)
676   Объявляет — const T x = points2d(0, i);
677   Объявляет — const T y = points2d(1, i);
678   Объявляет — const T xy = x * y;
679   Объявляет — const T xx = x * x;
680   Объявляет — const T yy = y * y;
682   Записывает в A(i, 0) значение x
683   Записывает в A(i, 1) значение y
684   Записывает в A(i, 2) значение xy
685   Записывает в A(i, 3) значение xx
686   Записывает в A(i, 4) значение yy
689 Объявляет — Eigen::VectorX<T> x = (A.transpose() * A).inverse() * (A.transpose() * b);
691 Возвращает x
```

<a id="sym-486337"></a>

## CombinePoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 695 · function

```
Eigen::Matrix<T,D,-1> CombinePoints(const std::vector<Eigen::Matrix<T,D,-1>> & vertices)
```

AST · строки 695–712

```
697 Объявляет — int pointsSum = 0;
698 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
700   Обновляет pointsSum операцией += с (int)vertices[i].cols()
703 Объявляет — Eigen::Matrix<T, D, -1> verticesCombined(vertices[0].rows(), pointsSum);
704 Объявляет — int currentCol = 0;
705 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
707   Записывает в verticesCombined.block(0, currentCol, vertices[i].rows(), vertices[i].cols()) значение vertices[i]
708   Обновляет currentCol операцией += с (int)vertices[i].cols()
711 Возвращает verticesCombined
```

<a id="sym-486338"></a>

## CombineRows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 715 · function

```
Eigen::Matrix<T,D,-1> CombineRows(const std::vector<Eigen::Matrix<T,D,-1>> & vertices)
```

AST · строки 715–732

```
717 Объявляет — int pointsSum = 0;
718 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
720   Обновляет pointsSum операцией += с (int)vertices[i].rows()
723 Объявляет — Eigen::Matrix<T, D, -1> verticesCombined(pointsSum, vertices[0].cols());
724 Объявляет — int currentRow = 0;
725 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
727   Записывает в verticesCombined.block(currentRow, 0, vertices[i].rows(), vertices[i].cols()) значение vertices[i]
728   Обновляет currentRow операцией += с (int)vertices[i].rows()
731 Возвращает verticesCombined
```

<a id="sym-486339"></a>

## CombinePoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 735 · function

```
Eigen::VectorX<T> CombinePoints(const std::vector<Eigen::VectorX<T>> & input)
```

AST · строки 735–752

```
737 Объявляет — int pointsSum = 0;
738 Цикл — for (size_t i = 0; i < input.size(); ++i)
740   Обновляет pointsSum операцией += с (int)input[i].size()
743 Объявляет — Eigen::VectorX<T> combined(pointsSum);
744 Объявляет — int currentPos = 0;
745 Цикл — for (size_t i = 0; i < input.size(); ++i)
747   Записывает в combined.segment(currentPos, input[i].size()) значение input[i]
748   Обновляет currentPos операцией += с (int)input[i].size()
751 Возвращает combined
```

<a id="sym-486340"></a>

## CombineMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 755 · function

```
std::pair<std::vector<int>,Mesh<T>> CombineMeshes(const std::vector<Mesh<T>> & meshes)
```

AST · строки 755–779

```
757 Объявляет — std::vector<int> vertexOffsets { 0 };
758 Объявляет — Eigen::Matrix<int, 4, -1> quads = meshes.front().Quads();
759 Объявляет — Eigen::Matrix<int, 3, -1> tris = meshes.front().Triangles();
760 Объявляет — Eigen::Matrix<T, 3, -1> vertices = meshes.front().Vertices();
761 Объявляет — int vertexOffset = meshes.front().NumVertices();
762 Цикл — for (size_t i = 1; i < meshes.size(); ++i)
764   Вызывает vertexOffsets.push_back(vertexOffset)
765   Вызывает quads.conservativeResize(4, quads.cols() + meshes[i].NumQuads())
766   Записывает в quads.rightCols(meshes[i].NumQuads()) значение (meshes[i].Quads().array() + vertexOffset).matrix()
767   Вызывает tris.conservativeResize(3, tris.cols() + meshes[i].NumTriangles())
768   Записывает в tris.rightCols(meshes[i].NumTriangles()) значение (meshes[i].Triangles().array() + vertexOffset).matrix()
769   Вызывает vertices.conservativeResize(3, vertices.cols() + meshes[i].NumVertices())
770   Записывает в vertices.rightCols(meshes[i].NumVertices()) значение meshes[i].Vertices()
771   Обновляет vertexOffset операцией += с meshes[i].NumVertices()
773 Вызывает vertexOffsets.push_back(vertexOffset)
774 Объявляет — Mesh<T> combinedMesh;
775 Вызывает combinedMesh.SetQuads(quads)
776 Вызывает combinedMesh.SetTriangles(tris)
777 Вызывает combinedMesh.SetVertices(vertices)
778 Возвращает { vertexOffsets, combinedMesh }
```

<a id="sym-486341"></a>

## SplitVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 782 · function

```
std::vector<Eigen::Matrix<T,D,-1>> SplitVertices(const Eigen::Matrix<T,D,-1> & combined,const std::vector<int> & offsets)
```

AST · строки 782–792

```
784 Объявляет — std::vector<Eigen::Matrix<T, D, -1>> output;
785 Объявляет — int offsetsAcc = 0;
786 Цикл — for (size_t i = 0; i < offsets.size(); ++i)
788   Вызывает output.push_back(combined.block(0, offsetsAcc, combined.rows(), offsets[i]))
789   Обновляет offsetsAcc операцией += с offsets[i]
791 Возвращает output
```

<a id="sym-486342"></a>

## CreateTrapezoidalPrism

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 795 · function

```
TITAN_NAMESPACE::Mesh<T> CreateTrapezoidalPrism(T start,T end,T startSize,T endSize)
```

AST · строки 795–839

```
797 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 6 * 4);
798 Объявляет — int count = 0;
799 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
800 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, startSize, start)
801 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, -startSize, start)
802 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, -startSize, start)
804 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
805 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, -endSize, end)
806 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, endSize, end)
807 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
809 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, -startSize, start)
810 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
811 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
812 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
814 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(startSize, startSize, start)
815 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, endSize, end)
816 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, -endSize, end)
817 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(startSize, -startSize, start)
819 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize,-startSize, start)
820 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize,-startSize, start)
821 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, -endSize, end)
822 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
824 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, startSize, start)
825 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
826 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
827 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, endSize, end)
829 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, 6);
830 Цикл — for (int k = 0; k < 6; ++k)
832   Записывает в quads.col(k) значение Eigen::Vector4i(4 * k + 0, 4 * k + 1, 4 * k + 2, 4 * k + 3)
835 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
836 Вызывает mesh.SetQuads(quads)
837 Вызывает mesh.SetVertices(vertices)
838 Возвращает mesh
```

<a id="sym-486343"></a>

## ExtractBoundaryLoops

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 851 · function

```
std::vector<std::vector<int>> ExtractBoundaryLoops(const Mesh<T> & mesh)
```

AST · строки 851–918

```
853 Объявляет — const std::vector<int> borderVerts = mesh.CalculateBorderVertices();
854 Если (borderVerts.empty())
854   Возвращает {}
856 Объявляет — const std::vector<std::pair<int, int>> borderEdges = mesh.GetEdges(borderVerts);
857 Если (borderEdges.empty())
857   Возвращает {}
860 Объявляет — std::unordered_map<int, std::vector<int>> adj;
861 Перебор — for (const auto& [a, b] : borderEdges)
863   Вызывает adj[a].push_back(b)
864   Вызывает adj[b].push_back(a)
868 Объявляет — std::unordered_set<int> visited;
869 Объявляет — std::vector<std::vector<int>> loops;
871 Перебор — for (int startVert : borderVerts)
873   Если (visited.count(startVert))
873     Переходит к следующей итерации — continue;
875   Объявляет — std::vector<int> loop;
876   Объявляет — int current = startVert;
877   Объявляет — int prev = -1;
879   Цикл с условием — while (true)
881     Вызывает visited.insert(current)
882     Вызывает loop.push_back(current)
884     Объявляет — const auto& neighbors = adj[current];
885     Объявляет — int next = -1;
886     Перебор — for (int n : neighbors)
888       Если (n != prev && !visited.count(n))
890         Записывает в next значение n
891         Выходит из ближайшего цикла или switch — break;
895     Если (next < 0)
898       Перебор — for (int n : neighbors)
900         Если (n == startVert && loop.size() > 2)
902           Записывает в next значение -2
903           Выходит из ближайшего цикла или switch — break;
906       Выходит из ближайшего цикла или switch — break;
909     Записывает в prev значение current
910     Записывает в current значение next
913   Если (loop.size() >= 3)
914     Вызывает loops.push_back(std::move(loop))
917 Возвращает loops
```

<a id="sym-486344"></a>

## FindAlignedBoundaryLoops

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 928 · function

```
std::vector<std::pair<int,int>> FindAlignedBoundaryLoops(const Mesh<T> & meshA,const Mesh<T> & meshB,T tolerance=T (0.01),bool allowDiffCount=false)
```

AST · строки 928–976

```
934 Объявляет — const auto loopsA = ExtractBoundaryLoops(meshA);
935 Объявляет — const auto loopsB = ExtractBoundaryLoops(meshB);
937 Объявляет — const T tolSq = tolerance * tolerance;
938 Объявляет — std::vector<std::pair<int, int>> aligned;
940 Цикл — for (int ia = 0; ia < (int)loopsA.size(); ++ia)
942   Цикл — for (int ib = 0; ib < (int)loopsB.size(); ++ib)
944     Объявляет — const auto& la = loopsA[ia];
945     Объявляет — const auto& lb = loopsB[ib];
947     Если (!allowDiffCount && la.size() != lb.size())
948       Переходит к следующей итерации — continue;
951     Объявляет — bool allWithinTol = true;
952     Объявляет — T maxDist = T(0);
953     Перебор — for (int vi : la)
955       Объявляет — const Eigen::Matrix<T, 3, 1> posA = meshA.Vertices().col(vi);
956       Объявляет — T bestDistSq = std::numeric_limits<T>::max();
957       Перебор — for (int vj : lb)
959         Объявляет — const T dSq = (posA - meshB.Vertices().col(vj)).squaredNorm();
960         Если (dSq < bestDistSq)
960           Записывает в bestDistSq значение dSq
962       Если (bestDistSq > tolSq)
964         Записывает в allWithinTol значение false
965         Выходит из ближайшего цикла или switch — break;
967       Записывает в maxDist значение std::max(maxDist, std::sqrt(bestDistSq))
970     Если (allWithinTol)
971       Вызывает aligned.emplace_back(ia, ib)
975 Возвращает aligned
```

<a id="sym-486345"></a>

## MergeMeshesAlongBoundary

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 986 · function

```
Mesh<T> MergeMeshesAlongBoundary(const Mesh<T> & meshA,const Mesh<T> & meshB,const std::vector<int> & loopA,const std::vector<int> & loopB)
```

AST · строки 986–1067

```
992 Объявляет — const int numVertsA = meshA.NumVertices();
993 Объявляет — const int numVertsB = meshB.NumVertices();
996 Объявляет — std::unordered_map<int, int> bToA;
997 Перебор — for (int vb : loopB)
999   Объявляет — const Eigen::Matrix<T, 3, 1> posB = meshB.Vertices().col(vb);
1000   Объявляет — T bestDistSq = std::numeric_limits<T>::max();
1001   Объявляет — int bestA = -1;
1002   Перебор — for (int va : loopA)
1004     Объявляет — const T dSq = (posB - meshA.Vertices().col(va)).squaredNorm();
1005     Если (dSq < bestDistSq)
1007       Записывает в bestDistSq значение dSq
1008       Записывает в bestA значение va
1011   Если (bestA >= 0)
1012     Записывает в bToA[vb] значение bestA
1018 Объявляет — std::vector<int> bRemap(numVertsB, -1);
1019 Объявляет — int nextIdx = numVertsA;
1020 Цикл — for (int i = 0; i < numVertsB; ++i)
1022   Объявляет — auto it = bToA.find(i);
1023   Если (it != bToA.end())
1024     Записывает в bRemap[i] значение it->second
1025   Иначе
1026     Записывает в bRemap[i] значение nextIdx++
1029 Объявляет — const int totalVerts = nextIdx;
1032 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, totalVerts);
1033 Записывает в vertices.leftCols(numVertsA) значение meshA.Vertices()
1034 Цикл — for (int i = 0; i < numVertsB; ++i)
1036   Если (bRemap[i] >= numVertsA)
1037     Записывает в vertices.col(bRemap[i]) значение meshB.Vertices().col(i)
1041 Объявляет — const int numTrisA = meshA.NumTriangles();
1042 Объявляет — const int numTrisB = meshB.NumTriangles();
1043 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTrisA + numTrisB);
1044 Записывает в tris.leftCols(numTrisA) значение meshA.Triangles()
1045 Цикл — for (int t = 0; t < numTrisB; ++t)
1047   Цикл — for (int k = 0; k < 3; ++k)
1048     Записывает в tris(k, numTrisA + t) значение bRemap[meshB.Triangles()(k, t)]
1052 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, meshA.NumQuads() + meshB.NumQuads());
1053 Если (meshA.NumQuads() > 0)
1054   Записывает в quads.leftCols(meshA.NumQuads()) значение meshA.Quads()
1055 Цикл — for (int q = 0; q < meshB.NumQuads(); ++q)
1057   Цикл — for (int k = 0; k < 4; ++k)
1058     Записывает в quads(k, meshA.NumQuads() + q) значение bRemap[meshB.Quads()(k, q)]
1061 Объявляет — Mesh<T> result;
1062 Вызывает result.SetVertices(vertices)
1063 Вызывает result.SetTriangles(tris)
1064 Если (quads.cols() > 0)
1065   Вызывает result.SetQuads(quads)
1066 Возвращает result
```

<a id="sym-486346"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 43 · prototype

```
HalfEdgeMesh::HalfEdgeMesh()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486347"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 44 · prototype

```
HalfEdgeMesh::HalfEdgeMesh(const HalfEdgeMesh & o)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486348"></a>

## HalfEdgeMesh::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 45 · prototype

```
HalfEdgeMesh & HalfEdgeMesh::operator =(const HalfEdgeMesh & o)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486349"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 47 · prototype

```
HalfEdgeMesh::HalfEdgeMesh(const Mesh<T> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-486350"></a>

## HalfEdgeMesh::GetTopologicalSymmetry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 49 · prototype

```
std::vector<int> HalfEdgeMesh::GetTopologicalSymmetry(const int referenceEdge) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487108)

<a id="sym-486351"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageHelpers.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–22

```
13 Объявляет — const T offset = T(0.055);
14 Если (srgb < T(0.04045))
16   Возвращает srgb / T(12.92)
18 Иначе
20   Возвращает T(std::pow((srgb + offset) / (1.0 + offset), 2.4))
```

<a id="sym-486352"></a>

## linear2srgb

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageHelpers.h, строка 25 · function

```
T linear2srgb(T linear)
```

AST · строки 25–35

```
27 Если (linear < T(0.0031308))
29   Возвращает T(12.92) * linear
31 Иначе
33   Возвращает T(1.055) * std::pow(linear, T(1.0) / T(2.4)) - T(0.055)
```

<a id="sym-486353"></a>

## BytesForPixelDepth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 17 · function

```
int BytesForPixelDepth(PixelDepth pixelDepth)
```

AST · строки 17–26

```
19 Выбор ветви — switch (pixelDepth)
21   Ветка PixelDepth::UINT8
21     Возвращает 1
22   Ветка PixelDepth::UINT16
22     Возвращает 2
23   Ветка PixelDepth::FLOAT
23     Возвращает 4
25 Возвращает 0
```

<a id="sym-486354"></a>

## ImageView::ImageView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 31 · function

```
ImageView::ImageView(void * imageData,int width,int height,PixelFormat pixelFormat,PixelDepth pixelDepth)
```

AST · строки 31–37

```
32 Инициализирует — : m_imageData(imageData) , m_width(width) , m_height(height) , m_pixelFormat(pixelFormat) , m_pixelDepth(pixelDepth)
37 Пустое тело функции.
```

<a id="sym-486355"></a>

## ImageView::Data

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 39 · function

```
void * ImageView::Data()
```

AST · строки 39–39

```
39 Возвращает m_imageData
```

<a id="sym-486356"></a>

## ImageView::Data

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 40 · function

```
const void * ImageView::Data() const
```

AST · строки 40–40

```
40 Возвращает m_imageData
```

<a id="sym-486357"></a>

## ImageView::Width

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 41 · function

```
int ImageView::Width() const
```

AST · строки 41–41

```
41 Возвращает m_width
```

<a id="sym-486358"></a>

## ImageView::Height

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 42 · function

```
int ImageView::Height() const
```

AST · строки 42–42

```
42 Возвращает m_height
```

<a id="sym-486359"></a>

## ImageView::GetPixelFormat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 43 · function

```
PixelFormat ImageView::GetPixelFormat() const
```

AST · строки 43–43

```
43 Возвращает m_pixelFormat
```

<a id="sym-486360"></a>

## ImageView::GetPixelDepth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 44 · function

```
PixelDepth ImageView::GetPixelDepth() const
```

AST · строки 44–44

```
44 Возвращает m_pixelDepth
```

<a id="sym-486361"></a>

## ImageView::GetSizeInBytes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 45 · function

```
int ImageView::GetSizeInBytes() const
```

AST · строки 45–45

```
45 Возвращает NumChannels(GetPixelFormat()) * BytesForPixelDepth(GetPixelDepth()) * Width() * Height()
```

<a id="sym-486362"></a>

## ConstImageView::ConstImageView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 58 · function

```
ConstImageView::ConstImageView(const void * imageData,int width,int height,PixelFormat pixelFormat,PixelDepth pixelDepth)
```

AST · строки 58–64

```
59 Инициализирует — : m_imageData(imageData) , m_width(width) , m_height(height) , m_pixelFormat(pixelFormat) , m_pixelDepth(pixelDepth)
64 Пустое тело функции.
```

<a id="sym-486363"></a>

## ConstImageView::ConstImageView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 66 · function

```
ConstImageView::ConstImageView(const ImageView & other)
```

AST · строки 66–72

```
67 Инициализирует — : m_imageData(other.Data()) , m_width(other.Width()) , m_height(other.Height()) , m_pixelFormat(other.GetPixelFormat()) , m_pixelDepth(other.GetPixelDepth())
72 Пустое тело функции.
```

<a id="sym-486364"></a>

## ConstImageView::Data

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 74 · function

```
const void * ConstImageView::Data() const
```

AST · строки 74–74

```
74 Возвращает m_imageData
```

<a id="sym-486365"></a>

## ConstImageView::Width

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 75 · function

```
int ConstImageView::Width() const
```

AST · строки 75–75

```
75 Возвращает m_width
```

<a id="sym-486366"></a>

## ConstImageView::Height

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 76 · function

```
int ConstImageView::Height() const
```

AST · строки 76–76

```
76 Возвращает m_height
```

<a id="sym-486367"></a>

## ConstImageView::GetPixelFormat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 77 · function

```
PixelFormat ConstImageView::GetPixelFormat() const
```

AST · строки 77–77

```
77 Возвращает m_pixelFormat
```

<a id="sym-486368"></a>

## ConstImageView::GetPixelDepth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 78 · function

```
PixelDepth ConstImageView::GetPixelDepth() const
```

AST · строки 78–78

```
78 Возвращает m_pixelDepth
```

<a id="sym-486369"></a>

## ConstImageView::GetSizeInBytes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/ImageView.h, строка 79 · function

```
int ConstImageView::GetSizeInBytes() const
```

AST · строки 79–79

```
79 Возвращает NumChannels(GetPixelFormat()) * BytesForPixelDepth(GetPixelDepth()) * Width() * Height()
```

<a id="sym-486370"></a>

## IncrementalPCA::AddTrainingData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 63 · function

```
void IncrementalPCA::AddTrainingData(const Eigen::Matrix<T,-1,-1> & dataMatrix,T forgetFactor,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 63–81

```
65 Вызывает assert(dataMatrix.cols() > 0)
66 Вызывает assert(dataMatrix.rows() > 0)
67 Вызывает assert(forgetFactor >= 0)
68 Вызывает assert(forgetFactor <= 1)
69 Вызывает assert(!IsTrained() || (order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables()))
73 Если (!IsTrained())
75   Вызывает Train(dataMatrix, maxModes, maxVariance, order)
77 Иначе
79   Вызывает Update(dataMatrix, forgetFactor, maxModes, maxVariance, order)
```

<a id="sym-486371"></a>

## IncrementalPCA::IsTrained

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 86 · function

```
bool IncrementalPCA::IsTrained()
```

AST · строки 86–86

```
86 Возвращает m_isTrained
```

<a id="sym-486372"></a>

## IncrementalPCA::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 92 · function

```
void IncrementalPCA::Reset()
```

AST · строки 92–96

```
94 Записывает в m_n значение 0
95 Записывает в m_isTrained значение false
```

<a id="sym-486373"></a>

## IncrementalPCA::Parameterize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 108 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::Parameterize(const Eigen::Matrix<T,-1,-1> & dataMatrix,DataOrder order)
```

AST · строки 108–123

```
110 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables())))
113 Если (DataOrder::ColsAreExamples == order)
115   Объявляет — Eigen::Matrix<T, -1, -1> meanSubtractedData = dataMatrix.colwise() - m_mean;
116   Возвращает m_U.transpose() * meanSubtractedData
118 Иначе
120   Объявляет — Eigen::Matrix<T, -1, -1> meanSubtractedData = dataMatrix.transpose().colwise() - m_mean;
121   Возвращает (m_U.transpose() * meanSubtractedData).transpose()
```

<a id="sym-486374"></a>

## IncrementalPCA::Reconstruct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 135 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::Reconstruct(const Eigen::Matrix<T,-1,-1> & parameterMatrix,DataOrder order)
```

AST · строки 135–151

```
137 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && parameterMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && parameterMatrix.cols() == NumVariables())))
141 Если (DataOrder::ColsAreExamples == order)
143   Объявляет — Eigen::Matrix<T, -1, -1> temp = (m_U * parameterMatrix);
144   Возвращает temp.colwise() + m_mean
146 Иначе
148   Объявляет — Eigen::Matrix<T, -1, -1> temp = (m_U * parameterMatrix.transpose());
149   Возвращает (temp.colwise() + m_mean).transpose()
```

<a id="sym-486375"></a>

## IncrementalPCA::BestFit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 163 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::BestFit(const Eigen::Matrix<T,-1,-1> & dataMatrix,DataOrder order)
```

AST · строки 163–170

```
165 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables())))
169 Возвращает Reconstruct(Parameterize(dataMatrix, order), order)
```

<a id="sym-486376"></a>

## IncrementalPCA::NumModes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 176 · function

```
int IncrementalPCA::NumModes()
```

AST · строки 176–176

```
176 Возвращает int(m_U.cols())
```

<a id="sym-486377"></a>

## IncrementalPCA::NumVariables

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 182 · function

```
int IncrementalPCA::NumVariables()
```

AST · строки 182–182

```
182 Возвращает int(m_U.rows())
```

<a id="sym-486378"></a>

## IncrementalPCA::StandardDeviations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 188 · function

```
const Eigen::Vector<T,-1> & IncrementalPCA::StandardDeviations()
```

Границы Ctags · строки 188–188

```
188 Возвращает m_stds
```

<a id="sym-486379"></a>

## IncrementalPCA::U

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 194 · function

```
const Eigen::Matrix<T,-1,-1> & IncrementalPCA::U()
```

Границы Ctags · строки 194–194

```
194 Возвращает m_U
```

<a id="sym-486380"></a>

## IncrementalPCA::Mean

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 200 · function

```
const Eigen::VectorX<T> & IncrementalPCA::Mean()
```

Границы Ctags · строки 200–200

```
200 Возвращает m_mean
```

<a id="sym-486381"></a>

## IncrementalPCA::Train

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 211 · function

```
void IncrementalPCA::Train(const Eigen::Matrix<T,-1,-1> & dataMatrix,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 211–278

```
213 Вызывает assert(dataMatrix.cols() > 0)
214 Вызывает assert(dataMatrix.rows() > 0)
215 Вызывает assert(maxModes > 0)
217 Объявляет — Eigen::Matrix<T, -1, -1> meanCenteredDataMatrix;
219 Если (DataOrder::ColsAreExamples == order)
221   Записывает в m_mean значение dataMatrix.rowwise().mean()
222   Записывает в meanCenteredDataMatrix значение dataMatrix.colwise() - m_mean
224 Иначе
226   Записывает в m_mean значение dataMatrix.transpose().rowwise().mean()
227   Записывает в meanCenteredDataMatrix значение dataMatrix.transpose().colwise() - m_mean
230 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
231 Записывает в m_U значение svd.matrixU()
234 Объявляет — Eigen::Matrix<T, -1, -1> absU = m_U.array().abs();
235 Цикл — for (int c = 0; c < absU.cols(); c++)
237   Объявляет — int i = 0;
238   Вызывает absU.col(c).maxCoeff(&i)
239   Если (m_U.col(c)(i) < 0)
241     Обновляет m_U.col(c) операцией *= с -T(1.0f)
245 Записывает в m_singularValues значение svd.singularValues()
246 Записывает в m_n значение static_cast<T>(meanCenteredDataMatrix.cols())
247 Записывает в m_stds значение m_singularValues / sqrt(T(m_n - 1))
250 Объявляет — T actualMaxVariance = std::min(T(0.99999), maxVariance);
251 Объявляет — T totalVariance = 0;
252 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
254   Объявляет — const T variance = m_stds[i] * m_stds[i];
255   Обновляет totalVariance операцией += с variance
257 Объявляет — T sumVariance = 0;
258 Объявляет — int finalIndex = 0;
259 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
261   Объявляет — const T variance = m_stds[i] * m_stds[i];
262   Обновляет sumVariance операцией += с variance
263   Если (sumVariance / totalVariance <= actualMaxVariance)
265     Записывает в finalIndex значение i
269 Объявляет — int rows = static_cast<int>(meanCenteredDataMatrix.rows());
270 Объявляет — int cols = static_cast<int>(meanCenteredDataMatrix.cols());
271 Объявляет — int hardMax = std::min(std::min(maxModes, std::min(rows, cols) - 1), finalIndex + 1);
272 Если (m_U.cols() > hardMax)
274   Вызывает m_U.conservativeResize(m_U.rows(), hardMax)
275   Вызывает m_singularValues.conservativeResize(hardMax)
277 Записывает в m_isTrained значение true
```

<a id="sym-486382"></a>

## IncrementalPCA::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 280 · function

```
void IncrementalPCA::Update(const Eigen::Matrix<T,-1,-1> & dataMatrix,T forgetFactor,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 280–390

```
282 Вызывает assert(dataMatrix.cols() > 0)
283 Вызывает assert(forgetFactor >= 0)
284 Вызывает assert(forgetFactor <= 1)
287 Объявляет — Eigen::VectorX<T> meanOfNewData;
288 Объявляет — Eigen::Matrix<T, -1, -1> bHat;
289 Если (DataOrder::ColsAreExamples == order)
291   Записывает в meanOfNewData значение dataMatrix.rowwise().mean()
292   Записывает в bHat значение dataMatrix.colwise() - meanOfNewData
294 Иначе
296   Записывает в meanOfNewData значение dataMatrix.transpose().rowwise().mean()
297   Записывает в bHat значение dataMatrix.transpose().colwise() - meanOfNewData
299 Объявляет — T nNewExamples = static_cast<T>(bHat.cols());
302 Объявляет — T weight1 = static_cast<T>(forgetFactor * m_n) / static_cast<T>(forgetFactor * m_n + nNewExamples);
303 Объявляет — T weight2 = static_cast<T>(nNewExamples) / static_cast<T>(forgetFactor * m_n + nNewExamples);
304 Объявляет — Eigen::VectorX<T> newCombinedMean = weight1 * m_mean + weight2 * meanOfNewData;
306 Вызывает bHat.conservativeResize(bHat.rows(), bHat.cols() + 1)
307 Объявляет — T multiplier = std::sqrt((nNewExamples * m_n) / (nNewExamples + m_n));
308 Записывает в bHat.col(bHat.cols() - 1) значение multiplier * (m_mean - meanOfNewData)
310 Объявляет — Eigen::Matrix<T, -1, -1> projection = m_U.transpose() * bHat;
311 Объявляет — Eigen::Matrix<T, -1, -1> residual = bHat - m_U * projection;
313 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd_orth(residual, Eigen::ComputeThinU | Eigen::ComputeThinV);
315 Объявляет — Eigen::Matrix<T, -1, -1> orth = svd_orth.matrixU();
316 Объявляет — Eigen::Matrix<T, -1, -1> Q;
317 Вызывает Q.resize(m_U.rows(), m_U.cols() + orth.cols())
318 Операция — Q << m_U, orth
320 Объявляет — Eigen::Matrix<T, -1, -1> topRow;
321 Объявляет — Eigen::Matrix<T, -1, -1> diag(m_singularValues.rows(), m_singularValues.rows());
322 Вызывает diag.setZero()
323 Цикл — for (int r = 0; r < diag.rows(); ++r)
325   Записывает в diag(r, r) значение m_singularValues(r)
328 Вызывает topRow.resize(diag.rows(), diag.cols() + projection.cols())
329 Операция — topRow << diag * forgetFactor, projection
330 Объявляет — Eigen::Matrix<T, -1, -1> bottomRowL;
331 Объявляет — Eigen::Matrix<T, -1, -1> bottomRowR;
332 Объявляет — Eigen::Matrix<T, -1, -1> bottomRow;
334 Записывает в bottomRowR значение orth.transpose() * residual
335 Вызывает bottomRowL.resize(bottomRowR.rows(), topRow.cols() - bottomRowR.cols())
336 Вызывает bottomRowL.setZero()
337 Вызывает bottomRow.resize(bottomRowL.rows(), bottomRowL.cols() + bottomRowR.cols())
338 Операция — bottomRow << bottomRowL, bottomRowR
339 Объявляет — Eigen::Matrix<T, -1, -1> R;
340 Вызывает R.resize(topRow.rows() + bottomRow.rows(), topRow.cols())
341 Операция — R << topRow, bottomRow
343 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(R, Eigen::ComputeThinU | Eigen::ComputeThinV);
344 Объявляет — Eigen::Matrix<T, -1, -1> newU = svd.matrixU();
347 Объявляет — Eigen::Matrix<T, -1, -1> absU = newU.array().abs();
348 Цикл — for (int c = 0; c < absU.cols(); c++)
350   Объявляет — int i = 0;
351   Вызывает absU.col(c).maxCoeff(&i)
352   Если (newU.col(c)(i) < 0)
354     Обновляет newU.col(c) операцией *= с -T(1.0f)
358 Записывает в m_U значение Q * newU
359 Записывает в m_mean значение newCombinedMean
360 Записывает в m_singularValues значение svd.singularValues()
361 Записывает в m_mean значение newCombinedMean
362 Записывает в m_n значение nNewExamples + forgetFactor * m_n
363 Записывает в m_stds значение m_singularValues / sqrt(T(m_n - 1))
365 Объявляет — T totalVariance = 0;
366 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
368   Объявляет — const T variance = m_stds[i] * m_stds[i];
369   Обновляет totalVariance операцией += с variance
371 Объявляет — T sumVariance = 0;
372 Объявляет — int finalIndex = 0;
373 Объявляет — T actualMaxVariance = std::min(T(0.99999), maxVariance);
374 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
376   Объявляет — const T variance = m_stds[i] * m_stds[i];
377   Обновляет sumVariance операцией += с variance
378   Если (sumVariance / totalVariance <= actualMaxVariance)
380     Записывает в finalIndex значение i
384 Объявляет — int hardMax = std::min(maxModes, finalIndex + 1);
385 Если (m_U.cols() > hardMax)
387   Вызывает m_U.conservativeResize(m_U.rows(), hardMax)
388   Вызывает m_singularValues.conservativeResize(hardMax)
```

<a id="sym-486383"></a>

## nearestInterpolate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Interpolation.h, строка 21 · function

```
TYPE nearestInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 21–28

```
23 Объявляет — int xi1 = int(std::round(x));
24 Объявляет — int yi1 = int(std::round(y));
25 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
26 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
27 Возвращает texture[yi1 * (maxX + 1) + xi1]
```

<a id="sym-486384"></a>

## bilinearInterpolate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Interpolation.h, строка 32 · function

```
TYPE bilinearInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 32–48

```
34 Объявляет — int xi1 = int(std::floor(x));
35 Объявляет — int yi1 = int(std::floor(y));
36 Объявляет — int xi2 = xi1 + 1;
37 Объявляет — int yi2 = yi1 + 1;
38 Объявляет — float wx2 = x - xi1;
39 Объявляет — float wy2 = y - yi1;
40 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
41 Записывает в xi2 значение std::clamp(xi2, 0, maxX)
42 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
43 Записывает в yi2 значение std::clamp(yi2, 0, maxY)
44 Возвращает (1.f - wx2) * (1.f - wy2) * texture[yi1 * (maxX + 1) + xi1] + (wx2) * (1.f - wy2) * texture[yi1 * (maxX + 1) + xi2] + (1.f - wx2) * (wy2) * texture[yi2 * (maxX + 1) + xi1] + (wx2) * (wy2) * texture[yi2 * (maxX + 1) + xi2]
```

<a id="sym-486385"></a>

## cubicValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Interpolation.h, строка 52 · function

```
TYPE cubicValue(float t,TYPE fm,TYPE f0,TYPE f1,TYPE f2)
```

AST · строки 52–60

```
54 Объявляет — const float A = -0.75f;
55 Объявляет — const float coeff0 = ((A * (t + 1) - 5 * A) * (t + 1) + 8 * A) * (t + 1) - 4 * A;
56 Объявляет — const float coeff1 = ((A + 2) * t - (A + 3)) * t * t + 1;
57 Объявляет — const float coeff2 = ((A + 2) * (1 - t) - (A + 3)) * (1 - t) * (1 - t) + 1;
58 Объявляет — const float coeff3 = 1.f - coeff0 - coeff1 - coeff2;
59 Возвращает coeff0 * fm + coeff1 * f0 + coeff2 * f1 + coeff3 * f2
```

<a id="sym-486386"></a>

## cubicInterpolate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Interpolation.h, строка 64 · function

```
TYPE cubicInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 64–90

```
66 Объявляет — int xi1 = int(std::floor(x));
67 Объявляет — int yi1 = int(std::floor(y));
68 Объявляет — int xi2 = xi1 + 1;
69 Объявляет — int yi2 = yi1 + 1;
70 Объявляет — const float tx1 = (x - xi1);
71 Объявляет — const float ty1 = (y - yi1);
72 Объявляет — const int xi0 = std::clamp(xi1 - 1, 0, maxX);
73 Объявляет — const int xi3 = std::clamp(xi2 + 1, 0, maxX);
74 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
75 Записывает в xi2 значение std::clamp(xi2, 0, maxX)
77 Объявляет — const int yi0 = std::clamp(yi1 - 1, 0, maxY);
78 Объявляет — const int yi3 = std::clamp(yi2 + 1, 0, maxY);
79 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
80 Записывает в yi2 значение std::clamp(yi2, 0, maxY)
81 Объявляет — const TYPE bm = cubicValue(tx1, texture[yi0 * (maxX + 1) + xi0], texture[yi0 * (maxX + 1) + xi1], texture[yi0 * (maxX + 1) + xi2], texture[yi0 * (maxX + 1) + xi3]);
83 Объявляет — const TYPE b0 = cubicValue(tx1, texture[yi1 * (maxX + 1) + xi0], texture[yi1 * (maxX + 1) + xi1], texture[yi1 * (maxX + 1) + xi2], texture[yi1 * (maxX + 1) + xi3]);
85 Объявляет — const TYPE b1 = cubicValue(tx1, texture[yi2 * (maxX + 1) + xi0], texture[yi2 * (maxX + 1) + xi1], texture[yi2 * (maxX + 1) + xi2], texture[yi2 * (maxX + 1) + xi3]);
87 Объявляет — const TYPE b2 = cubicValue(tx1, texture[yi3 * (maxX + 1) + xi0], texture[yi3 * (maxX + 1) + xi1], texture[yi3 * (maxX + 1) + xi2], texture[yi3 * (maxX + 1) + xi3]);
89 Возвращает cubicValue(ty1, bm, b0, b1, b2)
```

<a id="sym-486387"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–37

```
20 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
21 Вызывает triplets.reserve(R * C * K)
22 Цикл — for (int c = 0; c < C; c++)
24   Цикл — for (int r = 0; r < R; r++)
26     Цикл — for (int k = 0; k < K; k++)
29       Вызывает triplets.push_back(Eigen::Triplet<T>(R * c + r, K * c + k, M.coeff(r, k)))
33 Объявляет — SparseMatrix<T> dAdX(R * C, K * C);
35 Вызывает dAdX.setFromTriplets(triplets.begin(), triplets.end())
36 Возвращает dAdX
```

<a id="sym-486388"></a>

## JacobianOfPremultipliedMatrixDense

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 40 · function

```
Eigen::Matrix<T,R * C,K * C,Eigen::RowMajor> JacobianOfPremultipliedMatrixDense(const Eigen::Matrix<T,R,K> & M)
```

AST · строки 40–55

```
42 Объявляет — Eigen::Matrix<T, R* C, K* C, Eigen::RowMajor> dAdX = Eigen::Matrix<T, R* C, K* C, Eigen::RowMajor>::Zero();
43 Цикл — for (int c = 0; c < C; c++)
45   Цикл — for (int r = 0; r < R; r++)
47     Цикл — for (int k = 0; k < K; k++)
50       Записывает в dAdX(R * c + r, K * c + k) значение M.coeff(r, k)
54 Возвращает dAdX
```

<a id="sym-486389"></a>

## JacobianOfPostmultipliedMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 65 · function

```
SparseMatrix<T> JacobianOfPostmultipliedMatrix(const Eigen::Matrix<T,K,C> & M)
```

AST · строки 65–84

```
67 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
68 Вызывает triplets.reserve(R * C * K)
69 Цикл — for (int c = 0; c < C; c++)
71   Цикл — for (int r = 0; r < R; r++)
73     Цикл — for (int k = 0; k < K; k++)
76       Вызывает triplets.push_back(Eigen::Triplet<T>(R * c + r, R * k + r, M.coeff(k, c)))
80 Объявляет — SparseMatrix<T> dAdX(R * C, R * K);
82 Вызывает dAdX.setFromTriplets(triplets.begin(), triplets.end())
83 Возвращает dAdX
```

<a id="sym-486390"></a>

## JacobianOfCrossProductMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 108 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrix(const T SCALE=T (1.0))
```

AST · строки 108–166

```
110 Объявляет — SparseMatrix<T> J(3 * 3, 3);
111 Вызывает J.resizeNonZeros(6)
122 Объявляет — int* outputRowIndices = J.outerIndexPtr();
123 Объявляет — int* outputColIndices = J.innerIndexPtr();
124 Объявляет — T* outputValues = J.valuePtr();
125 Объявляет — int outputCurrIndex = 0;
127 Записывает в outputRowIndices[0] значение outputCurrIndex
129 Записывает в outputRowIndices[1] значение outputCurrIndex
130 Записывает в outputColIndices[outputCurrIndex] значение 2
131 Записывает в outputValues[outputCurrIndex] значение SCALE
132 Операция — outputCurrIndex++
134 Записывает в outputRowIndices[2] значение outputCurrIndex
135 Записывает в outputColIndices[outputCurrIndex] значение 1
136 Записывает в outputValues[outputCurrIndex] значение -SCALE
137 Операция — outputCurrIndex++
139 Записывает в outputRowIndices[3] значение outputCurrIndex
140 Записывает в outputColIndices[outputCurrIndex] значение 2
141 Записывает в outputValues[outputCurrIndex] значение -SCALE
142 Операция — outputCurrIndex++
144 Записывает в outputRowIndices[4] значение outputCurrIndex
146 Записывает в outputRowIndices[5] значение outputCurrIndex
147 Записывает в outputColIndices[outputCurrIndex] значение 0
148 Записывает в outputValues[outputCurrIndex] значение SCALE
149 Операция — outputCurrIndex++
151 Записывает в outputRowIndices[6] значение outputCurrIndex
152 Записывает в outputColIndices[outputCurrIndex] значение 1
153 Записывает в outputValues[outputCurrIndex] значение SCALE
154 Операция — outputCurrIndex++
156 Записывает в outputRowIndices[7] значение outputCurrIndex
157 Записывает в outputColIndices[outputCurrIndex] значение 0
158 Записывает в outputValues[outputCurrIndex] значение -SCALE
159 Операция — outputCurrIndex++
161 Записывает в outputRowIndices[8] значение outputCurrIndex
163 Записывает в outputRowIndices[9] значение outputCurrIndex
165 Возвращает J
```

<a id="sym-486391"></a>

## JacobianOfCrossProductMatrixPostMultipliedByMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 206 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrixPostMultipliedByMatrix(Eigen::Map<const Eigen::Matrix<T,3,C>> M,const T SCALE=T (1.0))
```

AST · строки 206–263

```
208 Объявляет — SparseMatrix<T> J(3 * C, 3);
209 Вызывает J.resizeNonZeros(6 * C)
222 Объявляет — int* outputRowIndices = J.outerIndexPtr();
223 Объявляет — int* outputColIndices = J.innerIndexPtr();
224 Объявляет — T* outputValues = J.valuePtr();
225 Объявляет — int outputCurrIndex = 0;
227 Цикл — for (int c = 0; c < C; c++)
229   Записывает в outputRowIndices[3 * c + 0] значение outputCurrIndex
231   Записывает в outputColIndices[outputCurrIndex] значение 1
232   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(2, c)
233   Операция — outputCurrIndex++
235   Записывает в outputColIndices[outputCurrIndex] значение 2
236   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(1, c)
237   Операция — outputCurrIndex++
239   Записывает в outputRowIndices[3 * c + 1] значение outputCurrIndex
241   Записывает в outputColIndices[outputCurrIndex] значение 2
242   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(0, c)
243   Операция — outputCurrIndex++
245   Записывает в outputColIndices[outputCurrIndex] значение 0
246   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(2, c)
247   Операция — outputCurrIndex++
249   Записывает в outputRowIndices[3 * c + 2] значение outputCurrIndex
251   Записывает в outputColIndices[outputCurrIndex] значение 0
252   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(1, c)
253   Операция — outputCurrIndex++
255   Записывает в outputColIndices[outputCurrIndex] значение 1
256   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(0, c)
257   Операция — outputCurrIndex++
259 Записывает в outputRowIndices[3 * C] значение outputCurrIndex
260 Вызывает CARBON_ASSERT(outputCurrIndex == 6 * C, "total index increments do not match number of non-zeros")
262 Возвращает J
```

<a id="sym-486392"></a>

## JacobianOfCrossProductMatrixPreMultipliedByMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Jacobians.h, строка 296 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrixPreMultipliedByMatrix(Eigen::Map<const Eigen::Matrix<T,R,3>> M,const T SCALE=T (1.0))
```

AST · строки 296–365

```
303 Объявляет — SparseMatrix<T> J(R * 3, 3);
304 Вызывает J.resizeNonZeros(R * 6)
320 Объявляет — int* outputRowIndices = J.outerIndexPtr();
321 Объявляет — int* outputColIndices = J.innerIndexPtr();
322 Объявляет — T* outputValues = J.valuePtr();
323 Объявляет — int outputCurrIndex = 0;
324 Цикл — for (int r = 0; r < R; r++)
326   Записывает в outputRowIndices[R * 0 + r] значение outputCurrIndex
328   Записывает в outputColIndices[outputCurrIndex] значение 1
329   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 2)
330   Операция — outputCurrIndex++
332   Записывает в outputColIndices[outputCurrIndex] значение 2
333   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 1)
334   Операция — outputCurrIndex++
336 Цикл — for (int r = 0; r < R; r++)
338   Записывает в outputRowIndices[R * 1 + r] значение outputCurrIndex
340   Записывает в outputColIndices[outputCurrIndex] значение 0
341   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 2)
342   Операция — outputCurrIndex++
344   Записывает в outputColIndices[outputCurrIndex] значение 2
345   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 0)
346   Операция — outputCurrIndex++
349 Цикл — for (int r = 0; r < R; r++)
351   Записывает в outputRowIndices[R * 2 + r] значение outputCurrIndex
353   Записывает в outputColIndices[outputCurrIndex] значение 0
354   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 1)
355   Операция — outputCurrIndex++
357   Записывает в outputColIndices[outputCurrIndex] значение 1
358   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 0)
359   Операция — outputCurrIndex++
361 Записывает в outputRowIndices[R * 3] значение outputCurrIndex
362 Вызывает CARBON_ASSERT(outputCurrIndex == R * 6, "total index increments do not match number of non-zeros")
364 Возвращает J
```

<a id="sym-486393"></a>

## LodGenerationConfiguration::LodData::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 35 · prototype

```
bool LodGenerationConfiguration::LodData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-486394"></a>

## LodGenerationConfiguration::LodGenerationData::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 42 · prototype

```
bool LodGenerationConfiguration::LodGenerationData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased=true)
```

[Разбор связанной реализации](symbols-0488.md#sym-487112)

<a id="sym-486395"></a>

## LodGenerationConfiguration::LodGenerationConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 45 · prototype

```
LodGenerationConfiguration::LodGenerationConfiguration()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486396"></a>

## LodGenerationConfiguration::Load

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 48 · prototype

```
bool LodGenerationConfiguration::Load(const std::string & filenameOrData)
```

[Разбор связанной реализации](symbols-0488.md#sym-487113)

Комментарий исходника

```
! Load data from either file or the data directly.
```

<a id="sym-486397"></a>

## LodGenerationConfiguration::RigPartLodGenerationData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 50 · function

```
const std::map<std::string,LodGenerationData> & LodGenerationConfiguration::RigPartLodGenerationData() const
```

Границы Ctags · строки 50–53

```
52 Возвращает m_rigPartLodGenerationData
```

<a id="sym-486398"></a>

## LodGenerationConfiguration::LoadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 58 · prototype

```
bool LodGenerationConfiguration::LoadJson(const std::string & jsonString,const std::string & baseDir,bool isFileBased)
```

[Разбор связанной реализации](symbols-0488.md#sym-487114)

<a id="sym-486399"></a>

## LodGeneration::LodGeneration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 71 · prototype

```
LodGeneration::LodGeneration()
```

[Разбор связанной реализации](symbols-0488.md#sym-487115)

<a id="sym-486400"></a>

## LodGeneration::SetThreadPool

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 74 · prototype

```
void LodGeneration::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487116)

Комментарий исходника

```
! Set a threadpool for parallelization of lod generation tasks (if not set, the default global threadpool will be used)
```

<a id="sym-486401"></a>

## LodGeneration::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 77 · prototype

```
bool LodGeneration::Init(const LodGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0488.md#sym-487117)

Комментарий исходника

```
! initialize the lod generation object from a config
```

<a id="sym-486402"></a>

## LodGeneration::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 80 · prototype

```
bool LodGeneration::Apply(std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0MeshVertices,std::map<std::string,Eigen::Matrix<T,3,-1>> & higherLodMeshVertices,bool bAllowMissingMeshes=false) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487120)

Комментарий исходника

```
! apply lod generation to a map of mesh name to vertices, once the object has been initialized, and return the results for the higher lods as a map of mesh name to vertices
```

<a id="sym-486403"></a>

## LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 83 · prototype

```
void LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates(std::map<std::string,std::vector<BarycentricCoordinates<T>>> & driverMeshClosestPointBarycentricCoordinates) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487119)

Комментарий исходника

```
! once the object has been initialized, for each higher lod mesh, get the barycentric coordinates for the closest vertices on the driver mesh, returning the results as a map of mesh names to vector of barycemtric coordinates
```

<a id="sym-486404"></a>

## LodGeneration::LoadModelBinary

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 86 · prototype

```
bool LodGeneration::LoadModelBinary(const std::string & lodGenerationModelFile)
```

[Разбор связанной реализации](symbols-0488.md#sym-487126)

Комментарий исходника

```
! load from a binary lod generation model filename
```

<a id="sym-486405"></a>

## LodGeneration::SaveModelBinary

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 89 · prototype

```
bool LodGeneration::SaveModelBinary(const std::string & lodGenerationModelFile) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487125)

Комментарий исходника

```
! save to a binary lod generation model filename
```

<a id="sym-486406"></a>

## LodGeneration::Lod0MeshNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 91 · function

```
const std::vector<std::string> & LodGeneration::Lod0MeshNames() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_baseMeshes
```

<a id="sym-486407"></a>

## LodGeneration::HigherLodMeshNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 92 · prototype

```
std::vector<std::string> LodGeneration::HigherLodMeshNames() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487123)

<a id="sym-486408"></a>

## LodGeneration::LodForMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 93 · prototype

```
int LodGeneration::LodForMesh(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487124)

<a id="sym-486409"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 20 · prototype

```
TITAN_NAMESPACE CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-486410"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 26 · prototype

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-486411"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 29 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<U> & mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-486412"></a>

## Mesh::Mesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 55 · prototype

```
Mesh::Mesh()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486413"></a>

## Mesh::Mesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 56 · prototype

```
Mesh::Mesh(const Mesh & o)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486414"></a>

## Mesh::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 57 · prototype

```
Mesh & Mesh::operator =(const Mesh & o)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486415"></a>

## Mesh::NumVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 59 · function

```
int Mesh::NumVertices() const
```

AST · строки 59–59

```
59 Возвращает int(m_vertices.cols())
```

<a id="sym-486416"></a>

## Mesh::NumTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 60 · function

```
int Mesh::NumTriangles() const
```

AST · строки 60–60

```
60 Возвращает int(m_tris.cols())
```

<a id="sym-486417"></a>

## Mesh::NumQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 61 · function

```
int Mesh::NumQuads() const
```

AST · строки 61–61

```
61 Возвращает int(m_quads.cols())
```

<a id="sym-486418"></a>

## Mesh::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 63 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::Vertices() const
```

Границы Ctags · строки 63–63

```
63 Возвращает m_vertices
```

<a id="sym-486419"></a>

## Mesh::SetVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 65 · function

```
void Mesh::SetVertices(Eigen::Matrix<T,3,-1> && vertices)
```

AST · строки 65–65

```
65 Записывает в m_vertices значение std::move(vertices)
65 Вызывает ClearVertexNormals()
```

<a id="sym-486420"></a>

## Mesh::SetVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 66 · function

```
void Mesh::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 66–66

```
66 Записывает в m_vertices значение vertices
66 Вызывает ClearVertexNormals()
```

<a id="sym-486421"></a>

## Mesh::Triangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 68 · function

```
const Eigen::Matrix<int,3,-1> & Mesh::Triangles() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_tris
```

<a id="sym-486422"></a>

## Mesh::SetTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 70 · function

```
void Mesh::SetTriangles(Eigen::Matrix<int,3,-1> && tris)
```

AST · строки 70–70

```
70 Записывает в m_tris значение std::move(tris)
70 Вызывает ClearVertexNormals()
```

<a id="sym-486423"></a>

## Mesh::SetTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 71 · function

```
void Mesh::SetTriangles(const Eigen::Matrix<int,3,-1> & tris)
```

AST · строки 71–71

```
71 Записывает в m_tris значение tris
71 Вызывает ClearVertexNormals()
```

<a id="sym-486424"></a>

## Mesh::Quads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 73 · function

```
const Eigen::Matrix<int,4,-1> & Mesh::Quads() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_quads
```

<a id="sym-486425"></a>

## Mesh::SetQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 75 · function

```
void Mesh::SetQuads(Eigen::Matrix<int,4,-1> && quads)
```

AST · строки 75–75

```
75 Записывает в m_quads значение std::move(quads)
75 Вызывает ClearVertexNormals()
```

<a id="sym-486426"></a>

## Mesh::SetQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 76 · function

```
void Mesh::SetQuads(const Eigen::Matrix<int,4,-1> & quads)
```

AST · строки 76–76

```
76 Записывает в m_quads значение quads
76 Вызывает ClearVertexNormals()
```

<a id="sym-486427"></a>

## Mesh::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 84 · prototype

```
void Mesh::SetTopology(const Eigen::VectorXi & topology,const Eigen::VectorXi & vIDs)
```

[Разбор связанной реализации](symbols-0488.md#sym-487141)

Комментарий исходника

```
Set the topology using the polygon format (as used in Maya).
@pre There should not be any prior tris and quads assigned to the mesh.
@param polygons      The number of vertices per polygons (only 3 for tris and 4 for quads are supported)
@param vIDs          The vertex IDs for the \p polygons (concatenated)
```

<a id="sym-486428"></a>

## Mesh::Validate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 90 · prototype

```
bool Mesh::Validate(bool checkVertexUsage) const
```

Комментарий исходника

```
Validates that all indices are correct (in bound)
@checkVertexUsage  Checks whether all vertices are being used
```

<a id="sym-486429"></a>

## Mesh::Triangulate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 100 · prototype

```
std::vector<std::pair<int,bool>> Mesh::Triangulate(TriangulationMethod triangulationMethod=TriangulationMethod::Quality,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0488.md#sym-487142)

<a id="sym-486430"></a>

## Mesh::TriangleAreas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 103 · prototype

```
Eigen::Vector<T,-1> Mesh::TriangleAreas() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487144)

Комментарий исходника

```
! Calculates the triangle areas. (only works for pure triangle meshes)
```

<a id="sym-486431"></a>

## Mesh::VertexAreas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 109 · prototype

```
Eigen::Vector<T,-1> Mesh::VertexAreas() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487145)

Комментарий исходника

```
Calculates the vertex areas (only works for pure triangle meshes) using the mixed area term as described in Fig. 4
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds")
```

<a id="sym-486432"></a>

## Mesh::VertexMeanCurvatureNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 116 · prototype

```
Eigen::Matrix<T,3,-1> Mesh::VertexMeanCurvatureNormals() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487146)

Комментарий исходника

```
Calculates the vertex mean curvature normal based on
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds").
The mean curvature value is half the magnitude.
```

<a id="sym-486433"></a>

## Mesh::HasVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 119 · function

```
bool Mesh::HasVertexNormals() const
```

AST · строки 119–119

```
119 Возвращает m_normals.cols() == m_vertices.cols()
```

<a id="sym-486434"></a>

## Mesh::ClearVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 122 · function

```
void Mesh::ClearVertexNormals()
```

Передаёт управление m_normals.resize с аргументами 3, 0. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает m_normals.resize(3, 0)
```

<a id="sym-486435"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 129 · prototype

```
const Eigen::Matrix<T,3,-1> & Mesh::CalculateVertexNormals(bool recompute=false,VertexNormalComputationType vertexNormalComputationType=VertexNormalComputationType::VoronoiAreaWeighted,bool stableNormalize=true,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0488.md#sym-487148)

Комментарий исходника

```
Calculates the vertex normals weighted by the mixed area term as described in Fig. 4
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds")
@param recompute  If false then the normals are only calculated if they are not already there, if True then calculation is forced
```

<a id="sym-486436"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 139 · prototype

```
void Mesh::CalculateVertexNormals(const Eigen::Matrix<T,3,-1> & vertices,Eigen::Matrix<T,3,-1> & normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487154)

Комментарий исходника

```
Calculates the vertex normals using the topology of this mesh and the vertices of @p vertices. Stores the result
in @p normals.
@param[in] accurate  If True, it uses the mixed area term (see above), otherwise it uses a faster version by weighing using the triangle area.
```

<a id="sym-486437"></a>

## Mesh::CalculateVertexNormalsRef

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 150 · prototype

```
void Mesh::CalculateVertexNormalsRef(Eigen::Ref<const Eigen::Matrix<T,3,-1>> vertices,Eigen::Ref<Eigen::Matrix<T,3,-1>> normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487152)

Комментарий исходника

```
Calculates the vertex normals using the topology of this mesh and the vertices of @p vertices. Stores the result
in @p normals.
@param[in] accurate  If True, it uses the mixed area term (see above), otherwise it uses a faster version by weighing using the triangle area.
```

<a id="sym-486438"></a>

## Mesh::VertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 157 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::VertexNormals() const
```

Границы Ctags · строки 157–157

```
157 Возвращает m_normals
```

<a id="sym-486439"></a>

## Mesh::SetVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 160 · function

```
void Mesh::SetVertexNormals(Eigen::Matrix<T,3,-1> && vertexNormals)
```

AST · строки 160–160

```
160 Записывает в m_normals значение std::move(vertexNormals)
```

<a id="sym-486440"></a>

## Mesh::SetVertexNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 161 · function

```
void Mesh::SetVertexNormals(const Eigen::Matrix<T,3,-1> & vertexNormals)
```

Выполняет присваивание m_normals из vertexNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в m_normals значение vertexNormals
```

<a id="sym-486441"></a>

## Mesh::CalculateBorderVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 164 · prototype

```
std::vector<int> Mesh::CalculateBorderVertices() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487162)

Комментарий исходника

```
! @returns the border vertices of the mesh
```

<a id="sym-486442"></a>

## Mesh::HasTexcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 167 · function

```
bool Mesh::HasTexcoords() const
```

AST · строки 167–167

```
167 Возвращает m_texcoords.size() > 0
```

<a id="sym-486443"></a>

## Mesh::NumTexcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 169 · function

```
int Mesh::NumTexcoords() const
```

AST · строки 169–169

```
169 Возвращает int(m_texcoords.cols())
```

<a id="sym-486444"></a>

## Mesh::NumTexTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 170 · function

```
int Mesh::NumTexTriangles() const
```

AST · строки 170–170

```
170 Возвращает int(m_tex_tris.cols())
```

<a id="sym-486445"></a>

## Mesh::NumTexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 171 · function

```
int Mesh::NumTexQuads() const
```

AST · строки 171–171

```
171 Возвращает int(m_tex_quads.cols())
```

<a id="sym-486446"></a>

## Mesh::SetTexcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 174 · function

```
void Mesh::SetTexcoords(Eigen::Matrix<T,2,-1> && texcoords)
```

AST · строки 174–174

```
174 Записывает в m_texcoords значение std::move(texcoords)
```

<a id="sym-486447"></a>

## Mesh::SetTexcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 175 · function

```
void Mesh::SetTexcoords(const Eigen::Matrix<T,2,-1> & texcoords)
```

Выполняет присваивание m_texcoords из texcoords. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в m_texcoords значение texcoords
```

<a id="sym-486448"></a>

## Mesh::Texcoords

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 177 · function

```
const Eigen::Matrix<T,2,-1> & Mesh::Texcoords() const
```

Границы Ctags · строки 177–177

```
177 Возвращает m_texcoords
```

<a id="sym-486449"></a>

## Mesh::TexTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 179 · function

```
const Eigen::Matrix<int,3,-1> & Mesh::TexTriangles() const
```

Границы Ctags · строки 179–179

```
179 Возвращает m_tex_tris
```

<a id="sym-486450"></a>

## Mesh::SetTexTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 180 · function

```
void Mesh::SetTexTriangles(Eigen::Matrix<int,3,-1> && tris)
```

AST · строки 180–180

```
180 Записывает в m_tex_tris значение std::move(tris)
```

<a id="sym-486451"></a>

## Mesh::SetTexTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 181 · function

```
void Mesh::SetTexTriangles(const Eigen::Matrix<int,3,-1> & tris)
```

Выполняет присваивание m_tex_tris из tris. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в m_tex_tris значение tris
```

<a id="sym-486452"></a>

## Mesh::TexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 183 · function

```
const Eigen::Matrix<int,4,-1> & Mesh::TexQuads() const
```

Границы Ctags · строки 183–183

```
183 Возвращает m_tex_quads
```

<a id="sym-486453"></a>

## Mesh::SetTexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 184 · function

```
void Mesh::SetTexQuads(Eigen::Matrix<int,4,-1> && quads)
```

AST · строки 184–184

```
184 Записывает в m_tex_quads значение std::move(quads)
```

<a id="sym-486454"></a>

## Mesh::SetTexQuads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 185 · function

```
void Mesh::SetTexQuads(const Eigen::Matrix<int,4,-1> & quads)
```

Выполняет присваивание m_tex_quads из quads. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в m_tex_quads значение quads
```

<a id="sym-486455"></a>

## Mesh::GetEdges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 188 · prototype

```
std::vector<std::pair<int,int>> Mesh::GetEdges(const std::vector<int> & vIDs) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487164)

Комментарий исходника

```
! @returns all the edges of the mesh. If vIDs.size() > 0 then only edges which are part of vIDs are returned.
```

<a id="sym-486456"></a>

## Mesh::Cast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 191 · function

```
Mesh<S> Mesh::Cast() const
```

AST · строки 191–202

```
193 Объявляет — Mesh<S> other;
194 Вызывает other.SetVertices(m_vertices.template cast<S>())
195 Вызывает other.SetTriangles(m_tris)
196 Вызывает other.SetQuads(m_quads)
197 Вызывает other.SetVertexNormals(m_normals.template cast<S>())
198 Вызывает other.SetTexcoords(m_texcoords.template cast<S>())
199 Вызывает other.SetTexTriangles(m_tex_tris)
200 Вызывает other.SetTexQuads(m_tex_quads)
201 Возвращает other
```

<a id="sym-486457"></a>

## Mesh::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 209 · prototype

```
void Mesh::Resample(const std::vector<int> & newToOldMap)
```

[Разбор связанной реализации](symbols-0488.md#sym-487169)

Комментарий исходника

```
@brief Resample the mesh such that new vertex i will correspond to previous vertex newToOldMap[i]. In the current implementation texture coordinates and
texture faces are discarded.
@pre newToOldMap Each new vertex needs to point to an existing vertex, and it needs to be unique.
```

<a id="sym-486458"></a>

## Mesh::CalculateTriangleNormals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 212 · prototype

```
Eigen::Matrix<T,3,-1> Mesh::CalculateTriangleNormals() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487147)

Комментарий исходника

```
! Calculate and return the triangle normals
```

<a id="sym-486459"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 215 · prototype

```
void Mesh::Mask(const Eigen::VectorX<T> & mask)
```

[Разбор связанной реализации](symbols-0488.md#sym-487171)

Комментарий исходника

```
! Remove all triangles and quads where any vertex is mask[vID] = 0.
```

<a id="sym-486460"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Mesh.h, строка 218 · prototype

```
void Mesh::Mask(const std::vector<int> & vIDs)
```

[Разбор связанной реализации](symbols-0488.md#sym-487172)

Комментарий исходника

```
! Keep only triangles and quads that contain vIDs
```

<a id="sym-486461"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 26 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch()
```

[Разбор связанной реализации](symbols-0488.md#sym-487127)

<a id="sym-486462"></a>

## MeshCorrespondenceSearch::~MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 27 · prototype

```
MeshCorrespondenceSearch::~MeshCorrespondenceSearch()
```

[Разбор связанной реализации](symbols-0488.md#sym-487128)

<a id="sym-486463"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 28 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(MeshCorrespondenceSearch && o)
```

[Разбор связанной реализации](symbols-0488.md#sym-487129)

<a id="sym-486464"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 29 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(const MeshCorrespondenceSearch & o)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486465"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 30 · prototype

```
MeshCorrespondenceSearch & MeshCorrespondenceSearch::operator =(MeshCorrespondenceSearch && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-486466"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 31 · prototype

```
MeshCorrespondenceSearch & MeshCorrespondenceSearch::operator =(const MeshCorrespondenceSearch & o)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486467"></a>

## MeshCorrespondenceSearch::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 33 · prototype

```
void MeshCorrespondenceSearch::Init(const Mesh<T> & targetMesh)
```

[Разбор связанной реализации](symbols-0488.md#sym-487131)

<a id="sym-486468"></a>

## MeshCorrespondenceSearch::TargetWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 36 · prototype

```
const Eigen::Vector<T,-1> & MeshCorrespondenceSearch::TargetWeights() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487134)

Комментарий исходника

```
! @returns the target vertex weights, by default border vertices are zero, all others are one.
```

<a id="sym-486469"></a>

## MeshCorrespondenceSearch::SetTargetWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 42 · prototype

```
void MeshCorrespondenceSearch::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

[Разбор связанной реализации](symbols-0488.md#sym-487135)

Комментарий исходника

```
Set custom target vertex weights.
@pre @p targetWeights need to have the size of the number of vertices of the target mesh
```

<a id="sym-486470"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 44 · prototype

```
void MeshCorrespondenceSearch::Search(const Mesh<T> & srcMesh,Result & result,const Eigen::VectorX<T> * weights=nullptr,T normalIncompatibilityThreshold=T (0.5)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487136)

<a id="sym-486471"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 45 · prototype

```
void MeshCorrespondenceSearch::Search(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & srcNormals,Result & result,const Eigen::VectorX<T> * weights=nullptr,T normalIncompatibilityThreshold=T (0.5)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487137)

<a id="sym-486472"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 54 · prototype

```
BarycentricCoordinates<T,3> MeshCorrespondenceSearch::Search(const Eigen::Vector3<T> & pt) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487139)

Комментарий исходника

```
Search for the closest point on the target mesh and return them as barycentric coordinates.
```

<a id="sym-486473"></a>

## MeshSmoothing::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 15 · prototype

```
void MeshSmoothing::SetTopology(const Mesh<T> & mesh,T identityWeight=T (0.44),T step=T (0.5))
```

[Разбор связанной реализации](symbols-0487.md#sym-486476)

<a id="sym-486474"></a>

## MeshSmoothing::SetWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 16 · function

```
void MeshSmoothing::SetWeights(const Eigen::VectorX<T> & weights)
```

Выполняет присваивание m_weights из weights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в m_weights значение weights
```

<a id="sym-486475"></a>

## MeshSmoothing::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 18 · prototype

```
void MeshSmoothing::Apply(Eigen::Matrix<T,3,-1> & vertices,int iterations)
```

[Разбор связанной реализации](symbols-0487.md#sym-486477)

<a id="sym-486476"></a>

## MeshSmoothing::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 26 · function

```
void MeshSmoothing::SetTopology(const Mesh<T> & mesh,T identityWeight,T step)
```

AST · строки 26–53

```
28 Объявляет — const std::vector<std::pair<int, int>> edges = mesh.GetEdges({});
29 Объявляет — const std::vector<int> borderVertices = mesh.CalculateBorderVertices();
30 Объявляет — std::vector<bool> isBorder(mesh.NumVertices(), false);
31 Перебор — for (int vID : borderVertices)
31   Записывает в isBorder[vID] значение true
32 Объявляет — std::vector<std::vector<int>> adjacency(mesh.NumVertices());
34 Перебор — for (const auto& [vID1, vID2] : edges)
36   Если (!isBorder[vID1])
36     Вызывает adjacency[vID1].push_back(vID2)
37   Если (!isBorder[vID2])
37     Вызывает adjacency[vID2].push_back(vID1)
40 Записывает в m_smoothingMatrix значение Eigen::SparseMatrix<T, Eigen::RowMajor>(mesh.NumVertices(), mesh.NumVertices())
41 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
42 Цикл — for (int vID1 = 0; vID1 < mesh.NumVertices(); ++vID1)
44   Объявляет — float sum = (identityWeight + T(adjacency[vID1].size()));
45   Объявляет — float weight = T(1) / sum;
46   Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, identityWeight / sum * step + (T(1) - step)))
47   Перебор — for (int vID2 : adjacency[vID1])
49     Вызывает triplets.push_back(Eigen::Triplet<float>(vID1, vID2, weight * step))
52 Вызывает m_smoothingMatrix.setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-486477"></a>

## MeshSmoothing::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 56 · function

```
void MeshSmoothing::Apply(Eigen::Matrix<T,3,-1> & vertices,int iterations)
```

AST · строки 56–72

```
58 Объявляет — Eigen::Matrix<float, 3, -1> initVertices = vertices;
59 Объявляет — Eigen::Matrix<float, 3, -1> newVertices = vertices;
61 Цикл — for (int iter = 0; iter < iterations; ++iter)
64   Записывает в newVertices.noalias() значение vertices * m_smoothingMatrix.transpose()
65   Вызывает std::swap(newVertices, vertices)
68 Если (m_weights.size() == (int)vertices.cols())
70   Записывает в vertices.array() значение initVertices.array() + (vertices - initVertices).array().rowwise() * m_weights.array().transpose()
```

<a id="sym-486478"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–31

```
20 Объявляет — T l = (b - a).squaredNorm();
21 Если (l > 0)
23   Объявляет — T t = std::clamp<T>((query - a).dot(b - a) / l, 0, T(1));
24   Объявляет — Eigen::Vector3f pos = (T(1) - t) * a + t * b;
25   Возвращает { t, (query - pos).norm() }
27 Иначе
29   Возвращает { T(0), (query - a).norm() }
```

<a id="sym-486479"></a>

## MeanValueCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 35 · function

```
Eigen::Vector<T,C> MeanValueCoordinates(const Eigen::Vector3f & query,const Eigen::Matrix<T,3,C> & vertices)
```

AST · строки 35–76

```
37 Объявляет — auto safeTanHalf = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
52 Объявляет — Eigen::Vector<T, C> weights(vertices.cols());
53 Объявляет — Eigen::Vector<T, C> tanHalfs(vertices.cols());
54 Цикл — for (int c = 0; c < C; ++c)
56   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(c);
57   Объявляет — const Eigen::Vector3<T> v1 = vertices.col((c + 1) % vertices.cols());
58   Объявляет — T cosValue = (v0 - query).normalized().dot((v1 - query).normalized());
59   Записывает в tanHalfs[c] значение safeTanHalf(cosValue)
61 Цикл — for (int c = 0; c < C; ++c)
63   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(c);
64   Объявляет — const T dist = (query - v0).norm();
65   Если (dist == 0)
68     Вызывает weights.setZero()
69     Записывает в weights[c] значение T(1)
70     Возвращает weights
72   Объявляет — const T weight = (tanHalfs[c] + tanHalfs[(c + vertices.cols() - 1) % vertices.cols()]) / dist;
73   Записывает в weights[c] значение weight
75 Возвращает weights / weights.sum()
```

<a id="sym-486480"></a>

## MeanValueCoordinates::__anone935ff2b0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 37 · function

```
MeanValueCoordinates::__anone935ff2b0102(T cosAngle)
```

Лямбда AST · строки 37–50

```
37 Захват лямбды — []
38 Если (cosAngle >= 1)
40   Возвращает T(0)
42 Иначе
42   Если (cosAngle <= -1)
44     Возвращает T(1e6)
46   Иначе
48     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-486481"></a>

## MeanValueCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 80 · function

```
std::vector<T> MeanValueCoordinates(const Eigen::Vector3f & query,const std::vector<int> & indices,const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 80–128

```
82 Объявляет — auto safeTanHalf = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
97 Объявляет — const int C = (int)indices.size();
98 Объявляет — std::vector<T> weights(C);
99 Объявляет — std::vector<T> tanHalfs(C);
100 Цикл — for (int c = 0; c < C; ++c)
102   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(indices[c]);
103   Объявляет — const Eigen::Vector3<T> v1 = vertices.col(indices[(c + 1) % C]);
104   Объявляет — T cosValue = (v0 - query).normalized().dot((v1 - query).normalized());
105   Записывает в tanHalfs[c] значение safeTanHalf(cosValue)
107 Объявляет — float sum = 0;
108 Цикл — for (int c = 0; c < C; ++c)
110   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(indices[c]);
111   Объявляет — const T dist = (query - v0).norm();
112   Если (dist == 0)
114     Записывает в weights[c] значение T(1e9f)
116   Иначе
118     Объявляет — const T weight = (tanHalfs[c] + tanHalfs[(c + C - 1) % C]) / dist;
119     Записывает в weights[c] значение weight
121   Обновляет sum операцией += с weights[c]
123 Цикл — for (int c = 0; c < C; ++c)
125   Обновляет weights[c] операцией /= с sum
127 Возвращает weights
```

<a id="sym-486482"></a>

## MeanValueCoordinates::__anone935ff2b0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 82 · function

```
MeanValueCoordinates::__anone935ff2b0202(T cosAngle)
```

Лямбда AST · строки 82–95

```
82 Захват лямбды — []
83 Если (cosAngle >= 1)
85   Возвращает T(0)
87 Иначе
87   Если (cosAngle <= -1)
89     Возвращает T(1e6)
91   Иначе
93     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-486483"></a>

## FaceCoord::FaceCoord

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 142 · prototype

```
FaceCoord::FaceCoord()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486484"></a>

## FaceCoord::FaceCoord

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 143 · function

```
FaceCoord::FaceCoord(int vID)
```

AST · строки 143–143

```
143 Инициализирует — : indices(1, vID), weights(1, 1.0f), fixed(false)
143 Пустое тело функции.
```

<a id="sym-486485"></a>

## FaceCoord::operator !=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 145 · function

```
bool FaceCoord::operator !=(const FaceCoord & other) const
```

AST · строки 145–151

```
147 Возвращает (indices != other.indices) || (weights != other.weights) || (fixed != other.fixed)
```

<a id="sym-486486"></a>

## FaceCoord::operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 152 · function

```
bool FaceCoord::operator ==(const FaceCoord & other) const
```

AST · строки 152–155

```
154 Возвращает !(*this != other)
```

<a id="sym-486487"></a>

## FaceCoord::IsSamePosition

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 157 · function

```
bool FaceCoord::IsSamePosition(const FaceCoord & other) const
```

AST · строки 157–161

```
159 Возвращает (indices == other.indices) && (weights == other.weights)
```

<a id="sym-486488"></a>

## FaceCoord::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 163 · function

```
bool FaceCoord::IsValid() const
```

AST · строки 163–163

```
163 Возвращает (indices.size() > 0) && (indices.size() == weights.size())
```

<a id="sym-486489"></a>

## FaceCoord::IsVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 164 · function

```
bool FaceCoord::IsVertex() const
```

AST · строки 164–164

```
164 Возвращает indices.size() == 1
```

<a id="sym-486490"></a>

## FaceCoord::IsEdge

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 165 · function

```
bool FaceCoord::IsEdge() const
```

AST · строки 165–165

```
165 Возвращает indices.size() == 2
```

<a id="sym-486491"></a>

## FaceCoord::IsTriangle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 166 · function

```
bool FaceCoord::IsTriangle() const
```

AST · строки 166–166

```
166 Возвращает indices.size() == 3
```

<a id="sym-486492"></a>

## FaceCoord::IsQuad

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 167 · function

```
bool FaceCoord::IsQuad() const
```

AST · строки 167–167

```
167 Возвращает indices.size() == 4
```

<a id="sym-486493"></a>

## FaceCoord::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 169 · function

```
Eigen::Vector3f FaceCoord::Evaluate(const Eigen::Matrix<float,3,-1> & vertices) const
```

AST · строки 169–178

```
171 Если (!IsValid())
171   Возвращает Eigen::Vector3f::Zero()
172 Объявляет — Eigen::Vector3f result = vertices.col(indices[0]) * weights[0];
173 Цикл — for (size_t i = 1; i < indices.size(); ++i)
175   Обновляет result операцией += с vertices.col(indices[i]) * weights[i]
177 Возвращает result
```

<a id="sym-486494"></a>

## FaceCoord::ClosestVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 180 · function

```
int FaceCoord::ClosestVertex(const Eigen::Matrix<float,3,-1> & vertices) const
```

AST · строки 180–195

```
182 Объявляет — const Eigen::Vector3f pos = Evaluate(vertices);
183 Объявляет — int best = 0;
184 Объявляет — float bestDist = (pos - vertices.col(indices[0])).norm();
185 Цикл — for (int k = 1; k < (int)indices.size(); ++k)
187   Объявляет — float dist = (pos - vertices.col(indices[k])).norm();
188   Если (dist < bestDist)
190     Записывает в bestDist значение dist
191     Записывает в best значение k
194 Возвращает indices[best]
```

<a id="sym-486495"></a>

## ContourCorrespondence::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 206 · function

```
bool ContourCorrespondence::IsValid() const
```

AST · строки 206–206

```
206 Возвращает (segment >= 0)
```

<a id="sym-486496"></a>

## MeshTools::MeshTools

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 221 · prototype

```
MeshTools::MeshTools()
```

[Разбор связанной реализации](symbols-0488.md#sym-487177)

<a id="sym-486497"></a>

## MeshTools::~MeshTools

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 222 · prototype

```
MeshTools::~MeshTools()
```

[Разбор связанной реализации](symbols-0488.md#sym-487178)

<a id="sym-486498"></a>

## MeshTools::Select

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 225 · prototype

```
std::pair<int,FaceCoord> MeshTools::Select(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,FaceCoord::Type type,float threshold=1e-1f)
```

[Разбор связанной реализации](symbols-0488.md#sym-487184)

Комментарий исходника

```
! Get the mesh selection (vertex, edge, face) based on a query point @p query
```

<a id="sym-486499"></a>

## MeshTools::ShortestPath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 232 · prototype

```
std::vector<FaceCoord> MeshTools::ShortestPath(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,FaceCoord startCoord,FaceCoord endCoord)
```

[Разбор связанной реализации](symbols-0488.md#sym-487185)

Комментарий исходника

```
! Calculate the shortest path between @p startVertexID and @p endVertexID
```

<a id="sym-486500"></a>

## MeshTools::GeodesicDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 235 · prototype

```
std::vector<std::pair<float,int>> MeshTools::GeodesicDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & rootCoord,float radius)
```

[Разбор связанной реализации](symbols-0488.md#sym-487187)

Комментарий исходника

```
! Calculate the approximate geodesic distance for all mesh vertices from @p rootCoord up to @p radius
```

<a id="sym-486501"></a>

## MeshTools::EuclideanDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 238 · prototype

```
std::vector<std::pair<float,int>> MeshTools::EuclideanDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,float radius)
```

[Разбор связанной реализации](symbols-0488.md#sym-487186)

Комментарий исходника

```
! Calculate the approximate euclidean distance for all mesh vertices from @p rootCoord up to @p radius
```

<a id="sym-486502"></a>

## MeshTools::ClosestFaceCoord

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 241 · prototype

```
FaceCoord MeshTools::ClosestFaceCoord(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,const FaceCoord & initCoord,std::vector<FaceCoord> * path=nullptr)
```

[Разбор связанной реализации](symbols-0488.md#sym-487188)

Комментарий исходника

```
! Find closest facecoord on the mesh to a target position using a walk over the mesh faces
```

<a id="sym-486503"></a>

## MeshTools::CalculateLineLength

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 244 · prototype

```
std::vector<float> MeshTools::CalculateLineLength(const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487189)

Комментарий исходника

```
! Calculate the length of the line
```

<a id="sym-486504"></a>

## MeshTools::CalculateClosestCorrespondences

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 247 · prototype

```
std::vector<ContourCorrespondence> MeshTools::CalculateClosestCorrespondences(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords,float maxRadius)
```

[Разбор связанной реализации](symbols-0488.md#sym-487190)

Комментарий исходника

```
! calculate for every vertex of @p mesh the closest correspondence to the contour defined by @p coords
```

<a id="sym-486505"></a>

## MeshTools::RefineContour

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 250 · prototype

```
Contour MeshTools::RefineContour(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Contour & contour,const ContourRefinementOptions & options)
```

[Разбор связанной реализации](symbols-0488.md#sym-487192)

Комментарий исходника

```
! Refine contour
```

<a id="sym-486506"></a>

## MeshTools::TopologicalSymmetry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 253 · prototype

```
std::vector<int> MeshTools::TopologicalSymmetry(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & coord)
```

[Разбор связанной реализации](symbols-0488.md#sym-487193)

Комментарий исходника

```
! Get topologyical symmetry based on a selected edge
```

<a id="sym-486507"></a>

## MeshTools::Prepare

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 256 · prototype

```
void MeshTools::Prepare(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh)
```

[Разбор связанной реализации](symbols-0488.md#sym-487179)

<a id="sym-486508"></a>

## MeshTools::PrepareHalfEdgeTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 257 · prototype

```
void MeshTools::PrepareHalfEdgeTopology()
```

[Разбор связанной реализации](symbols-0488.md#sym-487180)

<a id="sym-486509"></a>

## MeshTools::PrepareKdTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 258 · prototype

```
void MeshTools::PrepareKdTree()
```

[Разбор связанной реализации](symbols-0488.md#sym-487181)

<a id="sym-486510"></a>

## MeshTools::PrepareAabbTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 259 · prototype

```
void MeshTools::PrepareAabbTree()
```

[Разбор связанной реализации](symbols-0488.md#sym-487182)

<a id="sym-486511"></a>

## MeshTools::PrepareEdgesMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MeshTools.h, строка 260 · prototype

```
void MeshTools::PrepareEdgesMap(bool withDiagonals)
```

[Разбор связанной реализации](symbols-0488.md#sym-487183)

<a id="sym-486512"></a>

## MetaShapeCamera::MetaShapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 39 · function

```
MetaShapeCamera::MetaShapeCamera()
```

AST · строки 39–45

```
39 Инициализирует — : Camera<T>() , m_radialDistortion(0, 0, 0, 0) , m_tangentialDistortion(0, 0, 0, 0) , m_skew(0, 0) , m_sensorID(-1) , m_cameraID(-1)
45 Пустое тело функции.
```

<a id="sym-486513"></a>

## MetaShapeCamera::~MetaShapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 47 · prototype

```
MetaShapeCamera::~MetaShapeCamera()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486514"></a>

## MetaShapeCamera::RadialDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 49 · function

```
const Eigen::Vector<T,4> & MetaShapeCamera::RadialDistortion() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_radialDistortion
```

<a id="sym-486515"></a>

## MetaShapeCamera::SetRadialDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 50 · function

```
void MetaShapeCamera::SetRadialDistortion(const Eigen::Vector<T,4> & radialDistortion)
```

Выполняет присваивание m_radialDistortion из radialDistortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в m_radialDistortion значение radialDistortion
```

<a id="sym-486516"></a>

## MetaShapeCamera::TangentialDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 52 · function

```
const Eigen::Vector<T,4> & MetaShapeCamera::TangentialDistortion() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_tangentialDistortion
```

<a id="sym-486517"></a>

## MetaShapeCamera::SetTangentialDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 53 · function

```
void MetaShapeCamera::SetTangentialDistortion(const Eigen::Vector<T,4> & tangentialDistortion)
```

Выполняет присваивание m_tangentialDistortion из tangentialDistortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в m_tangentialDistortion значение tangentialDistortion
```

<a id="sym-486518"></a>

## MetaShapeCamera::Skew

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 55 · function

```
const Eigen::Vector<T,2> & MetaShapeCamera::Skew() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_skew
```

<a id="sym-486519"></a>

## MetaShapeCamera::SetSkew

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 56 · function

```
void MetaShapeCamera::SetSkew(const Eigen::Vector<T,2> & skew)
```

Выполняет присваивание m_skew из skew. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в m_skew значение skew
```

<a id="sym-486520"></a>

## MetaShapeCamera::SensorID

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 58 · function

```
int MetaShapeCamera::SensorID() const
```

AST · строки 58–58

```
58 Возвращает m_sensorID
```

<a id="sym-486521"></a>

## MetaShapeCamera::SetSensorID

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 59 · function

```
void MetaShapeCamera::SetSensorID(int id)
```

Выполняет присваивание m_sensorID из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в m_sensorID значение id
```

<a id="sym-486522"></a>

## MetaShapeCamera::CameraID

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 61 · function

```
int MetaShapeCamera::CameraID() const
```

AST · строки 61–61

```
61 Возвращает m_cameraID
```

<a id="sym-486523"></a>

## MetaShapeCamera::SetCameraID

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 62 · function

```
void MetaShapeCamera::SetCameraID(int id)
```

Выполняет присваивание m_cameraID из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в m_cameraID значение id
```

<a id="sym-486524"></a>

## MetaShapeCamera::Distort

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 65 · function

```
Eigen::Vector2<T> MetaShapeCamera::Distort(const Eigen::Vector2<T> & pix) const
```

AST · строки 65–90

```
67 Объявляет — const Eigen::Vector3<T> pt = Camera<T>::ToImagePlane(pix);
68 Объявляет — const T x = pt[0];
69 Объявляет — const T y = pt[1];
70 Объявляет — const T r2 = x * x + y * y;
71 Объявляет — const T r4 = r2 * r2;
72 Объявляет — const T r6 = r4 * r2;
73 Объявляет — const T r8 = r4 * r4;
74 Объявляет — const T K1 = m_radialDistortion[0];
75 Объявляет — const T K2 = m_radialDistortion[1];
76 Объявляет — const T K3 = m_radialDistortion[2];
77 Объявляет — const T K4 = m_radialDistortion[3];
78 Объявляет — const T P1 = m_tangentialDistortion[0];
79 Объявляет — const T P2 = m_tangentialDistortion[1];
80 Объявляет — const T P3 = m_tangentialDistortion[2];
81 Объявляет — const T P4 = m_tangentialDistortion[3];
82 Объявляет — const T radial = (T(1) + K1 * r2 + K2 * r4 + K3 * r6 + K4 * r8);
83 Объявляет — const T tangentialX = P1 * (r2 + 2 * x * x) + 2 * P2 * x * y;
84 Объявляет — const T tangentialY = P2 * (r2 + 2 * y * y) + 2 * P1 * x * y;
85 Объявляет — const T xdash = x * radial + tangentialX * (T(1) + P3 * r2 + P4 * r4);
86 Объявляет — const T ydash = y * radial + tangentialY * (T(1) + P3 * r2 + P4 * r4);
87 Объявляет — const T u = (Camera<T>::Intrinsics()(0, 0) + m_skew[0]) * xdash + m_skew[1] * ydash + Camera<T>::Intrinsics()(0, 2);
88 Объявляет — const T v = Camera<T>::Intrinsics()(1, 1) * ydash + Camera<T>::Intrinsics()(1, 2);
89 Возвращает Eigen::Vector2<T>(u, v)
```

<a id="sym-486525"></a>

## MetaShapeCamera::Undistort

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 93 · function

```
Eigen::Vector2<T> MetaShapeCamera::Undistort(const Eigen::Vector2<T> & pix,T eps=T (1e-6),int maxIter=100) const
```

AST · строки 93–127

```
95 Объявляет — const T ydash = (pix[1] - Camera<T>::Intrinsics()(1, 2)) / Camera<T>::Intrinsics()(1, 1);
96 Объявляет — const T xdash = (pix[0] - Camera<T>::Intrinsics()(0, 2) - m_skew[1] * ydash) / (Camera<T>::Intrinsics()(0, 0) + m_skew[0]);
97 Объявляет — Eigen::Vector2<T> curr(xdash, ydash);
98 Объявляет — Eigen::Vector2<T> next = curr;
99 Объявляет — int iter = 0;
100 Тело цикла — do
102   Записывает в curr значение next
103   Объявляет — const T x = curr[0];
104   Объявляет — const T y = curr[1];
105   Объявляет — const T r2 = x * x + y * y;
106   Объявляет — const T r4 = r2 * r2;
107   Объявляет — const T r6 = r4 * r2;
108   Объявляет — const T r8 = r4 * r4;
109   Объявляет — const T K1 = m_radialDistortion[0];
110   Объявляет — const T K2 = m_radialDistortion[1];
111   Объявляет — const T K3 = m_radialDistortion[2];
112   Объявляет — const T K4 = m_radialDistortion[3];
113   Объявляет — const T P1 = m_tangentialDistortion[0];
114   Объявляет — const T P2 = m_tangentialDistortion[1];
115   Объявляет — const T P3 = m_tangentialDistortion[2];
116   Объявляет — const T P4 = m_tangentialDistortion[3];
117   Объявляет — const T radial = (T(1) + K1 * r2 + K2 * r4 + K3 * r6 + K4 * r8);
118   Объявляет — const T tangentialX = P1 * (r2 + T(2) * x * x) + T(2) * P2 * x * y;
119   Объявляет — const T tangentialY = P2 * (r2 + T(2) * y * y) + T(2) * P1 * x * y;
120   Записывает в next[0] значение (xdash - tangentialX * (T(1) + P3 * r2 + P4 * r4)) / radial
121   Записывает в next[1] значение (ydash - tangentialY * (T(1) + P3 * r2 + P4 * r4)) / radial
100 Условие продолжения — ((curr - next).norm() > eps && iter++ < maxIter)
124 Записывает в curr значение next
126 Возвращает Camera<T>::Project(Eigen::Vector3<T>(curr[0], curr[1], T(1)), /*withExtrinsics=*/false)
```

<a id="sym-486526"></a>

## MultiCameraSetup::MultiCameraSetup

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 19 · prototype

```
MultiCameraSetup::MultiCameraSetup()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486527"></a>

## MultiCameraSetup::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 21 · function

```
void MultiCameraSetup::Init(const std::vector<MetaShapeCamera<float>> & cameras)
```

AST · строки 21–30

```
23 Вызывает m_cameraMap.clear()
24 Вызывает m_cameraNames.clear()
25 Перебор — for (const MetaShapeCamera<float>& camera : cameras)
27   Вызывает m_cameraNames.push_back(camera.Label())
28   Записывает в m_cameraMap[camera.Label()] значение camera
```

<a id="sym-486528"></a>

## MultiCameraSetup::SetCameraRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 32 · function

```
void MultiCameraSetup::SetCameraRanges(const std::map<std::string,std::pair<T,T>> & cameraRanges)
```

AST · строки 32–38

```
34 Перебор — for (const auto& [cameraName, range] : cameraRanges)
36   Вызывает SetCameraRange(cameraName, range)
```

<a id="sym-486529"></a>

## MultiCameraSetup::SetCameraRange

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 40 · function

```
void MultiCameraSetup::SetCameraRange(const std::string & cameraName,const std::pair<T,T> & cameraRange)
```

AST · строки 40–47

```
42 Если (!HasCamera(cameraName))
44   Вызывает CARBON_CRITICAL("cannot set camera range as there is no camera {}", cameraName)
46 Записывает в m_cameraRanges[cameraName] значение cameraRange
```

<a id="sym-486530"></a>

## MultiCameraSetup::GetCameraNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 49 · function

```
const std::vector<std::string> & MultiCameraSetup::GetCameraNames() const
```

Границы Ctags · строки 49–52

```
51 Возвращает m_cameraNames
```

<a id="sym-486531"></a>

## MultiCameraSetup::GetCamerasAsVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 54 · function

```
std::vector<MetaShapeCamera<T>> MultiCameraSetup::GetCamerasAsVector() const
```

AST · строки 54–62

```
56 Объявляет — std::vector<MetaShapeCamera<float>> cameras;
57 Перебор — for (const auto& [_, camera] : m_cameraMap)
59   Вызывает cameras.push_back(camera)
61 Возвращает cameras
```

<a id="sym-486532"></a>

## MultiCameraSetup::HasCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 64 · function

```
bool MultiCameraSetup::HasCamera(const std::string & name) const
```

AST · строки 64–64

```
64 Возвращает (m_cameraMap.find(name) != m_cameraMap.end())
```

<a id="sym-486533"></a>

## MultiCameraSetup::GetCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 66 · function

```
const MetaShapeCamera<T> & MultiCameraSetup::GetCamera(const std::string & name) const
```

Границы Ctags · строки 66–77

```
68 Объявляет — auto it = m_cameraMap.find(name);
69 Если (it != m_cameraMap.end())
71   Возвращает it->second
73 Иначе
75   Вызывает CARBON_CRITICAL("No camera {} in multi camera setup", name)
```

<a id="sym-486534"></a>

## MultiCameraSetup::GetCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 79 · function

```
const std::map<std::string,MetaShapeCamera<T>> & MultiCameraSetup::GetCameras() const
```

Границы Ctags · строки 79–79

```
79 Возвращает m_cameraMap
```

<a id="sym-486535"></a>

## MultiCameraSetup::HasCameraRange

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 81 · function

```
bool MultiCameraSetup::HasCameraRange(const std::string & name) const
```

AST · строки 81–81

```
81 Возвращает (m_cameraRanges.find(name) != m_cameraRanges.end())
```

<a id="sym-486536"></a>

## MultiCameraSetup::GetCameraRange

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 83 · function

```
const std::pair<T,T> & MultiCameraSetup::GetCameraRange(const std::string & name) const
```

Границы Ctags · строки 83–94

```
85 Объявляет — auto it = m_cameraRanges.find(name);
86 Если (it != m_cameraRanges.end())
88   Возвращает it->second
90 Иначе
92   Вызывает CARBON_CRITICAL("No range for camera {} in multi camera setup", name)
```

<a id="sym-486537"></a>

## MultiCameraSetup::GetCameraRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 96 · function

```
const std::map<std::string,std::pair<T,T>> & MultiCameraSetup::GetCameraRanges() const
```

Границы Ctags · строки 96–96

```
96 Возвращает m_cameraRanges
```

<a id="sym-486538"></a>

## MultiCameraSetup::ScaleCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 98 · function

```
void MultiCameraSetup::ScaleCameras(T scale)
```

AST · строки 98–116

```
100 Обновляет m_originalCamerasToCurrentCamerasScale операцией *= с scale
103 Перебор — for (auto&& [_, camera] : m_cameraMap)
105   Объявляет — Affine<float, 3, 3> extrinsics = camera.Extrinsics();
106   Вызывает extrinsics.SetTranslation(scale * extrinsics.Translation())
107   Вызывает camera.SetExtrinsics(extrinsics)
111 Перебор — for (auto&& [_, cameraRange] : m_cameraRanges)
113   Обновляет cameraRange.first операцией *= с scale
114   Обновляет cameraRange.second операцией *= с scale
```

<a id="sym-486539"></a>

## MultiCameraSetup::GetScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 118 · function

```
T MultiCameraSetup::GetScale() const
```

AST · строки 118–118

```
118 Возвращает m_originalCamerasToCurrentCamerasScale
```

<a id="sym-486540"></a>

## MultiCameraTriangulation::SetCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 26 · function

```
void MultiCameraTriangulation::SetCameras(const std::vector<Camera<T>> & cameras)
```

AST · строки 26–38

```
28 Если (cameras.size() < 2)
30   Вызывает CARBON_CRITICAL("multi camera triangulation requires at least 2 cameras")
32 Записывает в m_cameras значение cameras
33 Вызывает m_Ps.clear()
34 Перебор — for (const Camera<T>& cam : cameras)
36   Вызывает m_Ps.push_back(cam.Intrinsics() * cam.Extrinsics().Matrix().block(0, 0, 3, 4))
```

<a id="sym-486541"></a>

## MultiCameraTriangulation::Triangulate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 40 · function

```
Eigen::Vector3<T> MultiCameraTriangulation::Triangulate(const std::vector<Eigen::Vector2<T>> & pixels) const
```

AST · строки 40–58

```
42 Если (pixels.size() != m_Ps.size())
44   Вызывает CARBON_CRITICAL("size of pixels/confidences need to match the number of cameras in multicamera triangulation")
48 Объявляет — Eigen::Matrix<T, -1, -1> A(2 * m_Ps.size(), 4);
49 Вызывает A.setZero()
50 Цикл — for (int i = 0; i < int(m_Ps.size()); i++)
52   Записывает в A.row(2 * i + 0) значение pixels[i][1] * m_Ps[i].row(2) - m_Ps[i].row(1)
53   Записывает в A.row(2 * i + 1) значение m_Ps[i].row(0) - pixels[i][0] * m_Ps[i].row(2)
55 Объявляет — const Eigen::JacobiSVD<Eigen::MatrixX<T>> svd(A, Eigen::ComputeThinU | Eigen::ComputeThinV);
56 Объявляет — Eigen::Vector4<T> result = svd.matrixV().col(3);
57 Возвращает result.template head<3>() / result[3]
```

<a id="sym-486542"></a>

## MultiCameraTriangulation::TriangulateNonlinear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 60 · function

```
Eigen::Vector3<T> MultiCameraTriangulation::TriangulateNonlinear(const Eigen::Vector3<T> & initial,const std::vector<Eigen::Vector2<T>> & pixels,const std::vector<T> & confidences) const
```

AST · строки 60–86

```
63 Если ((pixels.size() != confidences.size()) || (pixels.size() != m_cameras.size()))
65   Вызывает CARBON_CRITICAL("size of pixels/confidences need to match the number of cameras in multicamera triangulation")
67 Объявляет — MatrixVariable<T, 3, -1> var(3, 1);
68 Вызывает var.Set(initial)
70 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; DiffDataMatrix<T, 3, -1> center = var.EvaluateMatrix(context); for (int i = 0; i < int(m_cameras.size()); i++) { DiffDataMatrix<T, 2, 1> projection = m_cameras[i].Project(center, /*withExtrinsics=*/true); DiffDataMatrix<T, 2, 1> diff = projection - DiffDataMatrix<T, 2, 1>(pixels[i]); cost.Add(std::move(diff), confidences[i]); } return cost.CostToDiffData(); };
83 Объявляет — GaussNewtonSolver<T> solver;
84 Вызывает solver.Solve(evaluationFunction, /*iterations=*/30)
85 Возвращает var.Matrix()
```

<a id="sym-486543"></a>

## MultiCameraTriangulation::TriangulateNonlinear::__anone9bfcea20102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 70 · function

```
MultiCameraTriangulation::TriangulateNonlinear::__anone9bfcea20102(Context<T>* context)
```

Лямбда AST · строки 70–81

```
70 Захват лямбды — [&]
71 Объявляет — Cost<T> cost;
72 Объявляет — DiffDataMatrix<T, 3, -1> center = var.EvaluateMatrix(context);
74 Цикл — for (int i = 0; i < int(m_cameras.size()); i++)
76   Объявляет — DiffDataMatrix<T, 2, 1> projection = m_cameras[i].Project(center, /*withExtrinsics=*/true);
77   Объявляет — DiffDataMatrix<T, 2, 1> diff = projection - DiffDataMatrix<T, 2, 1>(pixels[i]);
78   Вызывает cost.Add(std::move(diff), confidences[i])
80 Возвращает cost.CostToDiffData()
```

<a id="sym-486544"></a>

## PCAHelper::NumberOfModes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 27 · function

```
int PCAHelper::NumberOfModes(const Eigen::VectorX<T> & stds,const T maxVariance,const int maxModes,bool verbose=false)
```

AST · строки 27–67

```
29 Объявляет — Eigen::VectorX<T> accumulatedVariance = Eigen::VectorX<T>::Zero(stds.size());
30 Объявляет — T totalVariance = 0;
31 Цикл — for (int i = 0; i < int(stds.size()); i++)
33   Объявляет — const T variance = stds[i] * stds[i];
34   Обновляет totalVariance операцией += с variance
35   Записывает в accumulatedVariance[i] значение totalVariance
37 Объявляет — int numModes = 1;
38 Цикл — for (int i = 0; i < int(stds.size()); i++)
40   Объявляет — const T variance = stds[i] * stds[i];
41   Если ((accumulatedVariance[i] / totalVariance < maxVariance) && (numModes < int(stds.size())))
43     Операция — numModes++
45   Если (verbose)
47     Вызывает LOG_VERBOSE("std/variance {}: {}/{} => {} ({})", i, stds[i], variance, variance / totalVariance, accumulatedVariance[i] / totalVariance)
50 Если ((maxModes > 0) && (numModes > maxModes))
52   Если (verbose)
54     Вызывает LOG_VERBOSE("restricting pca to {} modes, and {} variance.", maxModes, accumulatedVariance[maxModes - 1] / totalVariance)
56   Записывает в numModes значение maxModes
58 Иначе
60   Если (verbose)
62     Вызывает LOG_VERBOSE("use {} out {} modes", numModes, int(stds.size()))
66 Возвращает numModes
```

<a id="sym-486545"></a>

## PCAHelper::NumSamples

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 71 · function

```
int PCAHelper::NumSamples(const Eigen::Matrix<T,-1,-1,MatOrder> & dataMatrix,const DataOrder dataOrder)
```

AST · строки 71–81

```
73 Если (dataOrder == DataOrder::ColsAreExamples)
75   Возвращает (int)dataMatrix.cols()
77 Иначе
79   Возвращает (int)dataMatrix.rows()
```

<a id="sym-486546"></a>

## PCAHelper::MeanCenterData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 85 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1,MatOrder>> PCAHelper::MeanCenterData(const Eigen::Matrix<T,-1,-1,MatOrder> & dataMatrix,const DataOrder dataOrder)
```

AST · строки 85–100

```
87 Объявляет — Eigen::VectorX<T> mean;
88 Объявляет — Eigen::Matrix<T, -1, -1, MatOrder> meanCenteredDataMatrix;
89 Если (dataOrder == DataOrder::ColsAreExamples)
91   Записывает в mean значение dataMatrix.rowwise().mean()
92   Записывает в meanCenteredDataMatrix значение dataMatrix.colwise() - mean
94 Иначе
96   Записывает в mean значение dataMatrix.colwise().mean()
97   Записывает в meanCenteredDataMatrix значение dataMatrix.rowwise() - mean.transpose()
99 Возвращает { std::move(mean), std::move(meanCenteredDataMatrix) }
```

<a id="sym-486547"></a>

## PCAHelper::MakeModesDeterministic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 104 · function

```
void PCAHelper::MakeModesDeterministic(Eigen::Matrix<T,-1,-1,MatOrder> & modes)
```

AST · строки 104–116

```
106 Объявляет — Eigen::Matrix<T, -1, -1, MatOrder> absModes = modes.array().abs();
107 Цикл — for (int c = 0; c < absModes.cols(); c++)
109   Объявляет — int i = 0;
110   Вызывает absModes.col(c).maxCoeff(&i)
111   Если (modes.col(c)(i) < 0)
113     Обновляет modes.col(c) операцией *= с -T(1.0f)
```

<a id="sym-486548"></a>

## EigPCA::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 130 · function

```
void EigPCA::Create(const Eigen::Matrix<T,-1,-1,MatOrderInput> & dataMatrix,const DataOrder & dataOrder,const T varianceToKeep,const int maxModes=0,bool verbose=false)
```

AST · строки 130–185

```
136 Объявляет — Eigen::Matrix<T, -1, -1, MatOrderInput> meanCenteredDataMatrix;
137 Записывает в std::tie(mean, meanCenteredDataMatrix) значение PCAHelper::MeanCenterData<T, MatOrderInput>(dataMatrix, dataOrder)
138 Объявляет — const int numSamples = PCAHelper::NumSamples<T, MatOrderInput>(dataMatrix, dataOrder);
140 Обновляет meanCenteredDataMatrix операцией /= с sqrt(T(numSamples - 1))
143 Объявляет — const int minSize = std::min((int)dataMatrix.rows(), (int)dataMatrix.cols());
144 Объявляет — Eigen::Matrix<T, -1, -1> AtA = Eigen::Matrix<T, -1, -1, MatOrderInput>::Zero(minSize, minSize);
145 Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
147   Записывает в AtA.template triangularView<Eigen::Lower>() значение meanCenteredDataMatrix.transpose() * meanCenteredDataMatrix
149 Иначе
151   Записывает в AtA.template triangularView<Eigen::Lower>() значение meanCenteredDataMatrix * meanCenteredDataMatrix.transpose()
155 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::Matrix<T, -1, -1>> eig(AtA);
156 Объявляет — const Eigen::VectorX<T> stds = eig.eigenvalues().reverse().cwiseMax(Eigen::VectorX<T>::Zero(minSize)).cwiseSqrt();
157 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes, verbose);
159 Если (dataOrder == DataOrder::ColsAreExamples)
161   Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
163     Записывает в modes значение (meanCenteredDataMatrix * eig.eigenvectors().rightCols(numModes)).rowwise().reverse()
165   Иначе
167     Записывает в modes значение eig.eigenvectors().rightCols(numModes).rowwise().reverse()
168     Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
171 Иначе
173   Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
175     Записывает в modes значение eig.eigenvectors().rightCols(numModes).rowwise().reverse()
176     Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
178   Иначе
180     Записывает в modes значение (meanCenteredDataMatrix.transpose() * eig.eigenvectors().rightCols(numModes)).rowwise().reverse()
184 Вызывает PCAHelper::MakeModesDeterministic<T, MatOrder>(modes)
```

<a id="sym-486549"></a>

## SvdPCA::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 199 · function

```
void SvdPCA::Create(const Eigen::Matrix<T,-1,-1,MatOrderInput> & dataMatrix,const DataOrder & dataOrder,const T varianceToKeep,const int maxModes=0,bool verbose=false)
```

AST · строки 199–226

```
205 Объявляет — Eigen::Matrix<T, -1, -1, MatOrderInput> meanCenteredDataMatrix;
206 Записывает в std::tie(mean, meanCenteredDataMatrix) значение PCAHelper::MeanCenterData<T, MatOrderInput>(dataMatrix, dataOrder)
207 Объявляет — const int numSamples = PCAHelper::NumSamples<T, MatOrderInput>(dataMatrix, dataOrder);
209 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
210 Объявляет — const Eigen::Vector<T, -1> stds = svd.singularValues() / sqrt(T(numSamples - 1));
211 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes, verbose);
213 Если (dataOrder == DataOrder::ColsAreExamples)
215   Записывает в modes значение svd.matrixU().leftCols(numModes)
217 Иначе
219   Записывает в modes значение svd.matrixV().leftCols(numModes)
223 Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
225 Вызывает PCAHelper::MakeModesDeterministic<T, MatOrder>(modes)
```

<a id="sym-486550"></a>

## CreatePCAWithMeanCenteredData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 235 · function

```
Eigen::Matrix<T,-1,-1> CreatePCAWithMeanCenteredData(const Eigen::Matrix<T,-1,-1> & meanCenteredDataMatrix,const T varianceToKeep,const int maxModes=0)
```

AST · строки 235–247

```
237 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
238 Объявляет — const Eigen::Vector<T, -1> stds = svd.singularValues() / sqrt(T(meanCenteredDataMatrix.rows() - 1));
239 Объявляет — Eigen::Matrix<T, -1, -1> modes = svd.matrixV();
240 Цикл — for (int i = 0; i < stds.size(); i++)
242   Обновляет modes.col(i) операцией *= с stds[i]
245 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes);
246 Возвращает modes.leftCols(numModes)
```

<a id="sym-486551"></a>

## CreatePCA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 255 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> CreatePCA(const Eigen::Matrix<T,-1,-1> & dataMatrix,const T varianceToKeep,const int maxModes=0)
```

AST · строки 255–260

```
257 Объявляет — const Eigen::VectorX<T> mean = dataMatrix.colwise().mean();
258 Объявляет — const Eigen::Matrix<T, -1, -1> meanCenteredDataMatrix = dataMatrix.rowwise() - mean.transpose();
259 Возвращает { mean, CreatePCAWithMeanCenteredData<T>(meanCenteredDataMatrix, varianceToKeep, maxModes) }
```

<a id="sym-486552"></a>

## PrepareRegionPCAData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 273 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> PrepareRegionPCAData(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const std::vector<std::pair<int,T>> & vertexWeights,const bool premultiplyWeight)
```

AST · строки 273–317

```
277 Объявляет — const int numVerticesInRegion = int(vertexWeights.size());
278 Объявляет — const int numShapes = int(meshes.size());
279 Объявляет — const int numDimensions = int(meshes[0].rows());
283 Объявляет — Eigen::Matrix<T, -1, -1> regionShapeMatrix = Eigen::Matrix<T, -1, -1>::Zero(numShapes, numDimensions * numVerticesInRegion);
284 Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
286   Объявляет — const int vertexIndex = vertexWeights[j].first;
287   Цикл — for (int i = 0; i < numShapes; i++)
289     Цикл — for (int k = 0; k < numDimensions; k++)
291       Записывает в regionShapeMatrix(i, numDimensions * j + k) значение (meshes[i](k, vertexIndex))
297 Объявляет — const Eigen::VectorX<T> mean = regionShapeMatrix.colwise().mean().transpose();
298 Обновляет regionShapeMatrix.rowwise() операцией -= с mean.transpose()
301 Если (premultiplyWeight)
303   Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
305     Объявляет — const T weight = vertexWeights[j].second;
306     Цикл — for (int i = 0; i < numShapes; i++)
308       Цикл — for (int k = 0; k < numDimensions; k++)
310         Обновляет regionShapeMatrix(i, numDimensions * j + k) операцией *= с weight
316 Возвращает { mean, regionShapeMatrix }
```

<a id="sym-486553"></a>

## PrepareRegionPCAData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 320 · function

```
Eigen::Matrix<T,-1,-1> PrepareRegionPCAData(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const Eigen::Matrix<T,D,-1> & mean,const std::vector<std::pair<int,T>> & vertexWeights,const bool premultiplyWeight)
```

AST · строки 320–365

```
325 Объявляет — const int numVerticesInRegion = int(vertexWeights.size());
326 Объявляет — const int numShapes = int(meshes.size());
327 Объявляет — const int numDimensions = int(meshes[0].rows());
329 Объявляет — Eigen::Matrix<T, D, -1> regionMean(mean.rows(), vertexWeights.size());
331 Объявляет — Eigen::Matrix<T, -1, -1> regionShapeMatrix = Eigen::Matrix<T, -1, -1>::Zero(numShapes, numDimensions * numVerticesInRegion);
332 Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
334   Объявляет — const int vertexIndex = vertexWeights[j].first;
335   Записывает в regionMean.col(j) значение mean.col(vertexIndex)
336   Цикл — for (int i = 0; i < numShapes; i++)
338     Цикл — for (int k = 0; k < numDimensions; k++)
340       Записывает в regionShapeMatrix(i, numDimensions * j + k) значение (meshes[i](k, vertexIndex))
345 Объявляет — const Eigen::VectorX<T> meanVec = Eigen::Map<const Eigen::Vector<float, -1>>(regionMean.data(), regionMean.cols() * regionMean.rows());
346 Обновляет regionShapeMatrix.rowwise() операцией -= с meanVec.transpose()
349 Если (premultiplyWeight)
351   Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
353     Объявляет — const T weight = vertexWeights[j].second;
354     Цикл — for (int i = 0; i < numShapes; i++)
356       Цикл — for (int k = 0; k < numDimensions; k++)
358         Обновляет regionShapeMatrix(i, numDimensions * j + k) операцией *= с weight
364 Возвращает regionShapeMatrix
```

<a id="sym-486554"></a>

## CreatePCA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PCA.h, строка 381 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> CreatePCA(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const std::vector<std::pair<int,T>> & vertexWeights,const T varianceToKeep,const bool premultiplyWeight,const int maxModes=0)
```

AST · строки 381–392

```
387 Объявляет — int numModes = maxModes;
388 Объявляет — auto [mean, data] = PrepareRegionPCAData(meshes, vertexWeights, premultiplyWeight);
389 Объявляет — Eigen::Matrix<T, -1, -1> modes = CreatePCAWithMeanCenteredData(data, varianceToKeep, numModes);
391 Возвращает { mean, modes }
```

<a id="sym-486555"></a>

## PixelFormatName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 21 · function

```
std::string PixelFormatName(PixelFormat pixelFormat)
```

AST · строки 21–32

```
23 Выбор ветви — switch (pixelFormat)
25   Ветка PixelFormat::MONOCHROME
25     Возвращает "MONOCHROME"
26   Ветка PixelFormat::BGR
26     Возвращает "BGR"
27   Ветка PixelFormat::RGB
27     Возвращает "RGB"
28   Ветка PixelFormat::BGRA
28     Возвращает "BGRA"
29   Ветка PixelFormat::RGBA
29     Возвращает "RGBA"
30   Ветка default
30     Вызывает CARBON_CRITICAL("pixel format is not supported")
```

<a id="sym-486556"></a>

## NumChannels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 34 · function

```
int NumChannels(PixelFormat pixelFormat)
```

AST · строки 34–45

```
36 Выбор ветви — switch (pixelFormat)
38   Ветка PixelFormat::MONOCHROME
38     Возвращает 1
39   Ветка PixelFormat::BGR
40   Ветка PixelFormat::RGB
40     Возвращает 3
41   Ветка PixelFormat::BGRA
42   Ветка PixelFormat::RGBA
42     Возвращает 4
43   Ветка default
43     Вызывает CARBON_CRITICAL("pixel format is not supported")
```

<a id="sym-486557"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 51 · prototype

```
T SaturatedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-486558"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 52 · function

```
float SaturatedValue()
```

AST · строки 52–52

```
52 Возвращает 1.0f
```

<a id="sym-486559"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 53 · function

```
uint8_t SaturatedValue()
```

AST · строки 53–53

```
53 Возвращает 255
```

<a id="sym-486560"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 54 · function

```
uint16_t SaturatedValue()
```

AST · строки 54–54

```
54 Возвращает 65535
```

<a id="sym-486561"></a>

## Convert

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 57 · function

```
void Convert(const T * src,T * target,int width,int height,PixelFormat srcPixelFormat,PixelFormat targetPixelFormat)
```

AST · строки 57–109

```
59 Если (srcPixelFormat == targetPixelFormat)
61   Вызывает memcpy(target, src, sizeof(T) * NumChannels(srcPixelFormat) * width * height)
62   Завершает вызов без значения
65 Если ((srcPixelFormat == PixelFormat::BGR) && (targetPixelFormat == PixelFormat::RGBA))
67   Цикл — for (int i = 0; i < width * height; ++i)
69     Записывает в target[4 * i + 0] значение src[3 * i + 2]
70     Записывает в target[4 * i + 1] значение src[3 * i + 1]
71     Записывает в target[4 * i + 2] значение src[3 * i + 0]
72     Записывает в target[4 * i + 3] значение SaturatedValue<T>()
75 Иначе
75   Если ((srcPixelFormat == PixelFormat::BGR) && (targetPixelFormat == PixelFormat::BGRA))
77     Цикл — for (int i = 0; i < width * height; ++i)
79       Записывает в target[4 * i + 0] значение src[3 * i + 0]
80       Записывает в target[4 * i + 1] значение src[3 * i + 1]
81       Записывает в target[4 * i + 2] значение src[3 * i + 2]
82       Записывает в target[4 * i + 3] значение SaturatedValue<T>()
85   Иначе
85     Если ((srcPixelFormat == PixelFormat::BGRA) && (targetPixelFormat == PixelFormat::RGBA))
87       Цикл — for (int i = 0; i < width * height; ++i)
89         Записывает в target[4 * i + 0] значение src[4 * i + 2]
90         Записывает в target[4 * i + 1] значение src[4 * i + 1]
91         Записывает в target[4 * i + 2] значение src[4 * i + 0]
92         Записывает в target[4 * i + 3] значение src[4 * i + 3]
95     Иначе
95       Если ((srcPixelFormat == PixelFormat::MONOCHROME) && (targetPixelFormat == PixelFormat::RGBA))
97         Цикл — for (int i = 0; i < width * height; ++i)
99           Записывает в target[4 * i + 0] значение src[i]
100           Записывает в target[4 * i + 1] значение src[i]
101           Записывает в target[4 * i + 2] значение src[i]
102           Записывает в target[4 * i + 3] значение SaturatedValue<T>()
105       Иначе
107         Вызывает CARBON_CRITICAL("unsupported conversion from {} to {}", PixelFormatName(srcPixelFormat), PixelFormatName(targetPixelFormat))
```

<a id="sym-486562"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 20 · prototype

```
Polyline::Polyline()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486563"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 21 · function

```
Polyline::Polyline(Eigen::Matrix<T,D,-1> && controlPoints)
```

AST · строки 21–24

```
23 Вызывает Set(std::move(controlPoints))
```

<a id="sym-486564"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 26 · function

```
Polyline::Polyline(const Eigen::Matrix<T,D,-1> & controlPoints)
```

Передаёт управление Set с аргументами controlPoints. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Set(controlPoints)
```

<a id="sym-486565"></a>

## Polyline::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 32 · function

```
void Polyline::Set(Eigen::Matrix<T,D,-1> && controlPoints)
```

AST · строки 32–36

```
34 Записывает в m_controlPoints значение std::move(controlPoints)
35 Вызывает RemoveEmptySegments()
```

<a id="sym-486566"></a>

## Polyline::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 38 · function

```
void Polyline::Set(const Eigen::Matrix<T,D,-1> & controlPoints)
```

AST · строки 38–42

```
40 Записывает в m_controlPoints значение controlPoints
41 Вызывает RemoveEmptySegments()
```

<a id="sym-486567"></a>

## Polyline::RemoveEmptySegments

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 44 · function

```
void Polyline::RemoveEmptySegments()
```

AST · строки 44–60

```
46 Если (m_controlPoints.size() > 1)
48   Объявляет — int lastIndex = 0;
50   Цикл — for (int k = 1; k < int(m_controlPoints.cols()); k++)
52     Если ((m_controlPoints.col(k) - m_controlPoints.col(lastIndex)).squaredNorm() > 0)
54       Операция — lastIndex++
55       Записывает в m_controlPoints.col(lastIndex) значение m_controlPoints.col(k)
58   Вызывает m_controlPoints.conservativeResize(D, lastIndex + 1)
```

<a id="sym-486568"></a>

## Polyline::ControlPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 62 · function

```
const Eigen::Matrix<T,D,-1> & Polyline::ControlPoints() const
```

Границы Ctags · строки 62–62

```
62 Возвращает m_controlPoints
```

<a id="sym-486569"></a>

## Polyline::NumControlPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 64 · function

```
int Polyline::NumControlPoints() const
```

AST · строки 64–64

```
64 Возвращает int(m_controlPoints.cols())
```

<a id="sym-486570"></a>

## Polyline::Valid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 67 · function

```
bool Polyline::Valid() const
```

AST · строки 67–67

```
67 Возвращает NumControlPoints() > 1
```

<a id="sym-486571"></a>

## Polyline::EvaluatePoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 69 · function

```
Eigen::Vector<T,D> Polyline::EvaluatePoint(int segment,T lambda) const
```

AST · строки 69–72

```
71 Возвращает (T(1) - lambda) * m_controlPoints.col(segment) + lambda * m_controlPoints.col(segment + 1)
```

<a id="sym-486572"></a>

## Polyline::ClosestPoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 82 · function

```
T Polyline::ClosestPoint(const Eigen::Vector<T,D> & query,int & closestSegment,T & closestLambda) const
```

AST · строки 82–125

```
84 Записывает в closestSegment значение 0
85 Записывает в closestLambda значение 0
86 Если (Valid())
88   Объявляет — T bestDist = std::numeric_limits<T>::max();
89   Объявляет — const int numControlPoints = int(m_controlPoints.cols());
90   Цикл — for (int i = 0; i < numControlPoints - 1; ++i)
92     Объявляет — const Eigen::Vector<T, D> P = m_controlPoints.col(i);
93     Объявляет — const Eigen::Vector<T, D> Q = m_controlPoints.col(i + 1);
94     Объявляет — const T lengthSquared = (Q - P).dot(Q - P);
95     Объявляет — T lambda = (lengthSquared > 0) ? (query - P).dot(Q - P) / lengthSquared : 0;
96     Объявляет — Eigen::Vector<T, D> V;
97     Если (lambda < 0)
99       Записывает в V значение P
100       Записывает в lambda значение 0
102     Иначе
102       Если (lambda > 1)
104         Записывает в V значение Q
105         Записывает в lambda значение 1
107       Иначе
109         Записывает в V значение P + lambda * (Q - P)
111     Объявляет — T dist = (query - V).squaredNorm();
112     Если (dist < bestDist)
114       Записывает в bestDist значение dist
115       Записывает в closestSegment значение i
116       Записывает в closestLambda значение lambda
119   Возвращает sqrt(bestDist)
121 Иначе
123   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-486573"></a>

## Polyline::ClosestPointAndDirection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 135 · function

```
T Polyline::ClosestPointAndDirection(const Eigen::Vector<T,D> & query,Eigen::Vector<T,D> & closest,Eigen::Vector<T,D> & direction,T & confidence,const Eigen::Vector<T,-1> * confidences=nullptr) const
```

AST · строки 135–165

```
141 Записывает в confidence значение 0
142 Если (Valid())
144   Объявляет — int segment = 0;
145   Объявляет — T lambda = 0;
146   Объявляет — const T dist = ClosestPoint(query, segment, lambda);
147   Объявляет — const int numControlPoints = int(m_controlPoints.cols());
148   Объявляет — const Eigen::Vector<T, D> dir = m_controlPoints.col(segment + 1) - m_controlPoints.col(segment);
149   Записывает в closest значение m_controlPoints.col(segment) + lambda * dir
150   Записывает в direction значение dir.normalized()
151   Объявляет — const bool correspondenceIsAtCurveEndPoints = (lambda <= 0 && segment == 0) || (lambda >= 1 && segment == (numControlPoints - 2));
152   Записывает в confidence значение correspondenceIsAtCurveEndPoints ? T(0) : T(1)
153   Если (confidences)
155     Обновляет confidence операцией *= с (T(1) - lambda) * (*confidences)[segment] + lambda * (*confidences)[segment + 1]
157   Возвращает dist
159 Иначе
161   Записывает в closest значение Eigen::Vector<T, D>::Zero()
162   Записывает в direction значение Eigen::Vector<T, D>::Zero()
163   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-486574"></a>

## Polyline::ClosestPointAndNormal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 176 · function

```
T Polyline::ClosestPointAndNormal(const Eigen::Vector<T,2> & query,Eigen::Vector<T,2> & closest,Eigen::Vector<T,2> & normal,T & confidence,const Eigen::Vector<T,-1> * confidences=nullptr,typename std::enable_if<std::is_same<U,T>::value && D==2>::type * =0) const
```

AST · строки 176–188

```
184 Объявляет — Eigen::Vector<T, 2> direction;
185 Объявляет — T dist = ClosestPointAndDirection(query, closest, direction, confidence, confidences);
186 Записывает в normal значение Eigen::Vector<T, 2>(-direction[1], direction[0])
187 Возвращает dist
```

<a id="sym-486575"></a>

## Polyline::ClosestPointAndNormal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 200 · function

```
T Polyline::ClosestPointAndNormal(const Eigen::Vector<T,3> & query,Eigen::Vector<T,3> & closest,Eigen::Vector<T,3> & normal,Eigen::Vector<T,3> & direction,T & confidence,typename std::enable_if<std::is_same<U,T>::value && D==3>::type * =0) const
```

AST · строки 200–219

```
207 Объявляет — T dist = ClosestPointAndDirection(query, closest, direction, confidence);
208 Объявляет — Eigen::Vector<T, 3> rnd = Eigen::Vector<T, 3>(T(0), T(0), T(0));
209 Если (std::abs(direction[0]) < std::abs(direction[1]))
211   Записывает в rnd[0] значение T(1)
213 Иначе
215   Записывает в rnd[1] значение T(1)
217 Записывает в normal значение rnd.cross(direction).normalized()
218 Возвращает dist
```

<a id="sym-486576"></a>

## Polyline::FindIntersections

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Polyline.h, строка 227 · function

```
std::vector<std::pair<T,int>> Polyline::FindIntersections(const Eigen::Vector2<T> & A,const Eigen::Vector2<T> & B,typename std::enable_if<std::is_same<U,T>::value && D==2>::type * =0) const
```

AST · строки 227–252

```
231 Объявляет — std::vector<std::pair<T, int>> intersections;
232 Объявляет — const int numControlPoints = int(m_controlPoints.cols());
234 Цикл — for (int i = 0; i < numControlPoints - 1; ++i)
236   Объявляет — const Eigen::Vector2<T> P = m_controlPoints.col(i);
237   Объявляет — const Eigen::Vector2<T> Q = m_controlPoints.col(i + 1);
238   Объявляет — const T v1 = (A[0] - P[0]) * (P[1] - Q[1]) - (A[1] - P[1]) * (P[0] - Q[0]);
239   Объявляет — const T v2 = (A[0] - B[0]) * (P[1] - Q[1]) - (A[1] - B[1]) * (P[0] - Q[0]);
240   Объявляет — const T v3 = -(A[0] - B[0]) * (A[1] - P[1]) + (A[1] - B[1]) * (A[0] - P[0]);
241   Если (fabs(v2) > T(1e-9))
243     Объявляет — const T alpha = v1 / v2;
244     Объявляет — const T beta = v3 / v2;
245     Если ((alpha >= 0) && (alpha <= 1) && (beta >= 0) && ((beta < 1) || ((i == numControlPoints - 2) && (beta <= 1))))
247       Вызывает intersections.push_back(std::pair<T, int>{ alpha, i })
251 Возвращает intersections
```

<a id="sym-486577"></a>

## Procrustes::AlignRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Procrustes.h, строка 22 · function

```
Affine<T,C,C> Procrustes::AlignRigid(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,bool withRotation=true)
```

AST · строки 22–51

```
24 Объявляет — Eigen::Vector<T, C> meanSrc = src.rowwise().mean();
25 Объявляет — Eigen::Vector<T, C> meanTarget = target.rowwise().mean();
26 Если (withRotation)
28   Объявляет — Eigen::Matrix<T, C, C> M = (target.colwise() - meanTarget) * (src.colwise() - meanSrc).transpose();
29   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
30   Объявляет — Eigen::Matrix<T, C, C> R;
31   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
33     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
34     Вызывает diag.setIdentity()
35     Записывает в diag.diagonal()[C - 1] значение T(-1)
36     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
38   Иначе
40     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
42   Объявляет — Affine<T, C, C> aff;
43   Вызывает aff.SetLinear(R)
44   Вызывает aff.SetTranslation(meanTarget - R * meanSrc)
45   Возвращает aff
47 Иначе
49   Возвращает Affine<T, C, C>::FromTranslation(meanTarget - meanSrc)
```

<a id="sym-486578"></a>

## Procrustes::AlignRigidWeighted

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Procrustes.h, строка 56 · function

```
Affine<T,C,C> Procrustes::AlignRigidWeighted(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,const Eigen::VectorX<T> & weights,bool withRotation=true)
```

AST · строки 56–87

```
60 Объявляет — Eigen::Matrix<T, C, -1> wSrc = src.array().rowwise() * weights.transpose().array();
61 Объявляет — Eigen::Matrix<T, C, -1> wTgt = target.array().rowwise() * weights.transpose().array();
62 Объявляет — Eigen::Vector<T, C> meanSrc = wSrc.rowwise().sum() / weights.sum();
63 Объявляет — Eigen::Vector<T, C> meanTarget = wTgt.rowwise().sum() / weights.sum();
64 Если (withRotation)
66   Объявляет — Eigen::Matrix<T, C, C> M = ((target.colwise() - meanTarget).array().rowwise() * weights.transpose().array()).matrix() * ((src.colwise() - meanSrc).array().rowwise() * weights.transpose().array()).matrix().transpose();
67   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
68   Объявляет — Eigen::Matrix<T, C, C> R;
69   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
70     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
71     Вызывает diag.setIdentity()
72     Записывает в diag.diagonal()[C - 1] значение T(-1)
73     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
75   Иначе
76     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
78   Объявляет — Affine<T, C, C> aff;
79   Вызывает aff.SetLinear(R)
80   Вызывает aff.SetTranslation(meanTarget - R * meanSrc)
81   Возвращает aff
83 Иначе
85   Возвращает Affine<T, C, C>::FromTranslation(meanTarget - meanSrc)
```

<a id="sym-486579"></a>

## Procrustes::AlignRigidAndScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Procrustes.h, строка 92 · function

```
std::pair<T,Affine<T,C,C>> Procrustes::AlignRigidAndScale(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,bool withRotation=true)
```

AST · строки 92–128

```
94 Объявляет — Eigen::Vector<T, C> meanSrc = src.rowwise().mean();
95 Объявляет — Eigen::Vector<T, C> meanTarget = target.rowwise().mean();
96 Объявляет — Eigen::Matrix<T, C, -1> movedSrc = (src.colwise() - meanSrc);
97 Объявляет — Eigen::Matrix<T, C, -1> movedTarget = (target.colwise() - meanTarget);
98 Объявляет — const T scaleSrc = sqrt(movedSrc.squaredNorm() / T(movedSrc.cols()));
99 Объявляет — const T scaleTarget = sqrt(movedTarget.squaredNorm() / T(movedTarget.cols()));
100 Объявляет — const T scale = scaleTarget / scaleSrc;
101 Если (withRotation)
103   Обновляет movedSrc операцией /= с scaleSrc
104   Обновляет movedTarget операцией /= с scaleTarget
105   Объявляет — Eigen::Matrix<T, C, C> M = movedTarget * movedSrc.transpose();
106   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
107   Объявляет — Eigen::Matrix<T, C, C> R;
108   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
110     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
111     Вызывает diag.setIdentity()
112     Записывает в diag.diagonal()[C - 1] значение T(-1)
113     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
115   Иначе
117     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
119   Объявляет — Affine<T, C, C> aff;
120   Вызывает aff.SetLinear(R)
121   Вызывает aff.SetTranslation(meanTarget - R * scale * meanSrc)
122   Возвращает std::pair<T, Affine<T, C, C>>(scale, aff)
124 Иначе
126   Возвращает std::pair<T, Affine<T, C, C>>(scale, Affine<T, C, C>::FromTranslation(meanTarget - scale * meanSrc))
```

<a id="sym-486580"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–25

```
14 Объявляет — Eigen::Matrix<T, 3, 3> mat;
15 Записывает в mat(0, 0) значение 0
16 Записывает в mat(1, 0) значение -T(2) * pt[2]
17 Записывает в mat(2, 0) значение T(2) * pt[1]
18 Записывает в mat(0, 1) значение T(2) * pt[2]
19 Записывает в mat(1, 1) значение 0
20 Записывает в mat(2, 1) значение -T(2) * pt[0]
21 Записывает в mat(0, 2) значение -T(2) * pt[1]
22 Записывает в mat(1, 2) значение T(2) * pt[0]
23 Записывает в mat(2, 2) значение 0
24 Возвращает mat
```

<a id="sym-486581"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 35 · function

```
QRigidMotion::QRigidMotion()
```

AST · строки 35–35

```
35 Инициализирует — : q(Eigen::Quaternion<T>::Identity()), t(Eigen::Vector3<T>::Zero())
35 Пустое тело функции.
```

<a id="sym-486582"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 36 · function

```
QRigidMotion::QRigidMotion(const Eigen::Quaternion<T> & q,const Eigen::Vector3<T> & t)
```

AST · строки 36–36

```
36 Инициализирует — : q(q), t(t)
36 Пустое тело функции.
```

<a id="sym-486583"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 37 · function

```
QRigidMotion::QRigidMotion(const Eigen::Matrix<T,4,4> & mat)
```

AST · строки 37–37

```
37 Инициализирует — : q(mat.template block<3, 3>(0, 0)), t(mat.template block<3, 1>(0, 3))
37 Пустое тело функции.
```

<a id="sym-486584"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 38 · function

```
QRigidMotion::QRigidMotion(const Eigen::Matrix<T,3,3> & rot,const Eigen::Vector<T,3> & t)
```

AST · строки 38–38

```
38 Инициализирует — : q(rot), t(t)
38 Пустое тело функции.
```

<a id="sym-486585"></a>

## QRigidMotion::ToEigenTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 41 · function

```
Eigen::Transform<T,3,Eigen::Affine> QRigidMotion::ToEigenTransform() const
```

AST · строки 41–47

```
43 Объявляет — Eigen::Transform<T, 3, Eigen::Affine> transform;
44 Записывает в transform.linear() значение q.toRotationMatrix()
45 Записывает в transform.translation() значение t
46 Возвращает transform
```

<a id="sym-486586"></a>

## QRigidMotion::ToEigenTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 49 · function

```
void QRigidMotion::ToEigenTransform(Eigen::Transform<T,3,Eigen::Affine> & transform) const
```

AST · строки 49–53

```
51 Записывает в transform.linear() значение q.toRotationMatrix()
52 Записывает в transform.translation() значение t
```

<a id="sym-486587"></a>

## QRigidMotion::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 55 · function

```
QRigidMotion QRigidMotion::operator *(const QRigidMotion & other) const
```

AST · строки 55–60

```
57 Объявляет — Eigen::Quaternion<T> qNew = q * other.q;
58 Объявляет — Eigen::Vector3<T> tNew = q._transformVector(other.t) + t;
59 Возвращает QRigidMotion{ qNew, tNew }
```

<a id="sym-486588"></a>

## QRigidMotion::Inverse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 62 · function

```
QRigidMotion QRigidMotion::Inverse() const
```

AST · строки 62–67

```
64 Объявляет — Eigen::Quaternion<T> qNew = q.inverse();
65 Объявляет — Eigen::Vector3<T> tNew = qNew._transformVector(-t);
66 Возвращает QRigidMotion{ qNew, tNew }
```

<a id="sym-486589"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–54

```
21 Объявляет — const T x = quaternion[0];
22 Объявляет — const T y = quaternion[1];
23 Объявляет — const T z = quaternion[2];
24 Объявляет — const T w = quaternion[3];
25 Объявляет — const T xx = x * x;
26 Объявляет — const T yy = y * y;
27 Объявляет — const T zz = z * z;
28 Объявляет — const T ww = w * w;
30 Объявляет — Eigen::Matrix<T, 3, 3> R;
32 Записывает в R.coeffRef(0, 0) значение (ww + xx - yy - zz)
33 Записывает в R.coeffRef(1, 0) значение T(2) * (x * y + z * w)
34 Записывает в R.coeffRef(2, 0) значение T(2) * (x * z - y * w)
36 Записывает в R.coeffRef(0, 1) значение T(2) * (x * y - z * w)
37 Записывает в R.coeffRef(1, 1) значение (ww - xx + yy - zz)
38 Записывает в R.coeffRef(2, 1) значение T(2) * (y * z + x * w)
40 Записывает в R.coeffRef(0, 2) значение T(2) * (x * z + y * w)
41 Записывает в R.coeffRef(1, 2) значение T(2) * (y * z - x * w)
42 Записывает в R.coeffRef(2, 2) значение (ww - xx - yy + zz)
44 Если (NORMALIZE)
46   Объявляет — const T normSquared = xx + yy + zz + ww;
47   Объявляет — const T oneOverNormSquared = T(1.0) / normSquared;
48   Возвращает R * oneOverNormSquared
50 Иначе
52   Возвращает R
```

<a id="sym-486590"></a>

## QuaternionInverse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 58 · function

```
Eigen::Matrix<T,4,1> QuaternionInverse(const Eigen::Matrix<T,4,1> & q)
```

AST · строки 58–68

```
60 Если (NORMALIZE)
62   Возвращает Eigen::Matrix<T, 4, 1>(-q[0], -q[1], -q[2], q[3]).normalized()
64 Иначе
66   Возвращает Eigen::Matrix<T, 4, 1>(-q[0], -q[1], -q[2], q[3])
```

<a id="sym-486591"></a>

## QuaternionMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 71 · function

```
Eigen::Matrix<T,4,1> QuaternionMultiplication(const Eigen::Matrix<T,4,1> & q1,const Eigen::Matrix<T,4,1> & q2)
```

AST · строки 71–88

```
73 Объявляет — Eigen::Matrix<T, 4, 1> q;
75 Записывает в q[0] значение q1[3] * q2[0] + q2[3] * q1[0] + (q1[1] * q2[2] - q1[2] * q2[1])
76 Записывает в q[1] значение q1[3] * q2[1] + q2[3] * q1[1] + (q1[2] * q2[0] - q1[0] * q2[2])
77 Записывает в q[2] значение q1[3] * q2[2] + q2[3] * q1[2] + (q1[0] * q2[1] - q1[1] * q2[0])
78 Записывает в q[3] значение q1[3] * q2[3] - (q1[0] * q2[0] + q1[1] * q2[1] + q1[2] * q2[2])
80 Если (NORMALIZE)
82   Возвращает q.normalized()
84 Иначе
86   Возвращает q
```

<a id="sym-486592"></a>

## QuaternionVectorMultiplication

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 95 · function

```
Eigen::Matrix<T,3,1> QuaternionVectorMultiplication(const Eigen::Matrix<T,4,1> & q,const Eigen::Matrix<T,3,1> & p)
```

AST · строки 95–110

```
97 Объявляет — const Eigen::Matrix<T, 4, 1> pext(p[0], p[1], p[2], 0);
98 Объявляет — const Eigen::Matrix<T, 4, 1> qinv = QuaternionInverse<T, false>(q);
99 Объявляет — const Eigen::Matrix<T, 4, 1> result = QuaternionMultiplication<T, false>(q, QuaternionMultiplication<T, false>(pext, qinv));
100 Вызывает CARBON_PRECONDITION(fabs(result[3]) < T(1e-6), "vector multiplication should keep w equal 0")
101 Если (NORMALIZE)
103   Объявляет — const T invNorm = T(1.0) / q.squaredNorm();
104   Возвращает Eigen::Matrix<T, 3, 1>(result[0], result[1], result[2]) * invNorm
106 Иначе
108   Возвращает Eigen::Matrix<T, 3, 1>(result[0], result[1], result[2])
```

<a id="sym-486593"></a>

## JacobianOfQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 117 · function

```
Eigen::Matrix<T,9,4> JacobianOfQuaternionToRotationMatrix(const Eigen::Vector4<T> & quaternion)
```

AST · строки 117–208

```
119 Объявляет — const T x = quaternion[0];
120 Объявляет — const T y = quaternion[1];
121 Объявляет — const T z = quaternion[2];
122 Объявляет — const T w = quaternion[3];
137 Объявляет — Eigen::Matrix<T, 9, 4> J;
138 Вызывает J.setZero()
140 Записывает в J.coeffRef(0, 0) значение T(2) * x
141 Записывает в J.coeffRef(0, 1) значение T(-2) * y
142 Записывает в J.coeffRef(0, 2) значение T(-2) * z
143 Записывает в J.coeffRef(0, 3) значение T(2) * w
145 Записывает в J.coeffRef(1, 0) значение T(2) * y
146 Записывает в J.coeffRef(1, 1) значение T(2) * x
147 Записывает в J.coeffRef(1, 2) значение T(2) * w
148 Записывает в J.coeffRef(1, 3) значение T(2) * z
150 Записывает в J.coeffRef(2, 0) значение T(2) * z
151 Записывает в J.coeffRef(2, 1) значение T(-2) * w
152 Записывает в J.coeffRef(2, 2) значение T(2) * x
153 Записывает в J.coeffRef(2, 3) значение T(-2) * y
155 Записывает в J.coeffRef(3, 0) значение T(2) * y
156 Записывает в J.coeffRef(3, 1) значение T(2) * x
157 Записывает в J.coeffRef(3, 2) значение T(-2) * w
158 Записывает в J.coeffRef(3, 3) значение T(-2) * z
160 Записывает в J.coeffRef(4, 0) значение T(-2) * x
161 Записывает в J.coeffRef(4, 1) значение T(2) * y
162 Записывает в J.coeffRef(4, 2) значение T(-2) * z
163 Записывает в J.coeffRef(4, 3) значение T(2) * w
165 Записывает в J.coeffRef(5, 0) значение T(2) * w
166 Записывает в J.coeffRef(5, 1) значение T(2) * z
167 Записывает в J.coeffRef(5, 2) значение T(2) * y
168 Записывает в J.coeffRef(5, 3) значение T(2) * x
170 Записывает в J.coeffRef(6, 0) значение T(2) * z
171 Записывает в J.coeffRef(6, 1) значение T(2) * w
172 Записывает в J.coeffRef(6, 2) значение T(2) * x
173 Записывает в J.coeffRef(6, 3) значение T(2) * y
175 Записывает в J.coeffRef(7, 0) значение T(-2) * w
176 Записывает в J.coeffRef(7, 1) значение T(2) * z
177 Записывает в J.coeffRef(7, 2) значение T(2) * y
178 Записывает в J.coeffRef(7, 3) значение T(-2) * x
180 Записывает в J.coeffRef(8, 0) значение T(-2) * x
181 Записывает в J.coeffRef(8, 1) значение T(-2) * y
182 Записывает в J.coeffRef(8, 2) значение T(2) * z
183 Записывает в J.coeffRef(8, 3) значение T(2) * w
185 Если (NORMALIZE)
194   Объявляет — const T normSquared = x * x + y * y + z * z + w * w;
195   Объявляет — const T oneOverNormSquared = T(1.0) / normSquared;
196   Объявляет — const Eigen::Matrix<T, 3, 3> R = QuaternionToRotationMatrix<T, true>(quaternion);
198   Цикл — for (int k = 0; k < 4; k++)
200     Цикл — for (int j = 0; j < 9; j++)
202       Записывает в J.coeffRef(j, k) значение -T(2) * quaternion[k] * oneOverNormSquared* R.data()[j] + J.coeffRef(j, k) * oneOverNormSquared
207 Возвращает J
```

<a id="sym-486594"></a>

## JacobianOfIdentityQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Quaternion.h, строка 219 · function

```
Eigen::Matrix<T,9,4> JacobianOfIdentityQuaternionToRotationMatrix()
```

AST · строки 219–269

```
226 Объявляет — Eigen::Matrix<T, 9, 4> J;
227 Вызывает J.setZero()
229 Если (NORMALIZE)
233 Иначе
235   Записывает в J.coeffRef(0, 3) значение T(2)
238 Записывает в J.coeffRef(1, 2) значение T(2)
240 Записывает в J.coeffRef(2, 1) значение T(-2)
242 Записывает в J.coeffRef(3, 2) значение T(-2)
244 Если (NORMALIZE)
248 Иначе
250   Записывает в J.coeffRef(4, 3) значение T(2)
253 Записывает в J.coeffRef(5, 0) значение T(2)
255 Записывает в J.coeffRef(6, 1) значение T(2)
257 Записывает в J.coeffRef(7, 0) значение T(-2)
259 Если (NORMALIZE)
263 Иначе
265   Записывает в J.coeffRef(8, 3) значение T(2)
268 Возвращает J
```

<a id="sym-486595"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionAverage.h, строка 14 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–31

```
22 Объявляет — const T total = Eigen::Map<const Eigen::VectorX<T>>(weights.data(), (int)weights.size()).sum();
23 Объявляет — Eigen::Matrix<T, 4, 4> QQt = Eigen::Matrix<T, 4, 4>::Zero();
24 Цикл — for (int k = 0; k < (int)qs.size(); ++k)
26   Объявляет — Eigen::Vector4<T> q = qs[k].normalized().coeffs();
27   Обновляет QQt.noalias() операцией += с (weights[k] / total) * q * q.transpose()
29 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::Matrix<T, -1, -1>> eig(QQt);
30 Возвращает Eigen::Quaternion<T>(Eigen::Vector4<T>(eig.eigenvectors().rightCols(1))).normalized()
```

<a id="sym-486596"></a>

## QuaternionVariable::QuaternionVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 32 · function

```
QuaternionVariable::QuaternionVariable()
```

AST · строки 32–32

```
32 Инициализирует — : MatrixVariable<T, 3, 3>(/*updateDimension=*/3)
32 Пустое тело функции.
```

<a id="sym-486597"></a>

## QuaternionVariable::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 34 · function

```
void QuaternionVariable::Update(const Vector<T> & dx)
```

AST · строки 34–48

```
36 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "dx needs to match update dimension")
38 Объявляет — Eigen::Matrix<T, 4, 1> dQ(dx[0], dx[1], dx[2], T(1.0));
39 Если (PREMULTIPLY)
41   Записывает в m_quaternion.coeffs() значение QuaternionMultiplication<T, /*NORMALIZE=*/true>(m_quaternion.coeffs(), dQ)
43 Иначе
45   Записывает в m_quaternion.coeffs() значение QuaternionMultiplication<T, /*NORMALIZE=*/true>(dQ, m_quaternion.coeffs())
47 Вызывает this->SetMatrix(QuaternionToRotationMatrix<T, /*NORMALIZE=*/false>(m_quaternion.coeffs()), /*projectToManifold=*/false)
```

<a id="sym-486598"></a>

## QuaternionVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 50 · function

```
bool QuaternionVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–55

```
54 Возвращает true
```

<a id="sym-486599"></a>

## QuaternionVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 59 · function

```
SparseMatrixConstPtr<T> QuaternionVariable::CalculateLocalJacobianMatrix()
```

AST · строки 59–88

```
61 Если (this->ConstantIndices().size() > 0)
63   Вызывает CARBON_CRITICAL("QuaternionVariable does not support partial contant indices")
66 Объявляет — const int Rows = this->OutputDimension();
67 Объявляет — const int Cols = this->UpdateDimension();
68 Вызывает CARBON_ASSERT(Rows == 9, "invalid jacobian row size")
69 Вызывает CARBON_ASSERT(Cols == 3, "invalid jacobian column size")
70 Объявляет — SparseMatrixConstPtr<T> J;
76 Если (PREMULTIPLY)
78   Записывает в J значение std::make_shared<SparseMatrix<T>>(JacobianOfCrossProductMatrixPreMultipliedByMatrix<T, 3>(this->Matrix(), T(2.0)))
80 Иначе
82   Записывает в J значение std::make_shared<SparseMatrix<T>>(JacobianOfCrossProductMatrixPostMultipliedByMatrix<T, 3>(this->Matrix(), T(2.0)))
84 Вызывает CARBON_POSTCONDITION(int(J->rows()) == Rows, "invalid jacobian row size")
85 Вызывает CARBON_POSTCONDITION(int(J->cols()) == Cols, "invalid jacobian column size")
87 Возвращает J
```

<a id="sym-486600"></a>

## QuaternionVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 90 · function

```
void QuaternionVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 90–99

```
93 Вызывает CARBON_PRECONDITION(value.size() == 9, "size of value needs to match the output dimension")
94 Объявляет — Eigen::Matrix3<T> rot = Eigen::Map<const Eigen::Matrix3<T>>(value.data());
95 Записывает в rot значение ProjectToClosestRotationMatrix<T, 3>(rot)
96 Записывает в m_quaternion значение Eigen::Quaternion<T>(rot)
97 Вызывает m_quaternion.normalize()
98 Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(value.data()) значение QuaternionToRotationMatrix<T, /*NORMALIZE=*/false>(m_quaternion.coeffs())
```

<a id="sym-486601"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RayTriangleIntersection.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–63

```
23 Объявляет — const T EPSILON = T(0.0000001);
24 Объявляет — const Eigen::Vector3<T> edge1 = vertex1 - vertex0;
25 Объявляет — const Eigen::Vector3<T> edge2 = vertex2 - vertex0;
26 Объявляет — const Eigen::Vector3<T> h = rayVector.cross(edge2);
27 Объявляет — const T a = edge1.dot(h);
28 Если ((a > -EPSILON) && (a < EPSILON))
30   Возвращает false
32 Объявляет — const T f = T(1.0) / a;
33 Объявляет — const Eigen::Vector3<T> s = rayOrigin - vertex0;
34 Объявляет — const T u = f * s.dot(h);
35 Если ((u < 0.0) || (u > 1.0))
37   Возвращает false
39 Объявляет — const Eigen::Vector3<T> q = s.cross(edge1);
40 Объявляет — const T v = f * rayVector.dot(q);
41 Если ((v < T(0.0)) || (u + v > T(1.0)))
43   Возвращает false
46 Объявляет — const T t = f * edge2.dot(q);
47 Если (outT)
49   Записывает в *outT значение t
51 Если (t > EPSILON)
53   Если (outIntersection)
55     Записывает в *outIntersection значение rayOrigin + rayVector * t
57   Возвращает true
59 Иначе
61   Возвращает false
```

<a id="sym-486602"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RigidICP.h, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487194)

<a id="sym-486603"></a>

## RigidICPFast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RigidICP.h, строка 22 · prototype

```
QRigidMotion<float> RigidICPFast(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & srcNormals,const std::vector<int> & srcIndices,const Camera<float> & targetCamera,const Eigen::Matrix<float,4,-1> & targetDepthAndNormals,const QRigidMotion<float> & inputRigidMotion,const int numIterations)
```

[Разбор связанной реализации](symbols-0488.md#sym-487195)

<a id="sym-486604"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487196)

<a id="sym-486605"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 33 · prototype

```
QRigidMotion<T> SolveRigid(const Eigen::Matrix<T,3,-1> & srcPts,const Eigen::Matrix<T,3,-1> & targetPts,const Eigen::Matrix<T,3,-1> & targetNormals,const Eigen::Vector<T,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

[Разбор связанной реализации](symbols-0488.md#sym-487199)

Комментарий исходника

```
Solves the rigid transformation minimizing the point to surface error i.e. sum(weight * targetNormal.dot(R * src + t - targetPt)) with
It only runs a single iteration of the linearization
@param[in] dimensionsToOptimize  Which dimensions of the rotation and translation to optimize [rx, ry, rz, tx, ty, tz]
```

<a id="sym-486606"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 48 · prototype

```
QRigidMotion<float> SolveRigid(const SimdType * srcPtsX,const SimdType * srcPtsY,const SimdType * srcPtsZ,const SimdType * targetPtsX,const SimdType * targetPtsY,const SimdType * targetPtsZ,const SimdType * targetNormalsX,const SimdType * targetNormalsY,const SimdType * targetNormalsZ,const SimdType * weights,const int numSimdElements,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487202)

<a id="sym-486607"></a>

## Rotation2DVariable::Rotation2DVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 26 · function

```
Rotation2DVariable::Rotation2DVariable()
```

AST · строки 26–27

```
26 Инициализирует — : MatrixVariable<T, 2, 2>(/*updateDimension=*/1)
27 Пустое тело функции.
```

<a id="sym-486608"></a>

## Rotation2DVariable::SetAngle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 29 · function

```
void Rotation2DVariable::SetAngle(const T & angle)
```

AST · строки 29–33

```
31 Записывает в m_rotation значение Eigen::Rotation2D<T>(angle)
32 Вызывает this->SetMatrix(m_rotation.toRotationMatrix(), /*projectToManifold=*/false)
```

<a id="sym-486609"></a>

## Rotation2DVariable::Angle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 35 · function

```
T Rotation2DVariable::Angle() const
```

Возвращает результат m_rotation.angle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает m_rotation.angle()
```

<a id="sym-486610"></a>

## Rotation2DVariable::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 40 · function

```
void Rotation2DVariable::Update(const Vector<T> & dx)
```

AST · строки 40–45

```
42 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "dx needs to match update dimension")
43 Обновляет m_rotation операцией *= с Eigen::Rotation2D<T>(dx[0])
44 Вызывает this->SetMatrix(m_rotation.toRotationMatrix(), /*projectToManifold=*/false)
```

<a id="sym-486611"></a>

## Rotation2DVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 47 · function

```
bool Rotation2DVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-486612"></a>

## Rotation2DVariable::CalculateDenseJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 53 · function

```
Eigen::Matrix<T,4,1> Rotation2DVariable::CalculateDenseJacobianMatrix()
```

AST · строки 53–61

```
55 Объявляет — const T dSindAngle = cos(m_rotation.angle());
56 Объявляет — const T dCosdAngle = -sin(m_rotation.angle());
60 Возвращает Eigen::Matrix<T, 4, 1>(dCosdAngle, dSindAngle, -dSindAngle, dCosdAngle)
```

<a id="sym-486613"></a>

## Rotation2DVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 64 · function

```
SparseMatrixConstPtr<T> Rotation2DVariable::CalculateLocalJacobianMatrix()
```

AST · строки 64–81

```
66 Если (this->ConstantIndices().size() > 0)
68   Вызывает CARBON_CRITICAL("Rotation2DVariable does not support partial contant indices")
72 Объявляет — const int Rows = this->OutputDimension();
73 Объявляет — const int Cols = this->UpdateDimension();
74 Вызывает CARBON_ASSERT(Rows == 4, "invalid jacobian row size")
75 Вызывает CARBON_ASSERT(Cols == 1, "invalid jacobian column size")
77 Объявляет — Eigen::Matrix<T, 4, 1> denseJacobianMatrix = CalculateDenseJacobianMatrix();
78 Объявляет — SparseMatrixPtr<T> jacobianMatrix = std::make_shared<SparseMatrix<T>>(Rows, Cols);
79 Записывает в *jacobianMatrix значение denseJacobianMatrix.sparseView()
80 Возвращает jacobianMatrix
```

<a id="sym-486614"></a>

## Rotation2DVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 83 · function

```
void Rotation2DVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 83–90

```
86 Вызывает CARBON_PRECONDITION(value.size() == 4, "size of value needs to match the output dimension")
87 Объявляет — Eigen::Matrix2<T> rot = Eigen::Map<const Eigen::Matrix2<T>>(value.data());
88 Вызывает m_rotation.fromRotationMatrix(ProjectToClosestRotationMatrix<T, 2>(rot))
89 Записывает в Eigen::Map<Eigen::Matrix<T, 2, 2>>(value.data()) значение m_rotation.toRotationMatrix()
```

<a id="sym-486615"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/RotationManifold.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487203)

<a id="sym-486616"></a>

## SnapConfig::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 26 · prototype

```
bool SnapConfig::ReadJson(const JsonElement & element)
```

Комментарий исходника

```
! read the snap config from a json element and return true if successful, false otherwise
```

<a id="sym-486617"></a>

## SnapConfig::Apply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 32 · prototype

```
void SnapConfig::Apply(const Eigen::Matrix<T,3,-1> & sourceVertices,Eigen::Matrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487210)

Комментарий исходника

```
Apply the snap config to 'snap' the target vertices to the same positions as the source vertices
@pre indices in the SnapConfig must be in range for the source and target vertices
```

<a id="sym-486618"></a>

## SnapConfig::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 35 · prototype

```
bool SnapConfig::IsValid(const Eigen::Matrix<T,3,-1> & sourceVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487209)

Комментарий исходника

```
! is the SnapConfig valid to apply for the supplied source and target vertices ie source and target vertex indices in range
```

<a id="sym-486619"></a>

## SnapConfig::WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 38 · prototype

```
void SnapConfig::WriteJson(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487211)

Комментарий исходника

```
! Write the SnapConfig to Json
```

<a id="sym-486620"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 43 · function

```
bool ToBinaryFile(FILE * pFile,const SnapConfig<T> & snapConfig)
```

AST · строки 43–51

```
45 Объявляет — bool success = true;
46 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.version)
47 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.sourceMesh)
48 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.sourceVertexIndices)
49 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.targetVertexIndices)
50 Возвращает success
```

<a id="sym-486621"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 54 · function

```
bool FromBinaryFile(FILE * pFile,SnapConfig<T> & snapConfig)
```

AST · строки 54–70

```
56 Объявляет — bool success = true;
57 Объявляет — int32_t version;
58 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
59 Если (success && version == 1)
61   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.sourceMesh)
62   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.sourceVertexIndices)
63   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.targetVertexIndices)
65 Иначе
67   Записывает в success значение false
69 Возвращает success
```

<a id="sym-486622"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 73 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,SnapConfig<T> & snapConfig)
```

AST · строки 73–97

```
75 Если (!stream)
77   Возвращает false
80 Объявляет — bool success = true;
81 Объявляет — int32_t version;
83 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
85 Если (success && version == 1)
87   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.sourceMesh)
88   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.sourceVertexIndices)
89   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.targetVertexIndices)
91 Иначе
93   Записывает в success значение false
96 Возвращает success
```

<a id="sym-486623"></a>

## SubdivisionMesh::Create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 20 · prototype

```
void SubdivisionMesh::Create(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-486624"></a>

## SubdivisionMesh::SetBaseMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 22 · prototype

```
void SubdivisionMesh::SetBaseMesh(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0488.md#sym-487213)

<a id="sym-486625"></a>

## SubdivisionMesh::SetBaseVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 23 · prototype

```
void SubdivisionMesh::SetBaseVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0488.md#sym-487214)

<a id="sym-486626"></a>

## SubdivisionMesh::EvaluateMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 25 · prototype

```
Mesh<T> SubdivisionMesh::EvaluateMesh(Eigen::VectorX<T> vertexDisplacements=Eigen::VectorX<T> ()) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487215)

<a id="sym-486627"></a>

## SubdivisionMesh::EvaluateWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 27 · prototype

```
Eigen::VectorX<T> SubdivisionMesh::EvaluateWeights(const Eigen::VectorX<T> & baseWeights) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487216)

<a id="sym-486628"></a>

## SubdivisionMesh::NumVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 29 · function

```
int SubdivisionMesh::NumVertices() const
```

Возвращает результат m_subdivisionMesh.NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает m_subdivisionMesh.NumVertices()
```

<a id="sym-486629"></a>

## SubdivisionMesh::GetSubdivisionMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 31 · function

```
const Mesh<T> & SubdivisionMesh::GetSubdivisionMesh() const
```

Границы Ctags · строки 31–31

```
31 Возвращает m_subdivisionMesh
```

<a id="sym-486630"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 13 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487217)

<a id="sym-486631"></a>

## TetConstraints::TetConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 31 · prototype

```
TetConstraints::TetConstraints()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486632"></a>

## TetConstraints::TetConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 32 · prototype

```
TetConstraints::TetConstraints(const TetConstraints & o)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486633"></a>

## TetConstraints::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 33 · prototype

```
TetConstraints & TetConstraints::operator =(const TetConstraints & o)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486634"></a>

## TetConstraints::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 36 · function

```
void TetConstraints::SetTopology(const Eigen::Matrix<int,4,-1> & tets)
```

Выполняет присваивание m_tets из tets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в m_tets значение tets
```

<a id="sym-486635"></a>

## TetConstraints::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 39 · prototype

```
void TetConstraints::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool allowInvertedTets=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487218)

Комментарий исходника

```
! Set the rest pose of the tetrahedral mesh.
```

<a id="sym-486636"></a>

## TetConstraints::SetTetsMask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 47 · prototype

```
void TetConstraints::SetTetsMask(const Eigen::Vector<int,-1> & mask)
```

[Разбор связанной реализации](symbols-0488.md#sym-487219)

Комментарий исходника

```
! Set mask for the tets.
it is different from fixing vertices in a MatrixVariable as
boundary primitives would still be evaluated.

(mask > 0) -> the tet is not optimized
(mask <= 0) -> the tet is optimized
```

<a id="sym-486637"></a>

## TetConstraints::ClearTetsMask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 50 · function

```
void TetConstraints::ClearTetsMask()
```

AST · строки 50–53

```
52 Записывает в m_mask значение Eigen::Vector<int, -1>(0)
```

<a id="sym-486638"></a>

## TetConstraints::NumTets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 56 · function

```
int TetConstraints::NumTets() const
```

AST · строки 56–56

```
56 Возвращает int(m_tets.cols())
```

<a id="sym-486639"></a>

## TetConstraints::InvRestFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 58 · function

```
const std::vector<Eigen::Matrix<T,3,3>> & TetConstraints::InvRestFrame() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_invRestFrame
```

<a id="sym-486640"></a>

## TetConstraints::SqrtRestVolume

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 59 · function

```
const std::vector<T> & TetConstraints::SqrtRestVolume() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_sqrtRestVolume
```

<a id="sym-486641"></a>

## TetConstraints::EvaluateStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 67 · prototype

```
DiffData<T> TetConstraints::EvaluateStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel=Corotated) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487226)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- corotated: r(x) = F(x) - R(F(x))
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(3)
```

<a id="sym-486642"></a>

## TetConstraints::SetupStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 71 · prototype

```
void TetConstraints::SetupStrain(const Eigen::Matrix<T,3,-1> & vertices,const T strainWeight,VertexConstraintsExt<T,9,4> & vertexConstraints) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487221)

Комментарий исходника

```
! Setup strain constraints in @p vertexConstraints.
It is not compatible with pre-stretch
```

<a id="sym-486643"></a>

## TetConstraints::EvaluateStrainLinearProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 79 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainLinearProjective(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel=Corotated,T minRange=T (1),T maxRange=T (1)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487222)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- linear elasticity: r(x) = F(x) - I
- corotated: r(x) = F(x) - R (where R is fixed to the rotation closest to F).
```

<a id="sym-486644"></a>

## TetConstraints::EvaluateVolumeLoss

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 90 · prototype

```
DiffData<T> TetConstraints::EvaluateVolumeLoss(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487223)

Комментарий исходника

```
Tetrahedral volume loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = det(F(x)) - 1
```

<a id="sym-486645"></a>

## TetConstraints::EvaluateVolumeLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 98 · prototype

```
DiffData<T> TetConstraints::EvaluateVolumeLossProjective(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight,T minRange=T (1),T maxRange=T (1)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487224)

Комментарий исходника

```
Tetrahedral volume loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is fixed to the volume preserving deformation closest to F)
```

<a id="sym-486646"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 105 · prototype

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,bool volumeWeighted=true,const std::vector<T> & perTetWeight=std::vector<T> ()) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487225)

Комментарий исходника

```
! @returns F(x)
```

<a id="sym-486647"></a>

## TetConstraints::EvaluateStrainActivation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 114 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainActivation(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & activations,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487228)

Комментарий исходника

```
Tetrahedral strain hyperelasticity evaluated in terms of activation.
Evaluates residual function r(x) and its Jacobian, e.g.
- r(x) = F(x) - R(x) * A
```

<a id="sym-486648"></a>

## TetConstraints::EvaluateDeformationGradientLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 123 · prototype

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradientLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & targetGradients,bool volumeWeighted) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487229)

Комментарий исходника

```
Evaluate residual and Jacobian between deformation gradient
and desired gradient value.
```

<a id="sym-486649"></a>

## TetConstraints::EvaluateGravityPotential

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 135 · prototype

```
DiffData<T> TetConstraints::EvaluateGravityPotential(const DiffDataMatrix<T,3,-1> & vertices,const T acceleration,const T density,const int hAxis=1) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487230)

Комментарий исходника

```
Evaluate gravity potential per-vertex
R(x) = mass * acceleration * location[hAxis]

The constraint is undefined for points below the zero plane.
In the current implementation, points under the zero plane are given zero potential
```

<a id="sym-486650"></a>

## TetConstraints::EvaluateCauchyGreenStrainTensor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 149 · prototype

```
Eigen::VectorX<T> TetConstraints::EvaluateCauchyGreenStrainTensor(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487231)

Комментарий исходника

```
Evaluates the Cauchy-Green tensor, e.g.
r(x) = 0.5 * (F^T * F - I)

It is useful for color coding the strain over a mesh.

The current implementation does not provide the Jacobian.
```

<a id="sym-486651"></a>

## TetConstraints::EvaluateStrainCorotated

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 159 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainCorotated(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487220)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- corotated: r(x) = F(x) - R(F(x))
```

<a id="sym-486652"></a>

## TetConstraints::EvaluateStrainNH

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 166 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainNH(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487227)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(3)
```

<a id="sym-486653"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 173 · prototype

```
Eigen::Matrix<T,3,3> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,const int * v,const int t) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487232)

Комментарий исходника

```
Evaluate elastic deformation gradient for one tet.
F_elastic = F_geometry * F_rest^-1
The elastic deformation gradient is employed in the elastic strain evaluation
```

<a id="sym-486654"></a>

## TetMesh::TetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 20 · prototype

```
TetMesh::TetMesh()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486655"></a>

## TetMesh::TetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 21 · prototype

```
TetMesh::TetMesh(const TetMesh & o)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486656"></a>

## TetMesh::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 22 · prototype

```
TetMesh & TetMesh::operator =(const TetMesh & o)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-486657"></a>

## TetMesh::NumVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 24 · function

```
int TetMesh::NumVertices() const
```

AST · строки 24–24

```
24 Возвращает int(m_vertices.cols())
```

<a id="sym-486658"></a>

## TetMesh::NumTets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 25 · function

```
int TetMesh::NumTets() const
```

AST · строки 25–25

```
25 Возвращает int(m_tets.cols())
```

<a id="sym-486659"></a>

## TetMesh::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 27 · function

```
const Eigen::Matrix<T,3,-1> & TetMesh::Vertices() const
```

Границы Ctags · строки 27–27

```
27 Возвращает m_vertices
```

<a id="sym-486660"></a>

## TetMesh::SetVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 28 · function

```
void TetMesh::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

Выполняет присваивание m_vertices из vertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в m_vertices значение vertices
```

<a id="sym-486661"></a>

## TetMesh::Tets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 30 · function

```
const Eigen::Matrix<int,4,-1> & TetMesh::Tets() const
```

Границы Ctags · строки 30–30

```
30 Возвращает m_tets
```

<a id="sym-486662"></a>

## TetMesh::SetTets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 31 · function

```
void TetMesh::SetTets(const Eigen::Matrix<int,4,-1> & tets)
```

Выполняет присваивание m_tets из tets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в m_tets значение tets
```

<a id="sym-486663"></a>

## TetMesh::LoadFromNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 34 · prototype

```
void TetMesh::LoadFromNPY(std::string vertices_fname,std::string tets_fname)
```

Комментарий исходника

```
! Loads m_vertices and m_tets from NPY files
```

<a id="sym-486664"></a>

## TetMesh::SaveToNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 37 · prototype

```
void TetMesh::SaveToNPY(std::string vertices_fname,std::string tets_fname) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487234)

Комментарий исходника

```
! Saves m_vertices and m_tets to NPY files
```

<a id="sym-486665"></a>

## TetMesh::BoundingBox

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 39 · prototype

```
void TetMesh::BoundingBox(Eigen::Vector3<T> & bbmin,Eigen::Vector3<T> & bbmax) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487235)

<a id="sym-486666"></a>

## TetMesh::CropByPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 42 · prototype

```
void TetMesh::CropByPlane(std::vector<bool> & tetMask,const Eigen::Vector<T,3> & normal,T offset) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487236)

Комментарий исходника

```
! Sets to false the tetMask tets which have at least one vertex below a plane specified by normal and offset
```

<a id="sym-486667"></a>

## TetMesh::FullVisualizationMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 45 · prototype

```
void TetMesh::FullVisualizationMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487237)

Комментарий исходника

```
! Sets a full visualization mesh: 12 triangles per tetrahedron
```

<a id="sym-486668"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 48 · prototype

```
void TetMesh::BoundaryMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent=nullptr) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487241)

Комментарий исходника

```
! Sets a boundary visualization mesh: one triangle per boundary face. tetPresent can flag tets to be ignored.
```

<a id="sym-486669"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 51 · prototype

```
void TetMesh::BoundaryMesh(Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent=nullptr) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487243)

Комментарий исходника

```
! Sets the boundary visualization mesh: one triangle per boundary face. tetPresent can flag tets to be ignored. Vertex indices are the same as for tets.
```

<a id="sym-486670"></a>

## TetMesh::BoundaryTets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 54 · prototype

```
std::vector<int> TetMesh::BoundaryTets() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487239)

Комментарий исходника

```
! @return all boundary tets
```

<a id="sym-486671"></a>

## TetMesh::TetVolumeStatistics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 56 · prototype

```
void TetMesh::TetVolumeStatistics(T & minVol,T & avgVol,T & maxVol,bool absValue=false) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487246)

<a id="sym-486672"></a>

## TetMesh::TetVolumes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TetMesh.h, строка 58 · prototype

```
Eigen::VectorX<T> TetMesh::TetVolumes() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487245)

<a id="sym-486673"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Triangle.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–37

```
20 Объявляет — const Eigen::Vector3<T>& e12 = v2 - v1;
21 Объявляет — const Eigen::Vector3<T>& e23 = v3 - v2;
22 Объявляет — const Eigen::Vector3<T>& e31 = v1 - v3;
23 Объявляет — const T l12 = e12.norm();
24 Объявляет — const T l23 = e23.norm();
25 Объявляет — const T l31 = e31.norm();
26 Объявляет — const T area2 = e12.cross(e23).norm();
27 Если (area2 > 0)
29   Объявляет — const T minL = std::min<T>(l12, std::min<T>(l23, l31));
30   Объявляет — const T diameter = (l12 * l23 * l31) / area2;
31   Возвращает diameter / minL
33 Иначе
35   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-486674"></a>

## ClosestPtPointTriangle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/Triangle.h, строка 44 · function

```
Eigen::Vector3<T> ClosestPtPointTriangle(Eigen::Vector3<T> p,Eigen::Vector3<T> a,Eigen::Vector3<T> b,Eigen::Vector3<T> c)
```

AST · строки 44–97

```
46 Объявляет — Eigen::Vector3<T> ab = b - a;
47 Объявляет — Eigen::Vector3<T> ac = c - a;
48 Объявляет — Eigen::Vector3<T> bc = c - b;
51 Объявляет — const T snom = (p - a).dot(ab);
52 Объявляет — const T sdenom = -(p - b).dot(ab);
55 Объявляет — const T tnom = (p - a).dot(ac);
56 Объявляет — const T tdenom = -(p - c).dot(ac);
57 Если ((snom <= 0) && (tnom <= 0))
57   Возвращает Eigen::Vector3<T>(1, 0, 0)
60 Объявляет — const T unom = (p - b).dot(bc);
61 Объявляет — const T udenom = -(p - c).dot(bc);
62 Если ((sdenom <= 0) && (unom <= 0))
62   Возвращает Eigen::Vector3<T>(0, 1, 0)
63 Если ((tdenom <= 0) && (udenom <= 0))
63   Возвращает Eigen::Vector3<T>(0, 0, 1)
65 Объявляет — const Eigen::Vector3<T> n = ab.cross(ac);
66 Объявляет — const T vc = n.dot((a - p).cross(b - p));
69 Если ((vc <= 0) && (snom >= 0) && (sdenom >= 0))
71   Объявляет — const T v = snom / (snom + sdenom);
72   Возвращает Eigen::Vector3<T>(T(1) - v, v, 0)
75 Объявляет — const T va = n.dot((b - p).cross(c - p));
78 Если ((va <= 0) && (unom >= 0) && (udenom >= 0))
80   Объявляет — const T w = unom / (unom + udenom);
81   Возвращает Eigen::Vector3<T>(0, T(1) - w, w)
84 Объявляет — const T vb = n.dot((c - p).cross(a - p));
87 Если ((vb <= 0) && (tnom >= 0) && (tdenom >= 0))
89   Объявляет — const T w = tnom / (tnom + tdenom);
90   Возвращает Eigen::Vector3<T>(T(1) - w, 0, w)
93 Объявляет — const T u = va / (va + vb + vc);
94 Объявляет — const T v = vb / (va + vb + vc);
95 Объявляет — const T w = 1.0f - u - v;
96 Возвращает Eigen::Vector3<T>(u, v, w)
```

<a id="sym-486675"></a>

## TriangleBending::TriangleBending

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 36 · prototype

```
TriangleBending::TriangleBending()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486676"></a>

## TriangleBending::TriangleBending

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 37 · prototype

```
TriangleBending::TriangleBending(const TriangleBending & o)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486677"></a>

## TriangleBending::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 38 · prototype

```
TriangleBending & TriangleBending::operator =(const TriangleBending & o)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486678"></a>

## TriangleBending::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 43 · prototype

```
void TriangleBending::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Комментарий исходника

```
Sets the triangles/topology for which to calculate the bending terms.
```

<a id="sym-486679"></a>

## TriangleBending::NumBendingTerms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 47 · function

```
int TriangleBending::NumBendingTerms() const
```

AST · строки 47–47

```
47 Возвращает int(m_trianglePairs.cols())
```

<a id="sym-486680"></a>

## TriangleBending::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 53 · prototype

```
void TriangleBending::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0488.md#sym-487248)

Комментарий исходника

```
Initializes the rest position for the bending constraints. Sets up the base data for both Quadratic and Dihedral
bending constraints.
```

<a id="sym-486681"></a>

## TriangleBending::EvaluateQuadratic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 70 · prototype

```
DiffData<T> TriangleBending::EvaluateQuadratic(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487249)

Комментарий исходника

```
Quadratic bending energy (energy = ||K x||_2^2) as described in
Bergou et al, "A Quadratic Bending Model for Inextensible Surfaces", see Implementation Details
as well as  Wardetzky et al, "Discrete Quadratic Curvature Energies", where Equation (7) is equivalent to the cotan formulation.
The latter shows the relationship to the Dihedral error.

The main issue of the quadratic bending model is that it is only accurate for inextensible surface i.e. surfaces that cannot
strain which is why the model is not scale invariant for different rest and deformed scales.
Also the model cannot differentiate between convex and concave curvature.
The advantage of the implementation is that the Jacobian is constant, though the Jacobian is also not fully
correct as it does not take the normalization of the target vector into account. (see implementation for details)

@param vertices       The current deformed vertex configuration.
@param bendingWeight  A global weighting factor: energy = bendingWeight ||K x||_2^2
```

<a id="sym-486682"></a>

## TriangleBending::EvaluateDihedral

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 82 · prototype

```
DiffData<T> TriangleBending::EvaluateDihedral(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487250)

Комментарий исходника

```
Dihedral bending energy (energy = (theta - theta_rest)^2 Le^2/Ae) as described in
Fröhlich and Botsch, "Example-Driven Deformations Based on Discrete Shells" and
Grinspun et al, "Discrete Shells", in each case Equation (2).
The advantage over the quadratic model is that it optimizes the dihedral angle of neighbouring triangles directly
and it is not influenced by any other in-plane deformation of the triangles. However, the cost is that

@param vertices       The current deformed vertex configuration.
@param bendingWeight  A global weighting factor.
```

<a id="sym-486683"></a>

## TriangleBending::EvaluateAngles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 85 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateAngles(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487251)

Комментарий исходника

```
! Calculates the dihedral angle for all neighbouring triangle pairs. Output size is NumBendingTerms().
```

<a id="sym-486684"></a>

## TriangleBending::RestBendingEnergy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 88 · function

```
const Eigen::VectorX<T> & TriangleBending::RestBendingEnergy() const
```

Границы Ctags · строки 88–88

```
88 Возвращает m_restBendingEnergy
```

<a id="sym-486685"></a>

## TriangleBending::RestEdgeAreaSqrt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 90 · function

```
const Eigen::VectorX<T> & TriangleBending::RestEdgeAreaSqrt() const
```

Границы Ctags · строки 90–90

```
90 Возвращает m_restEdgeAreaSqrt
```

<a id="sym-486686"></a>

## TriangleBending::RestAngle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 91 · function

```
const Eigen::VectorX<T> & TriangleBending::RestAngle() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_restAngle
```

<a id="sym-486687"></a>

## TriangleBending::RestEdgeLength

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 92 · function

```
const Eigen::VectorX<T> & TriangleBending::RestEdgeLength() const
```

Границы Ctags · строки 92–92

```
92 Возвращает m_restEdgeLength
```

<a id="sym-486688"></a>

## TriangleBending::TrianglePairs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 94 · function

```
const Eigen::Matrix<int,4,-1> TriangleBending::TrianglePairs() const
```

AST · строки 94–94

```
94 Возвращает m_trianglePairs
```

<a id="sym-486689"></a>

## TriangleBending::EvaluateQuadraticPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 97 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateQuadraticPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487252)

Комментарий исходника

```
! Evaluate the quadratic bending per edgepair, and then assign for each vertex the maximum bending value
```

<a id="sym-486690"></a>

## TriangleBending::EvaluateDihedralPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 100 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateDihedralPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487253)

Комментарий исходника

```
! Evaluate the diahedral bending per edgepair, and then assign for each vertex the maximum bending value
```

<a id="sym-486691"></a>

## TriangleDeformationGradient::TriangleDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 32 · prototype

```
TriangleDeformationGradient::TriangleDeformationGradient()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486692"></a>

## TriangleDeformationGradient::TriangleDeformationGradient

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 33 · prototype

```
TriangleDeformationGradient::TriangleDeformationGradient(const TriangleDeformationGradient & o)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486693"></a>

## TriangleDeformationGradient::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 34 · prototype

```
TriangleDeformationGradient & TriangleDeformationGradient::operator =(const TriangleDeformationGradient & o)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486694"></a>

## TriangleDeformationGradient::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 37 · prototype

```
void TriangleDeformationGradient::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Комментарий исходника

```
! Set the mesh topology
```

<a id="sym-486695"></a>

## TriangleDeformationGradient::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 40 · prototype

```
void TriangleDeformationGradient::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0488.md#sym-487255)

Комментарий исходника

```
! Set the rest pose
```

<a id="sym-486696"></a>

## TriangleDeformationGradient::NumTriangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 43 · function

```
int TriangleDeformationGradient::NumTriangles() const
```

AST · строки 43–43

```
43 Возвращает int(m_triangles.cols())
```

<a id="sym-486697"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 48 · prototype

```
Eigen::Matrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487256)

Комментарий исходника

```
Calculate the 3D deformation gradient from the rest pose (@see SetRestPose()) to @p vertices
```

<a id="sym-486698"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 56 · prototype

```
DiffDataMatrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487257)

Комментарий исходника

```
Calculate the 3D deformation gradient from the rest pose (@see SetRestPose()) to @p vertices.
As described in "Deformation Transfer for Detail-Preserving Surface Editing", by Botsch et al
the Gradient Matrix G does not need the normal, but instead is set to be zero. The Jacobian
output accordingly does not need the normal.
```

<a id="sym-486699"></a>

## TriangleStrain::TriangleStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 38 · prototype

```
TriangleStrain::TriangleStrain()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486700"></a>

## TriangleStrain::TriangleStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 39 · prototype

```
TriangleStrain::TriangleStrain(const TriangleStrain & o)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486701"></a>

## TriangleStrain::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 40 · prototype

```
TriangleStrain & TriangleStrain::operator =(const TriangleStrain & o)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486702"></a>

## TriangleStrain::SetTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 42 · prototype

```
void TriangleStrain::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Реализация для этой записи пока не установлена.

<a id="sym-486703"></a>

## TriangleStrain::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 44 · prototype

```
void TriangleStrain::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool areaWeighs=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487259)

<a id="sym-486704"></a>

## TriangleStrain::SqrtRestArea

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 46 · function

```
const std::vector<T> & TriangleStrain::SqrtRestArea() const
```

Границы Ctags · строки 46–53

```
48 Если (m_sqrtRestArea.size() != m_invRestFrame2D.size())
50   Вызывает CARBON_CRITICAL("Square root areas are available only if the rest pose is set with the flag areaWeighs = true.")
52 Возвращает m_sqrtRestArea
```

<a id="sym-486705"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 64 · prototype

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda=T (1),const T maxLambda=T (1)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487260)

Комментарий исходника

```
Triangle projective strain
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is the closest feasible deformation gradient)

Triangle inversions are handled according to inversionCheck.
(inversionCheckinversionCheck[i] < 0) -> the triangle is flipped and the eigenvalue of the deformation gradient is reflected

(maxLambda > 1) and (minLambda < 1) define the maximum allowed stretch and compression
```

<a id="sym-486706"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 72 · function

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const T minLambda=T (1),const T maxLambda=T (1)) const
```

AST · строки 72–75

```
74 Возвращает EvaluateProjectiveStrain(vertices, strainWeight, Eigen::Vector<T, -1>(0), minLambda, maxLambda)
```

<a id="sym-486707"></a>

## TriangleStrain::EvaluateGreenStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 77 · prototype

```
DiffData<T> TriangleStrain::EvaluateGreenStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487261)

<a id="sym-486708"></a>

## TriangleStrain::EvaluateNHStrain

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 84 · prototype

```
DiffData<T> TriangleStrain::EvaluateNHStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487262)

Комментарий исходника

```
Triangular strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(2)
```

<a id="sym-486709"></a>

## TriangleStrain::Triangles

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 86 · function

```
const Eigen::Matrix<int,3,-1> & TriangleStrain::Triangles() const
```

Границы Ctags · строки 86–86

```
86 Возвращает m_triangles
```

<a id="sym-486710"></a>

## TriangleStrain::EvaluateProjectiveStrainPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 89 · prototype

```
Eigen::VectorX<T> TriangleStrain::EvaluateProjectiveStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487263)

Комментарий исходника

```
! Evaluate the projective strain per triangle, and then assign for each vertex the maximum strain value
```

<a id="sym-486711"></a>

## TriangleStrain::EvaluateGreenStrainPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 92 · prototype

```
Eigen::VectorX<T> TriangleStrain::EvaluateGreenStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487264)

Комментарий исходника

```
! Evaluate the green strain per triangle, and then assign for each vertex the maximum strain value
```

<a id="sym-486712"></a>

## TriangleStrain::EvaluateAreaLoss

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 98 · prototype

```
DiffData<T> TriangleStrain::EvaluateAreaLoss(const DiffDataMatrix<T,3,-1> & vertices,T areaWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487265)

Комментарий исходника

```
Triangle area loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = sqrt(det(F(x).T * F)) - 1
```

<a id="sym-486713"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 109 · prototype

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda=T (1),const T maxLambda=T (1)) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487266)

Комментарий исходника

```
Triangle projective area loss
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is fixed to the area preserving deformation closest to F)

Triangle inversions are handled according to inversionCheck.
(inversionCheckinversionCheck[i] < 0) -> the triangle is flipped and the eigenvalue of the deformation gradient is reflected

(maxLambda > 1) and (minLambda < 1) define the maximum allowed stretch and compression
```

<a id="sym-486714"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 117 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const T minLambda=T (1),const T maxLambda=T (1)) const
```

AST · строки 117–120

```
119 Возвращает EvaluateAreaLossProjective(vertices, areaWeight, Eigen::Vector<T, -1>(0), minLambda, maxLambda)
```

<a id="sym-486715"></a>

## VertexConstraints::NumberOfConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 28 · function

```
int64_t VertexConstraints::NumberOfConstraints() const
```

AST · строки 28–28

```
28 Возвращает m_numConstraints
```

<a id="sym-486716"></a>

## VertexConstraints::NumberOfReservedConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 30 · function

```
int64_t VertexConstraints::NumberOfReservedConstraints() const
```

AST · строки 30–30

```
30 Возвращает m_reservedConstraints
```

<a id="sym-486717"></a>

## VertexConstraints::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 32 · function

```
void VertexConstraints::Clear(bool clearMemory=false)
```

AST · строки 32–43

```
34 Записывает в m_numConstraints значение 0
35 Если (clearMemory)
37   Вызывает m_vIDs.resize(0)
38   Вызывает m_weightsPerVertex.resize(0)
39   Вызывает m_residuals.resize(0)
40   Вызывает m_jacobians.resize(0)
41   Записывает в m_reservedConstraints значение 0
```

<a id="sym-486718"></a>

## VertexConstraints::ResizeToFitAdditionalConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 45 · function

```
void VertexConstraints::ResizeToFitAdditionalConstraints(int64_t numAdditionalConstraints)
```

AST · строки 45–56

```
47 Объявляет — const int64_t requiredAdditionalConstraints = (NumberOfConstraints() + numAdditionalConstraints) - m_reservedConstraints;
48 Если (requiredAdditionalConstraints > 0)
50   Обновляет m_reservedConstraints операцией += с requiredAdditionalConstraints
51   Вызывает m_vIDs.resize(m_reservedConstraints)
52   Вызывает m_weightsPerVertex.resize(m_reservedConstraints)
53   Вызывает m_residuals.resize(m_reservedConstraints)
54   Вызывает m_jacobians.resize(m_reservedConstraints)
```

<a id="sym-486719"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 58 · function

```
void VertexConstraints::AddConstraint(const Eigen::Vector<int,NumConstraintVertices> & vIDs,const Eigen::Vector<T,NumConstraintVertices> & weightsPerVertex,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 58–69

```
63 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
64 Записывает в m_vIDs[NumberOfConstraints()] значение vIDs
65 Записывает в m_weightsPerVertex[NumberOfConstraints()] значение weightsPerVertex
66 Записывает в m_residuals[NumberOfConstraints()] значение residual
67 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
68 Операция — m_numConstraints++
```

<a id="sym-486720"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 71 · function

```
void VertexConstraints::AddConstraint(int vID,const T residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 71–81

```
73 Операция — static_assert(NumConstraintVertices == 1);
74 Операция — static_assert(ResidualSize == 1);
75 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
76 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
77 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
78 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
79 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
80 Операция — m_numConstraints++
```

<a id="sym-486721"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 83 · function

```
void VertexConstraints::AddConstraint(int vID,const T residual,Eigen::Matrix<T,ResidualSize,3> && jacobian)
```

AST · строки 83–93

```
85 Операция — static_assert(NumConstraintVertices == 1);
86 Операция — static_assert(ResidualSize == 1);
87 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
88 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
89 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
90 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
91 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
92 Операция — m_numConstraints++
```

<a id="sym-486722"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 95 · function

```
void VertexConstraints::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 95–104

```
97 Операция — static_assert(NumConstraintVertices == 1);
98 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
99 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
100 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
101 Записывает в m_residuals[NumberOfConstraints()] значение residual
102 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
103 Операция — m_numConstraints++
```

<a id="sym-486723"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 106 · function

```
void VertexConstraints::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,Eigen::Matrix<T,ResidualSize,3> && jacobian)
```

AST · строки 106–115

```
108 Операция — static_assert(NumConstraintVertices == 1);
109 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
110 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
111 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
112 Записывает в m_residuals[NumberOfConstraints()] значение residual
113 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
114 Операция — m_numConstraints++
```

<a id="sym-486724"></a>

## VertexConstraints::Residual

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 117 · function

```
Eigen::Ref<const Eigen::VectorX<T>> VertexConstraints::Residual() const
```

AST · строки 117–120

```
119 Возвращает Eigen::Map<const Eigen::VectorX<T>>(m_residuals.front().data(), NumberOfConstraints() * ResidualSize)
```

<a id="sym-486725"></a>

## VertexConstraints::EvaluateResidual

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 122 · function

```
Eigen::VectorX<T> VertexConstraints::EvaluateResidual(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & baseVertices) const
```

AST · строки 122–137

```
124 Объявляет — Eigen::VectorX<T> residual = Residual();
126 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
128   Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
130     Обновляет residual.segment(i * ResidualSize, ResidualSize).noalias() операцией += с m_weightsPerVertex[i][k] * m_jacobians[i] * (vertices.col(m_vIDs[i][k]) - baseVertices.col(m_vIDs[i][k]))
136 Возвращает residual
```

<a id="sym-486726"></a>

## VertexConstraints::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 139 · function

```
Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> VertexConstraints::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian,Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & denseVertexConstraintJacobian,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

AST · строки 139–184

```
144 Если ((denseVertexConstraintJacobian.rows() < NumberOfConstraints() * ResidualSize) || (denseVertexConstraintJacobian.cols() < denseVertexJacobian.cols()))
147   Вызывает denseVertexConstraintJacobian.resize(NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
150 Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; ++i) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() = m_weightsPerVertex[i][0] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols()); if constexpr (NumConstraintVertices > 1) { for (int k = 1; k < NumConstraintVertices; ++k) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() += m_weightsPerVertex[i][k] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols()); } } } };
174 Если (taskThreadPool)
176   Вызывает taskThreadPool->AddTaskRangeAndWait(int(NumberOfConstraints()), process)
178 Иначе
180   Вызывает process(0, int(NumberOfConstraints()))
183 Возвращает denseVertexConstraintJacobian.block(0, 0, NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
```

<a id="sym-486727"></a>

## VertexConstraints::EvaluateJacobian::__anon3578ab630102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 150 · function

```
VertexConstraints::EvaluateJacobian::__anon3578ab630102(int start, int end)
```

Лямбда AST · строки 150–172

```
150 Захват лямбды — [&]
151 Цикл — for (int i = start; i < end; ++i)
153   Записывает в denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() значение m_weightsPerVertex[i][0] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols())
159   Если (NumConstraintVertices > 1)
161     Цикл — for (int k = 1; k < NumConstraintVertices; ++k)
163       Обновляет denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() операцией += с m_weightsPerVertex[i][k] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols())
```

<a id="sym-486728"></a>

## VertexConstraints::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 186 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> VertexConstraints::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian) const
```

AST · строки 186–191

```
188 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> denseVertexConstraintJacobian;
189 Вызывает EvaluateJacobian(denseVertexJacobian, denseVertexConstraintJacobian)
190 Возвращает denseVertexConstraintJacobian
```

<a id="sym-486729"></a>

## VertexConstraints::SparseJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 193 · function

```
SparseMatrix<T> VertexConstraints::SparseJacobian(int numVertices) const
```

AST · строки 193–213

```
195 Объявляет — SparseMatrix<T> localJacobian(NumberOfConstraints() * ResidualSize, numVertices * 3);
196 Вызывает localJacobian.reserve(NumberOfConstraints() * ResidualSize * NumConstraintVertices * 3)
197 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
199   Цикл — for (int j = 0; j < ResidualSize; ++j)
201     Вызывает localJacobian.startVec(i * ResidualSize + j)
202     Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
204       Цикл — for (int l = 0; l < 3; ++l)
206         Записывает в localJacobian.insertBackByOuterInner(i * ResidualSize + j, 3 * m_vIDs[i][k] + l) значение m_weightsPerVertex[i][k] * m_jacobians[i](j, l)
211 Вызывает localJacobian.finalize()
212 Возвращает localJacobian
```

<a id="sym-486730"></a>

## VertexConstraints::Jacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 215 · function

```
const std::vector<Eigen::Matrix<T,ResidualSize,3>> & VertexConstraints::Jacobians() const
```

Границы Ctags · строки 215–215

```
215 Возвращает m_jacobians
```

<a id="sym-486731"></a>

## VertexConstraints::VertexIDs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 216 · function

```
const std::vector<Eigen::Vector<int,NumConstraintVertices>> & VertexConstraints::VertexIDs() const
```

Границы Ctags · строки 216–216

```
216 Возвращает m_vIDs
```

<a id="sym-486732"></a>

## VertexConstraints::WeightsPerVertex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 217 · function

```
const std::vector<Eigen::Vector<T,NumConstraintVertices>> & VertexConstraints::WeightsPerVertex() const
```

Границы Ctags · строки 217–217

```
217 Возвращает m_weightsPerVertex
```

<a id="sym-486733"></a>

## VertexConstraintsExt::NumberOfConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 242 · function

```
int64_t VertexConstraintsExt::NumberOfConstraints() const
```

AST · строки 242–242

```
242 Возвращает m_numConstraints
```

<a id="sym-486734"></a>

## VertexConstraintsExt::NumberOfReservedConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 244 · function

```
int64_t VertexConstraintsExt::NumberOfReservedConstraints() const
```

AST · строки 244–244

```
244 Возвращает m_reservedConstraints
```

<a id="sym-486735"></a>

## VertexConstraintsExt::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 246 · function

```
void VertexConstraintsExt::Clear(bool clearMemory=false)
```

AST · строки 246–256

```
248 Записывает в m_numConstraints значение 0
249 Если (clearMemory)
251   Вызывает m_vIDs.resize(0)
252   Вызывает m_residuals.resize(0)
253   Вызывает m_jacobians.resize(0)
254   Записывает в m_reservedConstraints значение 0
```

<a id="sym-486736"></a>

## VertexConstraintsExt::ResizeToFitAdditionalConstraints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 258 · function

```
void VertexConstraintsExt::ResizeToFitAdditionalConstraints(int64_t numAdditionalConstraints)
```

AST · строки 258–268

```
260 Объявляет — const int64_t requiredAdditionalConstraints = (NumberOfConstraints() + numAdditionalConstraints) - m_reservedConstraints;
261 Если (requiredAdditionalConstraints > 0)
263   Обновляет m_reservedConstraints операцией += с requiredAdditionalConstraints
264   Вызывает m_vIDs.resize(m_reservedConstraints)
265   Вызывает m_residuals.resize(m_reservedConstraints)
266   Вызывает m_jacobians.resize(m_reservedConstraints)
```

<a id="sym-486737"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 270 · function

```
void VertexConstraintsExt::AddConstraint(const Eigen::Vector<int,NumConstraintVertices> & vIDs,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 270–281

```
276 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
277 Записывает в m_vIDs[NumberOfConstraints()] значение vIDs
278 Записывает в m_residuals[NumberOfConstraints()] значение residual
279 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
280 Операция — m_numConstraints++
```

<a id="sym-486738"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 283 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const T residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 283–292

```
285 Операция — static_assert(NumConstraintVertices == 1);
286 Операция — static_assert(ResidualSize == 1);
287 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
288 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
289 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
290 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
291 Операция — m_numConstraints++
```

<a id="sym-486739"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 294 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const T residual,Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> && jacobian)
```

AST · строки 294–303

```
296 Операция — static_assert(NumConstraintVertices == 1);
297 Операция — static_assert(ResidualSize == 1);
298 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
299 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
300 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
301 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
302 Операция — m_numConstraints++
```

<a id="sym-486740"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 305 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 305–313

```
307 Операция — static_assert(NumConstraintVertices == 1);
308 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
309 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
310 Записывает в m_residuals[NumberOfConstraints()] значение residual
311 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
312 Операция — m_numConstraints++
```

<a id="sym-486741"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 315 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> && jacobian)
```

AST · строки 315–323

```
317 Операция — static_assert(NumConstraintVertices == 1);
318 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
319 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
320 Записывает в m_residuals[NumberOfConstraints()] значение residual
321 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
322 Операция — m_numConstraints++
```

<a id="sym-486742"></a>

## VertexConstraintsExt::Residual

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 325 · function

```
Eigen::Ref<const Eigen::VectorX<T>> VertexConstraintsExt::Residual() const
```

AST · строки 325–328

```
327 Возвращает Eigen::Map<const Eigen::VectorX<T>>(m_residuals.front().data(), NumberOfConstraints() * ResidualSize)
```

<a id="sym-486743"></a>

## VertexConstraintsExt::EvaluateResidual

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 330 · function

```
Eigen::VectorX<T> VertexConstraintsExt::EvaluateResidual(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & baseVertices) const
```

AST · строки 330–345

```
332 Объявляет — Eigen::VectorX<T> residual = Residual();
334 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
336   Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
338     Обновляет residual.segment(i * ResidualSize, ResidualSize).noalias() операцией += с m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * (vertices.col(m_vIDs[i][k]) - baseVertices.col(m_vIDs[i][k]))
344 Возвращает residual
```

<a id="sym-486744"></a>

## VertexConstraintsExt::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 347 · function

```
Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> VertexConstraintsExt::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian,Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & denseVertexConstraintJacobian,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

AST · строки 347–392

```
352 Если ((denseVertexConstraintJacobian.rows() < NumberOfConstraints() * ResidualSize) || (denseVertexConstraintJacobian.cols() < denseVertexJacobian.cols()))
355   Вызывает denseVertexConstraintJacobian.resize(NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
358 Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; ++i) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() = m_jacobians[i].block(0, 0, ResidualSize, 3) * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols()); if constexpr (NumConstraintVertices > 1) { for (int k = 1; k < NumConstraintVertices; ++k) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() += m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * denseVertexJacobian.block( 3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols()); } } } };
382 Если (taskThreadPool)
384   Вызывает taskThreadPool->AddTaskRangeAndWait(int(NumberOfConstraints()), process)
386 Иначе
388   Вызывает process(0, int(NumberOfConstraints()))
391 Возвращает denseVertexConstraintJacobian.block(0, 0, NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
```

<a id="sym-486745"></a>

## VertexConstraintsExt::EvaluateJacobian::__anon3578ab630202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 358 · function

```
VertexConstraintsExt::EvaluateJacobian::__anon3578ab630202(int start, int end)
```

Лямбда AST · строки 358–380

```
358 Захват лямбды — [&]
359 Цикл — for (int i = start; i < end; ++i)
361   Записывает в denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() значение m_jacobians[i].block(0, 0, ResidualSize, 3) * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols())
366   Если (NumConstraintVertices > 1)
368     Цикл — for (int k = 1; k < NumConstraintVertices; ++k)
370       Обновляет denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() операцией += с m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * denseVertexJacobian.block( 3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols())
```

<a id="sym-486746"></a>

## VertexConstraintsExt::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 394 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> VertexConstraintsExt::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian) const
```

AST · строки 394–399

```
396 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> denseVertexConstraintJacobian;
397 Вызывает EvaluateJacobian(denseVertexJacobian, denseVertexConstraintJacobian)
398 Возвращает denseVertexConstraintJacobian
```

<a id="sym-486747"></a>

## VertexConstraintsExt::SparseJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 401 · function

```
SparseMatrix<T> VertexConstraintsExt::SparseJacobian(int numVertices) const
```

AST · строки 401–421

```
403 Объявляет — SparseMatrix<T> localJacobian(NumberOfConstraints() * ResidualSize, numVertices * 3);
404 Вызывает localJacobian.reserve(NumberOfConstraints() * ResidualSize * NumConstraintVertices * 3)
405 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
407   Цикл — for (int j = 0; j < ResidualSize; ++j)
409     Вызывает localJacobian.startVec(i * ResidualSize + j)
410     Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
412       Цикл — for (int l = 0; l < 3; ++l)
414         Записывает в localJacobian.insertBackByOuterInnerUnordered(i * ResidualSize + j, 3 * m_vIDs[i][k] + l) значение m_jacobians[i](j, 3 * k + l)
419 Вызывает localJacobian.finalize()
420 Возвращает localJacobian
```

<a id="sym-486748"></a>

## VertexConstraintsExt::Residuals

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 423 · function

```
const std::vector<Eigen::Vector<T,ResidualSize>> & VertexConstraintsExt::Residuals() const
```

Границы Ctags · строки 423–423

```
423 Возвращает m_residuals
```

<a id="sym-486749"></a>

## VertexConstraintsExt::Jacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 424 · function

```
const std::vector<Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices>> & VertexConstraintsExt::Jacobians() const
```

Границы Ctags · строки 424–424

```
424 Возвращает m_jacobians
```

<a id="sym-486750"></a>

## VertexConstraintsExt::VertexIDs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 425 · function

```
const std::vector<Eigen::Vector<int,NumConstraintVertices>> & VertexConstraintsExt::VertexIDs() const
```

Границы Ctags · строки 425–425

```
425 Возвращает m_vIDs
```

<a id="sym-486751"></a>

## VertexLaplacian::VertexLaplacian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 30 · prototype

```
VertexLaplacian::VertexLaplacian()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486752"></a>

## VertexLaplacian::VertexLaplacian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 31 · prototype

```
VertexLaplacian::VertexLaplacian(const VertexLaplacian & o)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486753"></a>

## VertexLaplacian::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 32 · prototype

```
VertexLaplacian & VertexLaplacian::operator =(const VertexLaplacian & o)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-486754"></a>

## VertexLaplacian::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 39 · prototype

```
void VertexLaplacian::SetRestPose(const Mesh<T> & mesh,Type type=Type::COTAN)
```

[Разбор связанной реализации](symbols-0488.md#sym-487269)

Комментарий исходника

```
Sets the rest pose i.e. defines the Laplacian matrix with weights depending on @p type
For all types, the resulting Laplacian weights are normalized and divided by the squared root of the vertex area.
This means that the resulting vertex laplacian is scale invariant.
```

<a id="sym-486755"></a>

## VertexLaplacian::EvaluateLaplacianOnOffsets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 46 · prototype

```
DiffDataMatrix<T,3,-1> VertexLaplacian::EvaluateLaplacianOnOffsets(const DiffDataMatrix<T,3,-1> & vertexOffsets,const T laplacianWeight) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487270)

Комментарий исходника

```
Evaluate Ldx (instead of Lx - Lx0)
@param vertexOffset   The current deformed vertex configuration.
@param laplacianWeight  A global weighting factor: energy = laplacianWeight ||L dx||_2^2
```

<a id="sym-486756"></a>

## VertexLaplacian::LaplacianMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 53 · prototype

```
SparseMatrix<T> VertexLaplacian::LaplacianMatrix(const Mesh<T> & mesh,Type type=Type::COTAN,int dim=1)
```

Комментарий исходника

```
@brief Calculates the laplacian matrix
@param dim Set the output dimension i.e. 3 if we use a laplacian per vertex
```

<a id="sym-486757"></a>

## WrapDeformerParams::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 40 · prototype

```
bool WrapDeformerParams::ReadJson(const JsonElement & element)
```

Реализация для этой записи пока не установлена.

<a id="sym-486758"></a>

## WrapDeformer::WrapDeformer

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 54 · function

```
WrapDeformer::WrapDeformer()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-486759"></a>

## WrapDeformer::SetMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 60 · prototype

```
void WrapDeformer::SetMeshes(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh)
```

[Разбор связанной реализации](symbols-0488.md#sym-487275)

Комментарий исходника

```
set the driver and wrapped meshes without initializing. Note that the driver mesh must contain triangles only. Note that this does NOT 
re-initialize the other internals of the class and can be used as a means to (re)set the meshes if they have been stored separately from the class
```

<a id="sym-486760"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 63 · prototype

```
void WrapDeformer::Init(const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0488.md#sym-487276)

Комментарий исходника

```
! initialize the deformer from parameters. The driver and wrapped meshes must have been set already.
```

<a id="sym-486761"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 66 · prototype

```
void WrapDeformer::Init(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh,const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0488.md#sym-487274)

Комментарий исходника

```
! initialize the deformer from the driver mesh, the wrapped mesh, and parameters. Note that the driver mesh must contain triangles only, and if specified, wrappedMeshIndicesToApplyTo must be in range
```

<a id="sym-486762"></a>

## WrapDeformer::Deform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 73 · prototype

```
void WrapDeformer::Deform(const Eigen::Matrix<T,3,-1> & deformedDriverMeshVertices,Eigen::Matrix<T,3,-1> & deformedWrappedMeshVertices) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487279)

Комментарий исходника

```
apply the deformer to the driver mesh vertices to give deformedWrappedMeshVertices as a result; deformedDriverMeshVertices must contain the correct number of vertices. 
Note that if you have specified wrappedMeshIndicesToApplyTo, if the input deformedWrappedMeshVertices contains vertices and is of the correct size, any vertices not specified in 
wrappedMeshIndicesToApplyTo will be set to the values of those in deformedWrappedMeshVertices
```

<a id="sym-486763"></a>

## WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 78 · prototype

```
void WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates(std::vector<BarycentricCoordinates<T>> & driverMeshClosestPointBarycentricCoordinates) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487278)

Комментарий исходника

```
once initialized, get the barycentric coordinates of the closest point on the driver mesh to each point on the wrapped mesh ie the highest weighted in the wrap deformer
```

<a id="sym-486764"></a>

## WrapDeformer::Params

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 80 · prototype

```
const WrapDeformerParams<T> & WrapDeformer::Params() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487277)

<a id="sym-486765"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 100 · prototype

```
bool ToBinaryFile(FILE * pFile,const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0488.md#sym-487272)

<a id="sym-486766"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 103 · prototype

```
bool FromBinaryFile(FILE * pFile,WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0488.md#sym-487273)

<a id="sym-486767"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 106 · prototype

```
bool ToBinaryFile(FILE * pFile,const WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0488.md#sym-487280)

<a id="sym-486768"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 109 · prototype

```
bool FromBinaryFile(FILE * pFile,WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0488.md#sym-487281)

<a id="sym-486769"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 112 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0488.md#sym-487282)

<a id="sym-486770"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 115 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0488.md#sym-487283)

<a id="sym-486771"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 13 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::mkl)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-486772"></a>

## CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 23 · prototype

```
void CreateEigenSparseMatrix(sparse_matrix_t mklA,Eigen::SparseMatrix<T,Options> & A)
```

[Разбор связанной реализации](symbols-0488.md#sym-487296)

Комментарий исходника

```
! Creates an Eigen Sparse matrix from an MKL sparse matrix.
```

<a id="sym-486773"></a>

## ComputeAtA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 27 · prototype

```
void ComputeAtA(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AtA)
```

[Разбор связанной реализации](symbols-0488.md#sym-487297)

Комментарий исходника

```
! Calculates AAt = A * A.transpose().
```

<a id="sym-486774"></a>

## ComputeAAt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 32 · prototype

```
void ComputeAAt(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AAt)
```

[Разбор связанной реализации](symbols-0488.md#sym-487298)

Комментарий исходника

```
! Calculates AAt = A * A.transpose().
```

<a id="sym-486775"></a>

## ComputeAAt_UpperOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 39 · prototype

```
void ComputeAAt_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AAt)
```

[Разбор связанной реализации](symbols-0488.md#sym-487299)

Комментарий исходника

```
Calculates AAt for the upper triangular matrix only. Note that this is currently
slower than ComputeAAt above, so for now this should be used.
```

<a id="sym-486776"></a>

## ComputeAtA_UpperOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 46 · prototype

```
void ComputeAtA_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AtA)
```

Комментарий исходника

```
Calculates AtA for the upper triangular matrix only. Note that this is currently
slower than ComputeAAt above, so for now this should be used.
```

<a id="sym-486777"></a>

## SparseMatrixMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 50 · function

```
void SparseMatrixMultiply(const Eigen::SparseMatrix<T,Options> & A,bool transposeA,const Eigen::SparseMatrix<T,Options> & B,bool transposeB,Eigen::SparseMatrix<T,Options> & C)
```

AST · строки 50–93

```
56 Если ((A.nonZeros() == 0) || (B.nonZeros() == 0))
59   Объявляет — const size_t C_rows = transposeA ? A.cols() : A.rows();
60   Объявляет — const size_t C_cols = transposeB ? B.rows() : B.cols();
61   Вызывает C.resize(C_rows, C_cols)
62   Вызывает C.resizeNonZeros(0)
63   Завершает вызов без значения
66 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
67 Объявляет — sparse_matrix_t mklB = CreateMKLSparseMatrix(B);
69 Объявляет — sparse_matrix_t mklC = nullptr;
70 Объявляет — matrix_descr descr { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
71 Объявляет — sparse_status_t status = mkl_sparse_sp2m(transposeA ? SPARSE_OPERATION_TRANSPOSE : SPARSE_OPERATION_NON_TRANSPOSE, descr, mklA, transposeB ? SPARSE_OPERATION_TRANSPOSE : SPARSE_OPERATION_NON_TRANSPOSE, descr, mklB, SPARSE_STAGE_FULL_MULT, &mklC);
78 Если (status != SPARSE_STATUS_SUCCESS)
80   Вызывает mkl_sparse_destroy(mklA)
81   Вызывает mkl_sparse_destroy(mklB)
82   Вызывает CARBON_CRITICAL(std::string("failure to perform sparse matrix product ") + std::to_string(status))
86 Вызывает mkl_sparse_order(mklC)
88 Вызывает CreateEigenSparseMatrix(mklC, C)
90 Вызывает mkl_sparse_destroy(mklA)
91 Вызывает mkl_sparse_destroy(mklB)
92 Вызывает mkl_sparse_destroy(mklC)
```

<a id="sym-486778"></a>

## SparseMatrixReorder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/MKLWrapper.h, строка 97 · function

```
void SparseMatrixReorder(Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 97–112

```
99 Если (A.nonZeros() == 0)
101   Завершает вызов без значения
104 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
105 Объявляет — sparse_status_t status = mkl_sparse_order(mklA);
106 Если (status != SPARSE_STATUS_SUCCESS)
108   Вызывает mkl_sparse_destroy(mklA)
109   Вызывает CARBON_CRITICAL(std::string("failure to reorder the matrix ") + std::to_string(status))
111 Вызывает mkl_sparse_destroy(mklA)
```

<a id="sym-486779"></a>

## random

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 32 · function

```
T random()
```

AST · строки 32–32

```
32 Возвращает T(std::rand()) / T(RAND_MAX)
```

<a id="sym-486780"></a>

## clamp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 35 · function

```
T clamp(T value,T minValue,T maxValue)
```

AST · строки 35–40

```
37 Если (value < minValue)
37   Возвращает minValue
38 Иначе
38   Если (value < maxValue)
38     Возвращает value
39 Возвращает maxValue
```

<a id="sym-486781"></a>

## clamped_acos

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 43 · function

```
T clamped_acos(T value)
```

AST · строки 43–57

```
45 Если (value <= -1)
47   Возвращает T(CARBON_PI)
49 Иначе
49   Если (value >= 1)
51     Возвращает 0
53   Иначе
55     Возвращает acos(value)
```

<a id="sym-486782"></a>

## cotangent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 61 · function

```
T cotangent(const Eigen::Vector3<T> & a,const Eigen::Vector3<T> & b)
```

AST · строки 61–66

```
63 Объявляет — const T cosAB = a.dot(b);
64 Объявляет — const T sinAB = std::sqrt(a.dot(a) * b.dot(b) - cosAB * cosAB);
65 Возвращает sinAB > 0 ? cosAB / sinAB : std::numeric_limits<T>::max()
```

<a id="sym-486783"></a>

## rad2degreeScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 69 · function

```
T rad2degreeScale()
```

Возвращает результат T с аргументами 180.0 / CARBON_PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает T(180.0 / CARBON_PI)
```

<a id="sym-486784"></a>

## rad2degree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 73 · function

```
T rad2degree(T deg)
```

AST · строки 73–73

```
73 Возвращает deg * rad2degreeScale<T>()
```

<a id="sym-486785"></a>

## degree2radScale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 77 · function

```
T degree2radScale()
```

Возвращает результат T с аргументами CARBON_PI / 180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает T(CARBON_PI / 180.0)
```

<a id="sym-486786"></a>

## degree2rad

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 80 · function

```
T degree2rad(T rad)
```

AST · строки 80–80

```
80 Возвращает rad * degree2radScale<T>()
```

<a id="sym-486787"></a>

## RoundUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 82 · function

```
int RoundUp(int value,int multiple)
```

AST · строки 82–86

```
84 Объявляет — const int offset = value % multiple;
85 Возвращает (offset > 0) ? (value - offset + multiple) : value
```

<a id="sym-486788"></a>

## RoundDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 88 · function

```
int RoundDown(int value,int multiple)
```

AST · строки 88–88

```
88 Возвращает value - (value % multiple)
```

<a id="sym-486789"></a>

## isIdentityMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 92 · function

```
bool isIdentityMatrix(const SparseMatrix<T> & mat)
```

AST · строки 92–100

```
94 Объявляет — bool isIdentity = (mat.rows() == mat.cols()) && (mat.rows() == mat.nonZeros());
95 Цикл — for (size_t i = 0; i < int(mat.rows()) && isIdentity; i++)
97   Записывает в isIdentity значение (mat.valuePtr()[i] == T(1) && mat.innerIndexPtr()[i] == i)
99 Возвращает isIdentity
```

<a id="sym-486790"></a>

## CrossProductMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 111 · function

```
Eigen::Matrix<T,3,3> CrossProductMatrix(const Eigen::Vector<T,3> & vec)
```

AST · строки 111–124

```
113 Объявляет — Eigen::Matrix<T, 3, 3> mat;
114 Записывает в mat.coeffRef(0, 0) значение 0
115 Записывает в mat.coeffRef(1, 0) значение vec[2]
116 Записывает в mat.coeffRef(2, 0) значение -vec[1]
117 Записывает в mat.coeffRef(0, 1) значение -vec[2]
118 Записывает в mat.coeffRef(1, 1) значение 0
119 Записывает в mat.coeffRef(2, 1) значение vec[0]
120 Записывает в mat.coeffRef(0, 2) значение vec[1]
121 Записывает в mat.coeffRef(1, 2) значение -vec[0]
122 Записывает в mat.coeffRef(2, 2) значение 0
123 Возвращает mat
```

<a id="sym-486791"></a>

## AddSparseMatricesAndPadColumns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 135 · function

```
SparseMatrix<T> AddSparseMatricesAndPadColumns(const SparseMatrix<T> & A,const SparseMatrix<T> & B,bool squeeze)
```

AST · строки 135–239

```
137 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
138 Вызывает CARBON_PRECONDITION(A.rows() == B.rows(), "number of rows of matrix A and B need to match, but {} != {}", A.rows(), B.rows())
139 Вызывает CARBON_PRECONDITION(A.isCompressed(), "A needs to be compressed")
140 Вызывает CARBON_PRECONDITION(B.isCompressed(), "B needs to be compressed")
142 Объявляет — const int rows = int(A.rows());
143 Объявляет — const int cols = std::max<int>(int(A.cols()), int(B.cols()));
146 Если (A.nonZeros() == 0)
148   Объявляет — SparseMatrix<T> output = B;
149   Вызывает output.conservativeResize(rows, cols)
150   Если (squeeze)
150     Вызывает output.data().squeeze()
151   Возвращает output
153 Если (B.nonZeros() == 0)
155   Объявляет — SparseMatrix<T> output = A;
156   Вызывает output.conservativeResize(rows, cols)
157   Если (squeeze)
157     Вызывает output.data().squeeze()
158   Возвращает output
162 Объявляет — const int maxNonZeros = int(std::min<uint64_t>(uint64_t(A.nonZeros() + B.nonZeros()), uint64_t(rows) * uint64_t(cols)));
164 Вызывает CARBON_PRECONDITION(rows > 0, "number of rows needs to be positive")
165 Вызывает CARBON_PRECONDITION(cols > 0, "number of columns needs to be positive")
166 Вызывает CARBON_PRECONDITION(maxNonZeros > 0, "number of maximum of nonzeros needs to be positive")
168 Объявляет — SparseMatrix<T> output(rows, cols);
169 Вызывает output.resizeNonZeros(maxNonZeros)
171 Объявляет — const int* aRowIndices = A.outerIndexPtr();
172 Объявляет — const int* bRowIndices = B.outerIndexPtr();
173 Объявляет — const int* aColIndices = A.innerIndexPtr();
174 Объявляет — const int* bColIndices = B.innerIndexPtr();
175 Объявляет — const T* aValues = A.valuePtr();
176 Объявляет — const T* bValues = B.valuePtr();
178 Объявляет — int* outputRowIndices = output.outerIndexPtr();
179 Объявляет — int* outputColIndices = output.innerIndexPtr();
180 Объявляет — T* outputValues = output.valuePtr();
181 Объявляет — int outputCurrIndex = 0;
183 Цикл — for (int r = 0; r < rows; r++)
185   Записывает в outputRowIndices[r] значение outputCurrIndex
186   Объявляет — const int startA = aRowIndices[r];
187   Объявляет — const int endA = aRowIndices[r + 1];
188   Объявляет — const int startB = bRowIndices[r];
189   Объявляет — const int endB = bRowIndices[r + 1];
190   Объявляет — int currA = startA;
191   Объявляет — int currB = startB;
192   Цикл с условием — while (currA < endA && currB < endB)
194     Объявляет — const int aColIndex = aColIndices[currA];
195     Объявляет — const int bColIndex = bColIndices[currB];
196     Если (aColIndex == bColIndex)
198       Записывает в outputColIndices[outputCurrIndex] значение aColIndex
199       Записывает в outputValues[outputCurrIndex] значение aValues[currA] + bValues[currB]
200       Операция — currA++
201       Операция — currB++
203     Иначе
203       Если (aColIndex < bColIndex)
205         Записывает в outputColIndices[outputCurrIndex] значение aColIndex
206         Записывает в outputValues[outputCurrIndex] значение aValues[currA]
207         Операция — currA++
209       Иначе
211         Записывает в outputColIndices[outputCurrIndex] значение bColIndex
212         Записывает в outputValues[outputCurrIndex] значение bValues[currB]
213         Операция — currB++
215     Операция — outputCurrIndex++
217   Если (currA < endA)
219     Объявляет — const int restOfA = endA - currA;
220     Вызывает memcpy(outputColIndices + outputCurrIndex, aColIndices + currA, restOfA * sizeof(int))
221     Вызывает memcpy(outputValues + outputCurrIndex, aValues + currA, restOfA * sizeof(T))
222     Обновляет outputCurrIndex операцией += с restOfA
223     Записывает в currA значение endA
225   Если (currB < endB)
227     Объявляет — const int restOfB = endB - currB;
228     Вызывает memcpy(outputColIndices + outputCurrIndex, bColIndices + currB, restOfB * sizeof(int))
229     Вызывает memcpy(outputValues + outputCurrIndex, bValues + currB, restOfB * sizeof(T))
230     Обновляет outputCurrIndex операцией += с restOfB
231     Записывает в currB значение endB
234 Записывает в outputRowIndices[rows] значение outputCurrIndex
236 Если (squeeze)
236   Вызывает output.data().squeeze()
238 Возвращает output
```

<a id="sym-486792"></a>

## RepeatRowsOfSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 249 · function

```
void RepeatRowsOfSparseMatrix(const SparseMatrix<T> & A,SparseMatrix<T> & output,int n)
```

AST · строки 249–309

```
251 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
252 Вызывает CARBON_PRECONDITION(A.isCompressed(), "A needs to be compressed")
254 Объявляет — const int rows = int(A.rows());
255 Объявляет — const int cols = int(A.cols());
256 Объявляет — const int nonZeros = int(A.nonZeros());
258 Вызывает output.resize(rows * n, cols)
259 Вызывает output.setZero()
260 Вызывает output.makeCompressed()
262 Если ((nonZeros == 0) || (n == 0))
264   Завершает вызов без значения
267 Вызывает output.resizeNonZeros(n * nonZeros)
269 Объявляет — const int* aRowIndices = A.outerIndexPtr();
270 Объявляет — const int* aColIndices = A.innerIndexPtr();
271 Объявляет — const T* aValues = A.valuePtr();
273 Объявляет — int* outputRowIndices = output.outerIndexPtr();
274 Объявляет — int* outputColIndices = output.innerIndexPtr();
275 Объявляет — T* outputValues = output.valuePtr();
278 Если (n > 0)
280   Вызывает memcpy(outputValues, aValues, sizeof(T) * nonZeros)
281   Вызывает memcpy(outputColIndices, aColIndices, sizeof(int) * nonZeros)
283   Объявляет — int copiedTiles = 1;
284   Цикл с условием — while (copiedTiles < n)
286     Объявляет — const int tilesToCopy = n - copiedTiles;
287     Объявляет — const int toCopy = std::min<int>(tilesToCopy, copiedTiles);
288     Вызывает memcpy(outputValues + copiedTiles * nonZeros, outputValues, sizeof(T) * nonZeros * toCopy)
289     Вызывает memcpy(outputColIndices + copiedTiles * nonZeros, outputColIndices, sizeof(int) * nonZeros * toCopy)
290     Обновляет copiedTiles операцией += с toCopy
300 Цикл — for (int i = 0; i < n; i++)
302   Цикл — for (int j = 0; j < rows; j++)
304     Записывает в outputRowIndices[i * rows + j] значение aRowIndices[j] + i * nonZeros
308 Записывает в outputRowIndices[n * rows] значение n * nonZeros
```

<a id="sym-486793"></a>

## ConcatenateSparseMatricesAlongRowDimension

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 317 · function

```
void ConcatenateSparseMatricesAlongRowDimension(const std::vector<std::reference_wrapper<const SparseMatrix<T>>> & inputs,SparseMatrix<T> & output)
```

AST · строки 317–396

```
319 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
321 Если (inputs.size() == 0)
323   Записывает в output значение SparseMatrix<T>()
324   Завершает вызов без значения
326 Иначе
326   Если (inputs.size() == 1)
328     Записывает в output значение inputs[0]
330   Иначе
332     Объявляет — int totalRows = 0;
333     Объявляет — int totalNonZeros = 0;
334     Объявляет — const int cols = int(inputs.front().get().cols());
335     Цикл — for (int i = 0; i < int(inputs.size()); i++)
337       Вызывает CARBON_PRECONDITION(inputs[i].get().cols() == cols, "all inputs need to have the same number of columns")
338       Обновляет totalRows операцией += с int(inputs[i].get().rows())
339       Обновляет totalNonZeros операцией += с int(inputs[i].get().nonZeros())
343     Вызывает output.resize(totalRows, cols)
344     Вызывает output.resizeNonZeros(totalNonZeros)
345     Вызывает CARBON_POSTCONDITION(output.isCompressed(), "output needs to be compressed")
347     Объявляет — int* outputRowIndices = output.outerIndexPtr();
348     Объявляет — int* outputColIndices = output.innerIndexPtr();
349     Объявляет — T* outputValues = output.valuePtr();
350     Объявляет — int outputCurrIndex = 0;
351     Объявляет — int outputRowIndex = 0;
354     Цикл — for (int i = 0; i < int(inputs.size()); i++)
356       Объявляет — const SparseMatrix<T>& input = inputs[i].get();
358       Объявляет — const int* inputRowIndices = input.outerIndexPtr();
359       Объявляет — const int* inputRowNumNonZeros = input.innerNonZeroPtr();
360       Объявляет — const int* inputColIndices = input.innerIndexPtr();
361       Объявляет — const T* inputValues = input.valuePtr();
363       Если (input.isCompressed())
366         Объявляет — const int numElements = int(input.nonZeros());
367         Вызывает memcpy(outputColIndices + outputCurrIndex, inputColIndices, numElements * sizeof(int))
368         Вызывает memcpy(outputValues + outputCurrIndex, inputValues, numElements * sizeof(T))
371         Цикл — for (int r = 0; r < input.rows(); r++)
373           Записывает в outputRowIndices[outputRowIndex++] значение outputCurrIndex + inputRowIndices[r]
375         Обновляет outputCurrIndex операцией += с int(input.nonZeros())
377       Иначе
380         Цикл — for (int r = 0; r < input.rows(); r++)
382           Объявляет — const int numElements = inputRowNumNonZeros[r];
383           Вызывает memcpy(outputColIndices + outputCurrIndex, inputColIndices + inputRowIndices[r], numElements * sizeof(int))
384           Вызывает memcpy(outputValues + outputCurrIndex, inputValues + inputRowIndices[r], numElements * sizeof(T))
386           Записывает в outputRowIndices[outputRowIndex++] значение outputCurrIndex
387           Обновляет outputCurrIndex операцией += с numElements
392     Вызывает CARBON_ASSERT(outputRowIndex == totalRows, "row index increment needs to match total number of rows")
393     Записывает в outputRowIndices[outputRowIndex] значение outputCurrIndex
394     Вызывает CARBON_ASSERT(outputCurrIndex == totalNonZeros, "element index increment needs to match total number of nonzeros")
```

<a id="sym-486794"></a>

## RowGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 404 · function

```
SparseMatrix<T> RowGather(const SparseMatrix<T> & inSparse,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 404–454

```
406 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
407 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
409 Объявляет — const int numRows = int(blockIndices.size()) * blockSize;
410 Объявляет — SparseMatrix<T> outSparse(numRows, inSparse.cols());
411 Объявляет — int totalNonZeros = 0;
412 Если (inSparse.nonZeros() > 0)
415   Объявляет — const int* inputRowIndices = inSparse.outerIndexPtr();
416   Объявляет — const int* inputColIndices = inSparse.innerIndexPtr();
417   Объявляет — const int* inputRowNumNonZeros = inSparse.innerNonZeroPtr();
418   Объявляет — const T* inputValues = inSparse.valuePtr();
420   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
422     Объявляет — const int blockIdx = blockIndices[i];
423     Цикл — for (int k = 0; k < blockSize; k++)
425       Объявляет — const int inIdx = blockIdx * blockSize + k;
426       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
427       Обновляет totalNonZeros операцией += с nonZerosInRow
430   Вызывает outSparse.resizeNonZeros(totalNonZeros)
431   Объявляет — int* outputRowIndices = outSparse.outerIndexPtr();
432   Объявляет — int* outputColIndices = outSparse.innerIndexPtr();
433   Объявляет — T* outputValues = outSparse.valuePtr();
434   Объявляет — int counter = 0;
435   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
437     Объявляет — const int blockIdx = blockIndices[i];
438     Цикл — for (int k = 0; k < blockSize; k++)
440       Объявляет — const int inIdx = blockIdx * blockSize + k;
441       Объявляет — const int outIdx = i * blockSize + k;
442       Записывает в outputRowIndices[outIdx] значение counter
443       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
444       Вызывает memcpy(outputColIndices + counter, inputColIndices + inputRowIndices[inIdx], sizeof(int) * nonZerosInRow)
445       Вызывает memcpy(outputValues + counter, inputValues + inputRowIndices[inIdx], sizeof(T) * nonZerosInRow)
446       Обновляет counter операцией += с nonZerosInRow
449   Вызывает CARBON_ASSERT(counter == totalNonZeros, "counter increment needs to match total number of nonzeros")
450   Записывает в outputRowIndices[numRows] значение counter
453 Возвращает outSparse
```

<a id="sym-486795"></a>

## RowScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 462 · function

```
SparseMatrix<T> RowScatter(const SparseMatrix<T> & inSparse,const int outputRows,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 462–506

```
464 Объявляет — SparseMatrix<T> outSparse(outputRows, inSparse.cols());
465 Объявляет — const int totalNonZeros = int(inSparse.nonZeros());
466 Если (totalNonZeros > 0)
468   Вызывает outSparse.resizeNonZeros(totalNonZeros)
470   Объявляет — const int* inputRowIndices = inSparse.outerIndexPtr();
471   Объявляет — const int* inputColIndices = inSparse.innerIndexPtr();
472   Объявляет — const int* inputRowNumNonZeros = inSparse.innerNonZeroPtr();
473   Объявляет — const T* inputValues = inSparse.valuePtr();
475   Объявляет — int* outputRowIndices = outSparse.outerIndexPtr();
476   Объявляет — int* outputColIndices = outSparse.innerIndexPtr();
477   Объявляет — T* outputValues = outSparse.valuePtr();
479   Объявляет — int counter = 0;
480   Объявляет — int currentRowIndex = 0;
481   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
483     Объявляет — const int blockIdx = blockIndices[i];
484     Цикл — for (int k = 0; k < blockSize; k++)
486       Объявляет — const int inIdx = i * blockSize + k;
487       Объявляет — const int outIdx = blockIdx * blockSize + k;
488       Цикл с условием — while (currentRowIndex <= outIdx)
490         Записывает в outputRowIndices[currentRowIndex++] значение counter
492       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
493       Вызывает memcpy(outputColIndices + counter, inputColIndices + inputRowIndices[inIdx], sizeof(int) * nonZerosInRow)
494       Вызывает memcpy(outputValues + counter, inputValues + inputRowIndices[inIdx], sizeof(T) * nonZerosInRow)
495       Обновляет counter операцией += с nonZerosInRow
498   Вызывает CARBON_ASSERT(counter == totalNonZeros, "counter increment needs to match total number of nonzeros")
499   Цикл с условием — while (currentRowIndex <= outputRows)
501     Записывает в outputRowIndices[currentRowIndex++] значение counter
505 Возвращает outSparse
```

<a id="sym-486796"></a>

## ColGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 514 · function

```
SparseMatrix<T> ColGather(const SparseMatrix<T> & inSparse,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 514–523

```
516 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
517 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
520 Объявляет — SparseMatrix<T> inSparseT = inSparse.transpose();
521 Объявляет — SparseMatrix<T> outSparse = RowGather(inSparseT, blockIndices, blockSize).transpose();
522 Возвращает outSparse
```

<a id="sym-486797"></a>

## ColScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 531 · function

```
SparseMatrix<T> ColScatter(const SparseMatrix<T> & inSparse,const int outputCols,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 531–540

```
533 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
534 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
537 Объявляет — SparseMatrix<T> inSparseT = inSparse.transpose();
538 Объявляет — SparseMatrix<T> outSparse = RowScatter(inSparseT, outputCols, blockIndices, blockSize).transpose();
539 Возвращает outSparse
```

<a id="sym-486798"></a>

## DiscardEmptyInnerDimensions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 547 · function

```
void DiscardEmptyInnerDimensions(Eigen::SparseMatrix<_Scalar,_Options,_StorageIndex> & sparse,Eigen::Matrix<int,-1,1> & indices)
```

AST · строки 547–598

```
550 Вызывает CARBON_PRECONDITION(sparse.isCompressed(), "input matrix needs to be compressed")
551 Объявляет — const int outerSize = int(sparse.outerSize());
552 Объявляет — const int innerSize = int(sparse.innerSize());
553 Вызывает indices.resize(outerSize)
555 Объявляет — int newOuterIndex = 0;
556 Цикл — for (int outerIndex = 0; outerIndex < outerSize; outerIndex++)
558   Объявляет — const int numInnerNonZeros = int(sparse.outerIndexPtr()[outerIndex + 1] - sparse.outerIndexPtr()[outerIndex]);
559   Если (numInnerNonZeros > 0)
561     Записывает в indices[outerIndex] значение newOuterIndex++
563   Иначе
565     Записывает в indices[outerIndex] значение -1
568 Объявляет — const int newOuterSize = newOuterIndex;
570 Если (newOuterSize < outerSize)
573   Объявляет — Eigen::SparseMatrix<_Scalar, _Options, _StorageIndex> newSparse;
574   Если (newSparse.IsRowMajor)
576     Вызывает newSparse.resize(newOuterSize, innerSize)
578   Иначе
580     Вызывает newSparse.resize(innerSize, newOuterSize)
582   Вызывает newSparse.resizeNonZeros(sparse.nonZeros())
584   Вызывает memcpy(newSparse.valuePtr(), sparse.valuePtr(), sizeof(_Scalar) * sparse.nonZeros())
585   Вызывает memcpy(newSparse.innerIndexPtr(), sparse.innerIndexPtr(), sizeof(_StorageIndex) * sparse.nonZeros())
586   Цикл — for (int outerIndex = 0; outerIndex < outerSize; outerIndex++)
588     Записывает в newOuterIndex значение indices[outerIndex]
589     Если (newOuterIndex >= 0)
591       Записывает в newSparse.outerIndexPtr()[newOuterIndex] значение sparse.outerIndexPtr()[outerIndex]
594   Записывает в newSparse.outerIndexPtr()[newOuterSize] значение sparse.outerIndexPtr()[outerSize]
596   Вызывает sparse.swap(newSparse)
```

<a id="sym-486799"></a>

## Dense2Sparse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 605 · function

```
void Dense2Sparse(const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & dense,SparseMatrix<T> & sparse,int rowOffset,int colOffset)
```

AST · строки 605–623

```
607 Вызывает sparse.resize(dense.rows() + rowOffset, dense.cols() + colOffset)
608 Вызывает sparse.resizeNonZeros(dense.rows() * dense.cols())
609 Цикл — for (int i = 0; i < int(dense.rows()); ++i)
611   Записывает в sparse.outerIndexPtr()[i + rowOffset] значение i * int(dense.cols())
613 Записывает в sparse.outerIndexPtr()[dense.rows() + rowOffset] значение int(dense.rows() * dense.cols())
614 Цикл — for (int i = 0; i < int(dense.cols()); ++i)
616   Записывает в sparse.innerIndexPtr()[i] значение colOffset + i
618 Цикл — for (int i = 0; i < int(dense.rows()); ++i)
620   Вызывает memcpy(sparse.innerIndexPtr() + i * int(dense.cols()), sparse.innerIndexPtr(), sizeof(int) * int(dense.cols()))
622 Вызывает memcpy(sparse.valuePtr(), dense.data(), sizeof(T) * dense.rows() * dense.cols())
```

<a id="sym-486800"></a>

## NumNonzerosForRow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/Math.h, строка 626 · function

```
int NumNonzerosForRow(const SparseMatrix<T> & smat,int row)
```

AST · строки 626–626

```
626 Возвращает (smat.outerIndexPtr()[row + 1] - smat.outerIndexPtr()[row])
```

<a id="sym-486801"></a>

## PCG::PCG

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 20 · function

```
PCG::PCG(int size=0,const std::shared_ptr<TaskThreadPool> & threadPool=TaskThreadPool::GlobalInstance (false))
```

AST · строки 20–24

```
21 Инициализирует — : m_xrpqzc(size, 6) , m_threadPool(threadPool)
23 Пустое тело функции.
```

<a id="sym-486802"></a>

## PCG::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 27 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::Solve(int iterations,const MatrixType & A,const Eigen::VectorX<T> & rhs,const Eigen::VectorX<T> & xInit)
```

AST · строки 27–89

```
29 Объявляет — const int size = (int)A.cols();
30 Если ((int)m_xrpqzc.rows() != size)
31   Вызывает m_xrpqzc.resize(size, 6)
34 Записывает в c() значение Eigen::DiagonalPreconditioner<T>(A).solve(Eigen::VectorX<T>::Ones(A.cols()))
36 Если (xInit.size() > 0)
37   Если (xInit.size() != x().size())
38     Вызывает CARBON_CRITICAL("invalid size for initial x: {} instead of {}", xInit.size(), x().size())
40   Записывает в x() значение xInit
42   Вызывает ParallelNoAliasGEMV<T>(r(), A, x(), m_threadPool.get())
43   Записывает в r() значение rhs - r()
44 Иначе
45   Вызывает x().setZero()
46   Записывает в r() значение rhs
49 Объявляет — const T bNormSquared = rhs.squaredNorm();
50 Если (bNormSquared == 0)
52   Возвращает x()
54 Объявляет — T residualNormSquared = r().squaredNorm();
55 Записывает в z() значение c().array() * r().array()
56 Записывает в p() значение z()
57 Объявляет — T delta = r().dot(p());
59 Записывает в m_tolError значение T(1)
60 Записывает в m_resError значение sqrt(residualNormSquared)
61 Объявляет — const T threshold = std::max<T>(std::numeric_limits<T>::min(), bNormSquared * std::numeric_limits<T>::epsilon() * std::numeric_limits<T>::epsilon());
63 Если (residualNormSquared < threshold)
64   Возвращает x()
67 Цикл — for (int iter = 0; iter < iterations; ++iter)
69   Вызывает ParallelNoAliasGEMV<T>(q(), A, p(), m_threadPool.get())
70   Объявляет — T alpha = delta / p().dot(q());
71   Обновляет x() операцией += с alpha * p()
72   Обновляет r() операцией -= с alpha * q()
73   Записывает в residualNormSquared значение r().squaredNorm()
74   Если (residualNormSquared < threshold)
75     Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
76     Записывает в m_resError значение sqrt(residualNormSquared)
77     Выходит из ближайшего цикла или switch — break;
79   Записывает в z() значение c().array() * r().array()
80   Объявляет — T deltaOld = delta;
81   Записывает в delta значение r().dot(z())
82   Объявляет — T beta = delta / deltaOld;
83   Записывает в p() значение z() + beta * p()
84   Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
85   Записывает в m_resError значение sqrt(residualNormSquared)
88 Возвращает x()
```

<a id="sym-486803"></a>

## PCG::x

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 91 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::x()
```

Возвращает результат m_xrpqzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает m_xrpqzc.col(0)
```

<a id="sym-486804"></a>

## PCG::r

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 92 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::r()
```

Возвращает результат m_xrpqzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает m_xrpqzc.col(1)
```

<a id="sym-486805"></a>

## PCG::p

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 93 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::p()
```

Возвращает результат m_xrpqzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает m_xrpqzc.col(2)
```

<a id="sym-486806"></a>

## PCG::q

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 94 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::q()
```

Возвращает результат m_xrpqzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает m_xrpqzc.col(3)
```

<a id="sym-486807"></a>

## PCG::z

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 95 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::z()
```

Возвращает результат m_xrpqzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает m_xrpqzc.col(4)
```

<a id="sym-486808"></a>

## PCG::c

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 96 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::c()
```

Возвращает результат m_xrpqzc.col с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает m_xrpqzc.col(5)
```

<a id="sym-486809"></a>

## PCG::x

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 98 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::x() const
```

Возвращает результат m_xrpqzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает m_xrpqzc.col(0)
```

<a id="sym-486810"></a>

## PCG::r

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 99 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::r() const
```

Возвращает результат m_xrpqzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает m_xrpqzc.col(1)
```

<a id="sym-486811"></a>

## PCG::p

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 100 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::p() const
```

Возвращает результат m_xrpqzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает m_xrpqzc.col(2)
```

<a id="sym-486812"></a>

## PCG::q

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 101 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::q() const
```

Возвращает результат m_xrpqzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает m_xrpqzc.col(3)
```

<a id="sym-486813"></a>

## PCG::z

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 102 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::z() const
```

Возвращает результат m_xrpqzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает m_xrpqzc.col(4)
```

<a id="sym-486814"></a>

## PCG::c

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 103 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::c() const
```

Возвращает результат m_xrpqzc.col с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает m_xrpqzc.col(5)
```

<a id="sym-486815"></a>

## PCG::TolError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 105 · function

```
const T PCG::TolError() const
```

AST · строки 105–105

```
105 Возвращает m_tolError
```

<a id="sym-486816"></a>

## PCG::ResError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 106 · function

```
const T PCG::ResError() const
```

AST · строки 106–106

```
106 Возвращает m_resError
```

<a id="sym-486817"></a>

## PCG::Result

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 107 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::Result() const
```

Возвращает результат x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает x()
```

<a id="sym-486818"></a>

## ParallelPCG::ParallelPCG

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 134 · function

```
ParallelPCG::ParallelPCG(const std::shared_ptr<TaskThreadPool> & threadPool)
```

AST · строки 134–139

```
135 Инициализирует — : m_threadPool(threadPool)
136 Если (!m_threadPool)
137   Вызывает CARBON_CRITICAL("parallel pcg requires a thread pool")
```

<a id="sym-486819"></a>

## ParallelPCG::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 142 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::Solve(int iterations,const CGProblem & problem,const Eigen::VectorX<T> & xInit=Eigen::VectorX<T> ())
```

AST · строки 142–231

```
144 Объявляет — const int size = (int)problem.Rhs().size();
145 Если ((int)m_xrpzc.rows() != size)
146   Вызывает m_xrpzc.resize(size, 5)
148 Если ((int)m_qs.cols() != problem.NumSegments() || (int)m_qs.rows() != size)
149   Вызывает m_qs.resize(size, problem.NumSegments())
152 Записывает в c() значение problem.DiagonalPreconditioner()
154 Если (xInit.size() > 0)
155   Если (xInit.size() != x().size())
156     Вызывает CARBON_CRITICAL("invalid size for initial x: {} instead of {}", xInit.size(), x().size())
158   Записывает в x() значение xInit
160   Объявляет — TaskFutures taskFutures;
161   Цикл — for (int i = 0; i < problem.NumSegments(); ++i)
162     Вызывает taskFutures.Add(m_threadPool->AddTask(std::bind([&](int segmentId) { problem.MatrixMultiply(q(segmentId), segmentId, x()); }, i)))
166   Вызывает taskFutures.Wait()
167   Цикл — for (int segmentId = 1; segmentId < problem.NumSegments(); ++segmentId)
168     Обновляет q(0) операцией += с q(segmentId)
170   Записывает в r() значение problem.Rhs() - q(0)
171 Иначе
172   Вызывает x().setZero()
173   Записывает в r() значение problem.Rhs()
177 Объявляет — const T bNormSquared = problem.Rhs().squaredNorm();
178 Если (bNormSquared == 0)
180   Возвращает x()
183 Объявляет — T residualNormSquared = r().squaredNorm();
185 Записывает в m_tolError значение T(1)
186 Записывает в m_resError значение sqrt(residualNormSquared)
188 Объявляет — const T threshold = std::max<T>(std::numeric_limits<T>::min(), bNormSquared * std::numeric_limits<T>::epsilon() * std::numeric_limits<T>::epsilon());
190 Если (residualNormSquared < threshold)
191   Возвращает x()
194 Записывает в z() значение c().array() * r().array()
195 Записывает в p() значение z()
196 Объявляет — T delta = r().dot(p());
198 Цикл — for (int iter = 0; iter < iterations; ++iter)
201   Объявляет — TaskFutures taskFutures;
202   Цикл — for (int i = 0; i < problem.NumSegments(); ++i)
203     Вызывает taskFutures.Add(m_threadPool->AddTask(std::bind([&](int segmentId) { problem.MatrixMultiply(q(segmentId), segmentId, p()); }, i)))
207   Вызывает taskFutures.Wait()
208   Цикл — for (int segmentId = 1; segmentId < problem.NumSegments(); ++segmentId)
209     Обновляет q(0) операцией += с q(segmentId)
212   Объявляет — T alpha = delta / p().dot(q(0));
213   Обновляет x() операцией += с alpha * p()
214   Обновляет r() операцией -= с alpha * q(0)
215   Записывает в residualNormSquared значение r().squaredNorm()
216   Если (residualNormSquared < threshold)
217     Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
218     Записывает в m_resError значение sqrt(residualNormSquared)
219     Выходит из ближайшего цикла или switch — break;
221   Записывает в z() значение c().array() * r().array()
222   Объявляет — T deltaOld = delta;
223   Записывает в delta значение r().dot(z())
224   Объявляет — T beta = delta / deltaOld;
225   Записывает в p() значение z() + beta * p()
226   Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
227   Записывает в m_resError значение sqrt(residualNormSquared)
230 Возвращает x()
```

<a id="sym-486820"></a>

## ParallelPCG::Solve::__anonc7fba0850102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 162 · function

```
ParallelPCG::Solve::__anonc7fba0850102(int segmentId)
```

Лямбда AST · строки 162–164

```
162 Захват лямбды — [&]
163 Вызывает problem.MatrixMultiply(q(segmentId), segmentId, x())
```

<a id="sym-486821"></a>

## ParallelPCG::Solve::__anonc7fba0850202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 203 · function

```
ParallelPCG::Solve::__anonc7fba0850202(int segmentId)
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — [&]
204 Вызывает problem.MatrixMultiply(q(segmentId), segmentId, p())
```

<a id="sym-486822"></a>

## ParallelPCG::x

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 233 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::x()
```

Возвращает результат m_xrpzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает m_xrpzc.col(0)
```

<a id="sym-486823"></a>

## ParallelPCG::r

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 234 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::r()
```

Возвращает результат m_xrpzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает m_xrpzc.col(1)
```

<a id="sym-486824"></a>

## ParallelPCG::p

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 235 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::p()
```

Возвращает результат m_xrpzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает m_xrpzc.col(2)
```

<a id="sym-486825"></a>

## ParallelPCG::z

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 236 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::z()
```

Возвращает результат m_xrpzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает m_xrpzc.col(3)
```

<a id="sym-486826"></a>

## ParallelPCG::c

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 237 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::c()
```

Возвращает результат m_xrpzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает m_xrpzc.col(4)
```

<a id="sym-486827"></a>

## ParallelPCG::x

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 239 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::x() const
```

Возвращает результат m_xrpzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает m_xrpzc.col(0)
```

<a id="sym-486828"></a>

## ParallelPCG::r

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 240 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::r() const
```

Возвращает результат m_xrpzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает m_xrpzc.col(1)
```

<a id="sym-486829"></a>

## ParallelPCG::p

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 241 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::p() const
```

Возвращает результат m_xrpzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает m_xrpzc.col(2)
```

<a id="sym-486830"></a>

## ParallelPCG::z

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 242 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::z() const
```

Возвращает результат m_xrpzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает m_xrpzc.col(3)
```

<a id="sym-486831"></a>

## ParallelPCG::c

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 243 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::c() const
```

Возвращает результат m_xrpzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает m_xrpzc.col(4)
```

<a id="sym-486832"></a>

## ParallelPCG::q

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 245 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::q(int i)
```

Возвращает результат m_qs.col с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает m_qs.col(i)
```

<a id="sym-486833"></a>

## ParallelPCG::q

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 246 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::q(int i) const
```

Возвращает результат m_qs.col с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает m_qs.col(i)
```

<a id="sym-486834"></a>

## ParallelPCG::TolError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 248 · function

```
T ParallelPCG::TolError() const
```

AST · строки 248–248

```
248 Возвращает m_tolError
```

<a id="sym-486835"></a>

## ParallelPCG::ResidualError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/PCG.h, строка 249 · function

```
T ParallelPCG::ResidualError() const
```

AST · строки 249–249

```
249 Возвращает m_resError
```

<a id="sym-486836"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-486837"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 19 · prototype

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487304)

Комментарий исходника

```
! Method to calculate out = A * x for a sparse matrix with explicit multi-threading.
```

<a id="sym-486838"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 29 · prototype

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & b,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487302)

Комментарий исходника

```
Method to calculate out = A * x + b with explicit multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
```

<a id="sym-486839"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 41 · prototype

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487306)

Комментарий исходника

```
Method to calculate the lower triangular matrix of AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() += A.transpose() * A
```

<a id="sym-486840"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 51 · prototype

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,T scale,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487308)

Комментарий исходника

```
Method to calculate the lower triangular matrix of scaled AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() += scale * A.transpose() * A
```

<a id="sym-486841"></a>

## ParallelAtALower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 62 · prototype

```
void ParallelAtALower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487310)

Комментарий исходника

```
Method to calculate the lower triangular matrix of AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() = A.transpose() * A
```

<a id="sym-486842"></a>

## SparseMatrixInnerBuilder::SparseMatrixInnerBuilder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 20 · function

```
SparseMatrixInnerBuilder::SparseMatrixInnerBuilder()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-486843"></a>

## SparseMatrixInnerBuilder::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 24 · function

```
void SparseMatrixInnerBuilder::Init(int innerSize)
```

AST · строки 24–30

```
26 Записывает в m_currentCounter значение 0
27 Записывает в m_indexMapping значение Eigen::VectorXi::Constant(innerSize, -1)
28 Вызывает m_innerIndices.resize(innerSize)
29 Вызывает m_values.resize(innerSize)
```

<a id="sym-486844"></a>

## SparseMatrixInnerBuilder::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 33 · function

```
void SparseMatrixInnerBuilder::Add(int innerIndex,T value)
```

AST · строки 33–48

```
35 Если (m_indexMapping[innerIndex] < 0)
38   Объявляет — int newIndex = m_currentCounter++;
39   Записывает в m_indexMapping[innerIndex] значение newIndex
40   Записывает в m_innerIndices[newIndex] значение innerIndex
41   Записывает в m_values[newIndex] значение value
43 Иначе
46   Обновляет m_values[m_indexMapping[innerIndex]] операцией += с value
```

<a id="sym-486845"></a>

## SparseMatrixInnerBuilder::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 51 · function

```
int SparseMatrixInnerBuilder::Size() const
```

AST · строки 51–54

```
53 Возвращает m_currentCounter
```

<a id="sym-486846"></a>

## SparseMatrixInnerBuilder::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 57 · function

```
void SparseMatrixInnerBuilder::Clear()
```

AST · строки 57–65

```
59 Цикл — for (int i = 0; i < m_currentCounter; i++)
62   Записывает в m_indexMapping[m_innerIndices[i]] значение -1
64 Записывает в m_currentCounter значение 0
```

<a id="sym-486847"></a>

## SparseMatrixInnerBuilder::InnerIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 68 · function

```
Eigen::VectorXi::ConstSegmentReturnType SparseMatrixInnerBuilder::InnerIndices() const
```

AST · строки 68–68

```
68 Возвращает m_innerIndices.head(Size())
```

<a id="sym-486848"></a>

## SparseMatrixInnerBuilder::Values

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 71 · function

```
Eigen::VectorX<T>::ConstSegmentReturnType SparseMatrixInnerBuilder::Values() const
```

AST · строки 71–71

```
71 Возвращает m_values.head(Size())
```

<a id="sym-486849"></a>

## SparseMatrixBuilder::SparseMatrixBuilder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 107 · function

```
SparseMatrixBuilder::SparseMatrixBuilder(int outerSize,int innerSize,T allocationRatio=T (0.1))
```

AST · строки 107–124

```
109 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
111   Вызывает m_innerBuilders[k].Init(innerSize)
114 Записывает в m_outerSize значение outerSize
115 Записывает в m_innerSize значение innerSize
116 Записывает в m_currentOuterIndexStart значение 0
118 Записывает в m_allocationIncrement значение std::max<int>(outerSize + 1, int(outerSize * innerSize * allocationRatio))
119 Записывает в m_allocatedSize значение m_allocationIncrement
120 Записывает в m_currentSize значение 0
121 Записывает в m_outerIndices значение Eigen::VectorXi::Zero(outerSize + 1)
122 Вызывает m_innerIndices.resize(m_allocatedSize)
123 Вызывает m_values.resize(m_allocatedSize)
```

<a id="sym-486850"></a>

## SparseMatrixBuilder::StartBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 127 · function

```
void SparseMatrixBuilder::StartBlock(int outerIndex)
```

AST · строки 127–134

```
129 Вызывает CARBON_PRECONDITION(outerIndex == m_currentOuterIndexStart, "outer index start needs to match block boundaries and start in sequential order")
130 Вызывает CARBON_PRECONDITION(!m_blockInProgress, "there is currently already a block in process")
132 Записывает в m_currentOuterIndexStart значение outerIndex
133 Записывает в m_blockInProgress значение true
```

<a id="sym-486851"></a>

## SparseMatrixBuilder::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 140 · function

```
void SparseMatrixBuilder::Add(int outerIndex,int innerIndex,T value)
```

AST · строки 140–152

```
142 Объявляет — const int builderIndex = outerIndex - m_currentOuterIndexStart;
143 Вызывает CARBON_PRECONDITION(builderIndex >= 0 && builderIndex < BLOCK_SIZE, "adding values needs to be within current block bounds")
144 Если ((builderIndex >= 0) && (builderIndex < BLOCK_SIZE))
146   Вызывает m_innerBuilders[builderIndex].Add(innerIndex, value)
148 Иначе
150   Вызывает CARBON_CRITICAL("outerIndex is out of range")
```

<a id="sym-486852"></a>

## SparseMatrixBuilder::FinalizeBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 157 · function

```
void SparseMatrixBuilder::FinalizeBlock()
```

AST · строки 157–186

```
159 Вызывает CARBON_PRECONDITION(m_blockInProgress, "there is currently no block being processed")
162 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
164   Объявляет — const int nonZeros = m_innerBuilders[k].Size();
165   Объявляет — const int requiredSize = nonZeros + m_currentSize;
166   Если (requiredSize >= m_allocatedSize)
168     Объявляет — const int additionalMemory = std::max<int>(requiredSize - m_allocatedSize, m_allocationIncrement);
169     Обновляет m_allocatedSize операцией += с additionalMemory
170     Вызывает m_innerIndices.conservativeResize(m_allocatedSize)
171     Вызывает m_values.conservativeResize(m_allocatedSize)
173   Записывает в m_innerIndices.segment(m_outerIndices[m_currentOuterIndexStart + k], nonZeros) значение m_innerBuilders[k].InnerIndices()
174   Записывает в m_values.segment(m_outerIndices[m_currentOuterIndexStart + k], nonZeros) значение m_innerBuilders[k].Values()
175   Записывает в m_currentSize значение m_outerIndices[m_currentOuterIndexStart + k] + nonZeros
176   Записывает в m_outerIndices[m_currentOuterIndexStart + k + 1] значение m_currentSize
179 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
181   Вызывает m_innerBuilders[k].Clear()
184 Обновляет m_currentOuterIndexStart операцией += с BLOCK_SIZE
185 Записывает в m_blockInProgress значение false
```

<a id="sym-486853"></a>

## SparseMatrixBuilder::Build

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 190 · function

```
void SparseMatrixBuilder::Build(Eigen::SparseMatrix<T,Options> & m)
```

AST · строки 190–207

```
192 Если (m_currentOuterIndexStart != m_outerSize)
194   Вызывает CARBON_CRITICAL("all blocks of the matrix have to been processed before building the sparse matrix")
197 Объявляет — const int rows = (Options == Eigen::RowMajor) ? m_outerSize : m_innerSize;
198 Объявляет — const int cols = (Options == Eigen::RowMajor) ? m_innerSize : m_outerSize;
200 Вызывает m.resize(rows, cols)
201 Вызывает m.resizeNonZeros(m_currentSize)
202 Вызывает memcpy(m.outerIndexPtr(), m_outerIndices.data(), (m_outerSize + 1) * sizeof(int))
203 Вызывает memcpy(m.innerIndexPtr(), m_innerIndices.data(), m_currentSize * sizeof(int))
204 Вызывает memcpy(m.valuePtr(), m_values.data(), m_currentSize * sizeof(T))
206 Вызывает SparseMatrixReorder(m)
```

<a id="sym-486854"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixMultiply.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–46

```
20 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
21   Объявляет — static constexpr int minimumNonZerosForMKL = 30;
22   Если ((A.nonZeros() > minimumNonZerosForMKL) && (B.nonZeros() > minimumNonZerosForMKL))
25     Вызывает mkl::SparseMatrixMultiply(A, transposeA, B, transposeB, C)
26     Завершает вызов без значения
30 Если (transposeA && transposeB)
32   Записывает в C значение A.transpose() * B.transpose()
34 Иначе
34   Если (transposeA)
36     Записывает в C значение A.transpose() * B
38   Иначе
38     Если (transposeB)
40       Записывает в C значение A * B.transpose()
42     Иначе
44       Записывает в C значение A * B
```

<a id="sym-486855"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/math/SparseMatrixReorder.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–23

```
16 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
17   Вызывает mkl::SparseMatrixReorder(A)
18   Ветка препроцессора — #else
20     Объявляет — SparseMatrix<T> other = A.transpose();
21     Записывает в A значение other.transpose()
```

<a id="sym-486856"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–19

```
18 Возвращает (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
```

<a id="sym-486857"></a>

## RasterizeTriangleInsideOut

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 28 · function

```
void RasterizeTriangleInsideOut(const Eigen::Matrix<T,3,3> & vertices,const Eigen::Matrix<T,4,3> & barycentricCoordinates,int width,int height,const std::function<void (int x,int y,T depth,const Eigen::Vector3<T> & bc)> & drawFunction)
```

AST · строки 28–92

```
34 Объявляет — int minx = std::max<int>(0, int(std::ceil(vertices.row(0).minCoeff())));
35 Объявляет — int maxx = std::min<int>(width - 1, int(std::floor(vertices.row(0).maxCoeff())));
36 Объявляет — int miny = std::max<int>(0, int(std::ceil(vertices.row(1).minCoeff())));
37 Объявляет — int maxy = std::min<int>(height - 1, int(std::floor(vertices.row(1).maxCoeff())));
39 Объявляет — const Eigen::Vector2<T> v0 = vertices.col(0).template head<2>();
40 Объявляет — const Eigen::Vector2<T> v1 = vertices.col(1).template head<2>();
41 Объявляет — const Eigen::Vector2<T> v2 = vertices.col(2).template head<2>();
43 Объявляет — const T area = OrientedArea2(v0, v1, v2);
44 Если (area <= 0)
46   Завершает вызов без значения
48 Объявляет — const T invArea = T(1) / area;
50 Объявляет — const Eigen::Vector2<T> edge0 = v2 - v1;
51 Объявляет — const Eigen::Vector2<T> edge1 = v0 - v2;
52 Объявляет — const Eigen::Vector2<T> edge2 = v1 - v0;
54 Цикл — for (int x = minx; x <= maxx; ++x)
56   Цикл — for (int y = miny; y <= maxy; ++y)
58     Объявляет — const Eigen::Vector2<T> p(x, y);
59     Объявляет — T w0 = OrientedArea2(v1, v2, p);
60     Объявляет — T w1 = OrientedArea2(v2, v0, p);
61     Объявляет — T w2 = OrientedArea2(v0, v1, p);
62     Если ((w0 >= 0) && (w1 >= 0) && (w2 >= 0))
65       Объявляет — bool topLeftRuleOk = true;
69       Обновляет topLeftRuleOk операцией &= с (w0 == 0 ? ((edge0[1] == 0 && edge0[0] > 0) || edge0[1] > 0) : true)
70       Обновляет topLeftRuleOk операцией &= с (w1 == 0 ? ((edge1[1] == 0 && edge1[0] < 0) || edge1[1] < 0) : true)
71       Обновляет topLeftRuleOk операцией &= с (w2 == 0 ? ((edge2[1] == 0 && edge2[0] < 0) || edge2[1] < 0) : true)
73       Если (topLeftRuleOk)
75         Обновляет w0 операцией *= с invArea
76         Обновляет w1 операцией *= с invArea
77         Обновляет w2 операцией *= с invArea
79         Объявляет — const T depth = w0 * vertices(2, 0) + w1 * vertices(2, 1) + w2 * vertices(2, 2);
80         Если ((depth > 0) && (depth <= 1))
83           Объявляет — const Eigen::Vector<T, 4> bc = w0 * barycentricCoordinates.col(0) + w1 * barycentricCoordinates.col(1) + w2 * barycentricCoordinates.col(2);
86           Вызывает drawFunction(x, y, depth, bc.template head<3>() / bc[3])
```

<a id="sym-486858"></a>

## cullAndRasterizeTriangle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 108 · function

```
void cullAndRasterizeTriangle(const Eigen::Matrix<T,4,3> & vertices,const int width,const int height,const std::function<void (int x,int y,T depth,const Eigen::Vector3<T> & bc)> & drawFunction)
```

AST · строки 108–201

```
114 Объявляет — const T w0 = vertices(3, 0);
115 Объявляет — const T w1 = vertices(3, 1);
116 Объявляет — const T w2 = vertices(3, 2);
121 Если ((w0 <= 0) || (w1 <= 0) || (w2 <= 0))
123   Завершает вызов без значения
127 Объявляет — const T area = OrientedArea2(Eigen::Vector2<T>(vertices.col(0).template head<2>()), Eigen::Vector2<T>(vertices.col(1).template head<2>()), Eigen::Vector2<T>(vertices.col(2).template head<2>()));
130 Если (area <= 0)
132   Завершает вызов без значения
135 Объявляет — const T x0 = vertices(0, 0);
136 Объявляет — const T y0 = vertices(1, 0);
137 Объявляет — const T z0 = vertices(2, 0);
138 Объявляет — const T x1 = vertices(0, 1);
139 Объявляет — const T y1 = vertices(1, 1);
140 Объявляет — const T z1 = vertices(2, 1);
141 Объявляет — const T x2 = vertices(0, 2);
142 Объявляет — const T y2 = vertices(1, 2);
143 Объявляет — const T z2 = vertices(2, 2);
145 Объявляет — std::bitset<6> clipMask0, clipMask1, clipMask2;
146 Вызывает clipMask0.set(0, x0 < -w0)
147 Вызывает clipMask0.set(1, x0 > w0)
148 Вызывает clipMask0.set(2, y0 < -w0)
149 Вызывает clipMask0.set(3, y0 > w0)
150 Вызывает clipMask0.set(4, z0 < 0)
151 Вызывает clipMask0.set(5, z0 > w0)
153 Вызывает clipMask1.set(0, x1 < -w1)
154 Вызывает clipMask1.set(1, x1 > w1)
155 Вызывает clipMask1.set(2, y1 < -w1)
156 Вызывает clipMask1.set(3, y1 > w1)
157 Вызывает clipMask1.set(4, z1 < 0)
158 Вызывает clipMask1.set(5, z1 > w1)
160 Вызывает clipMask2.set(0, x2 < -w2)
161 Вызывает clipMask2.set(1, x2 > w2)
162 Вызывает clipMask2.set(2, y2 < -w2)
163 Вызывает clipMask2.set(3, y2 > w2)
164 Вызывает clipMask2.set(4, z2 < 0)
165 Вызывает clipMask2.set(5, z2 > w2)
167 Если ((clipMask0 & clipMask1 & clipMask2).any())
170   Завершает вызов без значения
172 Иначе
176   Объявляет — Eigen::Matrix<T, 4, 3> bcs = Eigen::Matrix<T, 4, 3>::Zero();
177   Записывает в bcs(0, 0) значение T(1) / w0
178   Записывает в bcs(3, 0) значение T(1) / w0
179   Записывает в bcs(1, 1) значение T(1) / w1
180   Записывает в bcs(3, 1) значение T(1) / w1
181   Записывает в bcs(2, 2) значение T(1) / w2
182   Записывает в bcs(3, 2) значение T(1) / w2
186   Объявляет — const T scale[3] = { T(width) / T(2), T(height) / T(2), T(1) };
187   Объявляет — const T offset[3] = { T(width) / T(2) - T(0.5), T(height) / T(2) - T(0.5), T(0) };
190   Объявляет — Eigen::Matrix<T, 3, 3> projectedVertices;
191   Цикл — for (int i = 0; i < 3; i++)
193     Цикл — for (int k = 0; k < 3; k++)
195       Записывает в projectedVertices(k, i) значение scale[k] * vertices(k, i) / vertices(3, i) + offset[k]
199   Вызывает RasterizeTriangleInsideOut<T>(projectedVertices, bcs, width, height, drawFunction)
```

<a id="sym-486859"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 13 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 13–17

```
17 Возвращает io::ToJson(aff.Matrix())
```

<a id="sym-486860"></a>

## ToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 20 · function

```
JsonElement ToJson(const std::vector<Affine<T,R,C>> & aff)
```

AST · строки 20–28

```
21 Объявляет — JsonElement j(JsonElement::JsonType::Array);
22 Перебор — for (const auto& a : aff)
24   Вызывает j.Append(ToJson(a))
27 Возвращает j
```

<a id="sym-486861"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 32 · function

```
void FromJson(const JsonElement & j,Affine<T,R,C> & aff)
```

AST · строки 32–35

```
34 Вызывает aff.SetMatrix(io::FromJson<Eigen::Matrix<T, R + 1, C + 1>>(j))
```

<a id="sym-486862"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 38 · function

```
void FromJson(const JsonElement & j,std::vector<Affine<T,R,C>> & aff)
```

AST · строки 38–47

```
40 Вызывает aff.clear()
41 Перебор — for (auto &&affineJson : j.Array())
43   Объявляет — Affine<T, R, C> mat;
44   Вызывает mat.SetMatrix(io::FromJson<Eigen::Matrix<T, R + 1, C + 1>>(affineJson))
45   Вызывает aff.push_back(mat)
```

<a id="sym-486863"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 51 · function

```
bool ToBinaryFile(FILE * pFile,const Affine<T,R,C> & mat)
```

AST · строки 51–59

```
53 Объявляет — bool success = true;
55 Обновляет success операцией &= с io::ToBinaryFile(pFile, mat.Translation())
56 Обновляет success операцией &= с io::ToBinaryFile(pFile, mat.Linear())
58 Возвращает success
```

<a id="sym-486864"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 63 · function

```
bool FromBinaryFile(FILE * pFile,Affine<T,R,C> & mat)
```

AST · строки 63–79

```
65 Объявляет — bool success = true;
66 Объявляет — Eigen::Vector<T, R> trans;
67 Объявляет — Eigen::Matrix<T, R, C> linear;
69 Обновляет success операцией &= с io::FromBinaryFile(pFile, trans)
70 Обновляет success операцией &= с io::FromBinaryFile(pFile, linear)
72 Если (success == true)
74   Вызывает mat.SetTranslation(trans)
75   Вызывает mat.SetLinear(linear)
78 Возвращает success
```

<a id="sym-486865"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 83 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Affine<T,R,C> & mat)
```

AST · строки 83–99

```
85 Объявляет — bool success = true;
86 Объявляет — Eigen::Vector<T, R> trans;
87 Объявляет — Eigen::Matrix<T, R, C> linear;
89 Обновляет success операцией &= с io::FromBinaryFile(stream, trans)
90 Обновляет success операцией &= с io::FromBinaryFile(stream, linear)
92 Если (success == true)
94   Вызывает mat.SetTranslation(trans)
95   Вызывает mat.SetLinear(linear)
98 Возвращает success
```

<a id="sym-486866"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 16 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

Границы Ctags · строки 16–42

```
20 Объявляет — int rows = mat.rows();
21 Объявляет — int cols = mat.cols();
22 Объявляет — int nnz = mat.nonZeros();
24 Объявляет — bool success = true;
26 Обновляет success операцией &= с (fwrite(&rows, sizeof(int), 1, pFile) == 1)
27 Обновляет success операцией &= с (fwrite(&cols, sizeof(int), 1, pFile) == 1)
28 Обновляет success операцией &= с (fwrite(&nnz, sizeof(int), 1, pFile) == 1)
30 Цикл — for (int k = 0; k < mat.outerSize(); ++k)
31   Цикл — for (typename Eigen::SparseMatrix<T>::InnerIterator it(mat, k); it; ++it)
32     Объявляет — int row = it.row();
33     Объявляет — int col = it.col();
34     Объявляет — T value = it.value();
35     Обновляет success операцией &= с (fwrite(&row, sizeof(int), 1, pFile) == 1)
36     Обновляет success операцией &= с (fwrite(&col, sizeof(int), 1, pFile) == 1)
37     Обновляет success операцией &= с (fwrite(&value, sizeof(T), 1, pFile) == 1)
41 Возвращает success
```

<a id="sym-486867"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 45 · function

```
bool ToBinaryFile(FILE * pFile,const T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 45–48

```
47 Возвращает (fwrite(&value, sizeof(T), 1, pFile) == 1)
```

<a id="sym-486868"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 51 · function

```
bool ToBinaryFile(FILE * pFile,const T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

AST · строки 51–57

```
53 Объявляет — bool success = true;
54 Обновляет success операцией &= с ToBinaryFile<uint32_t>(pFile, (uint32_t)str.size())
55 Обновляет success операцией &= с (fwrite(str.data(), 1, str.size(), pFile) == str.size())
56 Возвращает success
```

<a id="sym-486869"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 61 · function

```
bool ToBinaryFile(FILE * pFile,const Eigen::Matrix<T,R,C> & mat)
```

AST · строки 61–73

```
63 Объявляет — bool success = true;
64 Объявляет — int r = static_cast<int>(mat.rows());
65 Объявляет — int c = static_cast<int>(mat.cols());
66 Обновляет success операцией &= с (fwrite(&r, sizeof(r), 1, pFile) == 1)
67 Обновляет success операцией &= с (fwrite(&c, sizeof(c), 1, pFile) == 1)
68 Если (mat.size() > 0)
70   Обновляет success операцией &= с (fwrite(mat.data(), sizeof(T) * r * c, 1, pFile) == 1)
72 Возвращает success
```

<a id="sym-486870"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 76 · prototype

```
bool ToBinaryFile(FILE * pFile,const std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0487.md#sym-486877)

<a id="sym-486871"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 79 · prototype

```
bool ToBinaryFile(FILE * pFile,const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486889)

<a id="sym-486872"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 82 · prototype

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486890)

<a id="sym-486873"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 85 · prototype

```
bool ToBinaryFile(FILE * pFile,const std::shared_ptr<const Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486891)

<a id="sym-486874"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 88 · prototype

```
bool FromBinaryFile(FILE * pFile,std::shared_ptr<Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486892)

<a id="sym-486875"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 91 · function

```
bool ToBinaryFile(FILE * pFile,const std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 91–96

```
93 Если (!ToBinaryFile<uint64_t>(pFile, (uint64_t)values.size()))
93   Возвращает false
94 Объявляет — size_t itemsWritten= fwrite(values.data(), sizeof(T), values.size(), pFile);
95 Возвращает (itemsWritten == values.size())
```

<a id="sym-486876"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 99 · function

```
bool ToBinaryFile(FILE * pFile,const std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 99–107

```
101 Если (!ToBinaryFile<uint64_t>(pFile, (uint64_t)values.size()))
101   Возвращает false
102 Цикл — for (size_t i = 0; i < values.size(); ++i)
104   Если (!ToBinaryFile(pFile, values[i]))
104     Возвращает false
106 Возвращает true
```

<a id="sym-486877"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 110 · function

```
bool ToBinaryFile(FILE * pFile,const std::map<S,T> & values)
```

AST · строки 110–119

```
112 Если (!ToBinaryFile<uint32_t>(pFile, (uint32_t)values.size()))
112   Возвращает false
113 Перебор — for (const auto& [key, value] : values)
115   Если (!ToBinaryFile(pFile, key))
115     Возвращает false
116   Если (!ToBinaryFile(pFile, value))
116     Возвращает false
118 Возвращает true
```

<a id="sym-486878"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 123 · function

```
bool ToBinaryFile(FILE * pFile,const std::pair<S,T> & pair)
```

AST · строки 123–131

```
125 Если (!ToBinaryFile(pFile, pair.first))
126   Возвращает false
127 Если (!ToBinaryFile(pFile, pair.second))
128   Возвращает false
130 Возвращает true
```

<a id="sym-486879"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 135 · function

```
bool FromBinaryFile(FILE * pFile,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 135–138

```
137 Возвращает (fread(&value, sizeof(T), 1, pFile) == 1)
```

<a id="sym-486880"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 141 · function

```
bool FromBinaryFile(FILE * pFile,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

AST · строки 141–147

```
143 Объявляет — uint32_t size = 0;
144 Если (!FromBinaryFile<uint32_t>(pFile, size))
144   Возвращает false
145 Вызывает str.resize(size)
146 Возвращает (fread(str.data(), 1, size, pFile) == (size_t)size)
```

<a id="sym-486881"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 150 · function

```
bool FromBinaryFile(FILE * pFile,Eigen::SparseMatrix<T> & mat)
```

AST · строки 150–193

```
151 Объявляет — int rows, cols, nnz;
153 Если (fread(&rows, sizeof(int), 1, pFile) != 1)
155   Возвращает false
157 Если (fread(&cols, sizeof(int), 1, pFile) != 1)
159   Возвращает false
161 Если (fread(&nnz, sizeof(int), 1, pFile) != 1)
163   Возвращает false
166 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
167 Вызывает triplets.reserve(nnz)
169 Цикл — for (int i = 0; i < nnz; ++i)
170   Объявляет — int row, col;
171   Объявляет — T value;
173   Если (fread(&row, sizeof(int), 1, pFile) != 1)
175     Возвращает false
177   Если (fread(&col, sizeof(int), 1, pFile) != 1)
179     Возвращает false
182   Если (fread(&value, sizeof(T), 1, pFile) != 1)
184     Возвращает false
187   Вызывает triplets.emplace_back(row, col, value)
190 Вызывает mat.resize(rows, cols)
191 Вызывает mat.setFromTriplets(triplets.begin(), triplets.end())
192 Возвращает true
```

<a id="sym-486882"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 197 · function

```
bool FromBinaryFile(FILE * pFile,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 197–228

```
199 Объявляет — int r = 0;
200 Объявляет — int c = 0;
202 Если (fread(&r, sizeof(r), 1, pFile) != 1)
204   Возвращает false
206 Если (fread(&c, sizeof(c), 1, pFile) != 1)
208   Возвращает false
211 Если (R >= 0)
213   Если (r != R)
213     Возвращает false
215 Если (C >= 0)
217   Если (c != C)
217     Возвращает false
219 Вызывает mat.resize(r, c)
220 Если (mat.size() > 0)
222   Если (fread(mat.data(), sizeof(T) * r * c, 1, pFile) != 1)
224     Возвращает false
227 Возвращает true
```

<a id="sym-486883"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 231 · prototype

```
bool FromBinaryFile(FILE * pFile,std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0487.md#sym-486886)

<a id="sym-486884"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 234 · function

```
bool FromBinaryFile(FILE * pFile,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 234–240

```
236 Объявляет — uint64_t size{};
237 Если (!FromBinaryFile<uint64_t>(pFile, size))
237   Возвращает false
238 Вызывает values.resize(size)
239 Возвращает (fread(values.data(), sizeof(T), values.size(), pFile) == values.size())
```

<a id="sym-486885"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 243 · function

```
bool FromBinaryFile(FILE * pFile,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 243–253

```
245 Объявляет — uint64_t size{};
246 Если (!FromBinaryFile<uint64_t>(pFile, size))
246   Возвращает false
247 Вызывает values.resize(size)
248 Цикл — for (size_t i = 0; i < values.size(); ++i)
250   Если (!FromBinaryFile(pFile, values[i]))
250     Возвращает false
252 Возвращает true
```

<a id="sym-486886"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 256 · function

```
bool FromBinaryFile(FILE * pFile,std::map<S,T> & values)
```

AST · строки 256–270

```
258 Вызывает values.clear()
259 Объявляет — uint32_t size;
260 Если (!FromBinaryFile<uint32_t>(pFile, size))
260   Возвращает false
261 Цикл — for (uint32_t i = 0; i < size; ++i)
263   Объявляет — S key;
264   Объявляет — T value;
265   Если (!FromBinaryFile(pFile, key))
265     Возвращает false
266   Если (!FromBinaryFile(pFile, value))
266     Возвращает false
267   Вызывает values.emplace(std::make_pair(std::move(key), std::move(value)))
269 Возвращает true
```

<a id="sym-486887"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 273 · function

```
bool FromBinaryFile(FILE * pFile,std::pair<S,T> & pair)
```

AST · строки 273–284

```
275 Объявляет — S key;
276 Объявляет — T value;
277 Если (!FromBinaryFile(pFile, key))
278   Возвращает false
279 Если (!FromBinaryFile(pFile, value))
280   Возвращает false
282 Записывает в pair значение std::make_pair(std::move(key), std::move(value))
283 Возвращает true
```

<a id="sym-486888"></a>

## ReadAndCheckOrRevertFromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 289 · function

```
bool ReadAndCheckOrRevertFromBinaryFile(FILE * pFile,const T & expected)
```

AST · строки 289–303

```
291 Объявляет — T value{};
292 Объявляет — size_t itemsRead = fread(&value, sizeof(T), 1, pFile);
293 Если (itemsRead != 1)
295   Возвращает false
297 Если (value != expected)
299   Вызывает fseek(pFile, -(int)sizeof(T), SEEK_CUR)
300   Возвращает false
302 Возвращает true
```

<a id="sym-486889"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 307 · function

```
bool ToBinaryFile(FILE * pFile,const Mesh<T> & mesh)
```

AST · строки 307–319

```
309 Объявляет — bool success = true;
310 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_version)
311 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_vertices)
312 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tris)
313 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_quads)
314 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_normals)
315 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_texcoords)
316 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tex_tris)
317 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tex_quads)
318 Возвращает success
```

<a id="sym-486890"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 322 · function

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

AST · строки 322–342

```
324 Объявляет — bool success = true;
325 Объявляет — int32_t version;
326 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
327 Если (success && version == 1)
329   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_vertices)
330   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tris)
331   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_quads)
332   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_normals)
333   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_texcoords)
334   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tex_tris)
335   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tex_quads)
337 Иначе
339   Записывает в success значение false
341 Возвращает success
```

<a id="sym-486891"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 347 · function

```
bool ToBinaryFile(FILE * pFile,const std::shared_ptr<const Mesh<T>> & mesh)
```

AST · строки 347–360

```
349 Объявляет — bool bInitialized = mesh.get() != nullptr;
350 Если (!io::ToBinaryFile(pFile, bInitialized))
351   Возвращает false
353 Если (bInitialized)
355   Если (!io::ToBinaryFile(pFile, *mesh))
356     Возвращает false
359 Возвращает true
```

<a id="sym-486892"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 364 · function

```
bool FromBinaryFile(FILE * pFile,std::shared_ptr<Mesh<T>> & mesh)
```

AST · строки 364–386

```
366 Объявляет — bool bInitialized;
367 Если (!io::FromBinaryFile(pFile, bInitialized))
369   Возвращает false
372 Если (!bInitialized)
374   Записывает в mesh значение nullptr
376 Иначе
378   Записывает в mesh значение std::make_shared<Mesh<T>>()
379   Если (!io::FromBinaryFile(pFile, *mesh.get()))
381     Возвращает false
385 Возвращает true
```

<a id="sym-486893"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 391 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0487.md#sym-486903)

<a id="sym-486894"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 394 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0487.md#sym-486904)

<a id="sym-486895"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 397 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::SparseMatrix<T> & mat)
```

[Разбор связанной реализации](symbols-0487.md#sym-486905)

<a id="sym-486896"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 400 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::Matrix<T,R,C> & mat)
```

[Разбор связанной реализации](symbols-0487.md#sym-486906)

<a id="sym-486897"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 403 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0487.md#sym-486909)

<a id="sym-486898"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 406 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0487.md#sym-486907)

<a id="sym-486899"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 409 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0487.md#sym-486908)

<a id="sym-486900"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 412 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::pair<S,T> & pair)
```

[Разбор связанной реализации](symbols-0487.md#sym-486910)

<a id="sym-486901"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 415 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486911)

<a id="sym-486902"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 418 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::shared_ptr<Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0487.md#sym-486912)

<a id="sym-486903"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 421 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type)
```

AST · строки 421–425

```
423 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&value), sizeof(T));
424 Возвращает (bytesRead == sizeof(T))
```

<a id="sym-486904"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 428 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type)
```

AST · строки 428–452

```
430 Объявляет — uint32_t size = 0;
431 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint32_t));
434 Объявляет — std::uint64_t currentPos = stream->tell();
435 Объявляет — std::uint64_t streamSize = stream->size();
436 Если (currentPos + size > streamSize)
438   Возвращает false
440 Вызывает str.resize(size)
441 Если (size > 0)
443   Записывает в bytesRead значение stream->read(const_cast<char*>(str.data()), size)
444   Если (bytesRead != size)
446     Возвращает false
450 Возвращает true
```

<a id="sym-486905"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 455 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::SparseMatrix<T> & mat)
```

AST · строки 455–489

```
457 Если (!stream)
459   Возвращает false
462 Объявляет — int rows, cols, nnz;
463 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&rows), sizeof(int));
464 Если (bytesRead != sizeof(int))
464   Возвращает false
465 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&cols), sizeof(int))
466 Если (bytesRead != sizeof(int))
466   Возвращает false
467 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&nnz), sizeof(int))
468 Если (bytesRead != sizeof(int))
468   Возвращает false
470 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
471 Вызывает triplets.reserve(nnz)
473 Цикл — for (int i = 0; i < nnz; ++i)
475   Объявляет — int row, col;
476   Объявляет — T value;
477   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&row), sizeof(int))
478   Если (bytesRead != sizeof(int))
478     Возвращает false
479   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&col), sizeof(int))
480   Если (bytesRead != sizeof(int))
480     Возвращает false
481   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&value), sizeof(T))
482   Если (bytesRead != sizeof(T))
482     Возвращает false
483   Вызывает triplets.emplace_back(row, col, value)
486 Вызывает mat.resize(rows, cols)
487 Вызывает mat.setFromTriplets(triplets.begin(), triplets.end())
488 Возвращает true
```

<a id="sym-486906"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 492 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 492–537

```
494 Если (!stream)
496   Возвращает false
499 Объявляет — int r = 0;
500 Объявляет — int c = 0;
501 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&r), sizeof(int));
502 Если (bytesRead != sizeof(int))
504   Возвращает false
507 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&c), sizeof(int))
508 Если (bytesRead != sizeof(int))
510   Возвращает false
513 Если (R >= 0)
515   Если (r != R)
517     Возвращает false
520 Если (C >= 0)
522   Если (c != C)
524     Возвращает false
528 Вызывает mat.resize(r, c)
529 Если (mat.size() > 0)
531   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(mat.data()), sizeof(T) * r * c)
532   Если (bytesRead != sizeof(T) * r * c)
533     Возвращает false
535 Возвращает true
```

<a id="sym-486907"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 540 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type)
```

AST · строки 540–564

```
542 Если (!stream)
544   Возвращает false
547 Объявляет — uint64_t size {};
548 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint64_t));
549 Если (bytesRead != sizeof(uint64_t))
551   Возвращает false
554 Вызывает values.resize(size)
555 Если (size > 0)
557   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(values.data()), sizeof(T) * size)
558   Если (bytesRead != sizeof(T) * size)
560     Возвращает false
563 Возвращает true
```

<a id="sym-486908"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 567 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type)
```

AST · строки 567–590

```
569 Если (!stream)
571   Возвращает false
574 Объявляет — uint64_t size {};
575 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint64_t));
576 Если (bytesRead != sizeof(uint64_t))
578   Возвращает false
581 Вызывает values.resize(size)
582 Цикл — for (size_t i = 0; i < values.size(); ++i)
584   Если (!FromBinaryFile(stream, values[i]))
586     Возвращает false
589 Возвращает true
```

<a id="sym-486909"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 593 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::map<S,T> & values)
```

AST · строки 593–624

```
595 Если (!stream)
597   Возвращает false
600 Вызывает values.clear()
601 Объявляет — uint32_t size;
602 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint32_t));
603 Если (bytesRead != sizeof(uint32_t))
605   Возвращает false
608 Цикл — for (uint32_t i = 0; i < size; ++i)
610   Объявляет — S key;
611   Объявляет — T value;
612   Если (!FromBinaryFile(stream, key))
614     Возвращает false
616   Если (!FromBinaryFile(stream, value))
618     Возвращает false
620   Вызывает values.emplace(std::make_pair(std::move(key), std::move(value)))
622 Возвращает true
```

<a id="sym-486910"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 627 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::pair<S,T> & pair)
```

AST · строки 627–647

```
629 Если (!stream)
631   Возвращает false
634 Объявляет — S key;
635 Объявляет — T value;
636 Если (!FromBinaryFile(stream, key))
638   Возвращает false
640 Если (!FromBinaryFile(stream, value))
642   Возвращает false
645 Записывает в pair значение std::make_pair(std::move(key), std::move(value))
646 Возвращает true
```

<a id="sym-486911"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 650 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<T> & mesh)
```

AST · строки 650–672

```
652 Если (!stream)
654   Возвращает false
657 Объявляет — bool success = true;
658 Объявляет — int32_t version;
660 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
661 Если (version == 1)
663   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_vertices)
664   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tris)
665   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_quads)
666   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_normals)
667   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_texcoords)
668   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tex_tris)
669   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tex_quads)
671 Возвращает success
```

<a id="sym-486912"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 675 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::shared_ptr<Mesh<T>> & mesh)
```

AST · строки 675–702

```
677 Если (!stream)
679   Возвращает false
682 Объявляет — bool bInitialized;
683 Если (!FromBinaryFile(stream, bInitialized))
685   Возвращает false
688 Если (!bInitialized)
690   Записывает в mesh значение nullptr
692 Иначе
694   Записывает в mesh значение std::make_shared<Mesh<T>>()
695   Если (!FromBinaryFile(stream, *mesh.get()))
697     Возвращает false
701 Возвращает true
```

<a id="sym-486913"></a>

## ReadAndCheckOrRevertFromBoundedIOStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 705 · function

```
bool ReadAndCheckOrRevertFromBoundedIOStream(trio::BoundedIOStream * stream,const T & expected)
```

AST · строки 705–728

```
707 Если (!stream)
709   Возвращает false
712 Объявляет — std::size_t currentPos = stream->tell();
713 Объявляет — T value {};
715 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&value), sizeof(T));
716 Если (bytesRead != sizeof(T))
718   Вызывает stream->seek(currentPos)
719   Возвращает false
722 Если (value != expected)
724   Вызывает stream->seek(currentPos)
725   Возвращает false
727 Возвращает true
```

<a id="sym-486914"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CSVReader.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–58

```
19 Объявляет — std::vector<std::vector<std::string>> csvTokens(1);
21 Объявляет — std::string allData = TITAN_NAMESPACE::ReadFile(filename);
22 Объявляет — size_t pos = 0;
23 Объявляет — std::string arr;
24 Вызывает arr.resize(allData.size())
25 Объявляет — size_t idx = 0;
26 Цикл с условием — while (pos < allData.size())
28   Объявляет — char c = allData[pos];
29   Операция — pos++
30   Если (c == '\r')
30     Переходит к следующей итерации — continue;
31   Если (c == delim)
33     Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
34     Записывает в idx значение 0
36   Иначе
36     Если (c == '\n')
38       Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
39       Вызывает csvTokens.push_back({})
40       Записывает в idx значение 0
42     Иначе
44       Записывает в arr[idx] значение c
45       Операция — idx++
48 Если (idx > 0)
50   Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
52 Если (csvTokens.back().empty())
54   Вызывает csvTokens.pop_back()
57 Возвращает csvTokens
```

<a id="sym-486915"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487312)

<a id="sym-486916"></a>

## WriteMetaShapeCamerasToJsonFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 20 · prototype

```
bool WriteMetaShapeCamerasToJsonFile(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

[Разбор связанной реализации](symbols-0488.md#sym-487314)

Комментарий исходника

```
Writes camera calibration information into our own camera json format.
```

<a id="sym-486917"></a>

## WriteMetaShapeCamerasToXmpFolder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 26 · prototype

```
bool WriteMetaShapeCamerasToXmpFolder(const std::string & folderPath,const std::vector<MetaShapeCamera<T>> & cameras,int type)
```

[Разбор связанной реализации](symbols-0488.md#sym-487316)

Комментарий исходника

```
Writes camera calibration information into xmp format.
```

<a id="sym-486918"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 47 · prototype

```
RealityCaptureCamera<T> ParseRealityCaptureXmp(const std::string & path)
```

[Разбор связанной реализации](symbols-0488.md#sym-487321)

Комментарий исходника

```
Parses a Reality Capture XMP sidecar file into a RealityCaptureCamera.
```

<a id="sym-486919"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 53 · prototype

```
MetaShapeCamera<T> RealityCaptureToMetashapeCamera(T width,T height,const RealityCaptureCamera<T> & rc)
```

[Разбор связанной реализации](symbols-0488.md#sym-487324)

Комментарий исходника

```
Converts a RealityCaptureCamera to a MetaShapeCamera given the image dimensions.
```

<a id="sym-486920"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

Границы Ctags · строки 11–51

```
25 Если ((R == 1) || (C == 1))
28   Объявляет — JsonElement j(JsonElement::JsonType::Array);
29   Цикл — for (int i = 0; i < int(mat.size()); i++)
31     Вызывает j.Append(JsonElement(*(mat.data() + i)))
33   Возвращает j
35 Иначе
37   Объявляет — JsonElement matObject(JsonElement::JsonType::Array);
38   Цикл — for (int c = 0; c < int(mat.cols()); c++)
40     Цикл — for (int r = 0; r < int(mat.rows()); r++)
42       Вызывает matObject.Append(JsonElement(mat(r, c)))
45   Объявляет — JsonElement j(JsonElement::JsonType::Object);
46   Вызывает j.Insert("rows", JsonElement(int(mat.rows())))
47   Вызывает j.Insert("cols", JsonElement(int(mat.cols())))
48   Вызывает j.Insert("data", std::move(matObject))
49   Возвращает j
```

<a id="sym-486921"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 55 · function

```
void FromJson(const JsonElement & j,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 55–106

```
57 Если (j.IsArray())
59   Объявляет — const int size = int(j.Size());
62   Объявляет — const bool isColumnVector = (C == 1 && (R < 0 || R == size));
63   Объявляет — const bool isRowVector = (R == 1 && (C < 0 || C == size));
64   Если (isColumnVector)
66     Вызывает mat.resize(size, 1)
68   Иначе
68     Если (isRowVector)
70       Вызывает mat.resize(1, size)
72     Иначе
74       Вызывает CARBON_CRITICAL("invalid size {} for matrix of size {}x{}", size, R, C)
76   Цикл — for (int i = 0; i < size; i++)
78     Записывает в *(mat.data() + i) значение j[i].template Get<T>()
81 Иначе
83   Объявляет — int rows = j["rows"].Get<int>();
84   Объявляет — int cols = j["cols"].Get<int>();
85   Если ((rows < 0) || (cols < 0))
87     Вызывает CARBON_CRITICAL("invalid number of rows and/or columns: {}x{}", rows, cols)
89   Если (R >= 0)
89     Вызывает assert(R == rows)
90   Если (C >= 0)
90     Вызывает assert(C == cols)
91   Вызывает mat.resize(rows, cols)
93   Объявляет — const JsonElement& jsonObject = j["data"];
94   Если (!jsonObject.IsArray() || (static_cast<int>(jsonObject.Size()) != rows * cols))
96     Вызывает CARBON_CRITICAL("object is not an array or not of the right size")
98   Цикл — for (int c = 0; c < cols; c++)
100     Цикл — for (int r = 0; r < rows; r++)
102       Записывает в mat(r, c) значение jsonObject[c * rows + r].template Get<T>()
```

<a id="sym-486922"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 110 · function

```
MatrixType FromJson(const JsonElement & j)
```

AST · строки 110–115

```
112 Объявляет — MatrixType mat;
113 Вызывает FromJson(j, mat)
114 Возвращает mat
```

<a id="sym-486923"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–17

```
17 Вызывает j.Insert("vertices", ToJson(vertices))
```

<a id="sym-486924"></a>

## GeometryFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 25 · function

```
void GeometryFromJson(const JsonElement & j,Eigen::Matrix<T,3,Eigen::Dynamic> & vertices)
```

Передаёт управление io::FromJson с аргументами j["vertices"], vertices. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает io::FromJson(j["vertices"], vertices)
```

<a id="sym-486925"></a>

## MultiGeometryFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 39 · function

```
void MultiGeometryFromJson(const JsonElement & j,std::map<std::string,Eigen::Matrix<T,3,Eigen::Dynamic>> & geometryMap)
```

AST · строки 39–48

```
41 Вызывает geometryMap.clear()
42 Перебор — for (const auto& [geometryName, verticesDict] : j["geometry"].Map())
44   Объявляет — Eigen::Matrix<T, 3, Eigen::Dynamic> vertices;
45   Вызывает GeometryFromJson(verticesDict, vertices)
46   Записывает в geometryMap[geometryName] значение vertices
```

<a id="sym-486926"></a>

## MultiGeometryFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 51 · function

```
void MultiGeometryFromJson(const JsonElement & j,std::vector<Eigen::Matrix<T,3,Eigen::Dynamic>> & geometryMap)
```

AST · строки 51–60

```
53 Вызывает geometryMap.clear()
54 Перебор — for (const auto& verticesDict : j.Array())
56   Объявляет — Eigen::Matrix<T, 3, Eigen::Dynamic> vertices;
57   Вызывает GeometryFromJson(verticesDict, vertices)
58   Вызывает geometryMap.push_back(vertices)
```

<a id="sym-486927"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/MeshSerialization.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–83

```
34 Если (mesh.NumVertices() > 0)
36   Вызывает j.Insert("vertices", io::ToJson(mesh.Vertices()))
37   Объявляет — JsonElement jTopology(JsonElement::JsonType::Object);
39   Если (exportAsPolygons)
41     Объявляет — const int totalPolygons = mesh.NumTriangles() + mesh.NumQuads();
42     Если (totalPolygons > 0)
44       Объявляет — Eigen::Matrix<int, -1, 1> polygons(totalPolygons);
45       Объявляет — Eigen::Matrix<int, -1, 1> vtxIDs(mesh.NumTriangles() * 3 + mesh.NumQuads() * 4);
46       Объявляет — int polygonCounter = 0;
47       Объявляет — int vtxIDcounter = 0;
48       Цикл — for (int i = 0; i < mesh.NumTriangles(); i++)
50         Записывает в polygons[polygonCounter++] значение 3
51         Цикл — for (int k = 0; k < 3; k++)
53           Записывает в vtxIDs[vtxIDcounter++] значение mesh.Triangles()(k, i)
56       Цикл — for (int i = 0; i < mesh.NumQuads(); i++)
58         Записывает в polygons[polygonCounter++] значение 4
59         Цикл — for (int k = 0; k < 4; k++)
61           Записывает в vtxIDs[vtxIDcounter++] значение mesh.Quads()(k, i)
64       Вызывает CARBON_ASSERT(polygonCounter == totalPolygons, "polycounter needs to have iterated through all polygons")
65       Вызывает CARBON_ASSERT(vtxIDcounter == mesh.NumTriangles() * 3 + mesh.NumQuads() * 4, "every polygon needs to have its own unique vertices")
66       Вызывает jTopology.Insert("polygons", io::ToJson(polygons))
67       Вызывает jTopology.Insert("vtxIDs", io::ToJson(vtxIDs))
70   Иначе
72     Если (mesh.NumTriangles() > 0)
74       Вызывает jTopology.Insert("tris", io::ToJson(mesh.Triangles()))
76     Если (mesh.NumQuads() > 0)
78       Вызывает jTopology.Insert("quads", io::ToJson(mesh.Quads()))
81   Вызывает j.Insert("topology", std::move(jTopology))
```

<a id="sym-486928"></a>

## MeshFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/MeshSerialization.h, строка 90 · function

```
void MeshFromJson(const JsonElement & j,Mesh<T> & mesh)
```

AST · строки 90–167

```
92 Если (j.Contains("vertices"))
94   Объявляет — Eigen::Matrix<T, 3, -1> vertices;
95   Вызывает io::FromJson(j["vertices"], vertices)
96   Вызывает mesh.SetVertices(vertices)
99 Если (j.Contains("topology"))
101   Если (j["topology"].Contains("polygons") && j["topology"].Contains("vtxIDs"))
103     Объявляет — Eigen::Matrix<int, -1, 1> polygons;
104     Объявляет — Eigen::Matrix<int, -1, 1> vtxIDs;
105     Вызывает io::FromJson(j["topology"]["polygons"], polygons)
106     Вызывает io::FromJson(j["topology"]["vtxIDs"], vtxIDs)
107     Объявляет — int numTris = 0;
108     Объявляет — int numQuads = 0;
109     Цикл — for (int i = 0; i < int(polygons.size()); i++)
111       Если (polygons[i] == 3)
113         Операция — numTris++
115       Иначе
115         Если (polygons[i] == 4)
117           Операция — numQuads++
119         Иначе
121           Вызывает CARBON_CRITICAL("Mesh only supports triangles and quads.")
124     Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
125     Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
126     Объявляет — int vtxIDcounter = 0;
127     Объявляет — int triIndex = 0;
128     Объявляет — int quadIndex = 0;
129     Цикл — for (int i = 0; i < int(polygons.size()); i++)
131       Если (polygons[i] == 3)
133         Цикл — for (int k = 0; k < 3; k++)
135           Записывает в tris(k, triIndex) значение vtxIDs[vtxIDcounter++]
137         Операция — triIndex++
139       Иначе
139         Если (polygons[i] == 4)
141           Цикл — for (int k = 0; k < 4; k++)
143             Записывает в quads(k, quadIndex) значение vtxIDs[vtxIDcounter++]
145           Операция — quadIndex++
148     Вызывает mesh.SetTriangles(tris)
149     Вызывает mesh.SetQuads(quads)
151   Иначе
153     Если (j["topology"].Contains("tris"))
155       Объявляет — Eigen::Matrix<int, 3, -1> tris;
156       Вызывает io::FromJson(j["topology"]["tris"], tris)
157       Вызывает mesh.SetTriangles(tris)
159     Если (j["topology"].Contains("quads"))
161       Объявляет — Eigen::Matrix<int, 4, -1> quads;
162       Вызывает io::FromJson(j["topology"]["quads"], quads)
163       Вызывает mesh.SetQuads(quads)
```

<a id="sym-486929"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0488.md#sym-487327)

<a id="sym-486930"></a>

## WriteMetaShapeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 26 · prototype

```
bool WriteMetaShapeCameras(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

[Разбор связанной реализации](symbols-0488.md#sym-487330)

Комментарий исходника

```
Writes the metashape cameras to a cameras.xml file in Agisoft Metashape format.
Writes out one sensor per camera even if two or more cameras have the same intrinsics and distortion parameters.
```

<a id="sym-486931"></a>

## ReadStabilizationFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 35 · prototype

```
bool ReadStabilizationFile(const std::string & filename,Affine<T,3,3> & transform,T & scale)
```

Комментарий исходника

```
Reads our custom formst stabilization file that describes the transformation from metashape to world coordinates.
The stabilisation file has the info as tx, ty, tz, rx, ry, rz, sx, sy, sz in Maya convention (rotations in degrees, xyz order, scale should be uniform).
The transformation from metashape to world is therefore:
P_world = EulerZ(rx) * EulerY(ry) * EulerX(rx) * sx * P_metashape + (tx, ty, tz)
```

<a id="sym-486932"></a>

## ObjFileReader::readObj

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 25 · prototype

```
bool ObjFileReader::readObj(const std::string & fileName,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (false))
```

[Разбор связанной реализации](symbols-0488.md#sym-487379)

<a id="sym-486933"></a>

## ObjFileReader::readObjFromString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 28 · prototype

```
bool ObjFileReader::readObjFromString(const std::string & data,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (false))
```

[Разбор связанной реализации](symbols-0488.md#sym-487380)

<a id="sym-486934"></a>

## ObjFileReader::ErrorTypeToString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 37 · prototype

```
const char * ObjFileReader::ErrorTypeToString(ErrorType errorType)
```

[Разбор связанной реализации](symbols-0488.md#sym-487382)

<a id="sym-486935"></a>

## ObjFileWriter::writeObj

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 45 · prototype

```
void ObjFileWriter::writeObj(const Mesh<T> & mesh,const std::string & filename,bool withTexture=true,bool withNormals=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487383)

<a id="sym-486936"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/QsaSerialization.h, строка 17 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 17–53

```
22 Объявляет — const std::vector<std::vector<std::string>> csvData = ReadCSVFile(filename);
24 Если (csvData.empty())
26   Вызывает LOG_ERROR("empty qsa file {}", filename)
27   Возвращает false
29 Объявляет — const std::vector<std::string> expectedTokens = { "control_name", "frame_number", "control_value" };
30 Если (csvData[0] != expectedTokens)
32   Вызывает LOG_ERROR("invalid header of qsa file {}", filename)
33   Возвращает false
36 Вызывает valuesPerFrameAndControl.clear()
38 Объявляет — const int numRows = int(csvData.size());
39 Цикл — for (int i = 1; i < numRows; ++i)
41   Объявляет — const int frameNumber = std::stoi(csvData[i][1]);
42   Объявляет — const std::string& controlName = csvData[i][0];
43   Объявляет — const T controlValue = T(std::stod(csvData[i][2]));
44   Объявляет — auto it = valuesPerFrameAndControl.find(frameNumber);
45   Если (it == valuesPerFrameAndControl.end())
47     Записывает в it значение valuesPerFrameAndControl.insert({ frameNumber, std::map<std::string, T>() }).first
49   Записывает в it->second[controlName] значение controlValue
52 Возвращает true
```

<a id="sym-486937"></a>

## WriteQsa

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/serialization/QsaSerialization.h, строка 56 · function

```
bool WriteQsa(const std::string & filename,const std::vector<std::string> & guiControlNames,const std::vector<Eigen::VectorX<T>> & guiControls,const std::vector<int> & frameNumbers,bool exportControlsThatAreAlwaysZero=true)
```

AST · строки 56–102

```
62 Объявляет — std::ostringstream out;
63 Если (!out)
65   Вызывает LOG_ERROR("failed to write csv file {}", filename)
66   Возвращает false
68 Если (frameNumbers.size() != guiControls.size())
70   Вызывает LOG_ERROR("number of frames and gui controls do not match")
71   Возвращает false
73 Цикл — for (size_t i = 0; i < guiControls.size(); ++i)
75   Если (int(guiControls[i].size()) != int(guiControlNames.size()))
77     Вызывает LOG_ERROR("gui controls for frame {} does not match size of gui control names: {} vs {}", i, guiControls[i].size(), guiControlNames.size())
78     Возвращает false
82 Операция — out << "control_name,frame_number,control_value" << std::endl
83 Цикл — for (size_t i = 0; i < guiControlNames.size(); ++i)
85   Объявляет — Eigen::VectorX<T> values(frameNumbers.size());
86   Цикл — for (int j = 0; j < int(frameNumbers.size()); ++j)
88     Записывает в values[j] значение guiControls[j][i]
90   Если (exportControlsThatAreAlwaysZero || (values.cwiseAbs().sum() > 0))
92     Цикл — for (int j = 0; j < int(frameNumbers.size()); ++j)
94       Операция — out << guiControlNames[i] << "," << frameNumbers[j] << "," << TITAN_NAMESPACE::fmt::to_string((double)values[j]) << std::endl
99 Вызывает TITAN_NAMESPACE::WriteFile(filename, out.str())
101 Возвращает true
```

<a id="sym-486938"></a>

## BoundedCoordinateDescentSolver::SolveCostFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 44 · prototype

```
bool BoundedCoordinateDescentSolver::SolveCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487395)

Комментарий исходника

```
Run the solve on the cost function with additional L1 regularization.
@param costFunction            The least squares evaluation function.
@param context                             The context that maps variables to the columns of the Jacobian of the evaluation function
@param boundedVectorVariables  A set of vector variable for which the bounds are applied. The costFunction needs to use these bounded variables.
@param settings				  The settings for the solver.
```

<a id="sym-486939"></a>

## BoundedCoordinateDescentSolver::EvaluateCostFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 51 · prototype

```
T BoundedCoordinateDescentSolver::EvaluateCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

[Разбор связанной реализации](symbols-0488.md#sym-487398)

Комментарий исходника

```
! Evaluate the total energy for the function: 1/2 || costFunction() ||_2^2 + sum_i | l1Reg boundedVectorVariable_i |_1 (optionally using saturated L1)
```

<a id="sym-486940"></a>

## BoundedCoordinateDescentSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 62 · prototype

```
bool BoundedCoordinateDescentSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

[Разбор связанной реализации](symbols-0488.md#sym-487396)

Комментарий исходника

```
Run the solve on the evaluation function with additional L1 regularization.
@param evaluationFunction      The least squares evaluation function.
@param context                             The context that maps variables to the columns of the Jacobian of the evaluation function
@param boundedVectorVariables  A set of vector variable for which the bounds are applied. The evaluationFunction needs to use these bounded variables.
@param settings				  The settings for the solver.
```

<a id="sym-486941"></a>

## BoundedCoordinateDescentSolver::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 70 · prototype

```
T BoundedCoordinateDescentSolver::Evaluate(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

[Разбор связанной реализации](symbols-0488.md#sym-487399)

Комментарий исходника

```
! Evaluate the total energy for the function: 1/2 || evaluationFunction() ||_2^2 + sum_i | l1Reg boundedVectorVariable_i |_1 (optionally using saturated
! L1)
```

<a id="sym-486942"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-486943"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 13 · prototype

```
T ResidualErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-486944"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 14 · prototype

```
T PredictionReductionErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-486945"></a>

## GaussNewtonSolver::GaussNewtonSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 32 · prototype

```
GaussNewtonSolver::GaussNewtonSolver()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486946"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 34 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 34–38

```
36 Объявляет — Context<T> context;
37 Возвращает Solve(evaluationFunction, context, iterations, reg)
```

<a id="sym-486947"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 40 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const Settings & settings) const
```

AST · строки 40–44

```
42 Объявляет — Context<T> context;
43 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-486948"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 46 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 46–53

```
49 Объявляет — Settings settings;
50 Записывает в settings.iterations значение iterations
51 Записывает в settings.reg значение reg
52 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-486949"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 55 · prototype

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487406)

<a id="sym-486950"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 57 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 57–61

```
59 Объявляет — Context<T> context;
60 Возвращает Solve(evaluationFunction, context, iterations, reg)
```

<a id="sym-486951"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 63 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,const Settings & settings) const
```

AST · строки 63–67

```
65 Объявляет — Context<T> context;
66 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-486952"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 69 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 69–76

```
72 Объявляет — Settings settings;
73 Записывает в settings.iterations значение iterations
74 Записывает в settings.reg значение reg
75 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-486953"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 78 · prototype

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487407)

<a id="sym-486954"></a>

## LBFGSSolver::LBFGSSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 15 · function

```
LBFGSSolver::LBFGSSolver()
```

AST · строки 15–22

```
18 Вызывает s.resize(historySize)
19 Вызывает y.resize(historySize)
20 Записывает в p значение Vector<T>::Zero(historySize)
21 Записывает в a значение Vector<T>::Zero(historySize)
```

<a id="sym-486955"></a>

## LBFGSSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 24 · function

```
bool LBFGSSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1) const
```

AST · строки 24–29

```
27 Объявляет — Context<T> context;
28 Возвращает Solve(evaluationFunction, context, iterations)
```

<a id="sym-486956"></a>

## LBFGSSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 31 · prototype

```
bool LBFGSSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-486957"></a>

## LBFGSSolver::SetResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 36 · function

```
void LBFGSSolver::SetResidualErrorStoppingCriterion(T value)
```

Выполняет присваивание residualErrorStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в residualErrorStoppingCriterion значение value
```

<a id="sym-486958"></a>

## LBFGSSolver::SetPredictionReductionStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 37 · function

```
void LBFGSSolver::SetPredictionReductionStoppingCriterion(T value)
```

Выполняет присваивание predictionReductionStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в predictionReductionStoppingCriterion значение value
```

<a id="sym-486959"></a>

## LBFGSSolver::SetAbsDeltaStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 38 · function

```
void LBFGSSolver::SetAbsDeltaStoppingCriterion(T value)
```

Выполняет присваивание absDeltaStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в absDeltaStoppingCriterion значение value
```

<a id="sym-486960"></a>

## LBFGSSolver::SetAbsDeltaStoppingWindow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 39 · function

```
void LBFGSSolver::SetAbsDeltaStoppingWindow(int value)
```

Выполняет присваивание absDeltaStoppingWindow из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в absDeltaStoppingWindow значение value
```

<a id="sym-486961"></a>

## LBFGSSolver::GetResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 42 · function

```
T LBFGSSolver::GetResidualErrorStoppingCriterion() const
```

AST · строки 42–42

```
42 Возвращает residualErrorStoppingCriterion
```

<a id="sym-486962"></a>

## LBFGSSolver::GetPredictionReductionStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 43 · function

```
T LBFGSSolver::GetPredictionReductionStoppingCriterion() const
```

AST · строки 43–43

```
43 Возвращает predictionReductionStoppingCriterion
```

<a id="sym-486963"></a>

## LBFGSSolver::GetAbsDeltaStoppingCriterion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 44 · function

```
T LBFGSSolver::GetAbsDeltaStoppingCriterion() const
```

AST · строки 44–44

```
44 Возвращает absDeltaStoppingCriterion
```

<a id="sym-486964"></a>

## LBFGSSolver::GetAbsDeltaStoppingWindow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 45 · function

```
int LBFGSSolver::GetAbsDeltaStoppingWindow() const
```

AST · строки 45–45

```
45 Возвращает absDeltaStoppingWindow
```

<a id="sym-486965"></a>

## LMSolver::LMSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LMSolver.h, строка 15 · prototype

```
LMSolver::LMSolver()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486966"></a>

## LMSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LMSolver.h, строка 19 · function

```
bool LMSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1,const T epsilon1=T (1e-8),const T epsilon2=T (1e-8)) const
```

AST · строки 19–24

```
22 Объявляет — Context<T> context;
23 Возвращает Solve(evaluationFunction, context, iterations, epsilon1, epsilon2)
```

<a id="sym-486967"></a>

## LMSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/LMSolver.h, строка 28 · prototype

```
bool LMSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const int iterations=1,const T epsilon1=T (1e-8),const T epsilon2=T (1e-8)) const
```

Комментарий исходника

```
epsilon1: stopping criterion for gradient norm
epsilon2: stopping criterion for step size
```

<a id="sym-486968"></a>

## SimpleGaussNewtonSolver::SimpleGaussNewtonSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 16 · prototype

```
SimpleGaussNewtonSolver::SimpleGaussNewtonSolver()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-486969"></a>

## SimpleGaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 20 · function

```
bool SimpleGaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & costFunction,int iterations,const T regularization,const T epsilon1,const T epsilon2,TaskThreadPool * threadPool) const
```

AST · строки 20–29

```
27 Объявляет — Context<T> context;
28 Возвращает Solve(costFunction, context, iterations, regularization, epsilon1, epsilon2, threadPool)
```

<a id="sym-486970"></a>

## SimpleGaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 33 · prototype

```
bool SimpleGaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const int iterations,const T regularization,const T epsilon1,const T epsilon2,TaskThreadPool * threadPool) const
```

Комментарий исходника

```
epsilon1: stopping criterion for gradient norm
epsilon2: stopping criterion for step size
```

<a id="sym-486971"></a>

## BilateralFilter::BilateralFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 12 · prototype

```
BilateralFilter::BilateralFilter()
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-486972"></a>

## BilateralFilter::CorrelatedFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 13 · prototype

```
std::vector<Eigen::VectorXf> BilateralFilter::CorrelatedFilter(const std::vector<Eigen::VectorXf> & InUnfilteredControls,const float & InDomainStdDev,const float & InRangeStdDev)
```

[Разбор связанной реализации](symbols-0488.md#sym-487414)

<a id="sym-486973"></a>

## BilateralFilter::IndependentFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 16 · prototype

```
std::vector<Eigen::VectorXf> BilateralFilter::IndependentFilter(const std::vector<Eigen::VectorXf> & InUnfilteredControls,const float & InDomainStdDev,const float & InRangeStdDev)
```

Реализация для этой записи пока не установлена.

<a id="sym-486974"></a>

## BilateralFilter::CreateGaussianFilter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 21 · prototype

```
std::vector<float> BilateralFilter::CreateGaussianFilter(const long long & half_width,const float & InDomainStdDev)
```

[Разбор связанной реализации](symbols-0488.md#sym-487415)

<a id="sym-486975"></a>

## Configuration::Configuration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 18 · prototype

```
Configuration::Configuration(const std::string & configName,const std::vector<std::pair<std::string,ConfigurationParameter>> & configParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-486976"></a>

## Configuration::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 21 · prototype

```
void Configuration::Set(const Configuration & other,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487418)

<a id="sym-486977"></a>

## Configuration::StringConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 23 · prototype

```
std::map<std::string,std::string> Configuration::StringConfiguration() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487419)

<a id="sym-486978"></a>

## Configuration::SetStringConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 24 · prototype

```
void Configuration::SetStringConfiguration(const std::map<std::string,std::string> & config,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0488.md#sym-487420)

<a id="sym-486979"></a>

## Configuration::HasParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 26 · prototype

```
bool Configuration::HasParameter(const std::string & name) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487421)

<a id="sym-486980"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 28 · prototype

```
const ConfigurationParameter & Configuration::operator [](const std::string & name) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487422)

<a id="sym-486981"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 29 · prototype

```
ConfigurationParameter & Configuration::operator [](const std::string & name)
```

[Разбор связанной реализации](symbols-0488.md#sym-487423)

<a id="sym-486982"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 31 · prototype

```
const std::map<std::string,ConfigurationParameter> & Configuration::Parameters() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487424)

<a id="sym-486983"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 32 · prototype

```
std::map<std::string,ConfigurationParameter> & Configuration::Parameters()
```

[Разбор связанной реализации](symbols-0488.md#sym-487425)

<a id="sym-486984"></a>

## Configuration::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 34 · prototype

```
const std::string & Configuration::Name() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487426)

<a id="sym-486985"></a>

## Configuration::AddParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 36 · prototype

```
void Configuration::AddParameter(const std::string & key,ConfigurationParameter && value)
```

[Разбор связанной реализации](symbols-0488.md#sym-487427)

<a id="sym-486986"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 37 · prototype

```
void Configuration::AddConfiguration(const std::string & key,const Configuration & config)
```

[Разбор связанной реализации](symbols-0488.md#sym-487428)

<a id="sym-486987"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 38 · prototype

```
void Configuration::AddConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0488.md#sym-487429)

<a id="sym-486988"></a>

## Configuration::AddConfigurations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 39 · prototype

```
void Configuration::AddConfigurations(const std::vector<Configuration> & configs)
```

[Разбор связанной реализации](symbols-0488.md#sym-487430)

<a id="sym-486989"></a>

## Configuration::ToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 41 · prototype

```
JsonElement Configuration::ToJson() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487431)

<a id="sym-486990"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 43 · prototype

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys)
```

[Разбор связанной реализации](symbols-0488.md#sym-487433)

<a id="sym-486991"></a>

## Configuration::ParameterOrder

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 48 · function

```
const std::vector<std::string> & Configuration::ParameterOrder()
```

Границы Ctags · строки 48–50

```
49 Возвращает m_paramOrder
```

<a id="sym-486992"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/Configuration.h, строка 53 · prototype

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys,const std::string & prefix)
```

[Разбор связанной реализации](symbols-0488.md#sym-487434)

<a id="sym-486993"></a>

## detail::IsType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 20 · function

```
bool detail::IsType(const ConfigurationParameterVariant & value)
```

AST · строки 20–20

```
20 Возвращает std::holds_alternative<T>(value)
```

<a id="sym-486994"></a>

## detail::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 22 · function

```
T & detail::Value(ConfigurationParameterVariant & value)
```

Границы Ctags с фрагментами · строки 22–30

```
24 Если (std::holds_alternative<T>(value))
24   Возвращает std::get<T>(value)
25 Ветка препроцессора — #if defined(WITH_EDITOR)
26   Операция — else { CARBON_CRITICAL("Not a valid config parameter type"); }
27   Ветка препроцессора — #else
28     Операция — else { CARBON_CRITICAL("Not a config parameter of type {}", typeid(T).name()); }
```

<a id="sym-486995"></a>

## detail::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 32 · function

```
const T & detail::Value(const ConfigurationParameterVariant & value)
```

Границы Ctags с фрагментами · строки 32–40

```
34 Если (std::holds_alternative<T>(value))
34   Возвращает std::get<T>(value)
35 Ветка препроцессора — #if defined(WITH_EDITOR)
36   Операция — else { CARBON_CRITICAL("Not a valid config parameter type"); }
37   Ветка препроцессора — #else
38     Операция — else { CARBON_CRITICAL("Not a config parameter of type {}", typeid(T).name()); }
```

<a id="sym-486996"></a>

## detail::AsString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 42 · function

```
std::string detail::AsString(const ConfigurationParameterVariant & value)
```

AST · строки 42–77

```
44 Возвращает std::visit([](auto&& arg) { using T = std::decay_t<decltype(arg)>; if constexpr (std::is_same_v<T, int> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, float> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, double> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, bool> ) { return std::string(arg ? "True" : "False"); } else if constexpr (std::is_same_v<T, std::string> ) { return arg; } else if constexpr (std::is_same_v<T, Configuration> ) { static_assert("cannot retrieve sub configuration as string"); return std::string(); } else { static_assert(TITAN_NAMESPACE::always_false<T>::value, "non-exhaustive visitor!"); return std::string(); } }, value)
```

<a id="sym-486997"></a>

## detail::AsString::__anoneee22d8b0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 44 · function

```
detail::AsString::__anoneee22d8b0102(auto&& arg)
```

Лямбда AST · строки 44–76

```
44 Захват лямбды — []
45 Операция — using T = std::decay_t<decltype(arg)>;
46 Если (std::is_same_v<T, int> )
48   Возвращает std::to_string(arg)
50 Иначе
50   Если (std::is_same_v<T, float> )
52     Возвращает std::to_string(arg)
54   Иначе
54     Если (std::is_same_v<T, double> )
56       Возвращает std::to_string(arg)
58     Иначе
58       Если (std::is_same_v<T, bool> )
60         Возвращает std::string(arg ? "True" : "False")
62       Иначе
62         Если (std::is_same_v<T, std::string> )
64           Возвращает arg
66         Иначе
66           Если (std::is_same_v<T, Configuration> )
68             Операция — static_assert("cannot retrieve sub configuration as string");
69             Возвращает std::string()
71           Иначе
73             Операция — static_assert(TITAN_NAMESPACE::always_false<T>::value, "non-exhaustive visitor!");
74             Возвращает std::string()
```

<a id="sym-486998"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 88 · function

```
ConfigurationParameter::ConfigurationParameter()
```

AST · строки 88–91

```
88 Инициализирует — : m_value(int(0)), m_rangeStart(int(0)), m_rangeEnd(int(0))
90 Вызывает CARBON_CRITICAL("Creating config parameter of invalid type")
```

<a id="sym-486999"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 96 · function

```
ConfigurationParameter::ConfigurationParameter(bool value)
```

AST · строки 96–97

```
96 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
97 Пустое тело функции.
```

<a id="sym-487000"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 99 · function

```
ConfigurationParameter::ConfigurationParameter(int value,int rangeStart=0,int rangeEnd=1)
```

AST · строки 99–100

```
99 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd(rangeEnd)
100 Пустое тело функции.
```

