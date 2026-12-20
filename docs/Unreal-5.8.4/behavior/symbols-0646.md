# Записи 645001–646000

[По модулям](README.md) · [Предыдущий том](symbols-0645.md) · [Следующий том](symbols-0647.md)

<a id="sym-645001"></a>

## gte::SeparatePoints3::WhichSide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSeparatePoints3.h, строка 36 · prototype

```
int gte::SeparatePoints3::WhichSide(Plane3<Real> const & plane,int numTriangles,int const * indices,Vector3<Real> const * points) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645004)

<a id="sym-645002"></a>

## gte::SeparatePoints3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSeparatePoints3.h, строка 42 · function

```
bool gte::SeparatePoints3::operator ()(int numPoints0,Vector3<Real> const * points0,int numPoints1,Vector3<Real> const * points1,Plane3<Real> & separatingPlane) const
```

AST · строки 42–180

```
47 Объявляет — ConvexHull3<Real, ComputeType> ch0;
48 Вызывает ch0(numPoints0, points0, (Real)0)
49 Если (ch0.GetDimension() != 3)
51   Возвращает false
55 Объявляет — ConvexHull3<Real, ComputeType> ch1;
56 Вызывает ch1(numPoints1, points1, (Real)0)
57 Если (ch1.GetDimension() != 3)
59   Возвращает false
62 Объявляет — auto const& hull0 = ch0.GetHullUnordered();
63 Объявляет — auto const& hull1 = ch1.GetHullUnordered();
64 Объявляет — int numTriangles0 = static_cast<int>(hull0.size());
65 Объявляет — int const* indices0 = reinterpret_cast<int const*>(&hull0[0]);
66 Объявляет — int numTriangles1 = static_cast<int>(hull1.size());
67 Объявляет — int const* indices1 = reinterpret_cast<int const*>(&hull1[0]);
70 Объявляет — int i, i0, i1, i2, side0, side1;
71 Объявляет — Vector3<Real> diff0, diff1;
72 Цикл — for (i = 0; i < numTriangles0; ++i)
75   Записывает в i0 значение indices0[3 * i]
76   Записывает в i1 значение indices0[3 * i + 1]
77   Записывает в i2 значение indices0[3 * i + 2]
80   Записывает в separatingPlane значение Plane3<Real>({ points0[i0], points0[i1], points0[i2] })
84   Записывает в side1 значение OnSameSide(separatingPlane, numTriangles1, indices1, points1)
86   Если (side1)
89     Записывает в side0 значение WhichSide(separatingPlane, numTriangles0, indices0, points0)
91     Если (side0*side1 <= 0)
93       Возвращает true
99 Цикл — for (i = 0; i < numTriangles1; ++i)
102   Записывает в i0 значение indices1[3 * i]
103   Записывает в i1 значение indices1[3 * i + 1]
104   Записывает в i2 значение indices1[3 * i + 2]
107   Записывает в separatingPlane значение Plane3<Real>({ points1[i0], points1[i1], points1[i2] })
111   Записывает в side0 значение OnSameSide(separatingPlane, numTriangles0, indices0, points0)
112   Если (side0)
115     Записывает в side1 значение WhichSide(separatingPlane, numTriangles1, indices1, points1)
117     Если (side0*side1 <= 0)
119       Возвращает true
125 Объявляет — std::set<std::pair<int, int>> edgeSet0;
126 Цикл — for (i = 0; i < numTriangles0; ++i)
129   Записывает в i0 значение indices0[3 * i]
130   Записывает в i1 значение indices0[3 * i + 1]
131   Записывает в i2 значение indices0[3 * i + 2]
132   Вызывает edgeSet0.insert(std::make_pair(i0, i1))
133   Вызывает edgeSet0.insert(std::make_pair(i0, i2))
134   Вызывает edgeSet0.insert(std::make_pair(i1, i2))
138 Объявляет — std::set<std::pair<int, int>> edgeSet1;
139 Цикл — for (i = 0; i < numTriangles1; ++i)
142   Записывает в i0 значение indices1[3 * i]
143   Записывает в i1 значение indices1[3 * i + 1]
144   Записывает в i2 значение indices1[3 * i + 2]
145   Вызывает edgeSet1.insert(std::make_pair(i0, i1))
146   Вызывает edgeSet1.insert(std::make_pair(i0, i2))
147   Вызывает edgeSet1.insert(std::make_pair(i1, i2))
152 Перебор — for (auto const& e0 : edgeSet0)
155   Записывает в diff0 значение points0[e0.second] - points0[e0.first]
157   Перебор — for (auto const& e1 : edgeSet1)
159     Записывает в diff1 значение points1[e1.second] - points1[e1.first]
162     Записывает в separatingPlane.normal значение UnitCross(diff0, diff1)
163     Записывает в separatingPlane.constant значение Dot(separatingPlane.normal, points0[e0.first])
167     Записывает в side0 значение OnSameSide(separatingPlane, numTriangles0, indices0, points0)
169     Записывает в side1 значение OnSameSide(separatingPlane, numTriangles1, indices1, points1)
172     Если (side0*side1 < 0)
174       Возвращает true
179 Возвращает false
```

<a id="sym-645003"></a>

## gte::SeparatePoints3::OnSameSide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSeparatePoints3.h, строка 183 · function

```
int gte::SeparatePoints3::OnSameSide(Plane3<Real> const & plane,int numTriangles,int const * indices,Vector3<Real> const * points) const
```

AST · строки 183–213

```
187 Объявляет — int posSide = 0, negSide = 0;
189 Цикл — for (int t = 0; t < numTriangles; ++t)
191   Цикл — for (int i = 0; i < 3; ++i)
193     Объявляет — int v = indices[3 * t + i];
194     Объявляет — Real c0 = Dot(plane.normal, points[v]);
195     Если (c0 > plane.constant)
197       Операция — ++posSide
199     Иначе
199       Если (c0 < plane.constant)
201         Операция — ++negSide
204     Если (posSide && negSide)
207       Возвращает 0
212 Возвращает (posSide ? +1 : -1)
```

<a id="sym-645004"></a>

## gte::SeparatePoints3::WhichSide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSeparatePoints3.h, строка 216 · function

```
int gte::SeparatePoints3::WhichSide(Plane3<Real> const & plane,int numTriangles,int const * indices,Vector3<Real> const * points) const
```

AST · строки 216–241

```
220 Цикл — for (int t = 0; t < numTriangles; ++t)
222   Цикл — for (int i = 0; i < 3; ++i)
224     Объявляет — int v = indices[3 * t + i];
225     Объявляет — Real c0 = Dot(plane.normal, points[v]);
226     Если (c0 > plane.constant)
229       Возвращает +1
231     Если (c0 < plane.constant)
234       Возвращает -1
240 Возвращает 0
```

<a id="sym-645005"></a>

## gte::SinEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 29 · prototype

```
Real gte::SinEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645013)

Комментарий исходника

```
The input constraint is x in [-pi/2,pi/2].  For example,
float x; // in [-pi/2,pi/2]
float result = SinEstimate<float>::Degree<3>(x);
```

<a id="sym-645006"></a>

## gte::SinEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 37 · prototype

```
Real gte::SinEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645014)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used to
generate a value y in [-pi/2,pi/2] for which sin(y) = sin(x).
For example,
float x;  // x any real number
float result = SinEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-645007"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 43 · prototype

```
Real gte::SinEstimate::Evaluate(degree<3>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645015)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-645008"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 44 · prototype

```
Real gte::SinEstimate::Evaluate(degree<5>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645016)

<a id="sym-645009"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 45 · prototype

```
Real gte::SinEstimate::Evaluate(degree<7>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645017)

<a id="sym-645010"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 46 · prototype

```
Real gte::SinEstimate::Evaluate(degree<9>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645018)

<a id="sym-645011"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 47 · prototype

```
Real gte::SinEstimate::Evaluate(degree<11>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645019)

<a id="sym-645012"></a>

## gte::SinEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 50 · prototype

```
Real gte::SinEstimate::Reduce(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645020)

Комментарий исходника

```
Support for range reduction.
```

<a id="sym-645013"></a>

## gte::SinEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 56 · function

```
Real gte::SinEstimate::Degree(Real x)
```

AST · строки 56–59

```
58 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-645014"></a>

## gte::SinEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 63 · function

```
Real gte::SinEstimate::DegreeRR(Real x)
```

AST · строки 63–66

```
65 Возвращает Degree<D>(Reduce(x))
```

<a id="sym-645015"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 69 · function

```
Real gte::SinEstimate::Evaluate(degree<3>,Real x)
```

AST · строки 69–77

```
71 Объявляет — Real xsqr = x * x;
72 Объявляет — Real poly;
73 Записывает в poly значение (Real)GTE_C_SIN_DEG3_C1
74 Записывает в poly значение (Real)GTE_C_SIN_DEG3_C0 + poly * xsqr
75 Записывает в poly значение poly * x
76 Возвращает poly
```

<a id="sym-645016"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 80 · function

```
Real gte::SinEstimate::Evaluate(degree<5>,Real x)
```

AST · строки 80–89

```
82 Объявляет — Real xsqr = x * x;
83 Объявляет — Real poly;
84 Записывает в poly значение (Real)GTE_C_SIN_DEG5_C2
85 Записывает в poly значение (Real)GTE_C_SIN_DEG5_C1 + poly * xsqr
86 Записывает в poly значение (Real)GTE_C_SIN_DEG5_C0 + poly * xsqr
87 Записывает в poly значение poly * x
88 Возвращает poly
```

<a id="sym-645017"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 92 · function

```
Real gte::SinEstimate::Evaluate(degree<7>,Real x)
```

AST · строки 92–102

```
94 Объявляет — Real xsqr = x * x;
95 Объявляет — Real poly;
96 Записывает в poly значение (Real)GTE_C_SIN_DEG7_C3
97 Записывает в poly значение (Real)GTE_C_SIN_DEG7_C2 + poly * xsqr
98 Записывает в poly значение (Real)GTE_C_SIN_DEG7_C1 + poly * xsqr
99 Записывает в poly значение (Real)GTE_C_SIN_DEG7_C0 + poly * xsqr
100 Записывает в poly значение poly * x
101 Возвращает poly
```

<a id="sym-645018"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 105 · function

```
Real gte::SinEstimate::Evaluate(degree<9>,Real x)
```

AST · строки 105–116

```
107 Объявляет — Real xsqr = x * x;
108 Объявляет — Real poly;
109 Записывает в poly значение (Real)GTE_C_SIN_DEG9_C4
110 Записывает в poly значение (Real)GTE_C_SIN_DEG9_C3 + poly * xsqr
111 Записывает в poly значение (Real)GTE_C_SIN_DEG9_C2 + poly * xsqr
112 Записывает в poly значение (Real)GTE_C_SIN_DEG9_C1 + poly * xsqr
113 Записывает в poly значение (Real)GTE_C_SIN_DEG9_C0 + poly * xsqr
114 Записывает в poly значение poly * x
115 Возвращает poly
```

<a id="sym-645019"></a>

## gte::SinEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 119 · function

```
Real gte::SinEstimate::Evaluate(degree<11>,Real x)
```

AST · строки 119–131

```
121 Объявляет — Real xsqr = x * x;
122 Объявляет — Real poly;
123 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C5
124 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C4 + poly * xsqr
125 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C3 + poly * xsqr
126 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C2 + poly * xsqr
127 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C1 + poly * xsqr
128 Записывает в poly значение (Real)GTE_C_SIN_DEG11_C0 + poly * xsqr
129 Записывает в poly значение poly * x
130 Возвращает poly
```

<a id="sym-645020"></a>

## gte::SinEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSinEstimate.h, строка 134 · function

```
Real gte::SinEstimate::Reduce(Real x)
```

AST · строки 134–158

```
137 Объявляет — Real quotient = (Real)GTE_C_INV_TWO_PI * x;
138 Если (x >= (Real)0)
140   Записывает в quotient значение (Real)((int)(quotient + (Real)0.5))
142 Иначе
144   Записывает в quotient значение (Real)((int)(quotient - (Real)0.5))
146 Объявляет — Real y = x - (Real)GTE_C_TWO_PI * quotient;
149 Если (y > (Real)GTE_C_HALF_PI)
151   Записывает в y значение (Real)GTE_C_PI - y
153 Иначе
153   Если (y < (Real)-GTE_C_HALF_PI)
155     Записывает в y значение (Real)-GTE_C_PI - y
157 Возвращает y
```

<a id="sym-645021"></a>

## gte::SingularValueDecomposition::SingularValueDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 125 · prototype

```
gte::SingularValueDecomposition::SingularValueDecomposition(int numRows,int numCols,unsigned int maxIterations)
```

[Разбор связанной реализации](symbols-0646.md#sym-645037)

Комментарий исходника

```
The solver processes MxN symmetric matrices, where M >= N > 1
('numRows' is M and 'numCols' is N) and the matrix is stored in
row-major order.  The maximum number of iterations ('maxIterations')
must be specified for the reduction of a bidiagonal matrix to a
diagonal matrix.  The goal is to compute MxM orthogonal U, NxN
orthogonal V, and MxN matrix S for which U^T*A*V = S.  The only
nonzero entries of S are on the diagonal; the diagonal entries are
the singular values of the original matrix.
```

<a id="sym-645022"></a>

## gte::SingularValueDecomposition::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 134 · prototype

```
unsigned int gte::SingularValueDecomposition::Solve(Real const * input,int sortType)
```

[Разбор связанной реализации](symbols-0646.md#sym-645038)

Комментарий исходника

```
A copy of the MxN input is made internally.  The order of the singular
values is specified by sortType: -1 (decreasing), 0 (no sorting), or +1
(increasing).  When sorted, the columns of the orthogonal matrices
are ordered accordingly.  The return value is the number of iterations
consumed when convergence occurred, 0xFFFFFFFF when convergence did not
occur or 0 when N <= 1 or M < N was passed to the constructor.
```

<a id="sym-645023"></a>

## gte::SingularValueDecomposition::GetSingularValues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 138 · prototype

```
void gte::SingularValueDecomposition::GetSingularValues(Real * singularValues) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645039)

Комментарий исходника

```
Get the singular values of the matrix passed to Solve(...).  The input
'singularValues' must have N elements.
```

<a id="sym-645024"></a>

## gte::SingularValueDecomposition::GetU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 144 · prototype

```
void gte::SingularValueDecomposition::GetU(Real * uMatrix) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645040)

Комментарий исходника

```
Accumulate the Householder reflections, the Givens rotations, and the
diagonal fix-up matrix to compute the orthogonal matrices U and V for
which U^T*A*V = S.  The input uMatrix must be MxM and the input vMatrix
must be NxN, both stored in row-major order.
```

<a id="sym-645025"></a>

## gte::SingularValueDecomposition::GetV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 145 · prototype

```
void gte::SingularValueDecomposition::GetV(Real * vMatrix) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645041)

<a id="sym-645026"></a>

## gte::SingularValueDecomposition::GetUColumn

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 150 · prototype

```
void gte::SingularValueDecomposition::GetUColumn(int index,Real * uColumn) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645042)

Комментарий исходника

```
Compute a single column of U or V.  The reflections and rotations are
applied incrementally.  This is useful when you want only a small
number of the singular values or vectors.
```

<a id="sym-645027"></a>

## gte::SingularValueDecomposition::GetVColumn

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 151 · prototype

```
void gte::SingularValueDecomposition::GetVColumn(int index,Real * vColumn) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645043)

<a id="sym-645028"></a>

## gte::SingularValueDecomposition::GetSingularValue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 152 · prototype

```
Real gte::SingularValueDecomposition::GetSingularValue(int index) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645044)

<a id="sym-645029"></a>

## gte::SingularValueDecomposition::Bidiagonalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 163 · prototype

```
void gte::SingularValueDecomposition::Bidiagonalize()
```

[Разбор связанной реализации](symbols-0646.md#sym-645045)

Комментарий исходника

```
Bidiagonalize using Householder reflections.  On input, mMatrix is a
copy of the input matrix and has one extra row.  On output, the
diagonal and superdiagonal contain the bidiagonalized results.  The
lower-triangular portion stores the essential parts of the Householder
u vectors (the elements of u after the leading 1-valued component) and
the upper-triangular portion stores the essential parts of the
Householder v vectors.  To avoid recomputing 2/Dot(u,u) and 2/Dot(v,v),
these quantities are stored in mTwoInvUTU and mTwoInvVTV.
```

<a id="sym-645030"></a>

## gte::SingularValueDecomposition::GetSinCos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 166 · prototype

```
void gte::SingularValueDecomposition::GetSinCos(Real u,Real v,Real & cs,Real & sn)
```

[Разбор связанной реализации](symbols-0646.md#sym-645046)

Комментарий исходника

```
A helper for generating Givens rotation sine and cosine robustly.
```

<a id="sym-645031"></a>

## gte::SingularValueDecomposition::DiagonalEntriesNonzero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 172 · prototype

```
bool gte::SingularValueDecomposition::DiagonalEntriesNonzero(int imin,int imax,Real threshold)
```

[Разбор связанной реализации](symbols-0646.md#sym-645047)

Комментарий исходника

```
Test for (effectively) zero-valued diagonal entries (through all but
the last).  For each such entry, the B matrix decouples.  Perform
that decoupling.  If there are no zero-valued entries, then the
Golub-Kahan step must be performed.
```

<a id="sym-645032"></a>

## gte::SingularValueDecomposition::DoGolubKahanStep

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 176 · prototype

```
void gte::SingularValueDecomposition::DoGolubKahanStep(int imin,int imax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645048)

Комментарий исходника

```
This is Algorithm 8.3.1 in "Matrix Computations, 2nd edition" by
G. H. Golub and C. F. Van Loan.
```

<a id="sym-645033"></a>

## gte::SingularValueDecomposition::EnsureNonnegativeDiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 182 · prototype

```
void gte::SingularValueDecomposition::EnsureNonnegativeDiagonal()
```

[Разбор связанной реализации](symbols-0646.md#sym-645049)

Комментарий исходника

```
The diagonal entries are not guaranteed to be nonnegative during the
construction.  After convergence to a diagonal matrix S, test for
negative entries and build a diagonal matrix that reverses the sign
on the S-entry.
```

<a id="sym-645034"></a>

## gte::SingularValueDecomposition::ComputePermutation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 189 · prototype

```
void gte::SingularValueDecomposition::ComputePermutation(int sortType)
```

[Разбор связанной реализации](symbols-0646.md#sym-645050)

Комментарий исходника

```
Sort the singular values and compute the corresponding permutation of
the indices of the array storing the singular values.  The permutation
is used for reordering the singular values and the corresponding
columns of the orthogonal matrix in the calls to GetSingularValues(...)
and GetOrthogonalMatrices(...).
```

<a id="sym-645035"></a>

## gte::SingularValueDecomposition::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 221 · prototype

```
gte::SingularValueDecomposition::GivensRotation::GivensRotation()
```

[Разбор связанной реализации](symbols-0646.md#sym-645053)

<a id="sym-645036"></a>

## gte::SingularValueDecomposition::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 222 · prototype

```
gte::SingularValueDecomposition::GivensRotation::GivensRotation(int inIndex0,int inIndex1,Real inCs,Real inSn)
```

[Разбор связанной реализации](symbols-0646.md#sym-645054)

<a id="sym-645037"></a>

## gte::SingularValueDecomposition::SingularValueDecomposition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 250 · function

```
gte::SingularValueDecomposition::SingularValueDecomposition(int numRows,int numCols,unsigned int maxIterations)
```

AST · строки 250–276

```
252 Инициализирует — : mNumRows(0), mNumCols(0), mMaxIterations(0)
257 Если (numCols > 1 && numRows >= numCols && maxIterations > 0)
259   Записывает в mNumRows значение numRows
260   Записывает в mNumCols значение numCols
261   Записывает в mMaxIterations значение maxIterations
262   Вызывает mMatrix.resize(numRows * numCols)
263   Вызывает mDiagonal.resize(numCols)
264   Вызывает mSuperdiagonal.resize(numCols - 1)
265   Вызывает mRGivens.reserve(maxIterations*(numCols - 1))
266   Вызывает mLGivens.reserve(maxIterations*(numCols - 1))
267   Вызывает mFixupDiagonal.resize(numCols)
268   Вызывает mPermutation.resize(numCols)
269   Вызывает mVisited.resize(numCols)
270   Вызывает mTwoInvUTU.resize(numCols)
271   Вызывает mTwoInvVTV.resize(numCols - 2)
272   Вызывает mUVector.resize(numRows)
273   Вызывает mVVector.resize(numCols)
274   Вызывает mWVector.resize(numRows)
```

<a id="sym-645038"></a>

## gte::SingularValueDecomposition::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 279 · function

```
unsigned int gte::SingularValueDecomposition::Solve(Real const * input,int sortType)
```

AST · строки 279–377

```
282 Если (mNumRows > 0)
284   Объявляет — int numElements = mNumRows * mNumCols;
285   Вызывает std::copy(input, input + numElements, mMatrix.begin())
286   Вызывает Bidiagonalize()
297   Объявляет — Real maxAbsComp = std::abs(input[0]);
298   Цикл — for (int i = 1; i < numElements; ++i)
300     Объявляет — Real absComp = std::abs(input[i]);
301     Если (absComp > maxAbsComp)
303       Записывает в maxAbsComp значение absComp
307   Объявляет — Real norm = (Real)0;
308   Если (maxAbsComp > (Real)0)
310     Объявляет — Real invMaxAbsComp = ((Real)1) / maxAbsComp;
311     Цикл — for (int i = 0; i < numElements; ++i)
313       Объявляет — Real ratio = input[i] * invMaxAbsComp;
314       Обновляет norm операцией += с ratio * ratio
316     Записывает в norm значение maxAbsComp * std::sqrt(norm)
319   Объявляет — Real const multiplier = (Real)8;
320   Объявляет — Real const epsilon = std::numeric_limits<Real>::epsilon();
321   Объявляет — Real const threshold = multiplier * epsilon * norm;
323   Вызывает mRGivens.clear()
324   Вызывает mLGivens.clear()
325   Цикл — for (unsigned int j = 0; j < mMaxIterations; ++j)
327     Объявляет — int imin = -1, imax = -1;
328     Цикл — for (int i = mNumCols - 2; i >= 0; --i)
332       Объявляет — Real a00 = mDiagonal[i];
333       Объявляет — Real a01 = mSuperdiagonal[i];
334       Объявляет — Real a11 = mDiagonal[i + 1];
335       Объявляет — Real sum = std::abs(a00) + std::abs(a11);
336       Если (sum + std::abs(a01) != sum)
338         Если (imax == -1)
340           Записывает в imax значение i
342         Записывает в imin значение i
344       Иначе
348         Если (imin >= 0)
350           Выходит из ближайшего цикла или switch — break;
355     Если (imax == -1)
358       Вызывает EnsureNonnegativeDiagonal()
359       Вызывает ComputePermutation(sortType)
360       Возвращает j
365     Если (DiagonalEntriesNonzero(imin, imax, threshold))
368       Вызывает DoGolubKahanStep(imin, imax)
371   Возвращает 0xFFFFFFFF
373 Иначе
375   Возвращает 0
```

<a id="sym-645039"></a>

## gte::SingularValueDecomposition::GetSingularValues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 380 · function

```
void gte::SingularValueDecomposition::GetSingularValues(Real * singularValues) const
```

AST · строки 380–401

```
383 Если (singularValues && mNumCols > 0)
385   Если (mPermutation[0] >= 0)
388     Цикл — for (int i = 0; i < mNumCols; ++i)
390       Объявляет — int p = mPermutation[i];
391       Записывает в singularValues[i] значение mDiagonal[p]
394   Иначе
397     Объявляет — size_t numBytes = mNumCols*sizeof(Real);
398     Вызывает Memcpy(singularValues, &mDiagonal[0], numBytes)
```

<a id="sym-645040"></a>

## gte::SingularValueDecomposition::GetU

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 404 · function

```
void gte::SingularValueDecomposition::GetU(Real * uMatrix) const
```

AST · строки 404–502

```
406 Если (!uMatrix || mNumCols == 0)
409   Завершает вызов без значения
413 Вызывает std::fill(uMatrix, uMatrix + mNumRows*mNumRows, (Real)0)
414 Цикл — for (int d = 0; d < mNumRows; ++d)
416   Записывает в uMatrix[d + mNumRows*d] значение (Real)1
420 Объявляет — int r, c;
421 Цикл — for (int i0 = mNumCols - 1, i1 = i0 + 1; i0 >= 0; --i0, --i1)
424   Объявляет — Real twoinvudu = mTwoInvUTU[i0];
425   Объявляет — Real const* column = &mMatrix[i0];
426   Записывает в mUVector[i0] значение (Real)1
427   Цикл — for (r = i1; r < mNumRows; ++r)
429     Записывает в mUVector[r] значение column[mNumCols*r]
433   Записывает в mWVector[i0] значение twoinvudu
434   Цикл — for (r = i1; r < mNumRows; ++r)
436     Записывает в mWVector[r] значение (Real)0
437     Цикл — for (c = i1; c < mNumRows; ++c)
439       Обновляет mWVector[r] операцией += с mUVector[c] * uMatrix[r + mNumRows*c]
441     Обновляет mWVector[r] операцией *= с twoinvudu
445   Цикл — for (r = i0; r < mNumRows; ++r)
447     Цикл — for (c = i0; c < mNumRows; ++c)
449       Обновляет uMatrix[c + mNumRows*r] операцией -= с mUVector[r] * mWVector[c]
455 Перебор — for (auto const& givens : mLGivens)
457   Объявляет — int j0 = givens.index0;
458   Объявляет — int j1 = givens.index1;
459   Цикл — for (r = 0; r < mNumRows; ++r, j0 += mNumRows, j1 += mNumRows)
461     Объявляет — Real& q0 = uMatrix[j0];
462     Объявляет — Real& q1 = uMatrix[j1];
463     Объявляет — Real prd0 = givens.cs * q0 - givens.sn * q1;
464     Объявляет — Real prd1 = givens.sn * q0 + givens.cs * q1;
465     Записывает в q0 значение prd0
466     Записывает в q1 значение prd1
470 Если (mPermutation[0] >= 0)
473   Вызывает std::fill(mVisited.begin(), mVisited.end(), 0)
474   Цикл — for (c = 0; c < mNumCols; ++c)
476     Если (mVisited[c] == 0 && mPermutation[c] != c)
479       Объявляет — int start = c, current = c, next;
480       Цикл — for (r = 0; r < mNumRows; ++r)
482         Записывает в mWVector[r] значение uMatrix[c + mNumRows*r]
484       Цикл с условием — while ((next = mPermutation[current]) != start)
486         Записывает в mVisited[current] значение 1
487         Цикл — for (r = 0; r < mNumRows; ++r)
489           Записывает в uMatrix[current + mNumRows*r] значение uMatrix[next + mNumRows*r]
492         Записывает в current значение next
494       Записывает в mVisited[current] значение 1
495       Цикл — for (r = 0; r < mNumRows; ++r)
497         Записывает в uMatrix[current + mNumRows*r] значение mWVector[r]
```

<a id="sym-645041"></a>

## gte::SingularValueDecomposition::GetV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 505 · function

```
void gte::SingularValueDecomposition::GetV(Real * vMatrix) const
```

AST · строки 505–615

```
507 Если (!vMatrix || mNumCols == 0)
510   Завершает вызов без значения
514 Вызывает std::fill(vMatrix, vMatrix + mNumCols*mNumCols, (Real)0)
515 Цикл — for (int d = 0; d < mNumCols; ++d)
517   Записывает в vMatrix[d + mNumCols*d] значение (Real)1
521 Объявляет — int i0 = mNumCols - 3;
522 Объявляет — int i1 = i0 + 1;
523 Объявляет — int i2 = i0 + 2;
524 Объявляет — int r, c;
525 Цикл — for (/**/; i0 >= 0; --i0, --i1, --i2)
528   Объявляет — Real twoinvvdv = mTwoInvVTV[i0];
529   Объявляет — Real const* row = &mMatrix[mNumCols*i0];
530   Записывает в mVVector[i1] значение (Real)1
531   Цикл — for (r = i2; r < mNumCols; ++r)
533     Записывает в mVVector[r] значение row[r]
537   Записывает в mWVector[i1] значение twoinvvdv
538   Цикл — for (r = i2; r < mNumCols; ++r)
540     Записывает в mWVector[r] значение (Real)0
541     Цикл — for (c = i2; c < mNumCols; ++c)
543       Обновляет mWVector[r] операцией += с mVVector[c] * vMatrix[r + mNumCols*c]
545     Обновляет mWVector[r] операцией *= с twoinvvdv
549   Цикл — for (r = i1; r < mNumCols; ++r)
551     Цикл — for (c = i1; c < mNumCols; ++c)
553       Обновляет vMatrix[c + mNumCols*r] операцией -= с mVVector[r] * mWVector[c]
559 Перебор — for (auto const& givens : mRGivens)
561   Объявляет — int j0 = givens.index0;
562   Объявляет — int j1 = givens.index1;
563   Цикл — for (c = 0; c < mNumCols; ++c, j0 += mNumCols, j1 += mNumCols)
565     Объявляет — Real& q0 = vMatrix[j0];
566     Объявляет — Real& q1 = vMatrix[j1];
567     Объявляет — Real prd0 = givens.cs * q0 - givens.sn * q1;
568     Объявляет — Real prd1 = givens.sn * q0 + givens.cs * q1;
569     Записывает в q0 значение prd0
570     Записывает в q1 значение prd1
575 Цикл — for (r = 0; r < mNumCols; ++r)
577   Цикл — for (c = 0; c < mNumCols; ++c)
579     Обновляет vMatrix[c + mNumCols*r] операцией *= с mFixupDiagonal[c]
583 Если (mPermutation[0] >= 0)
586   Вызывает std::fill(mVisited.begin(), mVisited.end(), 0)
587   Цикл — for (c = 0; c < mNumCols; ++c)
589     Если (mVisited[c] == 0 && mPermutation[c] != c)
592       Объявляет — int start = c, current = c, next;
593       Цикл — for (r = 0; r < mNumCols; ++r)
595         Записывает в mWVector[r] значение vMatrix[c + mNumCols*r]
597       Цикл с условием — while ((next = mPermutation[current]) != start)
599         Записывает в mVisited[current] значение 1
600         Цикл — for (r = 0; r < mNumCols; ++r)
602           Записывает в vMatrix[current + mNumCols*r] значение vMatrix[next + mNumCols*r]
605         Записывает в current значение next
607       Записывает в mVisited[current] значение 1
608       Цикл — for (r = 0; r < mNumCols; ++r)
610         Записывает в vMatrix[current + mNumCols*r] значение mWVector[r]
```

<a id="sym-645042"></a>

## gte::SingularValueDecomposition::GetUColumn

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 618 · function

```
void gte::SingularValueDecomposition::GetUColumn(int index,Real * uColumn) const
```

AST · строки 618–687

```
621 Если (0 <= index && index < mNumRows)
624   Объявляет — Real* x = uColumn;
625   Объявляет — Real* y = &mWVector[0];
628   Вызывает memset(x, 0, mNumRows * sizeof(Real))
629   Если (index < mNumCols && mPermutation[0] >= 0)
632     Записывает в x[mPermutation[index]] значение (Real)1
634   Иначе
636     Записывает в x[index] значение (Real)1
640   Перебор — for (auto const& givens : gte::reverse(mLGivens))
642     Объявляет — Real& xr0 = x[givens.index0];
643     Объявляет — Real& xr1 = x[givens.index1];
644     Объявляет — Real tmp0 = givens.cs * xr0 + givens.sn * xr1;
645     Объявляет — Real tmp1 = -givens.sn * xr0 + givens.cs * xr1;
646     Записывает в xr0 значение tmp0
647     Записывает в xr1 значение tmp1
651   Цикл — for (int c = mNumCols - 1; c >= 0; --c)
654     Объявляет — int r;
655     Цикл — for (r = 0; r < c; ++r)
657       Записывает в y[r] значение x[r]
661     Объявляет — Real s = x[r];
662     Цикл — for (int j = r + 1; j < mNumRows; ++j)
664       Обновляет s операцией += с x[j] * mMatrix[c + mNumCols * j]
666     Обновляет s операцией *= с mTwoInvUTU[c]
669     Записывает в y[r] значение x[r] - s
672     Цикл — for (++r; r < mNumRows; ++r)
674       Записывает в y[r] значение x[r] - s * mMatrix[c + mNumCols * r]
677     Вызывает std::swap(x, y)
681   Если (x != uColumn)
683     Объявляет — size_t numBytes = mNumRows*sizeof(Real);
684     Вызывает Memcpy(uColumn, x, numBytes)
```

<a id="sym-645043"></a>

## gte::SingularValueDecomposition::GetVColumn

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 690 · function

```
void gte::SingularValueDecomposition::GetVColumn(int index,Real * vColumn) const
```

AST · строки 690–760

```
693 Если (0 <= index && index < mNumCols)
696   Объявляет — Real* x = vColumn;
697   Объявляет — Real* y = &mWVector[0];
700   Вызывает memset(x, 0, mNumCols * sizeof(Real))
701   Если (mPermutation[0] >= 0)
704     Объявляет — int p = mPermutation[index];
705     Записывает в x[p] значение mFixupDiagonal[p]
707   Иначе
709     Записывает в x[index] значение mFixupDiagonal[index]
713   Перебор — for (auto const& givens : gte::reverse(mRGivens))
715     Объявляет — Real& xr0 = x[givens.index0];
716     Объявляет — Real& xr1 = x[givens.index1];
717     Объявляет — Real tmp0 = givens.cs * xr0 + givens.sn * xr1;
718     Объявляет — Real tmp1 = -givens.sn * xr0 + givens.cs * xr1;
719     Записывает в xr0 значение tmp0
720     Записывает в xr1 значение tmp1
724   Цикл — for (int r = mNumCols - 3; r >= 0; --r)
727     Объявляет — int c;
728     Цикл — for (c = 0; c < r + 1; ++c)
730       Записывает в y[c] значение x[c]
734     Объявляет — Real s = x[c];
735     Цикл — for (int j = c + 1; j < mNumCols; ++j)
737       Обновляет s операцией += с x[j] * mMatrix[j + mNumCols * r]
739     Обновляет s операцией *= с mTwoInvVTV[r]
742     Записывает в y[c] значение x[c] - s
745     Цикл — for (++c; c < mNumCols; ++c)
747       Записывает в y[c] значение x[c] - s * mMatrix[c + mNumCols * r]
750     Вызывает std::swap(x, y)
754   Если (x != vColumn)
756     Объявляет — size_t numBytes = mNumCols*sizeof(Real);
757     Вызывает Memcpy(vColumn, x, numBytes)
```

<a id="sym-645044"></a>

## gte::SingularValueDecomposition::GetSingularValue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 763 · function

```
Real gte::SingularValueDecomposition::GetSingularValue(int index) const
```

AST · строки 763–782

```
765 Если (0 <= index && index < mNumCols)
767   Если (mPermutation[0] >= 0)
770     Возвращает mDiagonal[mPermutation[index]]
772   Иначе
775     Возвращает mDiagonal[index]
778 Иначе
780   Возвращает (Real)0
```

<a id="sym-645045"></a>

## gte::SingularValueDecomposition::Bidiagonalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 785 · function

```
void gte::SingularValueDecomposition::Bidiagonalize()
```

AST · строки 785–907

```
787 Объявляет — int r, c;
788 Цикл — for (int i = 0, ip1 = 1; i < mNumCols; ++i, ++ip1)
791   Объявляет — Real length = (Real)0;
792   Цикл — for (r = i; r < mNumRows; ++r)
794     Объявляет — Real ur = mMatrix[i + mNumCols*r];
795     Записывает в mUVector[r] значение ur
796     Обновляет length операцией += с ur * ur
798   Объявляет — Real udu = (Real)1;
799   Записывает в length значение std::sqrt(length)
800   Если (length >(Real)0)
802     Объявляет — Real& u1 = mUVector[i];
803     Объявляет — Real sgn = (u1 >= (Real)0 ? (Real)1 : (Real)-1);
804     Объявляет — Real invDenom = ((Real)1) / (u1 + sgn * length);
805     Записывает в u1 значение (Real)1
806     Цикл — for (r = ip1; r < mNumRows; ++r)
808       Объявляет — Real& ur = mUVector[r];
809       Обновляет ur операцией *= с invDenom
810       Обновляет udu операцией += с ur * ur
815   Объявляет — Real invudu = (Real)1 / udu;
816   Объявляет — Real twoinvudu = invudu * (Real)2;
817   Цикл — for (c = i; c < mNumCols; ++c)
819     Записывает в mWVector[c] значение (Real)0
820     Цикл — for (r = i; r < mNumRows; ++r)
822       Обновляет mWVector[c] операцией += с mMatrix[c + mNumCols*r] * mUVector[r]
824     Обновляет mWVector[c] операцией *= с twoinvudu
828   Цикл — for (r = i; r < mNumRows; ++r)
830     Цикл — for (c = i; c < mNumCols; ++c)
832       Обновляет mMatrix[c + mNumCols*r] операцией -= с mUVector[r] * mWVector[c]
836   Если (i < mNumCols - 2)
839     Записывает в length значение (Real)0
840     Цикл — for (c = ip1; c < mNumCols; ++c)
842       Объявляет — Real vc = mMatrix[c + mNumCols*i];
843       Записывает в mVVector[c] значение vc
844       Обновляет length операцией += с vc * vc
846     Объявляет — Real vdv = (Real)1;
847     Записывает в length значение std::sqrt(length)
848     Если (length >(Real)0)
850       Объявляет — Real& v1 = mVVector[ip1];
851       Объявляет — Real sgn = (v1 >= (Real)0 ? (Real)1 : (Real)-1);
852       Объявляет — Real invDenom = ((Real)1) / (v1 + sgn * length);
853       Записывает в v1 значение (Real)1
854       Цикл — for (c = ip1 + 1; c < mNumCols; ++c)
856         Объявляет — Real& vc = mVVector[c];
857         Обновляет vc операцией *= с invDenom
858         Обновляет vdv операцией += с vc * vc
863     Объявляет — Real invvdv = (Real)1 / vdv;
864     Объявляет — Real twoinvvdv = invvdv * (Real)2;
865     Цикл — for (r = i; r < mNumRows; ++r)
867       Записывает в mWVector[r] значение (Real)0
868       Цикл — for (c = ip1; c < mNumCols; ++c)
870         Обновляет mWVector[r] операцией += с mMatrix[c + mNumCols*r] * mVVector[c]
872       Обновляет mWVector[r] операцией *= с twoinvvdv
876     Цикл — for (r = i; r < mNumRows; ++r)
878       Цикл — for (c = ip1; c < mNumCols; ++c)
880         Обновляет mMatrix[c + mNumCols*r] операцией -= с mWVector[r] * mVVector[c]
884     Записывает в mTwoInvVTV[i] значение twoinvvdv
885     Цикл — for (c = i + 2; c < mNumCols; ++c)
887       Записывает в mMatrix[c + mNumCols*i] значение mVVector[c]
891   Записывает в mTwoInvUTU[i] значение twoinvudu
892   Цикл — for (r = ip1; r < mNumRows; ++r)
894     Записывает в mMatrix[i + mNumCols*r] значение mUVector[r]
900 Объявляет — int k, ksup = mNumCols - 1, index = 0, delta = mNumCols + 1;
901 Цикл — for (k = 0; k < ksup; ++k, index += delta)
903   Записывает в mDiagonal[k] значение mMatrix[index]
904   Записывает в mSuperdiagonal[k] значение mMatrix[index + 1]
906 Записывает в mDiagonal[k] значение mMatrix[index]
```

<a id="sym-645046"></a>

## gte::SingularValueDecomposition::GetSinCos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 910 · function

```
void gte::SingularValueDecomposition::GetSinCos(Real x,Real y,Real & cs,Real & sn)
```

AST · строки 910–935

```
914 Объявляет — Real tau;
915 Если (y != (Real)0)
917   Если (std::abs(y) > std::abs(x))
919     Записывает в tau значение -x / y
920     Записывает в sn значение ((Real)1) / std::sqrt(((Real)1) + tau*tau)
921     Записывает в cs значение sn * tau
923   Иначе
925     Записывает в tau значение -y / x
926     Записывает в cs значение ((Real)1) / std::sqrt(((Real)1) + tau*tau)
927     Записывает в sn значение cs * tau
930 Иначе
932   Записывает в cs значение (Real)1
933   Записывает в sn значение (Real)0
```

<a id="sym-645047"></a>

## gte::SingularValueDecomposition::DiagonalEntriesNonzero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 938 · function

```
bool gte::SingularValueDecomposition::DiagonalEntriesNonzero(int imin,int imax,Real threshold)
```

AST · строки 938–967

```
941 Цикл — for (int i = imin; i <= imax; ++i)
943   Если (std::abs(mDiagonal[i]) <= threshold)
947     Объявляет — Real x, z, cs, sn;
948     Объявляет — Real y = mSuperdiagonal[i];
949     Записывает в mSuperdiagonal[i] значение (Real)0
950     Цикл — for (int j = i + 1; j <= imax + 1; ++j)
952       Записывает в x значение mDiagonal[j]
953       Вызывает GetSinCos(x, y, cs, sn)
954       Вызывает mLGivens.push_back(GivensRotation(i, j, cs, sn))
955       Записывает в mDiagonal[j] значение cs*x - sn*y
956       Если (j <= imax)
958         Записывает в z значение mSuperdiagonal[j]
959         Записывает в mSuperdiagonal[j] значение cs*z
960         Записывает в y значение sn*z
963     Возвращает false
966 Возвращает true
```

<a id="sym-645048"></a>

## gte::SingularValueDecomposition::DoGolubKahanStep

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 970 · function

```
void gte::SingularValueDecomposition::DoGolubKahanStep(int imin,int imax)
```

AST · строки 970–1040

```
974 Объявляет — Real f0 = (imax >= (Real)1 ? mSuperdiagonal[imax - 1] : (Real)0);
975 Объявляет — Real d1 = mDiagonal[imax];
976 Объявляет — Real f1 = mSuperdiagonal[imax];
977 Объявляет — Real d2 = mDiagonal[imax + 1];
978 Объявляет — Real a00 = d1*d1 + f0*f0;
979 Объявляет — Real a01 = d1*f1;
980 Объявляет — Real a11 = d2*d2 + f1*f1;
981 Объявляет — Real dif = (a00 - a11) * (Real)0.5;
982 Объявляет — Real sgn = (dif >= (Real)0 ? (Real)1 : (Real)-1);
983 Объявляет — Real a01sqr = a01 * a01;
984 Объявляет — Real u = a11 - a01sqr / (dif + sgn * std::sqrt(dif*dif + a01sqr));
985 Объявляет — Real x = mDiagonal[imin] * mDiagonal[imin] - u;
986 Объявляет — Real y = mDiagonal[imin] * mSuperdiagonal[imin];
988 Объявляет — Real a12, a21, a22, a23, cs, sn;
989 Объявляет — Real a02 = (Real)0;
990 Объявляет — int i0 = imin - 1, i1 = imin, i2 = imin + 1;
991 Цикл — for (/**/; i1 <= imax; ++i0, ++i1, ++i2)
995   Вызывает GetSinCos(x, y, cs, sn)
996   Вызывает mRGivens.push_back(GivensRotation(i1, i2, cs, sn))
999   Если (i1 > imin)
1001     Записывает в mSuperdiagonal[i0] значение cs*mSuperdiagonal[i0] - sn*a02
1004   Записывает в a11 значение mDiagonal[i1]
1005   Записывает в a12 значение mSuperdiagonal[i1]
1006   Записывает в a22 значение mDiagonal[i2]
1007   Записывает в mDiagonal[i1] значение cs*a11 - sn*a12
1008   Записывает в mSuperdiagonal[i1] значение sn*a11 + cs*a12
1009   Записывает в mDiagonal[i2] значение cs*a22
1010   Записывает в a21 значение -sn*a22
1013   Записывает в x значение mDiagonal[i1]
1014   Записывает в y значение a21
1018   Вызывает GetSinCos(x, y, cs, sn)
1019   Вызывает mLGivens.push_back(GivensRotation(i1, i2, cs, sn))
1022   Записывает в a11 значение mDiagonal[i1]
1023   Записывает в a12 значение mSuperdiagonal[i1]
1024   Записывает в a22 значение mDiagonal[i2]
1025   Записывает в mDiagonal[i1] значение cs*a11 - sn*a21
1026   Записывает в mSuperdiagonal[i1] значение cs*a12 - sn*a22
1027   Записывает в mDiagonal[i2] значение sn*a12 + cs*a22
1029   Если (i1 < imax)
1031     Записывает в a23 значение mSuperdiagonal[i2]
1032     Записывает в a02 значение -sn*a23
1033     Записывает в mSuperdiagonal[i2] значение cs*a23
1036     Записывает в x значение mSuperdiagonal[i1]
1037     Записывает в y значение a02
```

<a id="sym-645049"></a>

## gte::SingularValueDecomposition::EnsureNonnegativeDiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1043 · function

```
void gte::SingularValueDecomposition::EnsureNonnegativeDiagonal()
```

AST · строки 1043–1057

```
1045 Цикл — for (int i = 0; i < mNumCols; ++i)
1047   Если (mDiagonal[i] >= (Real)0)
1049     Записывает в mFixupDiagonal[i] значение (Real)1
1051   Иначе
1053     Записывает в mDiagonal[i] значение -mDiagonal[i]
1054     Записывает в mFixupDiagonal[i] значение (Real)-1
```

<a id="sym-645050"></a>

## gte::SingularValueDecomposition::ComputePermutation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1060 · function

```
void gte::SingularValueDecomposition::ComputePermutation(int sortType)
```

AST · строки 1060–1126

```
1062 Если (sortType == 0)
1066   Записывает в mPermutation[0] значение -1
1067   Завершает вызов без значения
1072 Операция — struct SortItem { Real singularValue; int index; }
1078 Объявляет — std::vector<SortItem> items(mNumCols);
1079 Объявляет — int i;
1080 Цикл — for (i = 0; i < mNumCols; ++i)
1082   Записывает в items[i].singularValue значение mDiagonal[i]
1083   Записывает в items[i].index значение i
1086 Если (sortType > 0)
1088   Вызывает std::sort(items.begin(), items.end(), [](SortItem const& item0, SortItem const& item1) { return item0.singularValue < item1.singularValue; } )
1095 Иначе
1097   Вызывает std::sort(items.begin(), items.end(), [](SortItem const& item0, SortItem const& item1) { return item0.singularValue > item1.singularValue; } )
1105 Записывает в i значение 0
1106 Перебор — for (auto const& item : items)
1108   Записывает в mPermutation[i++] значение item.index
```

<a id="sym-645051"></a>

## gte::SingularValueDecomposition::ComputePermutation::__anon6167ff6e0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1090 · function

```
gte::SingularValueDecomposition::ComputePermutation::__anon6167ff6e0102(SortItem const& item0, SortItem const& item1)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — []
1091 Возвращает item0.singularValue < item1.singularValue
```

<a id="sym-645052"></a>

## gte::SingularValueDecomposition::ComputePermutation::__anon6167ff6e0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1099 · function

```
gte::SingularValueDecomposition::ComputePermutation::__anon6167ff6e0202(SortItem const& item0, SortItem const& item1)
```

Лямбда AST · строки 1099–1101

```
1098 Захват лямбды — []
1100 Возвращает item0.singularValue > item1.singularValue
```

<a id="sym-645053"></a>

## gte::SingularValueDecomposition::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1129 · function

```
gte::SingularValueDecomposition::GivensRotation::GivensRotation()
```

Границы Ctags · строки 1129–1133

```
1130 Пустое тело функции.
```

<a id="sym-645054"></a>

## gte::SingularValueDecomposition::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSingularValueDecomposition.h, строка 1136 · function

```
gte::SingularValueDecomposition::GivensRotation::GivensRotation(int inIndex0,int inIndex1,Real inCs,Real inSn)
```

Границы Ctags · строки 1136–1144

```
1143 Пустое тело функции.
```

<a id="sym-645055"></a>

## gte::SLERP::Estimate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSlerpEstimate.h, строка 38 · function

```
Quaternion<Real> gte::SLERP::Estimate(Real t,Quaternion<Real> const & q0,Quaternion<Real> const & q1)
```

AST · строки 38–58

```
40 Операция — static_assert(1 <= N && N <= 16, "Invalid degree.");
42 Объявляет — Real cs = Dot(q0, q1);
43 Объявляет — Real sign;
44 Если (cs >= (Real)0)
46   Записывает в sign значение (Real)1
48 Иначе
50   Записывает в cs значение -cs
51   Записывает в sign значение (Real)-1
54 Объявляет — Real f0, f1;
55 Вызывает ChebyshevRatio<Real>::template GetEstimate<N>(t, (Real)1 - cs, f0, f1)
57 Возвращает q0 * f0 + q1 * (sign * f1)
```

<a id="sym-645056"></a>

## gte::SLERP::EstimateR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSlerpEstimate.h, строка 73 · function

```
Quaternion<Real> gte::SLERP::EstimateR(Real t,Quaternion<Real> const & q0,Quaternion<Real> const & q1)
```

AST · строки 73–81

```
75 Операция — static_assert(1 <= N && N <= 16, "Invalid degree.");
77 Объявляет — Real f0, f1;
78 Вызывает ChebyshevRatio<Real>::template GetEstimate<N>(t, (Real)1 - Dot(q0, q1), f0, f1)
80 Возвращает q0 * f0 + q1 * f1
```

<a id="sym-645057"></a>

## gte::SLERP::EstimateRP

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSlerpEstimate.h, строка 104 · function

```
Quaternion<Real> gte::SLERP::EstimateRP(Real t,Quaternion<Real> const & q0,Quaternion<Real> const & q1,Real omcosA)
```

AST · строки 104–113

```
107 Операция — static_assert(1 <= N && N <= 16, "Invalid degree.");
109 Объявляет — Real f0, f1;
110 Вызывает ChebyshevRatio<Real>::template GetEstimate<N>(t, omcosA, f0, f1)
112 Возвращает q0 * f0 + q1 * f1
```

<a id="sym-645058"></a>

## gte::SLERP::EstimateRPH

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSlerpEstimate.h, строка 135 · function

```
Quaternion<Real> gte::SLERP::EstimateRPH(Real t,Quaternion<Real> const & q0,Quaternion<Real> const & q1,Quaternion<Real> const & qh,Real omcosAH)
```

AST · строки 135–154

```
138 Операция — static_assert(1 <= N && N <= 16, "Invalid degree.");
140 Объявляет — Real f0, f1;
141 Объявляет — Real twoT = t * (Real)2;
142 Если (twoT <= (Real)1)
144   Вызывает ChebyshevRatio<Real>::template GetEstimate<N>(twoT, omcosAH, f0, f1)
146   Возвращает q0 * f0 + qh * f1
148 Иначе
150   Вызывает ChebyshevRatio<Real>::template GetEstimate<N>(twoT - (Real)1, omcosAH, f0, f1)
152   Возвращает qh * f0 + q1 * f1
```

<a id="sym-645059"></a>

## gte::SqrtEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 27 · prototype

```
Real gte::SqrtEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645071)

Комментарий исходника

```
The input constraint is x in [1,2].  For example,
float x; // in [1,2]
float result = SqrtEstimate<float>::Degree<3>(x);
```

<a id="sym-645060"></a>

## gte::SqrtEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 35 · prototype

```
Real gte::SqrtEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645072)

Комментарий исходника

```
The input constraint is x >= 0.  Range reduction is used to generate a
value y in [0,1], call Degree(y), and combine the output with the
proper exponent to obtain the approximation.  For example,
float x;  // x >= 0
float result = SqrtEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-645061"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 41 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<1>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645073)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-645062"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 42 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<2>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645074)

<a id="sym-645063"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 43 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<3>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645075)

<a id="sym-645064"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 44 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<4>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645076)

<a id="sym-645065"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 45 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<5>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645077)

<a id="sym-645066"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 46 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<6>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645078)

<a id="sym-645067"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 47 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<7>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645079)

<a id="sym-645068"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 48 · prototype

```
Real gte::SqrtEstimate::Evaluate(degree<8>,Real t)
```

[Разбор связанной реализации](symbols-0646.md#sym-645080)

<a id="sym-645069"></a>

## gte::SqrtEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 51 · prototype

```
void gte::SqrtEstimate::Reduce(Real x,Real & adj,Real & y,int & p)
```

[Разбор связанной реализации](symbols-0646.md#sym-645081)

Комментарий исходника

```
Support for range reduction.
```

<a id="sym-645070"></a>

## gte::SqrtEstimate::Combine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 52 · prototype

```
Real gte::SqrtEstimate::Combine(Real adj,Real y,int p)
```

[Разбор связанной реализации](symbols-0646.md#sym-645082)

<a id="sym-645071"></a>

## gte::SqrtEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 58 · function

```
Real gte::SqrtEstimate::Degree(Real x)
```

AST · строки 58–62

```
60 Объявляет — Real t = x - (Real)1;
61 Возвращает Evaluate(degree<D>(), t)
```

<a id="sym-645072"></a>

## gte::SqrtEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 66 · function

```
Real gte::SqrtEstimate::DegreeRR(Real x)
```

AST · строки 66–74

```
68 Объявляет — Real adj, y;
69 Объявляет — int p;
70 Вызывает Reduce(x, adj, y, p)
71 Объявляет — Real poly = Degree<D>(y);
72 Объявляет — Real result = Combine(adj, poly, p);
73 Возвращает result
```

<a id="sym-645073"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 77 · function

```
Real gte::SqrtEstimate::Evaluate(degree<1>,Real t)
```

AST · строки 77–83

```
79 Объявляет — Real poly;
80 Записывает в poly значение (Real)GTE_C_SQRT_DEG1_C1
81 Записывает в poly значение (Real)GTE_C_SQRT_DEG1_C0 + poly * t
82 Возвращает poly
```

<a id="sym-645074"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 86 · function

```
Real gte::SqrtEstimate::Evaluate(degree<2>,Real t)
```

AST · строки 86–93

```
88 Объявляет — Real poly;
89 Записывает в poly значение (Real)GTE_C_SQRT_DEG2_C2
90 Записывает в poly значение (Real)GTE_C_SQRT_DEG2_C1 + poly * t
91 Записывает в poly значение (Real)GTE_C_SQRT_DEG2_C0 + poly * t
92 Возвращает poly
```

<a id="sym-645075"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 96 · function

```
Real gte::SqrtEstimate::Evaluate(degree<3>,Real t)
```

AST · строки 96–104

```
98 Объявляет — Real poly;
99 Записывает в poly значение (Real)GTE_C_SQRT_DEG3_C3
100 Записывает в poly значение (Real)GTE_C_SQRT_DEG3_C2 + poly * t
101 Записывает в poly значение (Real)GTE_C_SQRT_DEG3_C1 + poly * t
102 Записывает в poly значение (Real)GTE_C_SQRT_DEG3_C0 + poly * t
103 Возвращает poly
```

<a id="sym-645076"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 107 · function

```
Real gte::SqrtEstimate::Evaluate(degree<4>,Real t)
```

AST · строки 107–116

```
109 Объявляет — Real poly;
110 Записывает в poly значение (Real)GTE_C_SQRT_DEG4_C4
111 Записывает в poly значение (Real)GTE_C_SQRT_DEG4_C3 + poly * t
112 Записывает в poly значение (Real)GTE_C_SQRT_DEG4_C2 + poly * t
113 Записывает в poly значение (Real)GTE_C_SQRT_DEG4_C1 + poly * t
114 Записывает в poly значение (Real)GTE_C_SQRT_DEG4_C0 + poly * t
115 Возвращает poly
```

<a id="sym-645077"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 119 · function

```
Real gte::SqrtEstimate::Evaluate(degree<5>,Real t)
```

AST · строки 119–129

```
121 Объявляет — Real poly;
122 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C5
123 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C4 + poly * t
124 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C3 + poly * t
125 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C2 + poly * t
126 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C1 + poly * t
127 Записывает в poly значение (Real)GTE_C_SQRT_DEG5_C0 + poly * t
128 Возвращает poly
```

<a id="sym-645078"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 132 · function

```
Real gte::SqrtEstimate::Evaluate(degree<6>,Real t)
```

AST · строки 132–143

```
134 Объявляет — Real poly;
135 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C6
136 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C5 + poly * t
137 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C4 + poly * t
138 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C3 + poly * t
139 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C2 + poly * t
140 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C1 + poly * t
141 Записывает в poly значение (Real)GTE_C_SQRT_DEG6_C0 + poly * t
142 Возвращает poly
```

<a id="sym-645079"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 146 · function

```
Real gte::SqrtEstimate::Evaluate(degree<7>,Real t)
```

AST · строки 146–158

```
148 Объявляет — Real poly;
149 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C7
150 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C6 + poly * t
151 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C5 + poly * t
152 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C4 + poly * t
153 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C3 + poly * t
154 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C2 + poly * t
155 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C1 + poly * t
156 Записывает в poly значение (Real)GTE_C_SQRT_DEG7_C0 + poly * t
157 Возвращает poly
```

<a id="sym-645080"></a>

## gte::SqrtEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 161 · function

```
Real gte::SqrtEstimate::Evaluate(degree<8>,Real t)
```

AST · строки 161–174

```
163 Объявляет — Real poly;
164 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C8
165 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C7 + poly * t
166 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C6 + poly * t
167 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C5 + poly * t
168 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C4 + poly * t
169 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C3 + poly * t
170 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C2 + poly * t
171 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C1 + poly * t
172 Записывает в poly значение (Real)GTE_C_SQRT_DEG8_C0 + poly * t
173 Возвращает poly
```

<a id="sym-645081"></a>

## gte::SqrtEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 177 · function

```
void gte::SqrtEstimate::Reduce(Real x,Real & adj,Real & y,int & p)
```

AST · строки 177–184

```
179 Записывает в y значение std::frexp(x, &p)
180 Записывает в y значение ((Real)2)*y
181 Операция — --p
182 Записывает в adj значение (1 & p)*(Real)GTE_C_SQRT_2 + (1 & ~p)*(Real)1
183 Обновляет p операцией >>= с 1
```

<a id="sym-645082"></a>

## gte::SqrtEstimate::Combine

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSqrtEstimate.h, строка 187 · function

```
Real gte::SqrtEstimate::Combine(Real adj,Real y,int p)
```

AST · строки 187–190

```
189 Возвращает adj * std::ldexp(y, p)
```

<a id="sym-645083"></a>

## gte::SymmetricEigensolver::SymmetricEigensolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 116 · prototype

```
gte::SymmetricEigensolver::SymmetricEigensolver(int size,unsigned int maxIterations)
```

[Разбор связанной реализации](symbols-0646.md#sym-645096)

Комментарий исходника

```
The solver processes NxN symmetric matrices, where N > 1 ('size' is N)
and the matrix is stored in row-major order.  The maximum number of
iterations ('maxIterations') must be specified for the reduction of a
tridiagonal matrix to a diagonal matrix.  The goal is to compute
NxN orthogonal Q and NxN diagonal D for which Q^T*A*Q = D.
```

<a id="sym-645084"></a>

## gte::SymmetricEigensolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 124 · prototype

```
unsigned int gte::SymmetricEigensolver::Solve(Real const * input,int sortType)
```

[Разбор связанной реализации](symbols-0646.md#sym-645097)

Комментарий исходника

```
A copy of the NxN symmetric input is made internally.  The order of
the eigenvalues is specified by sortType: -1 (decreasing), 0 (no
sorting), or +1 (increasing).  When sorted, the eigenvectors are
ordered accordingly.  The return value is the number of iterations
consumed when convergence occurred, 0xFFFFFFFF when convergence did
not occur, or 0 when N <= 1 was passed to the constructor.
```

<a id="sym-645085"></a>

## gte::SymmetricEigensolver::GetEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 128 · prototype

```
void gte::SymmetricEigensolver::GetEigenvalues(Real * eigenvalues) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645098)

Комментарий исходника

```
Get the eigenvalues of the matrix passed to Solve(...).  The input
'eigenvalues' must have N elements.
```

<a id="sym-645086"></a>

## gte::SymmetricEigensolver::GetEigenvectors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 138 · prototype

```
void gte::SymmetricEigensolver::GetEigenvectors(Real * eigenvectors) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645099)

Комментарий исходника

```
Accumulate the Householder reflections and Givens rotations to produce
the orthogonal matrix Q for which Q^T*A*Q = D.  The input
'eigenvectors' must have N*N elements.  The array is filled in as
if the eigenvector matrix is stored in row-major order.  The i-th
eigenvector is
(eigenvectors[i+size*0], ... eigenvectors[i+size*(size - 1)])
which is the i-th column of 'eigenvectors' as an NxN matrix stored
in row-major order.
```

<a id="sym-645087"></a>

## gte::SymmetricEigensolver::GetEigenvectorMatrixType

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 144 · prototype

```
int gte::SymmetricEigensolver::GetEigenvectorMatrixType() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645100)

Комментарий исходника

```
The eigenvector matrix is a rotation (return +1) or a reflection
(return 0).  If the input 'size' to the constructor is 0 or the
input 'eigenvectors' to GetEigenvectors is null, the returned value
is -1.
```

<a id="sym-645088"></a>

## gte::SymmetricEigensolver::GetEigenvector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 149 · prototype

```
void gte::SymmetricEigensolver::GetEigenvector(int c,Real * eigenvector) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645101)

Комментарий исходника

```
Compute a single eigenvector, which amounts to computing column c
of matrix Q.  The reflections and rotations are applied incrementally.
This is useful when you want only a small number of the eigenvectors.
```

<a id="sym-645089"></a>

## gte::SymmetricEigensolver::GetEigenvalue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 150 · prototype

```
Real gte::SymmetricEigensolver::GetEigenvalue(int c) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645102)

<a id="sym-645090"></a>

## gte::SymmetricEigensolver::Tridiagonalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 160 · prototype

```
void gte::SymmetricEigensolver::Tridiagonalize()
```

[Разбор связанной реализации](symbols-0646.md#sym-645103)

Комментарий исходника

```
Tridiagonalize using Householder reflections.  On input, mMatrix is a
copy of the input matrix.  On output, the upper-triangular part of
mMatrix including the diagonal stores the tridiagonalization.  The
lower-triangular part contains 2/Dot(v,v) that are used in computing
eigenvectors and the part below the subdiagonal stores the essential
parts of the Householder vectors v (the elements of v after the
leading 1-valued component).
```

<a id="sym-645091"></a>

## gte::SymmetricEigensolver::GetSinCos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 163 · prototype

```
void gte::SymmetricEigensolver::GetSinCos(Real u,Real v,Real & cs,Real & sn)
```

[Разбор связанной реализации](symbols-0646.md#sym-645104)

Комментарий исходника

```
A helper for generating Givens rotation sine and cosine robustly.
```

<a id="sym-645092"></a>

## gte::SymmetricEigensolver::DoQRImplicitShift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 173 · prototype

```
void gte::SymmetricEigensolver::DoQRImplicitShift(int imin,int imax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645105)

Комментарий исходника

```
The QR step with implicit shift.  Generally, the initial T is unreduced
tridiagonal (all subdiagonal entries are nonzero).  If a QR step causes
a superdiagonal entry to become zero, the matrix decouples into a block
diagonal matrix with two tridiagonal blocks.  These blocks can be
reduced independently of each other, which allows for parallelization
of the algorithm.  The inputs imin and imax identify the subblock of T
to be processed.   That block has upper-left element T(imin,imin) and
lower-right element T(imax,imax).
```

<a id="sym-645093"></a>

## gte::SymmetricEigensolver::ComputePermutation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 179 · prototype

```
void gte::SymmetricEigensolver::ComputePermutation(int sortType)
```

[Разбор связанной реализации](symbols-0646.md#sym-645106)

Комментарий исходника

```
Sort the eigenvalues and compute the corresponding permutation of the
indices of the array storing the eigenvalues.  The permutation is used
for reordering the eigenvalues and eigenvectors in the calls to
GetEigenvalues(...) and GetEigenvectors(...).
```

<a id="sym-645094"></a>

## gte::SymmetricEigensolver::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 207 · prototype

```
gte::SymmetricEigensolver::GivensRotation::GivensRotation()
```

[Разбор связанной реализации](symbols-0646.md#sym-645109)

<a id="sym-645095"></a>

## gte::SymmetricEigensolver::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 208 · prototype

```
gte::SymmetricEigensolver::GivensRotation::GivensRotation(int inIndex,Real inCs,Real inSn)
```

[Разбор связанной реализации](symbols-0646.md#sym-645110)

<a id="sym-645096"></a>

## gte::SymmetricEigensolver::SymmetricEigensolver

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 234 · function

```
gte::SymmetricEigensolver::SymmetricEigensolver(int size,unsigned int maxIterations)
```

AST · строки 234–255

```
236 Инициализирует — : mSize(0), mMaxIterations(0), mEigenvectorMatrixType(-1)
241 Если (size > 1 && maxIterations > 0)
243   Записывает в mSize значение size
244   Записывает в mMaxIterations значение maxIterations
245   Вызывает mMatrix.resize(size*size)
246   Вызывает mDiagonal.resize(size)
247   Вызывает mSuperdiagonal.resize(size - 1)
248   Вызывает mGivens.reserve(maxIterations * (size - 1))
249   Вызывает mPermutation.resize(size)
250   Вызывает mVisited.resize(size)
251   Вызывает mPVector.resize(size)
252   Вызывает mVVector.resize(size)
253   Вызывает mWVector.resize(size)
```

<a id="sym-645097"></a>

## gte::SymmetricEigensolver::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 258 · function

```
unsigned int gte::SymmetricEigensolver::Solve(Real const * input,int sortType)
```

AST · строки 258–315

```
261 Записывает в mEigenvectorMatrixType значение -1
263 Если (mSize > 0)
265   Вызывает std::copy(input, input + mSize*mSize, mMatrix.begin())
266   Вызывает Tridiagonalize()
268   Вызывает mGivens.clear()
269   Цикл — for (unsigned int j = 0; j < mMaxIterations; ++j)
271     Объявляет — int imin = -1, imax = -1;
272     Цикл — for (int i = mSize - 2; i >= 0; --i)
276       Объявляет — Real a00 = mDiagonal[i];
277       Объявляет — Real a01 = mSuperdiagonal[i];
278       Объявляет — Real a11 = mDiagonal[i + 1];
279       Объявляет — Real sum = std::abs(a00) + std::abs(a11);
280       Если (sum + std::abs(a01) != sum)
282         Если (imax == -1)
284           Записывает в imax значение i
286         Записывает в imin значение i
288       Иначе
292         Если (imin >= 0)
294           Выходит из ближайшего цикла или switch — break;
299     Если (imax == -1)
302       Вызывает ComputePermutation(sortType)
303       Возвращает j
307     Вызывает DoQRImplicitShift(imin, imax)
309   Возвращает 0xFFFFFFFF
311 Иначе
313   Возвращает 0
```

<a id="sym-645098"></a>

## gte::SymmetricEigensolver::GetEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 318 · function

```
void gte::SymmetricEigensolver::GetEigenvalues(Real * eigenvalues) const
```

AST · строки 318–338

```
320 Если (eigenvalues && mSize > 0)
322   Если (mPermutation[0] >= 0)
325     Цикл — for (int i = 0; i < mSize; ++i)
327       Объявляет — int p = mPermutation[i];
328       Записывает в eigenvalues[i] значение mDiagonal[p]
331   Иначе
334     Объявляет — size_t numBytes = mSize*sizeof(Real);
335     Вызывает Memcpy(eigenvalues, &mDiagonal[0], numBytes)
```

<a id="sym-645099"></a>

## gte::SymmetricEigensolver::GetEigenvectors

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 341 · function

```
void gte::SymmetricEigensolver::GetEigenvectors(Real * eigenvectors) const
```

AST · строки 341–448

```
343 Записывает в mEigenvectorMatrixType значение -1
345 Если (eigenvectors && mSize > 0)
348   Вызывает std::fill(eigenvectors, eigenvectors + mSize*mSize, (Real)0)
349   Цикл — for (int d = 0; d < mSize; ++d)
351     Записывает в eigenvectors[d + mSize*d] значение (Real)1
355   Объявляет — int r, c;
356   Цикл — for (int i = mSize - 3, rmin = i + 1; i >= 0; --i, --rmin)
359     Объявляет — Real const* column = &mMatrix[i];
360     Объявляет — Real twoinvvdv = column[mSize*(i + 1)];
361     Цикл — for (r = 0; r < i + 1; ++r)
363       Записывает в mVVector[r] значение (Real)0
365     Записывает в mVVector[r] значение (Real)1
366     Цикл — for (++r; r < mSize; ++r)
368       Записывает в mVVector[r] значение column[mSize*r]
372     Цикл — for (r = 0; r < mSize; ++r)
374       Записывает в mWVector[r] значение (Real)0
375       Цикл — for (c = rmin; c < mSize; ++c)
377         Обновляет mWVector[r] операцией += с mVVector[c] * eigenvectors[r + mSize*c]
379       Обновляет mWVector[r] операцией *= с twoinvvdv
383     Цикл — for (r = rmin; r < mSize; ++r)
385       Цикл — for (c = 0; c < mSize; ++c)
387         Обновляет eigenvectors[c + mSize*r] операцией -= с mVVector[r] * mWVector[c]
393   Перебор — for (auto const& givens : mGivens)
395     Цикл — for (r = 0; r < mSize; ++r)
397       Объявляет — int j = givens.index + mSize*r;
398       Объявляет — Real& q0 = eigenvectors[j];
399       Объявляет — Real& q1 = eigenvectors[j + 1];
400       Объявляет — Real prd0 = givens.cs * q0 - givens.sn * q1;
401       Объявляет — Real prd1 = givens.sn * q0 + givens.cs * q1;
402       Записывает в q0 значение prd0
403       Записывает в q1 значение prd1
412   Записывает в mEigenvectorMatrixType значение 1 - (mSize & 1)
414   Если (mPermutation[0] >= 0)
417     Вызывает std::fill(mVisited.begin(), mVisited.end(), 0)
418     Цикл — for (int i = 0; i < mSize; ++i)
420       Если (mVisited[i] == 0 && mPermutation[i] != i)
423         Объявляет — int start = i, current = i, j, next;
424         Цикл — for (j = 0; j < mSize; ++j)
426           Записывает в mPVector[j] значение eigenvectors[i + mSize*j]
428         Цикл с условием — while ((next = mPermutation[current]) != start)
430           Записывает в mEigenvectorMatrixType значение 1 - mEigenvectorMatrixType
431           Записывает в mVisited[current] значение 1
432           Цикл — for (j = 0; j < mSize; ++j)
434             Записывает в eigenvectors[current + mSize*j] значение eigenvectors[next + mSize*j]
437           Записывает в current значение next
439         Записывает в mVisited[current] значение 1
440         Цикл — for (j = 0; j < mSize; ++j)
442           Записывает в eigenvectors[current + mSize*j] значение mPVector[j]
```

<a id="sym-645100"></a>

## gte::SymmetricEigensolver::GetEigenvectorMatrixType

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 451 · function

```
int gte::SymmetricEigensolver::GetEigenvectorMatrixType() const
```

AST · строки 451–454

```
453 Возвращает mEigenvectorMatrixType
```

<a id="sym-645101"></a>

## gte::SymmetricEigensolver::GetEigenvector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 457 · function

```
void gte::SymmetricEigensolver::GetEigenvector(int c,Real * eigenvector) const
```

AST · строки 457–527

```
460 Если (0 <= c && c < mSize)
463   Объявляет — Real* x = eigenvector;
464   Объявляет — Real* y = &mPVector[0];
467   Вызывает memset(x, 0, mSize*sizeof(Real))
468   Если (mPermutation[0] >= 0)
471     Записывает в x[mPermutation[c]] значение (Real)1
473   Иначе
475     Записывает в x[c] значение (Real)1
479   Перебор — for (auto const& givens : gte::reverse(mGivens))
481     Объявляет — Real& xr = x[givens.index];
482     Объявляет — Real& xrp1 = x[givens.index + 1];
483     Объявляет — Real tmp0 = givens.cs * xr + givens.sn * xrp1;
484     Объявляет — Real tmp1 = -givens.sn * xr + givens.cs * xrp1;
485     Записывает в xr значение tmp0
486     Записывает в xrp1 значение tmp1
490   Цикл — for (int i = mSize - 3; i >= 0; --i)
493     Объявляет — Real const* column = &mMatrix[i];
494     Объявляет — Real twoinvvdv = column[mSize*(i + 1)];
495     Объявляет — int r;
496     Цикл — for (r = 0; r < i + 1; ++r)
498       Записывает в y[r] значение x[r]
502     Объявляет — Real s = x[r];
503     Цикл — for (int j = r + 1; j < mSize; ++j)
505       Обновляет s операцией += с x[j] * column[mSize*j]
507     Обновляет s операцией *= с twoinvvdv
509     Записывает в y[r] значение x[r] - s
512     Цикл — for (++r; r < mSize; ++r)
514       Записывает в y[r] значение x[r] - s * column[mSize*r]
517     Вызывает std::swap(x, y)
521   Если (x != eigenvector)
523     Объявляет — size_t numBytes = mSize*sizeof(Real);
524     Вызывает Memcpy(eigenvector, x, numBytes)
```

<a id="sym-645102"></a>

## gte::SymmetricEigensolver::GetEigenvalue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 530 · function

```
Real gte::SymmetricEigensolver::GetEigenvalue(int c) const
```

AST · строки 530–549

```
532 Если (mSize > 0)
534   Если (mPermutation[0] >= 0)
537     Возвращает mDiagonal[mPermutation[c]]
539   Иначе
542     Возвращает mDiagonal[c]
545 Иначе
547   Возвращает std::numeric_limits<Real>::max()
```

<a id="sym-645103"></a>

## gte::SymmetricEigensolver::Tridiagonalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 552 · function

```
void gte::SymmetricEigensolver::Tridiagonalize()
```

AST · строки 552–646

```
554 Объявляет — int r, c;
555 Цикл — for (int i = 0, ip1 = 1; i < mSize - 2; ++i, ++ip1)
559   Объявляет — Real length = (Real)0;
560   Цикл — for (r = 0; r < ip1; ++r)
562     Записывает в mVVector[r] значение (Real)0
564   Цикл — for (r = ip1; r < mSize; ++r)
566     Объявляет — Real vr = mMatrix[r + mSize*i];
567     Записывает в mVVector[r] значение vr
568     Обновляет length операцией += с vr * vr
570   Объявляет — Real vdv = (Real)1;
571   Записывает в length значение std::sqrt(length)
572   Если (length >(Real)0)
574     Объявляет — Real& v1 = mVVector[ip1];
575     Объявляет — Real sgn = (v1 >= (Real)0 ? (Real)1 : (Real)-1);
576     Объявляет — Real invDenom = ((Real)1) / (v1 + sgn * length);
577     Записывает в v1 значение (Real)1
578     Цикл — for (r = ip1 + 1; r < mSize; ++r)
580       Объявляет — Real& vr = mVVector[r];
581       Обновляет vr операцией *= с invDenom
582       Обновляет vdv операцией += с vr * vr
587   Объявляет — Real invvdv = (Real)1 / vdv;
588   Объявляет — Real twoinvvdv = invvdv * (Real)2;
589   Объявляет — Real pdvtvdv = (Real)0;
590   Цикл — for (r = i; r < mSize; ++r)
592     Записывает в mPVector[r] значение (Real)0
593     Цикл — for (c = i; c < r; ++c)
595       Обновляет mPVector[r] операцией += с mMatrix[r + mSize*c] * mVVector[c]
597     Цикл — for (/**/; c < mSize; ++c)
599       Обновляет mPVector[r] операцией += с mMatrix[c + mSize*r] * mVVector[c]
601     Обновляет mPVector[r] операцией *= с twoinvvdv
602     Обновляет pdvtvdv операцией += с mPVector[r] * mVVector[r]
605   Обновляет pdvtvdv операцией *= с invvdv
606   Цикл — for (r = i; r < mSize; ++r)
608     Записывает в mWVector[r] значение mPVector[r] - pdvtvdv * mVVector[r]
612   Цикл — for (r = i; r < mSize; ++r)
614     Объявляет — Real vr = mVVector[r];
615     Объявляет — Real wr = mWVector[r];
616     Объявляет — Real offset = vr * wr * (Real)2;
617     Обновляет mMatrix[r + mSize*r] операцией -= с offset
618     Цикл — for (c = r + 1; c < mSize; ++c)
620       Записывает в offset значение vr * mWVector[c] + wr * mVVector[c]
621       Обновляет mMatrix[c + mSize*r] операцией -= с offset
630   Записывает в mMatrix[i + mSize*ip1] значение twoinvvdv
631   Цикл — for (r = ip1 + 1; r < mSize; ++r)
633     Записывает в mMatrix[i + mSize*r] значение mVVector[r]
639 Объявляет — int k, ksup = mSize - 1, index = 0, delta = mSize + 1;
640 Цикл — for (k = 0; k < ksup; ++k, index += delta)
642   Записывает в mDiagonal[k] значение mMatrix[index]
643   Записывает в mSuperdiagonal[k] значение mMatrix[index + 1]
645 Записывает в mDiagonal[k] значение mMatrix[index]
```

<a id="sym-645104"></a>

## gte::SymmetricEigensolver::GetSinCos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 649 · function

```
void gte::SymmetricEigensolver::GetSinCos(Real x,Real y,Real & cs,Real & sn)
```

AST · строки 649–673

```
652 Объявляет — Real tau;
653 Если (y != (Real)0)
655   Если (std::abs(y) > std::abs(x))
657     Записывает в tau значение -x / y
658     Записывает в sn значение ((Real)1) / std::sqrt(((Real)1) + tau*tau)
659     Записывает в cs значение sn * tau
661   Иначе
663     Записывает в tau значение -y / x
664     Записывает в cs значение ((Real)1) / std::sqrt(((Real)1) + tau*tau)
665     Записывает в sn значение cs * tau
668 Иначе
670   Записывает в cs значение (Real)1
671   Записывает в sn значение (Real)0
```

<a id="sym-645105"></a>

## gte::SymmetricEigensolver::DoQRImplicitShift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 676 · function

```
void gte::SymmetricEigensolver::DoQRImplicitShift(int imin,int imax)
```

AST · строки 676–740

```
680 Объявляет — Real a00 = mDiagonal[imax];
681 Объявляет — Real a01 = mSuperdiagonal[imax];
682 Объявляет — Real a11 = mDiagonal[imax + 1];
683 Объявляет — Real dif = (a00 - a11) * (Real)0.5;
684 Объявляет — Real sgn = (dif >= (Real)0 ? (Real)1 : (Real)-1);
685 Объявляет — Real a01sqr = a01 * a01;
686 Объявляет — Real u = a11 - a01sqr / (dif + sgn * std::sqrt(dif*dif + a01sqr));
687 Объявляет — Real x = mDiagonal[imin] - u;
688 Объявляет — Real y = mSuperdiagonal[imin];
690 Объявляет — Real a12, a22, a23, tmp11, tmp12, tmp21, tmp22, cs, sn;
691 Объявляет — Real a02 = (Real)0;
692 Объявляет — int i0 = imin - 1, i1 = imin, i2 = imin + 1;
693 Цикл — for (/**/; i1 <= imax; ++i0, ++i1, ++i2)
697   Вызывает GetSinCos(x, y, cs, sn)
698   Вызывает mGivens.push_back(GivensRotation(i1, cs, sn))
713   Если (i1 > imin)
715     Записывает в mSuperdiagonal[i0] значение cs*mSuperdiagonal[i0] - sn*a02
718   Записывает в a11 значение mDiagonal[i1]
719   Записывает в a12 значение mSuperdiagonal[i1]
720   Записывает в a22 значение mDiagonal[i2]
721   Записывает в tmp11 значение cs*a11 - sn*a12
722   Записывает в tmp12 значение cs*a12 - sn*a22
723   Записывает в tmp21 значение sn*a11 + cs*a12
724   Записывает в tmp22 значение sn*a12 + cs*a22
725   Записывает в mDiagonal[i1] значение cs*tmp11 - sn*tmp12
726   Записывает в mSuperdiagonal[i1] значение sn*tmp11 + cs*tmp12
727   Записывает в mDiagonal[i2] значение sn*tmp21 + cs*tmp22
729   Если (i1 < imax)
731     Записывает в a23 значение mSuperdiagonal[i2]
732     Записывает в a02 значение -sn*a23
733     Записывает в mSuperdiagonal[i2] значение cs*a23
736     Записывает в x значение mSuperdiagonal[i1]
737     Записывает в y значение a02
```

<a id="sym-645106"></a>

## gte::SymmetricEigensolver::ComputePermutation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 743 · function

```
void gte::SymmetricEigensolver::ComputePermutation(int sortType)
```

AST · строки 743–815

```
750 Записывает в mEigenvectorMatrixType значение 1 - (mSize & 1)
752 Если (sortType == 0)
756   Записывает в mPermutation[0] значение -1
757   Завершает вызов без значения
762 Операция — struct SortItem { Real eigenvalue; int index; }
768 Объявляет — std::vector<SortItem> items(mSize);
769 Объявляет — int i;
770 Цикл — for (i = 0; i < mSize; ++i)
772   Записывает в items[i].eigenvalue значение mDiagonal[i]
773   Записывает в items[i].index значение i
776 Если (sortType > 0)
778   Вызывает std::sort(items.begin(), items.end(), [](SortItem const& item0, SortItem const& item1) { return item0.eigenvalue < item1.eigenvalue; } )
785 Иначе
787   Вызывает std::sort(items.begin(), items.end(), [](SortItem const& item0, SortItem const& item1) { return item0.eigenvalue > item1.eigenvalue; } )
795 Записывает в i значение 0
796 Перебор — for (auto const& item : items)
798   Записывает в mPermutation[i++] значение item.index
```

<a id="sym-645107"></a>

## gte::SymmetricEigensolver::ComputePermutation::__anonc4b0f74f0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 780 · function

```
gte::SymmetricEigensolver::ComputePermutation::__anonc4b0f74f0102(SortItem const& item0, SortItem const& item1)
```

Лямбда AST · строки 780–782

```
779 Захват лямбды — []
781 Возвращает item0.eigenvalue < item1.eigenvalue
```

<a id="sym-645108"></a>

## gte::SymmetricEigensolver::ComputePermutation::__anonc4b0f74f0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 789 · function

```
gte::SymmetricEigensolver::ComputePermutation::__anonc4b0f74f0202(SortItem const& item0, SortItem const& item1)
```

Лямбда AST · строки 789–791

```
788 Захват лямбды — []
790 Возвращает item0.eigenvalue > item1.eigenvalue
```

<a id="sym-645109"></a>

## gte::SymmetricEigensolver::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 818 · function

```
gte::SymmetricEigensolver::GivensRotation::GivensRotation()
```

Границы Ctags · строки 818–822

```
819 Пустое тело функции.
```

<a id="sym-645110"></a>

## gte::SymmetricEigensolver::GivensRotation::GivensRotation

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver.h, строка 825 · function

```
gte::SymmetricEigensolver::GivensRotation::GivensRotation(int inIndex,Real inCs,Real inSn)
```

Границы Ctags · строки 825–832

```
831 Пустое тело функции.
```

<a id="sym-645111"></a>

## gte::SymmetricEigensolver2x2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver2x2.h, строка 30 · prototype

```
void gte::SymmetricEigensolver2x2::operator ()(Real a00,Real a01,Real a11,int sortType,std::array<Real,2> & eval,std::array<std::array<Real,2>,2> & evec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645112)

<a id="sym-645112"></a>

## gte::SymmetricEigensolver2x2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver2x2.h, строка 37 · function

```
void gte::SymmetricEigensolver2x2::operator ()(Real a00,Real a01,Real a11,int sortType,std::array<Real,2> & eval,std::array<std::array<Real,2>,2> & evec) const
```

AST · строки 37–91

```
43 Объявляет — Real const zero = (Real)0, one = (Real)1, half = (Real)0.5;
44 Объявляет — Real c2 = half * (a00 - a11), s2 = a01;
45 Объявляет — Real maxAbsComp = std::max(std::abs(c2), std::abs(s2));
46 Если (maxAbsComp > zero)
48   Обновляет c2 операцией /= с maxAbsComp
49   Обновляет s2 операцией /= с maxAbsComp
50   Объявляет — Real length = std::sqrt(c2 * c2 + s2 * s2);
51   Обновляет c2 операцией /= с length
52   Обновляет s2 операцией /= с length
53   Если (c2 > zero)
55     Записывает в c2 значение -c2
56     Записывает в s2 значение -s2
59 Иначе
61   Записывает в c2 значение -one
62   Записывает в s2 значение zero
65 Объявляет — Real s = std::sqrt(half * (one - c2));
66 Объявляет — Real c = half * s2 / s;
68 Объявляет — Real diagonal[2];
69 Объявляет — Real csqr = c * c, ssqr = s * s, mid = s2 * a01;
70 Записывает в diagonal[0] значение csqr * a00 + mid + ssqr * a11
71 Записывает в diagonal[1] значение csqr * a11 - mid + ssqr * a00
73 Если (sortType == 0 || sortType * diagonal[0] <= sortType * diagonal[1])
75   Записывает в eval[0] значение diagonal[0]
76   Записывает в eval[1] значение diagonal[1]
77   Записывает в evec[0][0] значение c
78   Записывает в evec[0][1] значение s
79   Записывает в evec[1][0] значение -s
80   Записывает в evec[1][1] значение c
82 Иначе
84   Записывает в eval[0] значение diagonal[1]
85   Записывает в eval[1] значение diagonal[0]
86   Записывает в evec[0][0] значение s
87   Записывает в evec[0][1] значение -c
88   Записывает в evec[1][0] значение c
89   Записывает в evec[1][1] значение s
```

<a id="sym-645113"></a>

## gte::SymmetricEigensolver3x3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 45 · prototype

```
int gte::SymmetricEigensolver3x3::operator ()(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,bool aggressive,int sortType,std::array<Real,3> & eval,std::array<std::array<Real,3>,3> & evec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645130)

<a id="sym-645114"></a>

## gte::SymmetricEigensolver3x3::Update0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 51 · prototype

```
void gte::SymmetricEigensolver3x3::Update0(Real Q[3][3],Real c,Real s) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645131)

Комментарий исходника

```
Update Q = Q*G in-place using G = {{c,0,-s},{s,0,c},{0,0,1}}.
```

<a id="sym-645115"></a>

## gte::SymmetricEigensolver3x3::Update1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 54 · prototype

```
void gte::SymmetricEigensolver3x3::Update1(Real Q[3][3],Real c,Real s) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645132)

Комментарий исходника

```
Update Q = Q*G in-place using G = {{0,1,0},{c,0,s},{-s,0,c}}.
```

<a id="sym-645116"></a>

## gte::SymmetricEigensolver3x3::Update2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 57 · prototype

```
void gte::SymmetricEigensolver3x3::Update2(Real Q[3][3],Real c,Real s) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645133)

Комментарий исходника

```
Update Q = Q*H in-place using H = {{c,s,0},{s,-c,0},{0,0,1}}.
```

<a id="sym-645117"></a>

## gte::SymmetricEigensolver3x3::Update3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 60 · prototype

```
void gte::SymmetricEigensolver3x3::Update3(Real Q[3][3],Real c,Real s) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645134)

Комментарий исходника

```
Update Q = Q*H in-place using H = {{1,0,0},{0,c,s},{0,s,-c}}.
```

<a id="sym-645118"></a>

## gte::SymmetricEigensolver3x3::GetCosSin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 70 · prototype

```
void gte::SymmetricEigensolver3x3::GetCosSin(Real u,Real v,Real & cs,Real & sn) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645135)

Комментарий исходника

```
Normalize (u,v) robustly, avoiding floating-point overflow in the sqrt
call.  The normalized pair is (cs,sn) with cs <= 0.  If (u,v) = (0,0),
the function returns (cs,sn) = (-1,0).  When used to generate a
Householder reflection, it does not matter whether (cs,sn) or (-cs,-sn)
is used.  When generating a Givens reflection, cs = cos(2*theta) and
sn = sin(2*theta).  Having a negative cosine for the double-angle
term ensures that the single-angle terms c = cos(theta) and
s = sin(theta) satisfy |c| <= |s|.
```

<a id="sym-645119"></a>

## gte::SymmetricEigensolver3x3::Converged

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 77 · prototype

```
bool gte::SymmetricEigensolver3x3::Converged(bool aggressive,Real bDiag0,Real bDiag1,Real bSuper) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645136)

Комментарий исходника

```
The convergence test.  When 'aggressive' is 'true', the superdiagonal
test is "bSuper == 0".  When 'aggressive' is 'false', the superdiagonal
test is "|bDiag0| + |bDiag1| + |bSuper| == |bDiag0| + |bDiag1|, which
means bSuper is effectively zero compared to the sizes of the diagonal
entries.
```

<a id="sym-645120"></a>

## gte::SymmetricEigensolver3x3::Sort

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 84 · prototype

```
bool gte::SymmetricEigensolver3x3::Sort(std::array<Real,3> const & d,int & i0,int & i1,int & i2) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645137)

Комментарий исходника

```
Support for sorting the eigenvalues and eigenvectors.  The output
(i0,i1,i2) is a permutation of (0,1,2) so that d[i0] <= d[i1] <= d[i2].
The 'bool' return indicates whether the permutation is odd.  If it is
not, the handedness of the Q matrix must be adjusted.
```

<a id="sym-645121"></a>

## gte::NISymmetricEigensolver3x3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 96 · prototype

```
void gte::NISymmetricEigensolver3x3::operator ()(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,std::array<Real,3> & eval,std::array<std::array<Real,3>,3> & evec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-645122"></a>

## gte::NISymmetricEigensolver3x3::Multiply

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 100 · prototype

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Multiply(Real s,std::array<Real,3> const & U)
```

[Разбор связанной реализации](symbols-0646.md#sym-645139)

<a id="sym-645123"></a>

## gte::NISymmetricEigensolver3x3::Subtract

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 101 · prototype

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Subtract(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

[Разбор связанной реализации](symbols-0646.md#sym-645140)

<a id="sym-645124"></a>

## gte::NISymmetricEigensolver3x3::Divide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 102 · prototype

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Divide(std::array<Real,3> const & U,Real s)
```

[Разбор связанной реализации](symbols-0646.md#sym-645141)

<a id="sym-645125"></a>

## gte::NISymmetricEigensolver3x3::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 103 · prototype

```
Real gte::NISymmetricEigensolver3x3::Dot(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

[Разбор связанной реализации](symbols-0646.md#sym-645142)

<a id="sym-645126"></a>

## gte::NISymmetricEigensolver3x3::Cross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 104 · prototype

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Cross(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

[Разбор связанной реализации](symbols-0646.md#sym-645143)

<a id="sym-645127"></a>

## gte::NISymmetricEigensolver3x3::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 106 · prototype

```
void gte::NISymmetricEigensolver3x3::ComputeOrthogonalComplement(std::array<Real,3> const & W,std::array<Real,3> & U,std::array<Real,3> & V) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645144)

<a id="sym-645128"></a>

## gte::NISymmetricEigensolver3x3::ComputeEigenvector0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 109 · prototype

```
void gte::NISymmetricEigensolver3x3::ComputeEigenvector0(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,Real eval0,std::array<Real,3> & evec0) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645145)

<a id="sym-645129"></a>

## gte::NISymmetricEigensolver3x3::ComputeEigenvector1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 112 · prototype

```
void gte::NISymmetricEigensolver3x3::ComputeEigenvector1(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,std::array<Real,3> const & evec0,Real eval1,std::array<Real,3> & evec1) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645146)

<a id="sym-645130"></a>

## gte::SymmetricEigensolver3x3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 118 · function

```
int gte::SymmetricEigensolver3x3::operator ()(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,bool aggressive,int sortType,std::array<Real,3> & eval,std::array<std::array<Real,3>,3> & evec) const
```

AST · строки 118–304

```
123 Объявляет — Real const zero = (Real)0, one = (Real)1, half = (Real)0.5;
124 Объявляет — bool isRotation = false;
125 Объявляет — Real c, s;
126 Вызывает GetCosSin(a12, -a02, c, s)
127 Объявляет — Real Q[3][3] = { { c, s, zero }, { s, -c, zero }, { zero, zero, one } };
128 Объявляет — Real term0 = c * a00 + s * a01;
129 Объявляет — Real term1 = c * a01 + s * a11;
130 Объявляет — Real b00 = c * term0 + s * term1;
131 Объявляет — Real b01 = s * term0 - c * term1;
132 Записывает в term0 значение s * a00 - c * a01
133 Записывает в term1 значение s * a01 - c * a11
134 Объявляет — Real b11 = s * term0 - c * term1;
135 Объявляет — Real b12 = s * a02 - c * a12;
136 Объявляет — Real b22 = a22;
139 Объявляет — int const maxIteration = 2 * (1 + std::numeric_limits<Real>::digits - std::numeric_limits<Real>::min_exponent);
141 Объявляет — int iteration;
142 Объявляет — Real c2, s2;
144 Если (std::abs(b12) <= std::abs(b01))
146   Объявляет — Real saveB00, saveB01, saveB11;
147   Цикл — for (iteration = 0; iteration < maxIteration; ++iteration)
150     Вызывает GetCosSin(half * (b00 - b11), b01, c2, s2)
151     Записывает в s значение std::sqrt(half * (one - c2))
152     Записывает в c значение half * s2 / s
155     Вызывает Update0(Q, c, s)
156     Записывает в isRotation значение !isRotation
160     Записывает в saveB00 значение b00
161     Записывает в saveB01 значение b01
162     Записывает в saveB11 значение b11
163     Записывает в term0 значение c * saveB00 + s * saveB01
164     Записывает в term1 значение c * saveB01 + s * saveB11
165     Записывает в b00 значение c * term0 + s * term1
166     Записывает в b11 значение b22
167     Записывает в term0 значение c * saveB01 - s * saveB00
168     Записывает в term1 значение c * saveB11 - s * saveB01
169     Записывает в b22 значение c * term1 - s * term0
170     Записывает в b01 значение s * b12
171     Записывает в b12 значение c * b12
173     Если (Converged(aggressive, b00, b11, b01))
176       Вызывает GetCosSin(half * (b00 - b11), b01, c2, s2)
177       Записывает в s значение std::sqrt(half * (one - c2))
178       Записывает в c значение half * s2 / s
181       Вызывает Update2(Q, c, s)
182       Записывает в isRotation значение !isRotation
185       Записывает в saveB00 значение b00
186       Записывает в saveB01 значение b01
187       Записывает в saveB11 значение b11
188       Записывает в term0 значение c * saveB00 + s * saveB01
189       Записывает в term1 значение c * saveB01 + s * saveB11
190       Записывает в b00 значение c * term0 + s * term1
191       Записывает в term0 значение s * saveB00 - c * saveB01
192       Записывает в term1 значение s * saveB01 - c * saveB11
193       Записывает в b11 значение s * term0 - c * term1
194       Выходит из ближайшего цикла или switch — break;
198 Иначе
200   Объявляет — Real saveB11, saveB12, saveB22;
201   Цикл — for (iteration = 0; iteration < maxIteration; ++iteration)
204     Вызывает GetCosSin(half * (b22 - b11), b12, c2, s2)
205     Записывает в s значение std::sqrt(half * (one - c2))
206     Записывает в c значение half * s2 / s
209     Вызывает Update1(Q, c, s)
210     Записывает в isRotation значение !isRotation
214     Записывает в saveB11 значение b11
215     Записывает в saveB12 значение b12
216     Записывает в saveB22 значение b22
217     Записывает в term0 значение c * saveB22 + s * saveB12
218     Записывает в term1 значение c * saveB12 + s * saveB11
219     Записывает в b22 значение c * term0 + s * term1
220     Записывает в b11 значение b00
221     Записывает в term0 значение c * saveB12 - s * saveB22
222     Записывает в term1 значение c * saveB11 - s * saveB12
223     Записывает в b00 значение c * term1 - s * term0
224     Записывает в b12 значение s * b01
225     Записывает в b01 значение c * b01
227     Если (Converged(aggressive, b11, b22, b12))
230       Вызывает GetCosSin(half * (b11 - b22), b12, c2, s2)
231       Записывает в s значение std::sqrt(half * (one - c2))
232       Записывает в c значение half * s2 / s
235       Вызывает Update3(Q, c, s)
236       Записывает в isRotation значение !isRotation
239       Записывает в saveB11 значение b11
240       Записывает в saveB12 значение b12
241       Записывает в saveB22 значение b22
242       Записывает в term0 значение c * saveB11 + s * saveB12
243       Записывает в term1 значение c * saveB12 + s * saveB22
244       Записывает в b11 значение c * term0 + s * term1
245       Записывает в term0 значение s * saveB11 - c * saveB12
246       Записывает в term1 значение s * saveB12 - c * saveB22
247       Записывает в b22 значение s * term0 - c * term1
248       Выходит из ближайшего цикла или switch — break;
253 Объявляет — std::array<Real, 3> diagonal = { { b00, b11, b22 } };
254 Объявляет — int i0, i1, i2;
255 Если (sortType >= 1)
258   Объявляет — bool isOdd = Sort(diagonal, i0, i1, i2);
259   Если (!isOdd)
261     Записывает в isRotation значение !isRotation
264 Иначе
264   Если (sortType <= -1)
267     Объявляет — bool isOdd = Sort(diagonal, i0, i1, i2);
268     Вызывает std::swap(i0, i2)
269     Если (isOdd)
271       Записывает в isRotation значение !isRotation
274   Иначе
276     Записывает в i0 значение 0
277     Записывает в i1 значение 1
278     Записывает в i2 значение 2
281 Записывает в eval[0] значение diagonal[i0]
282 Записывает в eval[1] значение diagonal[i1]
283 Записывает в eval[2] значение diagonal[i2]
284 Записывает в evec[0][0] значение Q[0][i0]
285 Записывает в evec[0][1] значение Q[1][i0]
286 Записывает в evec[0][2] значение Q[2][i0]
287 Записывает в evec[1][0] значение Q[0][i1]
288 Записывает в evec[1][1] значение Q[1][i1]
289 Записывает в evec[1][2] значение Q[2][i1]
290 Записывает в evec[2][0] значение Q[0][i2]
291 Записывает в evec[2][1] значение Q[1][i2]
292 Записывает в evec[2][2] значение Q[2][i2]
295 Если (!isRotation)
297   Цикл — for (int j = 0; j < 3; ++j)
299     Записывает в evec[2][j] значение -evec[2][j]
303 Возвращает iteration
```

<a id="sym-645131"></a>

## gte::SymmetricEigensolver3x3::Update0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 307 · function

```
void gte::SymmetricEigensolver3x3::Update0(Real Q[3][3],Real c,Real s) const
```

AST · строки 307–319

```
310 Цикл — for (int r = 0; r < 3; ++r)
312   Объявляет — Real tmp0 = c * Q[r][0] + s * Q[r][1];
313   Объявляет — Real tmp1 = Q[r][2];
314   Объявляет — Real tmp2 = c * Q[r][1] - s * Q[r][0];
315   Записывает в Q[r][0] значение tmp0
316   Записывает в Q[r][1] значение tmp1
317   Записывает в Q[r][2] значение tmp2
```

<a id="sym-645132"></a>

## gte::SymmetricEigensolver3x3::Update1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 322 · function

```
void gte::SymmetricEigensolver3x3::Update1(Real Q[3][3],Real c,Real s) const
```

AST · строки 322–334

```
325 Цикл — for (int r = 0; r < 3; ++r)
327   Объявляет — Real tmp0 = c * Q[r][1] - s * Q[r][2];
328   Объявляет — Real tmp1 = Q[r][0];
329   Объявляет — Real tmp2 = c * Q[r][2] + s * Q[r][1];
330   Записывает в Q[r][0] значение tmp0
331   Записывает в Q[r][1] значение tmp1
332   Записывает в Q[r][2] значение tmp2
```

<a id="sym-645133"></a>

## gte::SymmetricEigensolver3x3::Update2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 337 · function

```
void gte::SymmetricEigensolver3x3::Update2(Real Q[3][3],Real c,Real s) const
```

AST · строки 337–347

```
340 Цикл — for (int r = 0; r < 3; ++r)
342   Объявляет — Real tmp0 = c * Q[r][0] + s * Q[r][1];
343   Объявляет — Real tmp1 = s * Q[r][0] - c * Q[r][1];
344   Записывает в Q[r][0] значение tmp0
345   Записывает в Q[r][1] значение tmp1
```

<a id="sym-645134"></a>

## gte::SymmetricEigensolver3x3::Update3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 350 · function

```
void gte::SymmetricEigensolver3x3::Update3(Real Q[3][3],Real c,Real s) const
```

AST · строки 350–360

```
353 Цикл — for (int r = 0; r < 3; ++r)
355   Объявляет — Real tmp0 = c * Q[r][1] + s * Q[r][2];
356   Объявляет — Real tmp1 = s * Q[r][1] - c * Q[r][2];
357   Записывает в Q[r][1] значение tmp0
358   Записывает в Q[r][2] значение tmp1
```

<a id="sym-645135"></a>

## gte::SymmetricEigensolver3x3::GetCosSin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 363 · function

```
void gte::SymmetricEigensolver3x3::GetCosSin(Real u,Real v,Real & cs,Real & sn) const
```

AST · строки 363–385

```
366 Объявляет — Real maxAbsComp = std::max(std::abs(u), std::abs(v));
367 Если (maxAbsComp > (Real)0)
369   Обновляет u операцией /= с maxAbsComp
370   Обновляет v операцией /= с maxAbsComp
371   Объявляет — Real length = std::sqrt(u * u + v * v);
372   Записывает в cs значение u / length
373   Записывает в sn значение v / length
374   Если (cs > (Real)0)
376     Записывает в cs значение -cs
377     Записывает в sn значение -sn
380 Иначе
382   Записывает в cs значение (Real)-1
383   Записывает в sn значение (Real)0
```

<a id="sym-645136"></a>

## gte::SymmetricEigensolver3x3::Converged

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 388 · function

```
bool gte::SymmetricEigensolver3x3::Converged(bool aggressive,Real bDiag0,Real bDiag1,Real bSuper) const
```

AST · строки 388–400

```
391 Если (aggressive)
393   Возвращает bSuper == (Real)0
395 Иначе
397   Объявляет — Real sum = std::abs(bDiag0) + std::abs(bDiag1);
398   Возвращает sum + std::abs(bSuper) == sum
```

<a id="sym-645137"></a>

## gte::SymmetricEigensolver3x3::Sort

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 403 · function

```
bool gte::SymmetricEigensolver3x3::Sort(std::array<Real,3> const & d,int & i0,int & i1,int & i2) const
```

AST · строки 403–438

```
406 Объявляет — bool odd;
407 Если (d[0] < d[1])
409   Если (d[2] < d[0])
411     Записывает в i0 значение 2
411     Записывает в i1 значение 0
411     Записывает в i2 значение 1
411     Записывает в odd значение true
413   Иначе
413     Если (d[2] < d[1])
415       Записывает в i0 значение 0
415       Записывает в i1 значение 2
415       Записывает в i2 значение 1
415       Записывает в odd значение false
417     Иначе
419       Записывает в i0 значение 0
419       Записывает в i1 значение 1
419       Записывает в i2 значение 2
419       Записывает в odd значение true
422 Иначе
424   Если (d[2] < d[1])
426     Записывает в i0 значение 2
426     Записывает в i1 значение 1
426     Записывает в i2 значение 0
426     Записывает в odd значение false
428   Иначе
428     Если (d[2] < d[0])
430       Записывает в i0 значение 1
430       Записывает в i1 значение 2
430       Записывает в i2 значение 0
430       Записывает в odd значение true
432     Иначе
434       Записывает в i0 значение 1
434       Записывает в i1 значение 0
434       Записывает в i2 значение 2
434       Записывает в odd значение false
437 Возвращает odd
```

<a id="sym-645138"></a>

## gte::NISymmetricEigensolver3x3::operator () 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 442 · function

```
void gte::NISymmetricEigensolver3x3::operator () (Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,std::array<Real,3> & eval,std::array<std::array<Real,3>,3> & evec) const
```

AST · строки 442–559

```
449 Объявляет — Real max0 = std::max(std::abs(a00), std::abs(a01));
450 Объявляет — Real max1 = std::max(std::abs(a02), std::abs(a11));
451 Объявляет — Real max2 = std::max(std::abs(a12), std::abs(a22));
452 Объявляет — Real maxAbsElement = std::max(std::max(max0, max1), max2);
453 Если (maxAbsElement == (Real)0)
456   Записывает в eval[0] значение (Real)0
457   Записывает в eval[1] значение (Real)0
458   Записывает в eval[2] значение (Real)0
459   Записывает в evec[0] значение { (Real)1, (Real)0, (Real)0 }
460   Записывает в evec[1] значение { (Real)0, (Real)1, (Real)0 }
461   Записывает в evec[2] значение { (Real)0, (Real)0, (Real)1 }
462   Завершает вызов без значения
465 Объявляет — Real invMaxAbsElement = (Real)1 / maxAbsElement;
466 Обновляет a00 операцией *= с invMaxAbsElement
467 Обновляет a01 операцией *= с invMaxAbsElement
468 Обновляет a02 операцией *= с invMaxAbsElement
469 Обновляет a11 операцией *= с invMaxAbsElement
470 Обновляет a12 операцией *= с invMaxAbsElement
471 Обновляет a22 операцией *= с invMaxAbsElement
473 Объявляет — Real norm = a01 * a01 + a02 * a02 + a12 * a12;
474 Если (norm > (Real)0)
481   Объявляет — Real q = (a00 + a11 + a22) / (Real)3;
490   Объявляет — Real b00 = a00 - q;
491   Объявляет — Real b11 = a11 - q;
492   Объявляет — Real b22 = a22 - q;
495   Объявляет — Real p = std::sqrt((b00 * b00 + b11 * b11 + b22 * b22 + norm * (Real)2) / (Real)6);
502   Объявляет — Real c00 = b11 * b22 - a12 * a12;
503   Объявляет — Real c01 = a01 * b22 - a12 * a02;
504   Объявляет — Real c02 = a01 * a12 - b11 * a02;
505   Объявляет — Real det = (b00 * c00 - a01 * c01 + a02 * c02) / (p * p * p);
511   Объявляет — Real halfDet = det * (Real)0.5;
512   Записывает в halfDet значение std::min(std::max(halfDet, (Real)-1), (Real)1)
517   Объявляет — Real angle = std::acos(halfDet) / (Real)3;
518   Объявляет — Real const twoThirdsPi = (Real)2.09439510239319549;
519   Объявляет — Real beta2 = std::cos(angle) * (Real)2;
520   Объявляет — Real beta0 = std::cos(angle + twoThirdsPi) * (Real)2;
521   Объявляет — Real beta1 = -(beta0 + beta2);
524   Записывает в eval[0] значение q + p * beta0
525   Записывает в eval[1] значение q + p * beta1
526   Записывает в eval[2] значение q + p * beta2
530   Если (halfDet >= (Real)0)
532     Вызывает ComputeEigenvector0(a00, a01, a02, a11, a12, a22, eval[2], evec[2])
533     Вызывает ComputeEigenvector1(a00, a01, a02, a11, a12, a22, evec[2], eval[1], evec[1])
534     Записывает в evec[0] значение Cross(evec[1], evec[2])
536   Иначе
538     Вызывает ComputeEigenvector0(a00, a01, a02, a11, a12, a22, eval[0], evec[0])
539     Вызывает ComputeEigenvector1(a00, a01, a02, a11, a12, a22, evec[0], eval[1], evec[1])
540     Записывает в evec[2] значение Cross(evec[0], evec[1])
543 Иначе
546   Записывает в eval[0] значение a00
547   Записывает в eval[1] значение a11
548   Записывает в eval[2] значение a22
549   Записывает в evec[0] значение { (Real)1, (Real)0, (Real)0 }
550   Записывает в evec[1] значение { (Real)0, (Real)1, (Real)0 }
551   Записывает в evec[2] значение { (Real)0, (Real)0, (Real)1 }
556 Обновляет eval[0] операцией *= с maxAbsElement
557 Обновляет eval[1] операцией *= с maxAbsElement
558 Обновляет eval[2] операцией *= с maxAbsElement
```

<a id="sym-645139"></a>

## gte::NISymmetricEigensolver3x3::Multiply

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 562 · function

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Multiply(Real s,std::array<Real,3> const & U)
```

AST · строки 562–567

```
565 Объявляет — std::array<Real, 3> product = { s * U[0], s * U[1], s * U[2] };
566 Возвращает product
```

<a id="sym-645140"></a>

## gte::NISymmetricEigensolver3x3::Subtract

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 570 · function

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Subtract(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

AST · строки 570–575

```
573 Объявляет — std::array<Real, 3> difference = { U[0] - V[0], U[1] - V[1], U[2] - V[2] };
574 Возвращает difference
```

<a id="sym-645141"></a>

## gte::NISymmetricEigensolver3x3::Divide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 578 · function

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Divide(std::array<Real,3> const & U,Real s)
```

AST · строки 578–584

```
581 Объявляет — Real invS = (Real)1 / s;
582 Объявляет — std::array<Real, 3> division = { U[0] * invS, U[1] * invS, U[2] * invS };
583 Возвращает division
```

<a id="sym-645142"></a>

## gte::NISymmetricEigensolver3x3::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 587 · function

```
Real gte::NISymmetricEigensolver3x3::Dot(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

AST · строки 587–592

```
590 Объявляет — Real dot = U[0] * V[0] + U[1] * V[1] + U[2] * V[2];
591 Возвращает dot
```

<a id="sym-645143"></a>

## gte::NISymmetricEigensolver3x3::Cross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 595 · function

```
std::array<Real,3> gte::NISymmetricEigensolver3x3::Cross(std::array<Real,3> const & U,std::array<Real,3> const & V)
```

AST · строки 595–605

```
598 Объявляет — std::array<Real, 3> cross = { U[1] * V[2] - U[2] * V[1], U[2] * V[0] - U[0] * V[2], U[0] * V[1] - U[1] * V[0] };
604 Возвращает cross
```

<a id="sym-645144"></a>

## gte::NISymmetricEigensolver3x3::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 608 · function

```
void gte::NISymmetricEigensolver3x3::ComputeOrthogonalComplement(std::array<Real,3> const & W,std::array<Real,3> & U,std::array<Real,3> & V) const
```

AST · строки 608–628

```
614 Объявляет — Real invLength;
615 Если (std::abs(W[0]) > std::abs(W[1]))
618   Записывает в invLength значение (Real)1 / std::sqrt(W[0] * W[0] + W[2] * W[2])
619   Записывает в U значение { -W[2] * invLength, (Real)0, +W[0] * invLength }
621 Иначе
624   Записывает в invLength значение (Real)1 / std::sqrt(W[1] * W[1] + W[2] * W[2])
625   Записывает в U значение { (Real)0, +W[2] * invLength, -W[1] * invLength }
627 Записывает в V значение Cross(W, U)
```

<a id="sym-645145"></a>

## gte::NISymmetricEigensolver3x3::ComputeEigenvector0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 631 · function

```
void gte::NISymmetricEigensolver3x3::ComputeEigenvector0(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,Real eval0,std::array<Real,3> & evec0) const
```

AST · строки 631–672

```
638 Объявляет — std::array<Real, 3> row0 = { a00 - eval0, a01, a02 };
639 Объявляет — std::array<Real, 3> row1 = { a01, a11 - eval0, a12 };
640 Объявляет — std::array<Real, 3> row2 = { a02, a12, a22 - eval0 };
641 Объявляет — std::array<Real, 3> r0xr1 = Cross(row0, row1);
642 Объявляет — std::array<Real, 3> r0xr2 = Cross(row0, row2);
643 Объявляет — std::array<Real, 3> r1xr2 = Cross(row1, row2);
644 Объявляет — Real d0 = Dot(r0xr1, r0xr1);
645 Объявляет — Real d1 = Dot(r0xr2, r0xr2);
646 Объявляет — Real d2 = Dot(r1xr2, r1xr2);
648 Объявляет — Real dmax = d0;
649 Объявляет — int imax = 0;
650 Если (d1 > dmax)
652   Записывает в dmax значение d1
653   Записывает в imax значение 1
655 Если (d2 > dmax)
657   Записывает в imax значение 2
660 Если (imax == 0)
662   Записывает в evec0 значение Divide(r0xr1, std::sqrt(d0))
664 Иначе
664   Если (imax == 1)
666     Записывает в evec0 значение Divide(r0xr2, std::sqrt(d1))
668   Иначе
670     Записывает в evec0 значение Divide(r1xr2, std::sqrt(d2))
```

<a id="sym-645146"></a>

## gte::NISymmetricEigensolver3x3::ComputeEigenvector1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteSymmetricEigensolver3x3.h, строка 675 · function

```
void gte::NISymmetricEigensolver3x3::ComputeEigenvector1(Real a00,Real a01,Real a02,Real a11,Real a12,Real a22,std::array<Real,3> const & evec0,Real eval1,std::array<Real,3> & evec1) const
```

AST · строки 675–775

```
680 Объявляет — std::array<Real, 3> U, V;
681 Вызывает ComputeOrthogonalComplement(evec0, U, V)
700 Объявляет — std::array<Real, 3> AU = { a00 * U[0] + a01 * U[1] + a02 * U[2], a01 * U[0] + a11 * U[1] + a12 * U[2], a02 * U[0] + a12 * U[1] + a22 * U[2] };
707 Объявляет — std::array<Real, 3> AV = { a00 * V[0] + a01 * V[1] + a02 * V[2], a01 * V[0] + a11 * V[1] + a12 * V[2], a02 * V[0] + a12 * V[1] + a22 * V[2] };
714 Объявляет — Real m00 = U[0] * AU[0] + U[1] * AU[1] + U[2] * AU[2] - eval1;
715 Объявляет — Real m01 = U[0] * AV[0] + U[1] * AV[1] + U[2] * AV[2];
716 Объявляет — Real m11 = V[0] * AV[0] + V[1] * AV[1] + V[2] * AV[2] - eval1;
723 Объявляет — Real absM00 = std::abs(m00);
724 Объявляет — Real absM01 = std::abs(m01);
725 Объявляет — Real absM11 = std::abs(m11);
726 Объявляет — Real maxAbsComp;
727 Если (absM00 >= absM11)
729   Записывает в maxAbsComp значение std::max(absM00, absM01)
730   Если (maxAbsComp > (Real)0)
732     Если (absM00 >= absM01)
734       Обновляет m01 операцией /= с m00
735       Записывает в m00 значение (Real)1 / std::sqrt((Real)1 + m01 * m01)
736       Обновляет m01 операцией *= с m00
738     Иначе
740       Обновляет m00 операцией /= с m01
741       Записывает в m01 значение (Real)1 / std::sqrt((Real)1 + m00 * m00)
742       Обновляет m00 операцией *= с m01
744     Записывает в evec1 значение Subtract(Multiply(m01, U), Multiply(m00, V))
746   Иначе
748     Записывает в evec1 значение U
751 Иначе
753   Записывает в maxAbsComp значение std::max(absM11, absM01)
754   Если (maxAbsComp > (Real)0)
756     Если (absM11 >= absM01)
758       Обновляет m01 операцией /= с m11
759       Записывает в m11 значение (Real)1 / std::sqrt((Real)1 + m01 * m01)
760       Обновляет m01 операцией *= с m11
762     Иначе
764       Обновляет m11 операцией /= с m01
765       Записывает в m01 значение (Real)1 / std::sqrt((Real)1 + m11 * m11)
766       Обновляет m11 операцией *= с m01
768     Записывает в evec1 значение Subtract(Multiply(m11, U), Multiply(m01, V))
770   Иначе
772     Записывает в evec1 значение U
```

<a id="sym-645147"></a>

## gte::TCBSplineCurve::~TCBSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 25 · prototype

```
gte::TCBSplineCurve::~TCBSplineCurve()
```

[Разбор связанной реализации](symbols-0646.md#sym-645157)

Комментарий исходника

```
Construction and destruction.  The object copies the input arrays.
The number of points must be at least 2.  To validate construction,
create an object as shown:
TCBSplineCurve<N, Real> curve(parameters);
if (!curve) { <constructor failed, handle accordingly>; }
```

<a id="sym-645148"></a>

## gte::TCBSplineCurve::TCBSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 26 · prototype

```
gte::TCBSplineCurve::TCBSplineCurve(int numPoints,Vector<N,Real> const * points,Real const * times,Real const * tension,Real const * continuity,Real const * bias)
```

[Разбор связанной реализации](symbols-0646.md#sym-645158)

<a id="sym-645149"></a>

## gte::TCBSplineCurve::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 31 · prototype

```
int gte::TCBSplineCurve::GetNumPoints() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645159)

Комментарий исходника

```
Member access.
```

<a id="sym-645150"></a>

## gte::TCBSplineCurve::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 32 · prototype

```
Vector<N,Real> const * gte::TCBSplineCurve::GetPoints() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645160)

<a id="sym-645151"></a>

## gte::TCBSplineCurve::GetTensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 33 · prototype

```
Real const * gte::TCBSplineCurve::GetTensions() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645161)

<a id="sym-645152"></a>

## gte::TCBSplineCurve::GetContinuities

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 34 · prototype

```
Real const * gte::TCBSplineCurve::GetContinuities() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645162)

<a id="sym-645153"></a>

## gte::TCBSplineCurve::GetBiases

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 35 · prototype

```
Real const * gte::TCBSplineCurve::GetBiases() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645163)

<a id="sym-645154"></a>

## gte::TCBSplineCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 43 · prototype

```
void gte::TCBSplineCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645164)

Комментарий исходника

```
Evaluation of the curve.  The function supports derivative calculation
through order 3; that is, maxOrder <= 3 is required.  If you want
only the position, pass in maxOrder of 0.  If you want the position and
first derivative, pass in maxOrder of 1, and so on.  The output
'values' are ordered as: position, first derivative, second derivative,
third derivative.
```

<a id="sym-645155"></a>

## gte::TCBSplineCurve::ComputePoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 48 · prototype

```
void gte::TCBSplineCurve::ComputePoly(int i0,int i1,int i2,int i3)
```

[Разбор связанной реализации](symbols-0646.md#sym-645165)

Комментарий исходника

```
Support for construction.
```

<a id="sym-645156"></a>

## gte::TCBSplineCurve::GetKeyInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 51 · prototype

```
void gte::TCBSplineCurve::GetKeyInfo(Real t,int & key,Real & dt) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645166)

Комментарий исходника

```
Determine the index i for which times[i] <= t < times[i+1].
```

<a id="sym-645157"></a>

## gte::TCBSplineCurve::~TCBSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 64 · function

```
gte::TCBSplineCurve::~TCBSplineCurve()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-645158"></a>

## gte::TCBSplineCurve::TCBSplineCurve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 69 · function

```
gte::TCBSplineCurve::TCBSplineCurve(int numPoints,Vector<N,Real> const * points,Real const * times,Real const * tension,Real const * continuity,Real const * bias)
```

AST · строки 69–108

```
72 Инициализирует — : ParametricCurve<N, Real>(numPoints - 1, times)
75 Если (numPoints < 2 || !points)
77   Вызывает LogError("Invalid input.")
78   Завершает вызов без значения
81 Вызывает mPoints.resize(numPoints)
82 Вызывает mTension.resize(numPoints)
83 Вызывает mContinuity.resize(numPoints)
84 Вызывает mBias.resize(numPoints)
85 Вызывает std::copy(points, points + numPoints, mPoints.begin())
86 Вызывает std::copy(tension, tension + numPoints, mTension.begin())
87 Вызывает std::copy(continuity, continuity + numPoints, mContinuity.begin())
88 Вызывает std::copy(bias, bias + numPoints, mBias.begin())
90 Объявляет — int numSegments = numPoints - 1;
91 Вызывает mA.resize(numSegments)
92 Вызывает mB.resize(numSegments)
93 Вызывает mC.resize(numSegments)
94 Вызывает mD.resize(numSegments)
97 Вызывает ComputePoly(0, 0, 1, 2)
99 Цикл — for (int i = 1; i < numSegments - 1; ++i)
101   Вызывает ComputePoly(i - 1, i, i + 1, i + 2)
105 Вызывает ComputePoly(numSegments - 2, numSegments - 1, numSegments, numSegments)
107 Записывает в this->mConstructed значение true
```

<a id="sym-645159"></a>

## gte::TCBSplineCurve::GetNumPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 111 · function

```
int gte::TCBSplineCurve::GetNumPoints() const
```

AST · строки 111–114

```
113 Возвращает static_cast<int>(mPoints.size())
```

<a id="sym-645160"></a>

## gte::TCBSplineCurve::GetPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 117 · function

```
Vector<N,Real> const * gte::TCBSplineCurve::GetPoints() const
```

AST · строки 117–120

```
119 Возвращает &mPoints[0]
```

<a id="sym-645161"></a>

## gte::TCBSplineCurve::GetTensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 123 · function

```
Real const * gte::TCBSplineCurve::GetTensions() const
```

AST · строки 123–126

```
125 Возвращает &mTension[0]
```

<a id="sym-645162"></a>

## gte::TCBSplineCurve::GetContinuities

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 129 · function

```
Real const * gte::TCBSplineCurve::GetContinuities() const
```

AST · строки 129–132

```
131 Возвращает &mContinuity[0]
```

<a id="sym-645163"></a>

## gte::TCBSplineCurve::GetBiases

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 135 · function

```
Real const * gte::TCBSplineCurve::GetBiases() const
```

AST · строки 135–138

```
137 Возвращает &mBias[0]
```

<a id="sym-645164"></a>

## gte::TCBSplineCurve::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 141 · function

```
void gte::TCBSplineCurve::Evaluate(Real t,unsigned int maxOrder,Vector<N,Real> values[4]) const
```

AST · строки 141–180

```
144 Если (!this->mConstructed)
147   Цикл — for (unsigned int order = 0; order < 4; ++order)
149     Вызывает values[order].MakeZero()
151   Завершает вызов без значения
154 Объявляет — int key;
155 Объявляет — Real dt;
156 Вызывает GetKeyInfo(t, key, dt)
157 Обновляет dt операцией /= с (this->mTime[key + 1] - this->mTime[key])
160 Записывает в values[0] значение mA[key] + dt * (mB[key] + dt * (mC[key] + dt * mD[key]))
161 Если (maxOrder >= 1)
164   Записывает в values[1] значение mB[key] + dt * (mC[key] * ((Real)2) + mD[key] * (((Real)3) * dt))
166   Если (maxOrder >= 2)
169     Записывает в values[2] значение mC[key] * ((Real)2) + mD[key] * (((Real)6) * dt)
170     Если (maxOrder == 3)
172       Записывает в values[3] значение ((Real)6) * mD[key]
174     Иначе
176       Вызывает values[3].MakeZero()
```

<a id="sym-645165"></a>

## gte::TCBSplineCurve::ComputePoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 183 · function

```
void gte::TCBSplineCurve::ComputePoly(int i0,int i1,int i2,int i3)
```

AST · строки 183–218

```
185 Объявляет — Vector<N, Real> diff = mPoints[i2] - mPoints[i1];
186 Объявляет — Real dt = this->mTime[i2] - this->mTime[i1];
189 Объявляет — Real oneMinusT0 = (Real)1 - mTension[i1];
190 Объявляет — Real oneMinusC0 = (Real)1 - mContinuity[i1];
191 Объявляет — Real onePlusC0 = (Real)1 + mContinuity[i1];
192 Объявляет — Real oneMinusB0 = (Real)1 - mBias[i1];
193 Объявляет — Real onePlusB0 = (Real)1 + mBias[i1];
194 Объявляет — Real adj0 = ((Real)2)*dt / (this->mTime[i2] - this->mTime[i0]);
195 Объявляет — Real out0 = ((Real)0.5)*adj0*oneMinusT0*onePlusC0*onePlusB0;
196 Объявляет — Real out1 = ((Real)0.5)*adj0*oneMinusT0*oneMinusC0*oneMinusB0;
199 Объявляет — Vector<N, Real> tOut = out1*diff + out0*(mPoints[i1] - mPoints[i0]);
202 Объявляет — Real oneMinusT1 = (Real)1 - mTension[i2];
203 Объявляет — Real oneMinusC1 = (Real)1 - mContinuity[i2];
204 Объявляет — Real onePlusC1 = (Real)1 + mContinuity[i2];
205 Объявляет — Real oneMinusB1 = (Real)1 - mBias[i2];
206 Объявляет — Real onePlusB1 = (Real)1 + mBias[i2];
207 Объявляет — Real adj1 = ((Real)2)*dt / (this->mTime[i3] - this->mTime[i1]);
208 Объявляет — Real in0 = ((Real)0.5)*adj1*oneMinusT1*oneMinusC1*onePlusB1;
209 Объявляет — Real in1 = ((Real)0.5)*adj1*oneMinusT1*onePlusC1*oneMinusB1;
212 Объявляет — Vector<N, Real> tIn = in1*(mPoints[i3] - mPoints[i2]) + in0*diff;
214 Записывает в mA[i1] значение mPoints[i1]
215 Записывает в mB[i1] значение tOut
216 Записывает в mC[i1] значение ((Real)3)*diff - ((Real)2)*tOut - tIn
217 Записывает в mD[i1] значение ((Real)-2)*diff + tOut + tIn
```

<a id="sym-645166"></a>

## gte::TCBSplineCurve::GetKeyInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTCBSplineCurve.h, строка 221 · function

```
void gte::TCBSplineCurve::GetKeyInfo(Real t,int & key,Real & dt) const
```

AST · строки 221–246

```
223 Объявляет — int numSegments = static_cast<int>(mA.size());
224 Если (t <= this->mTime[0])
226   Записывает в key значение 0
227   Записывает в dt значение (Real)0
229 Иначе
229   Если (t >= this->mTime[numSegments])
231     Записывает в key значение numSegments - 1
232     Записывает в dt значение this->mTime[numSegments] - this->mTime[numSegments - 1]
234   Иначе
236     Цикл — for (int i = 0; i < numSegments; ++i)
238       Если (t < this->mTime[i + 1])
240         Записывает в key значение i
241         Записывает в dt значение t - this->mTime[i]
242         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-645167"></a>

## gte::TIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTIQuery.h, строка 30 · prototype

```
Result gte::TIQuery::operator ()(Type0 const & primitive0,Type1 const & primitive1)
```

Реализация для этой записи пока не установлена.

<a id="sym-645168"></a>

## TSManifoldMesh::~TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 14 · function

```
TSManifoldMesh::~TSManifoldMesh()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-645169"></a>

## TSManifoldMesh::TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 18 · function

```
TSManifoldMesh::TSManifoldMesh(TCreator tCreator,SCreator sCreator)
```

AST · строки 18–24

```
19 Инициализирует — : mTCreator(tCreator ? tCreator : CreateTriangle), mSCreator(sCreator ? sCreator : CreateTetrahedron), mAssertOnNonmanifoldInsertion(true)
23 Пустое тело функции.
```

<a id="sym-645170"></a>

## TSManifoldMesh::TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 26 · function

```
TSManifoldMesh::TSManifoldMesh(TSManifoldMesh const & mesh)
```

AST · строки 26–29

```
28 Записывает в *this значение mesh
```

<a id="sym-645171"></a>

## TSManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 31 · function

```
TSManifoldMesh & TSManifoldMesh::operator =(TSManifoldMesh const & mesh)
```

Границы Ctags · строки 31–44

```
33 Вызывает Clear()
35 Записывает в mTCreator значение mesh.mTCreator
36 Записывает в mSCreator значение mesh.mSCreator
37 Записывает в mAssertOnNonmanifoldInsertion значение mesh.mAssertOnNonmanifoldInsertion
38 Перебор — for (auto const& element : mesh.mSMap)
40   Вызывает Insert(element.first.V[0], element.first.V[1], element.first.V[2], element.first.V[3])
43 Возвращает *this
```

<a id="sym-645172"></a>

## TSManifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 46 · function

```
TSManifoldMesh::TMap const & TSManifoldMesh::GetTriangles() const
```

Границы Ctags · строки 46–49

```
48 Возвращает mTMap
```

<a id="sym-645173"></a>

## TSManifoldMesh::GetTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 51 · function

```
TSManifoldMesh::SMap const & TSManifoldMesh::GetTetrahedra() const
```

Границы Ctags · строки 51–54

```
53 Возвращает mSMap
```

<a id="sym-645174"></a>

## TSManifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 56 · function

```
std::shared_ptr<TSManifoldMesh::Triangle> TSManifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

AST · строки 56–59

```
58 Возвращает std::make_shared<Triangle>(v0, v1, v2)
```

<a id="sym-645175"></a>

## TSManifoldMesh::CreateTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 61 · function

```
std::shared_ptr<TSManifoldMesh::Tetrahedron> TSManifoldMesh::CreateTetrahedron(int v0,int v1,int v2,int v3)
```

AST · строки 61–64

```
63 Возвращает std::make_shared<Tetrahedron>(v0, v1, v2, v3)
```

<a id="sym-645176"></a>

## TSManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 66 · function

```
void TSManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

Выполняет присваивание mAssertOnNonmanifoldInsertion из doAssert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в mAssertOnNonmanifoldInsertion значение doAssert
```

<a id="sym-645177"></a>

## TSManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 71 · function

```
std::shared_ptr<TSManifoldMesh::Tetrahedron> TSManifoldMesh::Insert(int v0,int v1,int v2,int v3)
```

AST · строки 71–146

```
73 Объявляет — TetrahedronKey<true> skey(v0, v1, v2, v3);
74 Если (mSMap.find(skey) != mSMap.end())
78   Возвращает nullptr
82 Объявляет — std::shared_ptr<Tetrahedron> tetra = mSCreator(v0, v1, v2, v3);
83 Записывает в mSMap[skey] значение tetra
86 Цикл — for (int i = 0; i < 4; ++i)
88   Объявляет — auto opposite = TetrahedronKey<true>::oppositeFace[i];
89   Объявляет — TriangleKey<false> tkey(tetra->V[opposite[0]], tetra->V[opposite[1]], tetra->V[opposite[2]]);
90   Объявляет — std::shared_ptr<Triangle> face;
91   Объявляет — auto titer = mTMap.find(tkey);
92   Если (titer == mTMap.end())
95     Записывает в face значение mTCreator(tetra->V[opposite[0]], tetra->V[opposite[1]], tetra->V[opposite[2]])
96     Записывает в mTMap[tkey] значение face
99     Записывает в face->T[0] значение tetra
100     Записывает в tetra->T[i] значение face
102   Иначе
105     Записывает в face значение titer->second
106     Если (!face)
108       Вызывает LogError("Unexpected condition.")
109       Возвращает nullptr
113     Если (face->T[1].lock())
115       Если (mAssertOnNonmanifoldInsertion)
117         Вызывает LogInformation("The mesh must be manifold.")
119       Возвращает nullptr
121     Записывает в face->T[1] значение tetra
124     Объявляет — auto adjacent = face->T[0].lock();
125     Если (!adjacent)
127       Вызывает LogError("Unexpected condition.")
128       Возвращает nullptr
130     Цикл — for (int j = 0; j < 4; ++j)
132       Если (adjacent->T[j].lock() == face)
134         Записывает в adjacent->S[j] значение tetra
135         Выходит из ближайшего цикла или switch — break;
140     Записывает в tetra->T[i] значение face
141     Записывает в tetra->S[i] значение adjacent
145 Возвращает tetra
```

<a id="sym-645178"></a>

## TSManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 148 · function

```
bool TSManifoldMesh::Remove(int v0,int v1,int v2,int v3)
```

AST · строки 148–213

```
150 Объявляет — TetrahedronKey<true> skey(v0, v1, v2, v3);
151 Объявляет — auto siter = mSMap.find(skey);
152 Если (siter == mSMap.end())
155   Возвращает false
159 Объявляет — std::shared_ptr<Tetrahedron> tetra = siter->second;
162 Цикл — for (int i = 0; i < 4; ++i)
165   Объявляет — auto face = tetra->T[i].lock();
166   Если (!face)
169     Вызывает LogError("Unexpected condition.")
170     Возвращает false
173   Если (face->T[0].lock() == tetra)
176     Записывает в face->T[0] значение face->T[1]
177     Вызывает face->T[1].reset()
179   Иначе
179     Если (face->T[1].lock() == tetra)
181       Вызывает face->T[1].reset()
183     Иначе
185       Вызывает LogError("Unexpected condition.")
186       Возвращает false
190   Если (!face->T[0].lock() && !face->T[1].lock())
192     Объявляет — TriangleKey<false> tkey(face->V[0], face->V[1], face->V[2]);
193     Вызывает mTMap.erase(tkey)
197   Объявляет — auto adjacent = tetra->S[i].lock();
198   Если (adjacent)
200     Цикл — for (int j = 0; j < 4; ++j)
202       Если (adjacent->S[j].lock() == tetra)
204         Вызывает adjacent->S[j].reset()
205         Выходит из ближайшего цикла или switch — break;
211 Вызывает mSMap.erase(skey)
212 Возвращает true
```

<a id="sym-645179"></a>

## TSManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 215 · function

```
void TSManifoldMesh::Clear()
```

AST · строки 215–219

```
217 Вызывает mTMap.clear()
218 Вызывает mSMap.clear()
```

<a id="sym-645180"></a>

## TSManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 221 · function

```
bool TSManifoldMesh::IsClosed() const
```

AST · строки 221–232

```
223 Перебор — for (auto const& element : mSMap)
225   Объявляет — auto tri = element.second;
226   Если (!tri->S[0].lock() || !tri->S[1].lock())
228     Возвращает false
231 Возвращает true
```

<a id="sym-645181"></a>

## TSManifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 234 · function

```
TSManifoldMesh::Triangle::~Triangle()
```

Границы Ctags · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-645182"></a>

## TSManifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 238 · function

```
TSManifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Границы Ctags · строки 238–243

```
240 Записывает в V[0] значение v0
241 Записывает в V[1] значение v1
242 Записывает в V[2] значение v2
```

<a id="sym-645183"></a>

## TSManifoldMesh::Tetrahedron::~Tetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 245 · function

```
TSManifoldMesh::Tetrahedron::~Tetrahedron()
```

Границы Ctags · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-645184"></a>

## TSManifoldMesh::Tetrahedron::Tetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.cpp, строка 249 · function

```
TSManifoldMesh::Tetrahedron::Tetrahedron(int v0,int v1,int v2,int v3)
```

Границы Ctags · строки 249–255

```
251 Записывает в V[0] значение v0
252 Записывает в V[1] значение v1
253 Записывает в V[2] значение v2
254 Записывает в V[3] значение v3
```

<a id="sym-645185"></a>

## gte::TSManifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 35 · prototype

```
gte::TSManifoldMesh::Triangle::~Triangle()
```

Реализация для этой записи пока не установлена.

<a id="sym-645186"></a>

## gte::TSManifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 36 · prototype

```
gte::TSManifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-645187"></a>

## gte::TSManifoldMesh::Tetrahedron::~Tetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 49 · prototype

```
gte::TSManifoldMesh::Tetrahedron::~Tetrahedron()
```

[Разбор связанной реализации](symbols-0646.md#sym-645183)

<a id="sym-645188"></a>

## gte::TSManifoldMesh::Tetrahedron::Tetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 50 · prototype

```
gte::TSManifoldMesh::Tetrahedron::Tetrahedron(int v0,int v1,int v2,int v3)
```

[Разбор связанной реализации](symbols-0646.md#sym-645184)

<a id="sym-645189"></a>

## gte::TSManifoldMesh::~TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 70 · prototype

```
gte::TSManifoldMesh::~TSManifoldMesh()
```

[Разбор связанной реализации](symbols-0646.md#sym-645168)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-645190"></a>

## gte::TSManifoldMesh::TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 71 · prototype

```
gte::TSManifoldMesh::TSManifoldMesh(TCreator tCreator=nullptr,SCreator sCreator=nullptr)
```

[Разбор связанной реализации](symbols-0646.md#sym-645169)

<a id="sym-645191"></a>

## gte::TSManifoldMesh::TSManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 78 · prototype

```
gte::TSManifoldMesh::TSManifoldMesh(TSManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645170)

Комментарий исходника

```
Support for a deep copy of the mesh.  The mTMap and mSMap objects have
dynamically allocated memory for triangles and tetrahedra.  A shallow
copy of the pointers to this memory is problematic.  Allowing sharing,
say, via std::shared_ptr, is an option but not really the intent of
copying the mesh graph.
```

<a id="sym-645192"></a>

## gte::TSManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 79 · prototype

```
TSManifoldMesh & gte::TSManifoldMesh::operator =(TSManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645171)

<a id="sym-645193"></a>

## gte::TSManifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 82 · prototype

```
TMap const & gte::TSManifoldMesh::GetTriangles() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645172)

Комментарий исходника

```
Member access.
```

<a id="sym-645194"></a>

## gte::TSManifoldMesh::GetTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 83 · prototype

```
SMap const & gte::TSManifoldMesh::GetTetrahedra() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645173)

<a id="sym-645195"></a>

## gte::TSManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 89 · prototype

```
void gte::TSManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

[Разбор связанной реализации](symbols-0646.md#sym-645176)

Комментарий исходника

```
If the insertion of a tetrahedron fails because the mesh would become
nonmanifold, the default behavior is to trigger a LogError message.
You can disable this behavior in situations where you want the Logger
system on but you want to continue gracefully without an assertion.
```

<a id="sym-645196"></a>

## gte::TSManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 95 · prototype

```
std::shared_ptr<Tetrahedron> gte::TSManifoldMesh::Insert(int v0,int v1,int v2,int v3)
```

Комментарий исходника

```
If <v0,v1,v2,v3> is not in the mesh, a Tetrahedron object is created
and returned; otherwise, <v0,v1,v2,v3> is in the mesh and nullptr is
returned.  If the insertion leads to a nonmanifold mesh, the call
fails with a nullptr returned.
```

<a id="sym-645197"></a>

## gte::TSManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 99 · prototype

```
bool gte::TSManifoldMesh::Remove(int v0,int v1,int v2,int v3)
```

[Разбор связанной реализации](symbols-0646.md#sym-645178)

Комментарий исходника

```
If <v0,v1,v2,v3> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1,v2,v3> is not in the mesh and 'false' is returned.
```

<a id="sym-645198"></a>

## gte::TSManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 102 · prototype

```
void gte::TSManifoldMesh::Clear()
```

[Разбор связанной реализации](symbols-0646.md#sym-645179)

Комментарий исходника

```
Destroy the triangles and tetrahedra to obtain an empty mesh.
```

<a id="sym-645199"></a>

## gte::TSManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 105 · prototype

```
bool gte::TSManifoldMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645180)

Комментарий исходника

```
A manifold mesh is closed if each face is shared twice.
```

<a id="sym-645200"></a>

## gte::TSManifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 109 · prototype

```
std::shared_ptr<Triangle> gte::TSManifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

Комментарий исходника

```
The triangle data and default triangle creation.
```

<a id="sym-645201"></a>

## gte::TSManifoldMesh::CreateTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTSManifoldMesh.h, строка 114 · prototype

```
std::shared_ptr<Tetrahedron> gte::TSManifoldMesh::CreateTetrahedron(int v0,int v1,int v2,int v3)
```

Комментарий исходника

```
The tetrahedron data and default tetrahedron creation.
```

<a id="sym-645202"></a>

## gte::TanEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 29 · prototype

```
Real gte::TanEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645211)

Комментарий исходника

```
The input constraint is x in [-pi/4,pi/4].  For example,
float x; // in [-pi/4,pi/4]
float result = TanEstimate<float>::Degree<3>(x);
```

<a id="sym-645203"></a>

## gte::TanEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 41 · prototype

```
Real gte::TanEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645212)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used to
generate a value y in [-pi/2,pi/2].  If |y| <= pi/4, then the
polynomial is evaluated.  If y in (pi/4,pi/2), set z = y - pi/4
and use the identity
tan(y) = tan(z + pi/4) = [1 + tan(z)]/[1 - tan(z)]
Be careful when evaluating at y nearly pi/2, because tan(y)
becomes infinite.  For example,
float x;  // x any real number
float result = TanEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-645204"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 47 · prototype

```
Real gte::TanEstimate::Evaluate(degree<3>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645213)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-645205"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 48 · prototype

```
Real gte::TanEstimate::Evaluate(degree<5>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645214)

<a id="sym-645206"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 49 · prototype

```
Real gte::TanEstimate::Evaluate(degree<7>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645215)

<a id="sym-645207"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 50 · prototype

```
Real gte::TanEstimate::Evaluate(degree<9>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645216)

<a id="sym-645208"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 51 · prototype

```
Real gte::TanEstimate::Evaluate(degree<11>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645217)

<a id="sym-645209"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 52 · prototype

```
Real gte::TanEstimate::Evaluate(degree<13>,Real x)
```

[Разбор связанной реализации](symbols-0646.md#sym-645218)

<a id="sym-645210"></a>

## gte::TanEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 55 · prototype

```
void gte::TanEstimate::Reduce(Real x,Real & y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645219)

Комментарий исходника

```
Support for range reduction.
```

<a id="sym-645211"></a>

## gte::TanEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 61 · function

```
Real gte::TanEstimate::Degree(Real x)
```

AST · строки 61–64

```
63 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-645212"></a>

## gte::TanEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 68 · function

```
Real gte::TanEstimate::DegreeRR(Real x)
```

AST · строки 68–86

```
70 Объявляет — Real y;
71 Вызывает Reduce(x, y)
72 Если (std::abs(y) <= (Real)GTE_C_QUARTER_PI)
74   Возвращает Degree<D>(y)
76 Иначе
76   Если (y > (Real)GTE_C_QUARTER_PI)
78     Объявляет — Real poly = Degree<D>(y - (Real)GTE_C_QUARTER_PI);
79     Возвращает ((Real)1 + poly) / ((Real)1 - poly)
81   Иначе
83     Объявляет — Real poly = Degree<D>(y + (Real)GTE_C_QUARTER_PI);
84     Возвращает -((Real)1 - poly) / ((Real)1 + poly)
```

<a id="sym-645213"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 89 · function

```
Real gte::TanEstimate::Evaluate(degree<3>,Real x)
```

AST · строки 89–97

```
91 Объявляет — Real xsqr = x * x;
92 Объявляет — Real poly;
93 Записывает в poly значение (Real)GTE_C_TAN_DEG3_C1
94 Записывает в poly значение (Real)GTE_C_TAN_DEG3_C0 + poly * xsqr
95 Записывает в poly значение poly * x
96 Возвращает poly
```

<a id="sym-645214"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 100 · function

```
Real gte::TanEstimate::Evaluate(degree<5>,Real x)
```

AST · строки 100–109

```
102 Объявляет — Real xsqr = x * x;
103 Объявляет — Real poly;
104 Записывает в poly значение (Real)GTE_C_TAN_DEG5_C2
105 Записывает в poly значение (Real)GTE_C_TAN_DEG5_C1 + poly * xsqr
106 Записывает в poly значение (Real)GTE_C_TAN_DEG5_C0 + poly * xsqr
107 Записывает в poly значение poly * x
108 Возвращает poly
```

<a id="sym-645215"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 112 · function

```
Real gte::TanEstimate::Evaluate(degree<7>,Real x)
```

AST · строки 112–122

```
114 Объявляет — Real xsqr = x * x;
115 Объявляет — Real poly;
116 Записывает в poly значение (Real)GTE_C_TAN_DEG7_C3
117 Записывает в poly значение (Real)GTE_C_TAN_DEG7_C2 + poly * xsqr
118 Записывает в poly значение (Real)GTE_C_TAN_DEG7_C1 + poly * xsqr
119 Записывает в poly значение (Real)GTE_C_TAN_DEG7_C0 + poly * xsqr
120 Записывает в poly значение poly * x
121 Возвращает poly
```

<a id="sym-645216"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 125 · function

```
Real gte::TanEstimate::Evaluate(degree<9>,Real x)
```

AST · строки 125–136

```
127 Объявляет — Real xsqr = x * x;
128 Объявляет — Real poly;
129 Записывает в poly значение (Real)GTE_C_TAN_DEG9_C4
130 Записывает в poly значение (Real)GTE_C_TAN_DEG9_C3 + poly * xsqr
131 Записывает в poly значение (Real)GTE_C_TAN_DEG9_C2 + poly * xsqr
132 Записывает в poly значение (Real)GTE_C_TAN_DEG9_C1 + poly * xsqr
133 Записывает в poly значение (Real)GTE_C_TAN_DEG9_C0 + poly * xsqr
134 Записывает в poly значение poly * x
135 Возвращает poly
```

<a id="sym-645217"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 139 · function

```
Real gte::TanEstimate::Evaluate(degree<11>,Real x)
```

AST · строки 139–151

```
141 Объявляет — Real xsqr = x * x;
142 Объявляет — Real poly;
143 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C5
144 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C4 + poly * xsqr
145 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C3 + poly * xsqr
146 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C2 + poly * xsqr
147 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C1 + poly * xsqr
148 Записывает в poly значение (Real)GTE_C_TAN_DEG11_C0 + poly * xsqr
149 Записывает в poly значение poly * x
150 Возвращает poly
```

<a id="sym-645218"></a>

## gte::TanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 154 · function

```
Real gte::TanEstimate::Evaluate(degree<13>,Real x)
```

AST · строки 154–167

```
156 Объявляет — Real xsqr = x * x;
157 Объявляет — Real poly;
158 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C6
159 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C5 + poly * xsqr
160 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C4 + poly * xsqr
161 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C3 + poly * xsqr
162 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C2 + poly * xsqr
163 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C1 + poly * xsqr
164 Записывает в poly значение (Real)GTE_C_TAN_DEG13_C0 + poly * xsqr
165 Записывает в poly значение poly * x
166 Возвращает poly
```

<a id="sym-645219"></a>

## gte::TanEstimate::Reduce

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTanEstimate.h, строка 170 · function

```
void gte::TanEstimate::Reduce(Real x,Real & y)
```

AST · строки 170–184

```
173 Записывает в y значение std::fmod(x, (Real)GTE_C_PI)
176 Если (y > (Real)GTE_C_HALF_PI)
178   Обновляет y операцией -= с (Real)GTE_C_PI
180 Иначе
180   Если (y < (Real)-GTE_C_HALF_PI)
182     Обновляет y операцией += с (Real)GTE_C_PI
```

<a id="sym-645220"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 31 · prototype

```
gte::Tetrahedron3::Tetrahedron3()
```

[Разбор связанной реализации](symbols-0646.md#sym-645231)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the
vertices to (0,0,0), (1,0,0), (0,1,0), and (0,0,1).
```

<a id="sym-645221"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 32 · prototype

```
gte::Tetrahedron3::Tetrahedron3(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3)
```

[Разбор связанной реализации](symbols-0646.md#sym-645232)

<a id="sym-645222"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 34 · prototype

```
gte::Tetrahedron3::Tetrahedron3(Vector3<Real> const inV[4])
```

[Разбор связанной реализации](symbols-0646.md#sym-645233)

<a id="sym-645223"></a>

## gte::Tetrahedron3::GetFaceIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 38 · prototype

```
void gte::Tetrahedron3::GetFaceIndices(int face,int index[3]) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645234)

Комментарий исходника

```
Get the vertex indices for the specified face.  The input 'face' must
be in {0,1,2,3}.
```

<a id="sym-645224"></a>

## gte::Tetrahedron3::GetPlanes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 43 · prototype

```
void gte::Tetrahedron3::GetPlanes(Plane3<Real> plane[4]) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645235)

Комментарий исходника

```
Construct the planes of the faces.  The planes have outer pointing
normal vectors.  The plane indexing is the same as the face indexing
mentioned previously.
```

<a id="sym-645225"></a>

## gte::Tetrahedron3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 50 · prototype

```
bool gte::Tetrahedron3::operator ==(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645236)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-645226"></a>

## gte::Tetrahedron3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 51 · prototype

```
bool gte::Tetrahedron3::operator !=(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645237)

<a id="sym-645227"></a>

## gte::Tetrahedron3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 52 · prototype

```
bool gte::Tetrahedron3::operator <(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645238)

<a id="sym-645228"></a>

## gte::Tetrahedron3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 53 · prototype

```
bool gte::Tetrahedron3::operator <=(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645239)

<a id="sym-645229"></a>

## gte::Tetrahedron3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 54 · prototype

```
bool gte::Tetrahedron3::operator >(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645240)

<a id="sym-645230"></a>

## gte::Tetrahedron3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 55 · prototype

```
bool gte::Tetrahedron3::operator >=(Tetrahedron3 const & tetrahedron) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645241)

<a id="sym-645231"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 60 · function

```
gte::Tetrahedron3::Tetrahedron3()
```

AST · строки 60–66

```
62 Записывает в v[0] значение Vector3<Real>::Zero()
63 Записывает в v[1] значение Vector3<Real>::Unit(0)
64 Записывает в v[2] значение Vector3<Real>::Unit(1)
65 Записывает в v[3] значение Vector3<Real>::Unit(2)
```

<a id="sym-645232"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 69 · function

```
gte::Tetrahedron3::Tetrahedron3(Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3)
```

AST · строки 69–76

```
72 Записывает в v[0] значение v0
73 Записывает в v[1] значение v1
74 Записывает в v[2] значение v2
75 Записывает в v[3] значение v3
```

<a id="sym-645233"></a>

## gte::Tetrahedron3::Tetrahedron3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 79 · function

```
gte::Tetrahedron3::Tetrahedron3(Vector3<Real> const inV[4])
```

AST · строки 79–85

```
81 Цикл — for (int i = 0; i < 4; ++i)
83   Записывает в v[i] значение inV[i]
```

<a id="sym-645234"></a>

## gte::Tetrahedron3::GetFaceIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 88 · function

```
void gte::Tetrahedron3::GetFaceIndices(int face,int index[3]) const
```

AST · строки 88–115

```
91 Если (face == 0)
93   Записывает в index[0] значение 0
94   Записывает в index[1] значение 2
95   Записывает в index[2] значение 1
97 Иначе
97   Если (face == 1)
99     Записывает в index[0] значение 0
100     Записывает в index[1] значение 1
101     Записывает в index[2] значение 3
103   Иначе
103     Если (face == 2)
105       Записывает в index[0] значение 0
106       Записывает в index[1] значение 3
107       Записывает в index[2] значение 2
109     Иначе
111       Записывает в index[0] значение 1
112       Записывает в index[1] значение 2
113       Записывает в index[2] значение 3
```

<a id="sym-645235"></a>

## gte::Tetrahedron3::GetPlanes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 118 · function

```
void gte::Tetrahedron3::GetPlanes(Plane3<Real> plane[4]) const
```

AST · строки 118–145

```
120 Объявляет — Vector3<Real> edge10 = v[1] - v[0];
121 Объявляет — Vector3<Real> edge20 = v[2] - v[0];
122 Объявляет — Vector3<Real> edge30 = v[3] - v[0];
123 Объявляет — Vector3<Real> edge21 = v[2] - v[1];
124 Объявляет — Vector3<Real> edge31 = v[3] - v[1];
126 Записывает в plane[0].normal значение UnitCross(edge20, edge10)
127 Записывает в plane[1].normal значение UnitCross(edge10, edge30)
128 Записывает в plane[2].normal значение UnitCross(edge30, edge20)
129 Записывает в plane[3].normal значение UnitCross(edge21, edge31)
131 Объявляет — Real det = Dot(edge10, plane[3].normal);
132 Если (det < (Real)0)
135   Цикл — for (int i = 0; i < 4; ++i)
137     Записывает в plane[i].normal значение -plane[i].normal
141 Цикл — for (int i = 0; i < 4; ++i)
143   Записывает в plane[i].constant значение Dot(v[i], plane[i].normal)
```

<a id="sym-645236"></a>

## gte::Tetrahedron3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 148 · function

```
bool gte::Tetrahedron3::operator ==(Tetrahedron3 const & tetrahedron) const
```

AST · строки 148–154

```
150 Возвращает v[0] == tetrahedron.v[0] && v[1] == tetrahedron.v[1] && v[2] == tetrahedron.v[2] && v[3] == tetrahedron.v[3]
```

<a id="sym-645237"></a>

## gte::Tetrahedron3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 157 · function

```
bool gte::Tetrahedron3::operator !=(Tetrahedron3 const & tetrahedron) const
```

AST · строки 157–160

```
159 Возвращает !operator==(tetrahedron)
```

<a id="sym-645238"></a>

## gte::Tetrahedron3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 163 · function

```
bool gte::Tetrahedron3::operator <(Tetrahedron3 const & tetrahedron) const
```

AST · строки 163–179

```
165 Цикл — for (int i = 0; i < 4; ++i)
167   Если (v[i] < tetrahedron.v[i])
169     Возвращает true
172   Если (v[i] > tetrahedron.v[i])
174     Возвращает false
178 Возвращает false
```

<a id="sym-645239"></a>

## gte::Tetrahedron3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 182 · function

```
bool gte::Tetrahedron3::operator <=(Tetrahedron3 const & tetrahedron) const
```

AST · строки 182–185

```
184 Возвращает operator<(tetrahedron) || operator==(tetrahedron)
```

<a id="sym-645240"></a>

## gte::Tetrahedron3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 188 · function

```
bool gte::Tetrahedron3::operator >(Tetrahedron3 const & tetrahedron) const
```

AST · строки 188–191

```
190 Возвращает !operator<=(tetrahedron)
```

<a id="sym-645241"></a>

## gte::Tetrahedron3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedron3.h, строка 194 · function

```
bool gte::Tetrahedron3::operator >=(Tetrahedron3 const & tetrahedron) const
```

AST · строки 194–197

```
196 Возвращает !operator<(tetrahedron)
```

<a id="sym-645242"></a>

## __anondbd2b3330111::Permute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.cpp, строка 14 · function

```
void __anondbd2b3330111::Permute(int u0,int u1,int u2,int V[4])
```

AST · строки 14–53

```
19 Если (u0 < u1)
21   Если (u0 < u2)
24     Записывает в V[1] значение u0
25     Записывает в V[2] значение u1
26     Записывает в V[3] значение u2
28   Иначе
31     Записывает в V[1] значение u2
32     Записывает в V[2] значение u0
33     Записывает в V[3] значение u1
36 Иначе
38   Если (u1 < u2)
41     Записывает в V[1] значение u1
42     Записывает в V[2] значение u2
43     Записывает в V[3] значение u0
45   Иначе
48     Записывает в V[1] значение u2
49     Записывает в V[2] значение u0
50     Записывает в V[3] значение u1
```

<a id="sym-645243"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.cpp, строка 69 · function

```
gte::TetrahedronKey::TetrahedronKey()
```

AST · строки 69–75

```
71 Записывает в V[0] значение -1
72 Записывает в V[1] значение -1
73 Записывает в V[2] значение -1
74 Записывает в V[3] значение -1
```

<a id="sym-645244"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.cpp, строка 78 · function

```
gte::TetrahedronKey::TetrahedronKey(int v0,int v1,int v2,int v3)
```

AST · строки 78–114

```
80 Объявляет — int imin = 0;
81 Записывает в V[0] значение v0
82 Если (v1 < V[0])
84   Записывает в V[0] значение v1
85   Записывает в imin значение 1
87 Если (v2 < V[0])
89   Записывает в V[0] значение v2
90   Записывает в imin значение 2
92 Если (v3 < V[0])
94   Записывает в V[0] значение v3
95   Записывает в imin значение 3
98 Если (imin == 0)
100   Вызывает Permute(v1, v2, v3, V)
102 Иначе
102   Если (imin == 1)
104     Вызывает Permute(v0, v3, v2, V)
106   Иначе
106     Если (imin == 2)
108       Вызывает Permute(v0, v1, v3, V)
110     Иначе
112       Вызывает Permute(v0, v2, v1, V)
```

<a id="sym-645245"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.cpp, строка 128 · function

```
gte::TetrahedronKey::TetrahedronKey()
```

AST · строки 128–134

```
130 Записывает в V[0] значение -1
131 Записывает в V[1] значение -1
132 Записывает в V[2] значение -1
133 Записывает в V[3] значение -1
```

<a id="sym-645246"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.cpp, строка 137 · function

```
gte::TetrahedronKey::TetrahedronKey(int v0,int v1,int v2,int v3)
```

AST · строки 137–144

```
139 Записывает в V[0] значение v0
140 Записывает в V[1] значение v1
141 Записывает в V[2] значение v2
142 Записывает в V[3] значение v3
143 Вызывает std::sort(&V[0], &V[4])
```

<a id="sym-645247"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.h, строка 37 · prototype

```
gte::TetrahedronKey::TetrahedronKey()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0646.md#sym-645243) · [вариант 2](symbols-0646.md#sym-645245)

Комментарий исходника

```
An ordered tetrahedron has V[0] = min(v0,v1,v2,v3).  Let {u1,u2,u3}
be the set of inputs excluding the one assigned to V[0] and define
V[1] = min(u1,u2,u3).  Choose (V[1],V[2],V[3]) to be a permutation
of (u1,u2,u3) so that the final storage is one of
(v0,v1,v2,v3), (v0,v2,v3,v1), (v0,v3,v1,v2)
(v1,v3,v2,v0), (v1,v2,v0,v3), (v1,v0,v3,v2)
(v2,v3,v0,v1), (v2,v0,v1,v3), (v2,v1,v3,v0)
(v3,v1,v0,v2), (v3,v0,v2,v1), (v3,v2,v1,v0)
The idea is that if v0 corresponds to (1,0,0,0), v1 corresponds to
(0,1,0,0), v2 corresponds to (0,0,1,0), and v3 corresponds to
(0,0,0,1), the ordering (v0,v1,v2,v3) corresponds to the 4x4
identity matrix I; the rows are the specified 4-tuples.  The
permutation (V[0],V[1],V[2],V[3]) induces a permutation of the rows
of the identity matrix to form a permutation matrix P with det(P)
= 1 = det(I).

An unordered tetrahedron stores a permutation of (v0,v1,v2,v3) so
that V[0] < V[1] < V[2] < V[3].
```

<a id="sym-645248"></a>

## gte::TetrahedronKey::TetrahedronKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTetrahedronKey.h, строка 38 · prototype

```
gte::TetrahedronKey::TetrahedronKey(int v0,int v1,int v2,int v3)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0646.md#sym-645244) · [вариант 2](symbols-0646.md#sym-645246)

<a id="sym-645249"></a>

## gte::Torus3::Torus3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 55 · prototype

```
gte::Torus3::Torus3()
```

[Разбор связанной реализации](symbols-0646.md#sym-645259)

Комментарий исходника

```
Construction and destruction.  The default constructor sets center to
(0,0,0), direction0 to (1,0,0), direction1 to (0,1,0), normal to
(0,0,1), radius0 to 2, and radius1 to 1.
```

<a id="sym-645250"></a>

## gte::Torus3::Torus3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 56 · prototype

```
gte::Torus3::Torus3(Vector3<Real> const & inCenter,Vector3<Real> const & inDirection0,Vector3<Real> const & inDirection1,Vector3<Real> const & inNormal,Real inRadius0,Real inRadius1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645260)

<a id="sym-645251"></a>

## gte::Torus3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 66 · prototype

```
void gte::Torus3::Evaluate(Real u,Real v,unsigned int maxOrder,Vector3<Real> values[6]) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645261)

Комментарий исходника

```
Evaluation of the surface.  The function supports derivative
calculation through order 2; that is, maxOrder <= 2 is required.  If
you want only the position, pass in maxOrder of 0.  If you want the
position and first-order derivatives, pass in maxOrder of 1, and so on.
The output 'values' are ordered as: position X; first-order derivatives
dX/du, dX/dv; second-order derivatives d2X/du2, d2X/dudv, d2X/dv2.
```

<a id="sym-645252"></a>

## gte::Torus3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 69 · prototype

```
void gte::Torus3::GetParameters(Vector3<Real> const & X,Real & u,Real & v) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645262)

Комментарий исходника

```
Reverse lookup of parameters from position.
```

<a id="sym-645253"></a>

## gte::Torus3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 76 · prototype

```
bool gte::Torus3::operator ==(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645263)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-645254"></a>

## gte::Torus3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 77 · prototype

```
bool gte::Torus3::operator !=(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645264)

<a id="sym-645255"></a>

## gte::Torus3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 78 · prototype

```
bool gte::Torus3::operator <(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645265)

<a id="sym-645256"></a>

## gte::Torus3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 79 · prototype

```
bool gte::Torus3::operator <=(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645266)

<a id="sym-645257"></a>

## gte::Torus3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 80 · prototype

```
bool gte::Torus3::operator >(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645267)

<a id="sym-645258"></a>

## gte::Torus3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 81 · prototype

```
bool gte::Torus3::operator >=(Torus3 const & torus) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645268)

<a id="sym-645259"></a>

## gte::Torus3::Torus3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 86 · function

```
gte::Torus3::Torus3()
```

AST · строки 86–95

```
87 Инициализирует — : center(Vector3<Real>::Zero()), direction0(Vector3<Real>::Unit(0)), direction1(Vector3<Real>::Unit(1)), normal(Vector3<Real>::Unit(2)), radius0((Real)2), radius1((Real)1)
94 Пустое тело функции.
```

<a id="sym-645260"></a>

## gte::Torus3::Torus3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 98 · function

```
gte::Torus3::Torus3(Vector3<Real> const & inCenter,Vector3<Real> const & inDirection0,Vector3<Real> const & inDirection1,Vector3<Real> const & inNormal,Real inRadius0,Real inRadius1)
```

AST · строки 98–109

```
101 Инициализирует — : center(inCenter), direction0(inDirection0), direction1(inDirection1), normal(inNormal), radius0(inRadius0), radius1(inRadius1)
108 Пустое тело функции.
```

<a id="sym-645261"></a>

## gte::Torus3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 112 · function

```
void gte::Torus3::Evaluate(Real u,Real v,unsigned int maxOrder,Vector3<Real> values[6]) const
```

AST · строки 112–149

```
116 Объявляет — Real csu = std::cos(u), snu = std::sin(u), csv = std::cos(v), snv = std::sin(v);
117 Объявляет — Real r1csv = radius1 * csv;
118 Объявляет — Real r1snv = radius1 * snv;
119 Объявляет — Real r0pr1csv = radius0 + r1csv;
120 Объявляет — Vector3<Real> combo0 = csu * direction0 + snu * direction1;
121 Объявляет — Vector3<Real> r0pr1csvcombo0 = r0pr1csv * combo0;
122 Объявляет — Vector3<Real> r1snvnormal = r1snv * normal;
123 Записывает в values[0] значение center + r0pr1csvcombo0 + r1snvnormal
125 Если (maxOrder >= 1)
128   Объявляет — Vector3<Real> combo1 = -snu * direction0 + csu * direction1;
129   Записывает в values[1] значение r0pr1csv * combo1
130   Записывает в values[2] значение -r1snv * combo0 + r1csv * normal
132   Если (maxOrder >= 2)
135     Записывает в values[3] значение -r0pr1csvcombo0
136     Записывает в values[4] значение -r1snv * combo1
137     Записывает в values[5] значение -r1csv * combo0 - r1snvnormal
139     Если (maxOrder >= 3)
142       Цикл — for (int i = 0; i < 6; ++i)
144         Записывает в values[i] значение Vector3<float>::Zero()
```

<a id="sym-645262"></a>

## gte::Torus3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 152 · function

```
void gte::Torus3::GetParameters(Vector3<Real> const & X,Real & u,Real & v) const
```

AST · строки 152–161

```
154 Объявляет — Vector3<Real> delta = X - center;
155 Объявляет — Real dot0 = Dot(direction0, delta);
156 Объявляет — Real dot1 = Dot(direction1, delta);
157 Объявляет — Real dot2 = Dot(normal, delta);
158 Объявляет — Real r1csv = std::sqrt(dot0 * dot0 + dot1 * dot1) - radius0;
159 Записывает в u значение std::atan2(dot1, dot0)
160 Записывает в v значение std::atan2(dot2, r1csv)
```

<a id="sym-645263"></a>

## gte::Torus3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 164 · function

```
bool gte::Torus3::operator ==(Torus3 const & torus) const
```

AST · строки 164–172

```
166 Возвращает center == torus.center && direction0 == torus.direction0 && direction1 == torus.direction1 && normal == torus.normal && radius0 == torus.radius0 && radius1 == torus.radius1
```

<a id="sym-645264"></a>

## gte::Torus3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 175 · function

```
bool gte::Torus3::operator !=(Torus3 const & torus) const
```

AST · строки 175–178

```
177 Возвращает !operator==(torus)
```

<a id="sym-645265"></a>

## gte::Torus3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 181 · function

```
bool gte::Torus3::operator <(Torus3 const & torus) const
```

AST · строки 181–234

```
183 Если (center < torus.center)
185   Возвращает true
188 Если (center > torus.center)
190   Возвращает false
193 Если (direction0 < torus.direction0)
195   Возвращает true
198 Если (direction0 > torus.direction0)
200   Возвращает false
203 Если (direction1 < torus.direction1)
205   Возвращает true
208 Если (direction1 > torus.direction1)
210   Возвращает false
213 Если (normal < torus.normal)
215   Возвращает true
218 Если (normal > torus.normal)
220   Возвращает false
223 Если (radius0 < torus.radius0)
225   Возвращает true
228 Если (radius0 > torus.radius0)
230   Возвращает false
233 Возвращает radius1 < torus.radius1
```

<a id="sym-645266"></a>

## gte::Torus3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 237 · function

```
bool gte::Torus3::operator <=(Torus3 const & torus) const
```

AST · строки 237–240

```
239 Возвращает operator<(torus) || operator==(torus)
```

<a id="sym-645267"></a>

## gte::Torus3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 243 · function

```
bool gte::Torus3::operator >(Torus3 const & torus) const
```

AST · строки 243–246

```
245 Возвращает !operator<=(torus)
```

<a id="sym-645268"></a>

## gte::Torus3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTorus3.h, строка 249 · function

```
bool gte::Torus3::operator >=(Torus3 const & torus) const
```

AST · строки 249–252

```
251 Возвращает !operator<(torus)
```

<a id="sym-645269"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 24 · prototype

```
gte::Triangle::Triangle()
```

[Разбор связанной реализации](symbols-0646.md#sym-645278)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the
vertices to (0,..,0), (1,0,...,0), and (0,1,0,...,0).
```

<a id="sym-645270"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 25 · prototype

```
gte::Triangle::Triangle(Vector<N,Real> const & v0,Vector<N,Real> const & v1,Vector<N,Real> const & v2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645279)

<a id="sym-645271"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 27 · prototype

```
gte::Triangle::Triangle(std::array<Vector<N,Real>,3> const & inV)
```

[Разбор связанной реализации](symbols-0646.md#sym-645280)

<a id="sym-645272"></a>

## gte::Triangle::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 34 · prototype

```
bool gte::Triangle::operator ==(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645281)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-645273"></a>

## gte::Triangle::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 35 · prototype

```
bool gte::Triangle::operator !=(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645282)

<a id="sym-645274"></a>

## gte::Triangle::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 36 · prototype

```
bool gte::Triangle::operator <(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645283)

<a id="sym-645275"></a>

## gte::Triangle::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 37 · prototype

```
bool gte::Triangle::operator <=(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645284)

<a id="sym-645276"></a>

## gte::Triangle::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 38 · prototype

```
bool gte::Triangle::operator >(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645285)

<a id="sym-645277"></a>

## gte::Triangle::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 39 · prototype

```
bool gte::Triangle::operator >=(Triangle const & triangle) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645286)

<a id="sym-645278"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 51 · function

```
gte::Triangle::Triangle()
```

AST · строки 51–56

```
53 Вызывает v[0].MakeZero()
54 Вызывает v[1].MakeUnit(0)
55 Вызывает v[2].MakeUnit(1)
```

<a id="sym-645279"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 59 · function

```
gte::Triangle::Triangle(Vector<N,Real> const & v0,Vector<N,Real> const & v1,Vector<N,Real> const & v2)
```

AST · строки 59–65

```
62 Записывает в v[0] значение v0
63 Записывает в v[1] значение v1
64 Записывает в v[2] значение v2
```

<a id="sym-645280"></a>

## gte::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 68 · function

```
gte::Triangle::Triangle(std::array<Vector<N,Real>,3> const & inV)
```

AST · строки 68–72

```
69 Инициализирует — : v(inV)
71 Пустое тело функции.
```

<a id="sym-645281"></a>

## gte::Triangle::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 75 · function

```
bool gte::Triangle::operator ==(Triangle const & triangle) const
```

Результат определяет оператор == для левого операнда v и правого операнда triangle.v.

AST · строки 75–78

```
77 Возвращает v == triangle.v
```

<a id="sym-645282"></a>

## gte::Triangle::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 81 · function

```
bool gte::Triangle::operator !=(Triangle const & triangle) const
```

AST · строки 81–84

```
83 Возвращает !operator==(triangle)
```

<a id="sym-645283"></a>

## gte::Triangle::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 87 · function

```
bool gte::Triangle::operator <(Triangle const & triangle) const
```

Результат определяет оператор < для левого операнда v и правого операнда triangle.v.

AST · строки 87–90

```
89 Возвращает v < triangle.v
```

<a id="sym-645284"></a>

## gte::Triangle::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 93 · function

```
bool gte::Triangle::operator <=(Triangle const & triangle) const
```

AST · строки 93–96

```
95 Возвращает operator<(triangle) || operator==(triangle)
```

<a id="sym-645285"></a>

## gte::Triangle::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 99 · function

```
bool gte::Triangle::operator >(Triangle const & triangle) const
```

AST · строки 99–102

```
101 Возвращает !operator<=(triangle)
```

<a id="sym-645286"></a>

## gte::Triangle::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangle.h, строка 105 · function

```
bool gte::Triangle::operator >=(Triangle const & triangle) const
```

AST · строки 105–108

```
107 Возвращает !operator<(triangle)
```

<a id="sym-645287"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 33 · prototype

```
gte::TriangleKey::TriangleKey()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0646.md#sym-645289) · [вариант 2](symbols-0646.md#sym-645291)

Комментарий исходника

```
An ordered triangle has V[0] = min(v0,v1,v2).  Choose
(V[0],V[1],V[2]) to be a permutation of (v0,v1,v2) so that the
final storage is one of
(v0,v1,v2), (v1,v2,v0), (v2,v0,v1)
The idea is that if v0 corresponds to (1,0,0), v1 corresponds to
(0,1,0), and v2 corresponds to (0,0,1), the ordering (v0,v1,v2)
corresponds to the 3x3 identity matrix I; the rows are the
specified 3-tuples.  The permutation (V[0],V[1],V[2]) induces a
permutation of the rows of the identity matrix to form a
permutation matrix P with det(P) = 1 = det(I).

An unordered triangle stores a permutation of (v0,v1,v2) so that
V[0] < V[1] < V[2].
```

<a id="sym-645288"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 34 · prototype

```
gte::TriangleKey::TriangleKey(int v0,int v1,int v2)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0646.md#sym-645290) · [вариант 2](symbols-0646.md#sym-645292)

<a id="sym-645289"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 39 · function

```
gte::TriangleKey::TriangleKey()
```

AST · строки 39–44

```
41 Записывает в V[0] значение -1
42 Записывает в V[1] значение -1
43 Записывает в V[2] значение -1
```

<a id="sym-645290"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 48 · function

```
gte::TriangleKey::TriangleKey(int v0,int v1,int v2)
```

AST · строки 48–84

```
50 Если (v0 < v1)
52   Если (v0 < v2)
55     Записывает в V[0] значение v0
56     Записывает в V[1] значение v1
57     Записывает в V[2] значение v2
59   Иначе
62     Записывает в V[0] значение v2
63     Записывает в V[1] значение v0
64     Записывает в V[2] значение v1
67 Иначе
69   Если (v1 < v2)
72     Записывает в V[0] значение v1
73     Записывает в V[1] значение v2
74     Записывает в V[2] значение v0
76   Иначе
79     Записывает в V[0] значение v2
80     Записывает в V[1] значение v0
81     Записывает в V[2] значение v1
```

<a id="sym-645291"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 88 · function

```
gte::TriangleKey::TriangleKey()
```

AST · строки 88–93

```
90 Записывает в V[0] значение -1
91 Записывает в V[1] значение -1
92 Записывает в V[2] значение -1
```

<a id="sym-645292"></a>

## gte::TriangleKey::TriangleKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangleKey.h, строка 97 · function

```
gte::TriangleKey::TriangleKey(int v0,int v1,int v2)
```

AST · строки 97–133

```
99 Если (v0 < v1)
101   Если (v0 < v2)
104     Записывает в V[0] значение v0
105     Записывает в V[1] значение std::min(v1, v2)
106     Записывает в V[2] значение std::max(v1, v2)
108   Иначе
111     Записывает в V[0] значение v2
112     Записывает в V[1] значение std::min(v0, v1)
113     Записывает в V[2] значение std::max(v0, v1)
116 Иначе
118   Если (v1 < v2)
121     Записывает в V[0] значение v1
122     Записывает в V[1] значение std::min(v2, v0)
123     Записывает в V[2] значение std::max(v2, v0)
125   Иначе
128     Записывает в V[0] значение v2
129     Записывает в V[1] значение std::min(v0, v1)
130     Записывает в V[2] значение std::max(v0, v1)
```

<a id="sym-645293"></a>

## gte::TriangulateCDT::TriangulateCDT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 46 · prototype

```
gte::TriangulateCDT::TriangulateCDT(int numPoints,Vector2<InputType> const * points)
```

[Разбор связанной реализации](symbols-0646.md#sym-645312)

Комментарий исходника

```
The class is a functor to support triangulating multiple polygons that
share vertices in a collection of points.  The interpretation of
'numPoints' and 'points' is described before each operator() function.
Preconditions are numPoints >= 3 and points is a nonnull pointer to an
array of at least numPoints elements.  If the preconditions are
satisfied, then operator() functions will return 'true'; otherwise,
they return 'false'.
```

<a id="sym-645294"></a>

## gte::TriangulateCDT::TriangulateCDT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 47 · prototype

```
gte::TriangulateCDT::TriangulateCDT(std::vector<Vector2<InputType>> const & points)
```

[Разбор связанной реализации](symbols-0646.md#sym-645313)

<a id="sym-645295"></a>

## gte::TriangulateCDT::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 50 · prototype

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetTriangles() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645314)

Комментарий исходника

```
The triangles of the polygon triangulation.
```

<a id="sym-645296"></a>

## gte::TriangulateCDT::GetOutsideTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 54 · prototype

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetOutsideTriangles() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645315)

Комментарий исходника

```
The triangles inside the convex hull of the points but outside the
triangulation.
```

<a id="sym-645297"></a>

## gte::TriangulateCDT::GetAllTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 57 · prototype

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetAllTriangles() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645316)

Комментарий исходника

```
The triangles of the convex hull of the inputs to the constructor.
```

<a id="sym-645298"></a>

## gte::TriangulateCDT::GetIsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 62 · prototype

```
std::vector<bool> const & gte::TriangulateCDT::GetIsInside() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645317)

Комментарий исходника

```
The classification of whether a triangle is part of the triangulation
or outside the triangulation.  These may be used in conjunction with
the array returned by GetAllTriangles().
```

<a id="sym-645299"></a>

## gte::TriangulateCDT::IsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 63 · prototype

```
bool gte::TriangulateCDT::IsInside(int triIndex) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645318)

<a id="sym-645300"></a>

## gte::TriangulateCDT::IsOutside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 64 · prototype

```
bool gte::TriangulateCDT::IsOutside(int triIndex) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645319)

<a id="sym-645301"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 73 · prototype

```
bool gte::TriangulateCDT::operator ()()
```

[Разбор связанной реализации](symbols-0646.md#sym-645320)

Комментарий исходника

```
The input 'points' represents an array of vertices for a simple
polygon. The vertices are points[0] through points[numPoints-1] and
are listed in counterclockwise order.
```

<a id="sym-645302"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 77 · prototype

```
bool gte::TriangulateCDT::operator ()(Polygon const & polygon)
```

[Разбор связанной реализации](symbols-0646.md#sym-645321)

Комментарий исходника

```
The input 'points' represents an array of vertices that contains the
vertices of a simple polygon.
```

<a id="sym-645303"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 82 · prototype

```
bool gte::TriangulateCDT::operator ()(Polygon const & outer,Polygon const & inner)
```

[Разбор связанной реализации](symbols-0646.md#sym-645322)

Комментарий исходника

```
The input 'points' is a shared array of vertices that contains the
vertices for two simple polygons, an outer polygon and an inner
polygon.  The inner polygon must be strictly inside the outer polygon.
```

<a id="sym-645304"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 88 · prototype

```
bool gte::TriangulateCDT::operator ()(Polygon const & outer,std::vector<Polygon> const & inners)
```

[Разбор связанной реализации](symbols-0646.md#sym-645323)

Комментарий исходника

```
The input 'points' is a shared array of vertices that contains the
vertices for multiple simple polygons, an outer polygon and one or more
inner polygons.  The inner polygons must be nonoverlapping and strictly
inside the outer polygon.
```

<a id="sym-645305"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 106 · prototype

```
bool gte::TriangulateCDT::operator ()(std::shared_ptr<Tree> const & tree)
```

[Разбор связанной реализации](symbols-0646.md#sym-645324)

Комментарий исходника

```
The input 'positions' is a shared array of vertices that contains the
vertices for multiple simple polygons in a tree of polygons.
```

<a id="sym-645306"></a>

## gte::TriangulateCDT::TriangulatePacked

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 116 · prototype

```
bool gte::TriangulateCDT::TriangulatePacked(int numPoints,Vector2<InputType> const * points,std::shared_ptr<Tree> const & tree,std::map<std::shared_ptr<Tree>,int> const & offsets)
```

[Разбор связанной реализации](symbols-0646.md#sym-645325)

Комментарий исходника

```
Triangulate the points referenced by an operator(...) query.  The
mAllTriangles and mIsInside are populated by this function, but the
indices of mAllTriangles are relative to the packed 'points'.  After
the call, the indices need to be mapped back to the original set
provided by the input arrays to operator(...).  The mTriangles and
mOutsideTriangles are generated after the call by examining
mAllTriangles and mIsInside.
```

<a id="sym-645307"></a>

## gte::TriangulateCDT::GetNumPointsAndOffsets

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 120 · prototype

```
int gte::TriangulateCDT::GetNumPointsAndOffsets(std::shared_ptr<Tree> const & tree,std::map<std::shared_ptr<Tree>,int> & offsets) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645326)

<a id="sym-645308"></a>

## gte::TriangulateCDT::PackPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 123 · prototype

```
void gte::TriangulateCDT::PackPoints(std::shared_ptr<Tree> const & tree,std::vector<Vector2<InputType>> & points)
```

[Разбор связанной реализации](symbols-0646.md#sym-645327)

<a id="sym-645309"></a>

## gte::TriangulateCDT::InsertEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 126 · prototype

```
bool gte::TriangulateCDT::InsertEdges(std::shared_ptr<Tree> const & tree)
```

[Разбор связанной реализации](symbols-0646.md#sym-645328)

<a id="sym-645310"></a>

## gte::TriangulateCDT::LookupIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 128 · prototype

```
void gte::TriangulateCDT::LookupIndex(std::shared_ptr<Tree> const & tree,int & v,std::map<std::shared_ptr<Tree>,int> const & offsets) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645329)

<a id="sym-645311"></a>

## gte::TriangulateCDT::IsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 131 · prototype

```
bool gte::TriangulateCDT::IsInside(std::shared_ptr<Tree> const & tree,Vector2<ComputeType> const * points,Vector2<ComputeType> const & test,std::map<std::shared_ptr<Tree>,int> const & offsets) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645330)

<a id="sym-645312"></a>

## gte::TriangulateCDT::TriangulateCDT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 151 · function

```
gte::TriangulateCDT::TriangulateCDT(int numPoints,Vector2<InputType> const * points)
```

AST · строки 151–165

```
152 Инициализирует — : mNumPoints(numPoints), mPoints(points)
156 Если (mNumPoints < 3 || !mPoints)
158   Вызывает LogError("Invalid input.")
159   Записывает в mNumPoints значение 0
160   Записывает в mPoints значение nullptr
```

<a id="sym-645313"></a>

## gte::TriangulateCDT::TriangulateCDT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 168 · function

```
gte::TriangulateCDT::TriangulateCDT(std::vector<Vector2<InputType>> const & points)
```

AST · строки 168–182

```
169 Инициализирует — : mNumPoints(static_cast<int>(points.size())), mPoints(points.data())
173 Если (mNumPoints < 3 || !mPoints)
175   Вызывает LogError("Invalid input.")
176   Записывает в mNumPoints значение 0
177   Записывает в mPoints значение nullptr
```

<a id="sym-645314"></a>

## gte::TriangulateCDT::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 185 · function

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetTriangles() const
```

Границы Ctags · строки 185–188

```
187 Возвращает mTriangles
```

<a id="sym-645315"></a>

## gte::TriangulateCDT::GetOutsideTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 191 · function

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetOutsideTriangles() const
```

Границы Ctags · строки 191–194

```
193 Возвращает mOutsideTriangles
```

<a id="sym-645316"></a>

## gte::TriangulateCDT::GetAllTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 197 · function

```
std::vector<std::array<int,3>> const & gte::TriangulateCDT::GetAllTriangles() const
```

Границы Ctags · строки 197–200

```
199 Возвращает mAllTriangles
```

<a id="sym-645317"></a>

## gte::TriangulateCDT::GetIsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 203 · function

```
std::vector<bool> const & gte::TriangulateCDT::GetIsInside() const
```

Границы Ctags · строки 203–206

```
205 Возвращает mIsInside
```

<a id="sym-645318"></a>

## gte::TriangulateCDT::IsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 209 · function

```
bool gte::TriangulateCDT::IsInside(int triIndex) const
```

AST · строки 209–219

```
211 Если (0 <= triIndex && triIndex < static_cast<int>(mIsInside.size()))
213   Возвращает mIsInside[triIndex]
215 Иначе
217   Возвращает false
```

<a id="sym-645319"></a>

## gte::TriangulateCDT::IsOutside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 222 · function

```
bool gte::TriangulateCDT::IsOutside(int triIndex) const
```

AST · строки 222–232

```
224 Если (0 <= triIndex && triIndex < static_cast<int>(mIsInside.size()))
226   Возвращает !mIsInside[triIndex]
228 Иначе
230   Возвращает false
```

<a id="sym-645320"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 235 · function

```
bool gte::TriangulateCDT::operator ()()
```

AST · строки 235–249

```
237 Если (mPoints)
239   Объявляет — std::shared_ptr<Tree> tree = std::make_shared<Tree>();
240   Вызывает tree->polygon.resize(mNumPoints)
241   Цикл — for (int i = 0; i < mNumPoints; ++i)
243     Записывает в tree->polygon[i] значение i
246   Возвращает operator()(tree)
248 Возвращает false
```

<a id="sym-645321"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 252 · function

```
bool gte::TriangulateCDT::operator ()(Polygon const & polygon)
```

AST · строки 252–262

```
254 Если (mPoints)
256   Объявляет — std::shared_ptr<Tree> tree = std::make_shared<Tree>();
257   Записывает в tree->polygon значение polygon
259   Возвращает operator()(tree)
261 Возвращает false
```

<a id="sym-645322"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 265 · function

```
bool gte::TriangulateCDT::operator ()(Polygon const & outer,Polygon const & inner)
```

AST · строки 265–280

```
267 Если (mPoints)
269   Объявляет — std::shared_ptr<Tree> otree = std::make_shared<Tree>();
270   Записывает в otree->polygon значение outer
271   Вызывает otree->child.resize(1)
273   Объявляет — std::shared_ptr<Tree> itree = std::make_shared<Tree>();
274   Записывает в itree->polygon значение inner
275   Записывает в otree->child[0] значение itree
277   Возвращает operator()(otree)
279 Возвращает false
```

<a id="sym-645323"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 283 · function

```
bool gte::TriangulateCDT::operator ()(Polygon const & outer,std::vector<Polygon> const & inners)
```

AST · строки 283–302

```
285 Если (mPoints)
287   Объявляет — std::shared_ptr<Tree> otree = std::make_shared<Tree>();
288   Записывает в otree->polygon значение outer
289   Вызывает otree->child.resize(inners.size())
291   Объявляет — std::vector<std::shared_ptr<Tree>> itree(inners.size());
292   Цикл — for (size_t i = 0; i < inners.size(); ++i)
294     Записывает в itree[i] значение std::make_shared<Tree>()
295     Записывает в itree[i]->polygon значение inners[i]
296     Записывает в otree->child[i] значение itree[i]
299   Возвращает operator()(otree)
301 Возвращает false
```

<a id="sym-645324"></a>

## gte::TriangulateCDT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 305 · function

```
bool gte::TriangulateCDT::operator ()(std::shared_ptr<Tree> const & tree)
```

AST · строки 305–339

```
307 Если (mPoints)
309   Объявляет — std::map<std::shared_ptr<Tree>, int> offsets;
310   Объявляет — int numPoints = GetNumPointsAndOffsets(tree, offsets);
311   Объявляет — std::vector<Vector2<InputType>> points(numPoints);
312   Вызывает PackPoints(tree, points)
314   Если (TriangulatePacked(numPoints, &points[0], tree, offsets))
316     Объявляет — int numTriangles = static_cast<int>(mAllTriangles.size());
317     Цикл — for (int t = 0; t < numTriangles; ++t)
319       Объявляет — auto& tri = mAllTriangles[t];
320       Цикл — for (int j = 0; j < 3; ++j)
322         Вызывает LookupIndex(tree, tri[j], offsets)
325       Если (mIsInside[t])
327         Вызывает mTriangles.push_back(tri)
329       Иначе
331         Вызывает mOutsideTriangles.push_back(tri)
334     Возвращает true
338 Возвращает false
```

<a id="sym-645325"></a>

## gte::TriangulateCDT::TriangulatePacked

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 342 · function

```
bool gte::TriangulateCDT::TriangulatePacked(int numPoints,Vector2<InputType> const * points,std::shared_ptr<Tree> const & tree,std::map<std::shared_ptr<Tree>,int> const & offsets)
```

AST · строки 342–371

```
346 Вызывает mTriangles.clear()
347 Вызывает mOutsideTriangles.clear()
348 Вызывает mAllTriangles.clear()
349 Вызывает mIsInside.clear()
351 Вызывает mConstrainedDelaunay(numPoints, points, static_cast<InputType>(0))
352 Вызывает InsertEdges(tree)
354 Объявляет — ComputeType half = static_cast<ComputeType>(0.5);
355 Объявляет — ComputeType fourth = static_cast<ComputeType>(0.25);
356 Объявляет — auto const& query = mConstrainedDelaunay.GetQuery();
357 Объявляет — auto const* ctPoints = query.GetVertices();
358 Объявляет — int numTriangles = mConstrainedDelaunay.GetNumTriangles();
359 Объявляет — int const* indices = &mConstrainedDelaunay.GetIndices()[0];
360 Вызывает mIsInside.resize(numTriangles)
361 Цикл — for (int t = 0; t < numTriangles; ++t)
363   Объявляет — int v0 = *indices++;
364   Объявляет — int v1 = *indices++;
365   Объявляет — int v2 = *indices++;
366   Объявляет — auto ctInside = fourth * ctPoints[v0] + half * ctPoints[v1] + fourth *ctPoints[v2];
367   Записывает в mIsInside[t] значение IsInside(tree, ctPoints, ctInside, offsets)
368   Вызывает mAllTriangles.push_back({ { v0, v1, v2 } })
370 Возвращает true
```

<a id="sym-645326"></a>

## gte::TriangulateCDT::GetNumPointsAndOffsets

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 374 · function

```
int gte::TriangulateCDT::GetNumPointsAndOffsets(std::shared_ptr<Tree> const & tree,std::map<std::shared_ptr<Tree>,int> & offsets) const
```

AST · строки 374–402

```
377 Объявляет — int numPoints = 0;
378 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
379 Вызывает treeQueue.push(tree)
380 Цикл с условием — while (treeQueue.size() > 0)
382   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
383   Вызывает treeQueue.pop()
384   Вызывает offsets.insert(std::make_pair(outer, numPoints))
385   Обновляет numPoints операцией += с static_cast<int>(outer->polygon.size())
387   Объявляет — int numChildren = static_cast<int>(outer->child.size());
388   Цикл — for (int c = 0; c < numChildren; ++c)
390     Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
391     Вызывает offsets.insert(std::make_pair(inner, numPoints))
392     Обновляет numPoints операцией += с static_cast<int>(inner->polygon.size())
394     Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
395     Цикл — for (int g = 0; g < numGrandChildren; ++g)
397       Вызывает treeQueue.push(inner->child[g])
401 Возвращает numPoints
```

<a id="sym-645327"></a>

## gte::TriangulateCDT::PackPoints

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 405 · function

```
void gte::TriangulateCDT::PackPoints(std::shared_ptr<Tree> const & tree,std::vector<Vector2<InputType>> & points)
```

AST · строки 405–440

```
408 Объявляет — int numPoints = 0;
409 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
410 Вызывает treeQueue.push(tree)
411 Цикл с условием — while (treeQueue.size() > 0)
413   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
414   Вызывает treeQueue.pop()
415   Объявляет — int const numOuterIndices = static_cast<int>(outer->polygon.size());
416   Объявляет — int const* outerIndices = outer->polygon.data();
417   Цикл — for (int i = 0; i < numOuterIndices; ++i)
419     Записывает в points[numPoints++] значение mPoints[outerIndices[i]]
422   Объявляет — int numChildren = static_cast<int>(outer->child.size());
423   Цикл — for (int c = 0; c < numChildren; ++c)
425     Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
426     Объявляет — int const numInnerIndices = static_cast<int>(inner->polygon.size());
427     Объявляет — int const* innerIndices = inner->polygon.data();
428     Цикл — for (int i = 0; i < numInnerIndices; ++i)
430       Записывает в points[numPoints++] значение mPoints[innerIndices[i]]
433     Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
434     Цикл — for (int g = 0; g < numGrandChildren; ++g)
436       Вызывает treeQueue.push(inner->child[g])
```

<a id="sym-645328"></a>

## gte::TriangulateCDT::InsertEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 443 · function

```
bool gte::TriangulateCDT::InsertEdges(std::shared_ptr<Tree> const & tree)
```

AST · строки 443–490

```
445 Объявляет — int numPoints = 0;
446 Объявляет — std::array<int, 2> edge;
447 Объявляет — std::vector<int> ignoreOutEdge;
448 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
449 Вызывает treeQueue.push(tree)
450 Цикл с условием — while (treeQueue.size() > 0)
452   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
453   Вызывает treeQueue.pop()
454   Объявляет — int numOuter = static_cast<int>(outer->polygon.size());
455   Цикл — for (int i0 = numOuter - 1, i1 = 0; i1 < numOuter; i0 = i1++)
457     Записывает в edge[0] значение numPoints + i0
458     Записывает в edge[1] значение numPoints + i1
459     Если (!mConstrainedDelaunay.Insert(edge, ignoreOutEdge))
461       Возвращает false
464   Обновляет numPoints операцией += с numOuter
466   Объявляет — int numChildren = static_cast<int>(outer->child.size());
467   Цикл — for (int c = 0; c < numChildren; ++c)
469     Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
470     Объявляет — int numInner = static_cast<int>(inner->polygon.size());
471     Цикл — for (int i0 = numInner - 1, i1 = 0; i1 < numInner; i0 = i1++)
473       Записывает в edge[0] значение numPoints + i0
474       Записывает в edge[1] значение numPoints + i1
475       Если (!mConstrainedDelaunay.Insert(edge, ignoreOutEdge))
477         Возвращает false
480     Обновляет numPoints операцией += с numInner
482     Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
483     Цикл — for (int g = 0; g < numGrandChildren; ++g)
485       Вызывает treeQueue.push(inner->child[g])
489 Возвращает true
```

<a id="sym-645329"></a>

## gte::TriangulateCDT::LookupIndex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 493 · function

```
void gte::TriangulateCDT::LookupIndex(std::shared_ptr<Tree> const & tree,int & v,std::map<std::shared_ptr<Tree>,int> const & offsets) const
```

AST · строки 493–531

```
496 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
497 Вызывает treeQueue.push(tree)
498 Цикл с условием — while (treeQueue.size() > 0)
500   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
501   Вызывает treeQueue.pop()
502   Объявляет — int const numOuterIndices = static_cast<int>(outer->polygon.size());
503   Объявляет — int const* outerIndices = outer->polygon.data();
504   Объявляет — int offset = offsets.find(outer)->second;
505   Если (v < offset + numOuterIndices)
507     Записывает в v значение outerIndices[v - offset]
508     Завершает вызов без значения
511   Объявляет — int numChildren = static_cast<int>(outer->child.size());
512   Цикл — for (int c = 0; c < numChildren; ++c)
514     Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
515     Объявляет — int const numInnerIndices = static_cast<int>(inner->polygon.size());
516     Объявляет — int const* innerIndices = inner->polygon.data();
517     Записывает в offset значение offsets.find(inner)->second
518     Если (v < offset + numInnerIndices)
520       Записывает в v значение innerIndices[v - offset]
521       Завершает вызов без значения
524     Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
525     Цикл — for (int g = 0; g < numGrandChildren; ++g)
527       Вызывает treeQueue.push(inner->child[g])
```

<a id="sym-645330"></a>

## gte::TriangulateCDT::IsInside

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateCDT.h, строка 534 · function

```
bool gte::TriangulateCDT::IsInside(std::shared_ptr<Tree> const & tree,Vector2<ComputeType> const * points,Vector2<ComputeType> const & test,std::map<std::shared_ptr<Tree>,int> const & offsets) const
```

AST · строки 534–574

```
538 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
539 Вызывает treeQueue.push(tree)
540 Цикл с условием — while (treeQueue.size() > 0)
542   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
543   Вызывает treeQueue.pop()
544   Объявляет — int const numOuterIndices = static_cast<int>(outer->polygon.size());
545   Объявляет — int offset = offsets.find(outer)->second;
546   Объявляет — PointInPolygon2<ComputeType> piOuter(numOuterIndices, points + offset);
547   Если (piOuter.Contains(test))
549     Объявляет — int numChildren = static_cast<int>(outer->child.size());
550     Объявляет — int c;
551     Цикл — for (c = 0; c < numChildren; ++c)
553       Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
554       Объявляет — int const numInnerIndices = static_cast<int>(inner->polygon.size());
555       Записывает в offset значение offsets.find(inner)->second
556       Объявляет — PointInPolygon2<ComputeType> piInner(numInnerIndices, points + offset);
557       Если (piInner.Contains(test))
559         Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
560         Цикл — for (int g = 0; g < numGrandChildren; ++g)
562           Вызывает treeQueue.push(inner->child[g])
564         Выходит из ближайшего цикла или switch — break;
567     Если (c == numChildren)
569       Возвращает true
573 Возвращает false
```

<a id="sym-645331"></a>

## gte::TriangulateEC::TriangulateEC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 37 · prototype

```
gte::TriangulateEC::TriangulateEC(int numPoints,Vector2<InputType> const * points)
```

[Разбор связанной реализации](symbols-0646.md#sym-645357)

Комментарий исходника

```
The class is a functor to support triangulating multiple polygons that
share vertices in a collection of points.  The interpretation of
'numPoints' and 'points' is described before each operator() function.
Preconditions are numPoints >= 3 and points is a nonnull pointer to an
array of at least numPoints elements.  If the preconditions are
satisfied, then operator() functions will return 'true'; otherwise,
they return 'false'.
```

<a id="sym-645332"></a>

## gte::TriangulateEC::TriangulateEC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 38 · prototype

```
gte::TriangulateEC::TriangulateEC(std::vector<Vector2<InputType>> const & points)
```

[Разбор связанной реализации](symbols-0646.md#sym-645358)

<a id="sym-645333"></a>

## gte::TriangulateEC::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 41 · prototype

```
std::vector<std::array<int,3>> const & gte::TriangulateEC::GetTriangles() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645359)

Комментарий исходника

```
Access the triangulation after each operator() call.
```

<a id="sym-645334"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 50 · prototype

```
bool gte::TriangulateEC::operator ()()
```

[Разбор связанной реализации](symbols-0646.md#sym-645360)

Комментарий исходника

```
The input 'points' represents an array of vertices for a simple
polygon. The vertices are points[0] through points[numPoints-1] and
are listed in counterclockwise order.
```

<a id="sym-645335"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 54 · prototype

```
bool gte::TriangulateEC::operator ()(Polygon const & polygon)
```

[Разбор связанной реализации](symbols-0646.md#sym-645361)

Комментарий исходника

```
The input 'points' represents an array of vertices that contains the
vertices of a simple polygon.
```

<a id="sym-645336"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 59 · prototype

```
bool gte::TriangulateEC::operator ()(Polygon const & outer,Polygon const & inner)
```

[Разбор связанной реализации](symbols-0646.md#sym-645362)

Комментарий исходника

```
The input 'points' is a shared array of vertices that contains the
vertices for two simple polygons, an outer polygon and an inner
polygon.  The inner polygon must be strictly inside the outer polygon.
```

<a id="sym-645337"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 65 · prototype

```
bool gte::TriangulateEC::operator ()(Polygon const & outer,std::vector<Polygon> const & inners)
```

[Разбор связанной реализации](symbols-0646.md#sym-645363)

Комментарий исходника

```
The input 'points' is a shared array of vertices that contains the
vertices for multiple simple polygons, an outer polygon and one or more
inner polygons.  The inner polygons must be nonoverlapping and strictly
inside the outer polygon.
```

<a id="sym-645338"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 83 · prototype

```
bool gte::TriangulateEC::operator ()(std::shared_ptr<Tree> const & tree)
```

[Разбор связанной реализации](symbols-0646.md#sym-645364)

Комментарий исходника

```
The input 'positions' is a shared array of vertices that contains the
vertices for multiple simple polygons in a tree of polygons.
```

<a id="sym-645339"></a>

## gte::TriangulateEC::InitializeVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 88 · prototype

```
void gte::TriangulateEC::InitializeVertices(int numVertices,int const * indices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645365)

Комментарий исходника

```
Create the vertex objects that store the various lists required by the
ear-clipping algorithm.
```

<a id="sym-645340"></a>

## gte::TriangulateEC::DoEarClipping

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 93 · prototype

```
void gte::TriangulateEC::DoEarClipping(int numVertices,int const * indices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645366)

Комментарий исходника

```
Apply ear clipping to the input polygon.  Polygons with holes are
preprocessed to obtain an index array that is nearly a simple polygon.
This outer polygon has a pair of coincident edges per inner polygon.
```

<a id="sym-645341"></a>

## gte::TriangulateEC::CombinePolygons

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 98 · prototype

```
bool gte::TriangulateEC::CombinePolygons(int nextElement,Polygon const & outer,Polygon const & inner,std::map<int,int> & indexMap,std::vector<int> & combined)
```

[Разбор связанной реализации](symbols-0646.md#sym-645367)

Комментарий исходника

```
Given an outer polygon that contains an inner polygon, this function
determines a pair of visible vertices and inserts two coincident edges
to generate a nearly simple polygon.
```

<a id="sym-645342"></a>

## gte::TriangulateEC::ProcessOuterAndInners

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 107 · prototype

```
bool gte::TriangulateEC::ProcessOuterAndInners(int & nextElement,Polygon const & outer,std::vector<Polygon> const & inners,std::map<int,int> & indexMap,std::vector<int> & combined)
```

[Разбор связанной реализации](symbols-0646.md#sym-645368)

Комментарий исходника

```
Given an outer polygon that contains a set of nonoverlapping inner
polygons, this function determines pairs of visible vertices and
inserts coincident edges to generate a nearly simple polygon.  It
repeatedly calls CombinePolygons for each inner polygon of the outer
polygon.
```

<a id="sym-645343"></a>

## gte::TriangulateEC::RemapIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 115 · prototype

```
void gte::TriangulateEC::RemapIndices(std::map<int,int> const & indexMap)
```

[Разбор связанной реализации](symbols-0646.md#sym-645369)

Комментарий исходника

```
The insertion of coincident edges to obtain a nearly simple polygon
requires duplication of vertices in order that the ear-clipping
algorithm work correctly.  After the triangulation, the indices of
the duplicated vertices are converted to the original indices.
```

<a id="sym-645344"></a>

## gte::TriangulateEC::InitializeFromTree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 121 · prototype

```
int gte::TriangulateEC::InitializeFromTree(std::shared_ptr<Tree> const & tree)
```

[Разбор связанной реализации](symbols-0646.md#sym-645370)

Комментарий исходника

```
Two extra elements are needed in the position array per outer-inners
polygon.  This function computes the total number of extra elements
needed for the input tree and it converts InputType vertices to
ComputeType values.
```

<a id="sym-645345"></a>

## gte::TriangulateEC::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 143 · prototype

```
gte::TriangulateEC::Vertex::Vertex()
```

[Разбор связанной реализации](symbols-0646.md#sym-645371)

<a id="sym-645346"></a>

## gte::TriangulateEC::V

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 152 · prototype

```
Vertex & gte::TriangulateEC::V(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645372)

<a id="sym-645347"></a>

## gte::TriangulateEC::IsConvex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 153 · prototype

```
bool gte::TriangulateEC::IsConvex(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645373)

<a id="sym-645348"></a>

## gte::TriangulateEC::IsEar

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 154 · prototype

```
bool gte::TriangulateEC::IsEar(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645374)

<a id="sym-645349"></a>

## gte::TriangulateEC::InsertAfterC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 155 · prototype

```
void gte::TriangulateEC::InsertAfterC(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645375)

<a id="sym-645350"></a>

## gte::TriangulateEC::InsertAfterR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 156 · prototype

```
void gte::TriangulateEC::InsertAfterR(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645376)

<a id="sym-645351"></a>

## gte::TriangulateEC::InsertEndE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 157 · prototype

```
void gte::TriangulateEC::InsertEndE(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645377)

<a id="sym-645352"></a>

## gte::TriangulateEC::InsertAfterE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 158 · prototype

```
void gte::TriangulateEC::InsertAfterE(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645378)

<a id="sym-645353"></a>

## gte::TriangulateEC::InsertBeforeE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 159 · prototype

```
void gte::TriangulateEC::InsertBeforeE(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645379)

<a id="sym-645354"></a>

## gte::TriangulateEC::RemoveV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 160 · prototype

```
void gte::TriangulateEC::RemoveV(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645380)

<a id="sym-645355"></a>

## gte::TriangulateEC::RemoveE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 161 · prototype

```
int gte::TriangulateEC::RemoveE(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645381)

<a id="sym-645356"></a>

## gte::TriangulateEC::RemoveR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 162 · prototype

```
void gte::TriangulateEC::RemoveR(int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645382)

<a id="sym-645357"></a>

## gte::TriangulateEC::TriangulateEC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 173 · function

```
gte::TriangulateEC::TriangulateEC(int numPoints,Vector2<InputType> const * points)
```

AST · строки 173–194

```
174 Инициализирует — : mNumPoints(numPoints), mPoints(points)
178 Если (mNumPoints >= 3 && mPoints)
180   Вызывает mComputePoints.resize(mNumPoints)
181   Вызывает mIsConverted.resize(mNumPoints)
182   Вызывает std::fill(mIsConverted.begin(), mIsConverted.end(), false)
183   Вызывает mQuery.Set(mNumPoints, &mComputePoints[0])
185 Иначе
187   Вызывает LogError("Invalid input.")
188   Записывает в mNumPoints значение 0
189   Записывает в mPoints значение nullptr
```

<a id="sym-645358"></a>

## gte::TriangulateEC::TriangulateEC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 197 · function

```
gte::TriangulateEC::TriangulateEC(std::vector<Vector2<InputType>> const & points)
```

AST · строки 197–218

```
198 Инициализирует — : mNumPoints(static_cast<int>(points.size())), mPoints(points.data())
202 Если (mNumPoints >= 3 && mPoints)
204   Вызывает mComputePoints.resize(mNumPoints)
205   Вызывает mIsConverted.resize(mNumPoints)
206   Вызывает std::fill(mIsConverted.begin(), mIsConverted.end(), false)
207   Вызывает mQuery.Set(mNumPoints, &mComputePoints[0])
209 Иначе
211   Вызывает LogError("Invalid input.")
212   Записывает в mNumPoints значение 0
213   Записывает в mPoints значение nullptr
```

<a id="sym-645359"></a>

## gte::TriangulateEC::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 221 · function

```
std::vector<std::array<int,3>> const & gte::TriangulateEC::GetTriangles() const
```

Границы Ctags · строки 221–224

```
223 Возвращает mTriangles
```

<a id="sym-645360"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 227 · function

```
bool gte::TriangulateEC::operator ()()
```

AST · строки 227–254

```
229 Вызывает mTriangles.clear()
230 Если (mPoints)
233   Цикл — for (int i = 0; i < mNumPoints; ++i)
235     Если (!mIsConverted[i])
237       Записывает в mIsConverted[i] значение true
238       Цикл — for (int j = 0; j < 2; ++j)
240         Записывает в mComputePoints[i][j] значение mPoints[i][j]
246   Вызывает InitializeVertices(mNumPoints, nullptr)
247   Вызывает DoEarClipping(mNumPoints, nullptr)
248   Возвращает true
250 Иначе
252   Возвращает false
```

<a id="sym-645361"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 257 · function

```
bool gte::TriangulateEC::operator ()(Polygon const & polygon)
```

AST · строки 257–287

```
259 Вызывает mTriangles.clear()
260 Если (mPoints)
263   Объявляет — int const numIndices = static_cast<int>(polygon.size());
264   Объявляет — int const* indices = polygon.data();
265   Цикл — for (int i = 0; i < numIndices; ++i)
267     Объявляет — int index = indices[i];
268     Если (!mIsConverted[index])
270       Записывает в mIsConverted[index] значение true
271       Цикл — for (int j = 0; j < 2; ++j)
273         Записывает в mComputePoints[index][j] значение mPoints[index][j]
279   Вызывает InitializeVertices(numIndices, indices)
280   Вызывает DoEarClipping(numIndices, indices)
281   Возвращает true
283 Иначе
285   Возвращает false
```

<a id="sym-645362"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 290 · function

```
bool gte::TriangulateEC::operator ()(Polygon const & outer,Polygon const & inner)
```

AST · строки 290–367

```
292 Вызывает mTriangles.clear()
293 Если (mPoints)
297   Объявляет — int numPointsPlusExtras = mNumPoints + 2;
298   Если (numPointsPlusExtras > static_cast<int>(mComputePoints.size()))
300     Вызывает mComputePoints.resize(numPointsPlusExtras)
301     Вызывает mIsConverted.resize(numPointsPlusExtras)
302     Записывает в mIsConverted[mNumPoints] значение false
303     Записывает в mIsConverted[mNumPoints + 1] значение false
304     Вызывает mQuery.Set(numPointsPlusExtras, &mComputePoints[0])
309   Объявляет — int const numOuterIndices = static_cast<int>(outer.size());
310   Объявляет — int const* outerIndices = outer.data();
311   Цикл — for (int i = 0; i < numOuterIndices; ++i)
313     Объявляет — int index = outerIndices[i];
314     Если (!mIsConverted[index])
316       Записывает в mIsConverted[index] значение true
317       Цикл — for (int j = 0; j < 2; ++j)
319         Записывает в mComputePoints[index][j] значение mPoints[index][j]
324   Объявляет — int const numInnerIndices = static_cast<int>(inner.size());
325   Объявляет — int const* innerIndices = inner.data();
326   Цикл — for (int i = 0; i < numInnerIndices; ++i)
328     Объявляет — int index = innerIndices[i];
329     Если (!mIsConverted[index])
331       Записывает в mIsConverted[index] значение true
332       Цикл — for (int j = 0; j < 2; ++j)
334         Записывает в mComputePoints[index][j] значение mPoints[index][j]
343   Объявляет — int nextElement = mNumPoints;
344   Объявляет — std::map<int, int> indexMap;
345   Объявляет — std::vector<int> combined;
346   Если (!CombinePolygons(nextElement, outer, inner, indexMap, combined))
349     Возвращает false
354   Объявляет — int numVertices = static_cast<int>(combined.size());
355   Объявляет — int* const indices = &combined[0];
356   Вызывает InitializeVertices(numVertices, indices)
357   Вызывает DoEarClipping(numVertices, indices)
360   Вызывает RemapIndices(indexMap)
361   Возвращает true
363 Иначе
365   Возвращает false
```

<a id="sym-645363"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 370 · function

```
bool gte::TriangulateEC::operator ()(Polygon const & outer,std::vector<Polygon> const & inners)
```

AST · строки 370–452

```
372 Вызывает mTriangles.clear()
373 Если (mPoints)
378   Объявляет — int numPointsPlusExtras = mNumPoints + 2 * (int)inners.size();
379   Если (numPointsPlusExtras > static_cast<int>(mComputePoints.size()))
381     Вызывает mComputePoints.resize(numPointsPlusExtras)
382     Вызывает mIsConverted.resize(numPointsPlusExtras)
383     Цикл — for (int i = mNumPoints; i < numPointsPlusExtras; ++i)
385       Записывает в mIsConverted[i] значение false
387     Вызывает mQuery.Set(numPointsPlusExtras, &mComputePoints[0])
392   Объявляет — int const numOuterIndices = static_cast<int>(outer.size());
393   Объявляет — int const* outerIndices = outer.data();
394   Цикл — for (int i = 0; i < numOuterIndices; ++i)
396     Объявляет — int index = outerIndices[i];
397     Если (!mIsConverted[index])
399       Записывает в mIsConverted[index] значение true
400       Цикл — for (int j = 0; j < 2; ++j)
402         Записывает в mComputePoints[index][j] значение mPoints[index][j]
407   Перебор — for (auto const& inner : inners)
409     Объявляет — int const numInnerIndices = static_cast<int>(inner.size());
410     Объявляет — int const* innerIndices = inner.data();
411     Цикл — for (int i = 0; i < numInnerIndices; ++i)
413       Объявляет — int index = innerIndices[i];
414       Если (!mIsConverted[index])
416         Записывает в mIsConverted[index] значение true
417         Цикл — for (int j = 0; j < 2; ++j)
419           Записывает в mComputePoints[index][j] значение mPoints[index][j]
428   Объявляет — int nextElement = mNumPoints;
429   Объявляет — std::map<int, int> indexMap;
430   Объявляет — std::vector<int> combined;
431   Если (!ProcessOuterAndInners(nextElement, outer, inners, indexMap, combined))
434     Возвращает false
439   Объявляет — int numVertices = static_cast<int>(combined.size());
440   Объявляет — int* const indices = &combined[0];
441   Вызывает InitializeVertices(numVertices, indices)
442   Вызывает DoEarClipping(numVertices, indices)
445   Вызывает RemapIndices(indexMap)
446   Возвращает true
448 Иначе
450   Возвращает false
```

<a id="sym-645364"></a>

## gte::TriangulateEC::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 455 · function

```
bool gte::TriangulateEC::operator ()(std::shared_ptr<Tree> const & tree)
```

AST · строки 455–537

```
457 Вызывает mTriangles.clear()
458 Если (mPoints)
463   Объявляет — int numPointsPlusExtras = mNumPoints + InitializeFromTree(tree);
464   Если (numPointsPlusExtras > static_cast<int>(mComputePoints.size()))
466     Вызывает mComputePoints.resize(numPointsPlusExtras)
467     Вызывает mIsConverted.resize(numPointsPlusExtras)
468     Цикл — for (int i = mNumPoints; i < numPointsPlusExtras; ++i)
470       Записывает в mIsConverted[i] значение false
472     Вызывает mQuery.Set(numPointsPlusExtras, &mComputePoints[0])
475   Объявляет — int nextElement = mNumPoints;
476   Объявляет — std::map<int, int> indexMap;
478   Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
479   Вызывает treeQueue.push(tree)
480   Цикл с условием — while (treeQueue.size() > 0)
482     Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
483     Вызывает treeQueue.pop()
485     Объявляет — int numChildren = static_cast<int>(outer->child.size());
486     Объявляет — int numVertices;
487     Объявляет — int const* indices;
489     Если (numChildren == 0)
493       Записывает в numVertices значение static_cast<int>(outer->polygon.size())
494       Записывает в indices значение outer->polygon.data()
495       Вызывает InitializeVertices(numVertices, indices)
496       Вызывает DoEarClipping(numVertices, indices)
498     Иначе
502       Объявляет — std::vector<Polygon> inners(numChildren);
503       Цикл — for (int c = 0; c < numChildren; ++c)
505         Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
506         Записывает в inners[c] значение inner->polygon
507         Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
508         Цикл — for (int g = 0; g < numGrandChildren; ++g)
510           Вызывает treeQueue.push(inner->child[g])
517       Объявляет — std::vector<int> combined;
518       Вызывает ProcessOuterAndInners(nextElement, outer->polygon, inners, indexMap, combined)
522       Записывает в numVertices значение static_cast<int>(combined.size())
523       Записывает в indices значение &combined[0]
524       Вызывает InitializeVertices(numVertices, indices)
525       Вызывает DoEarClipping(numVertices, indices)
530   Вызывает RemapIndices(indexMap)
531   Возвращает true
533 Иначе
535   Возвращает false
```

<a id="sym-645365"></a>

## gte::TriangulateEC::InitializeVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 540 · function

```
void gte::TriangulateEC::InitializeVertices(int numVertices,int const * indices)
```

AST · строки 540–577

```
542 Вызывает mVertices.clear()
543 Вызывает mVertices.resize(numVertices)
544 Записывает в mCFirst значение -1
545 Записывает в mCLast значение -1
546 Записывает в mRFirst значение -1
547 Записывает в mRLast значение -1
548 Записывает в mEFirst значение -1
549 Записывает в mELast значение -1
553 Объявляет — int numVerticesM1 = numVertices - 1;
554 Цикл — for (int i = 0; i <= numVerticesM1; ++i)
556   Объявляет — Vertex& vertex = V(i);
557   Записывает в vertex.index значение (indices ? indices[i] : i)
558   Записывает в vertex.vPrev значение (i > 0 ? i - 1 : numVerticesM1)
559   Записывает в vertex.vNext значение (i < numVerticesM1 ? i + 1 : 0)
566 Цикл — for (int i = 0; i <= numVerticesM1; ++i)
568   Если (IsConvex(i))
570     Вызывает InsertAfterC(i)
572   Иначе
574     Вызывает InsertAfterR(i)
```

<a id="sym-645366"></a>

## gte::TriangulateEC::DoEarClipping

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 580 · function

```
void gte::TriangulateEC::DoEarClipping(int numVertices,int const * indices)
```

AST · строки 580–698

```
583 Если (mRFirst == -1)
585   Объявляет — int numVerticesM1 = numVertices - 1;
586   Если (indices)
588     Цикл — for (int i = 1; i < numVerticesM1; ++i)
590       Вызывает mTriangles.push_back({ { indices[0], indices[i], indices[i + 1] } })
593   Иначе
595     Цикл — for (int i = 1; i < numVerticesM1; ++i)
597       Вызывает mTriangles.push_back({ { 0, i, i + 1 } })
600   Завершает вызов без значения
611 Цикл — for (int i = mCFirst; i != -1; i = V(i).sNext)
613   Если (IsEar(i))
615     Вызывает InsertEndE(i)
618 Записывает в V(mEFirst).ePrev значение mELast
619 Записывает в V(mELast).eNext значение mEFirst
622 Объявляет — bool bRemoveAnEar = true;
623 Цикл с условием — while (bRemoveAnEar)
626   Объявляет — int iVPrev = V(mEFirst).vPrev;
627   Объявляет — int iVNext = V(mEFirst).vNext;
628   Вызывает mTriangles.push_back({ { V(iVPrev).index, V(mEFirst).index, V(iVNext).index } })
631   Вызывает RemoveV(mEFirst)
632   Если (--numVertices == 3)
635     Записывает в mEFirst значение RemoveE(mEFirst)
636     Записывает в iVPrev значение V(mEFirst).vPrev
637     Записывает в iVNext значение V(mEFirst).vNext
638     Вызывает mTriangles.push_back({ { V(iVPrev).index, V(mEFirst).index, V(iVNext).index } })
639     Записывает в bRemoveAnEar значение false
640     Переходит к следующей итерации — continue;
645   Объявляет — Vertex& vPrev = V(iVPrev);
646   Если (vPrev.isEar)
648     Если (!IsEar(iVPrev))
650       Вызывает RemoveE(iVPrev)
653   Иначе
655     Объявляет — bool wasReflex = !vPrev.isConvex;
656     Если (IsConvex(iVPrev))
658       Если (wasReflex)
660         Вызывает RemoveR(iVPrev)
663       Если (IsEar(iVPrev))
665         Вызывает InsertBeforeE(iVPrev)
670   Объявляет — Vertex& vNext = V(iVNext);
671   Если (vNext.isEar)
673     Если (!IsEar(iVNext))
675       Вызывает RemoveE(iVNext)
678   Иначе
680     Объявляет — bool wasReflex = !vNext.isConvex;
681     Если (IsConvex(iVNext))
683       Если (wasReflex)
685         Вызывает RemoveR(iVNext)
688       Если (IsEar(iVNext))
690         Вызывает InsertAfterE(iVNext)
696   Записывает в mEFirst значение RemoveE(mEFirst)
```

<a id="sym-645367"></a>

## gte::TriangulateEC::CombinePolygons

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 701 · function

```
bool gte::TriangulateEC::CombinePolygons(int nextElement,Polygon const & outer,Polygon const & inner,std::map<int,int> & indexMap,std::vector<int> & combined)
```

AST · строки 701–978

```
705 Объявляет — int const numOuterIndices = static_cast<int>(outer.size());
706 Объявляет — int const* outerIndices = outer.data();
707 Объявляет — int const numInnerIndices = static_cast<int>(inner.size());
708 Объявляет — int const* innerIndices = inner.data();
711 Объявляет — ComputeType xmax = mComputePoints[innerIndices[0]][0];
712 Объявляет — int xmaxIndex = 0;
713 Цикл — for (int i = 1; i < numInnerIndices; ++i)
715   Объявляет — ComputeType x = mComputePoints[innerIndices[i]][0];
716   Если (x > xmax)
718     Записывает в xmax значение x
719     Записывает в xmaxIndex значение i
722 Объявляет — Vector2<ComputeType> M = mComputePoints[innerIndices[xmaxIndex]];
726 Объявляет — ComputeType const cmax = static_cast<ComputeType>(std::numeric_limits<InputType>::max());
727 Объявляет — ComputeType const zero = static_cast<ComputeType>(0);
728 Объявляет — Vector2<ComputeType> intr{ cmax, M[1] };
729 Объявляет — int v0min = -1, v1min = -1, endMin = -1;
730 Объявляет — int i0, i1;
731 Объявляет — ComputeType s = cmax;
732 Объявляет — ComputeType t = cmax;
733 Цикл — for (i0 = numOuterIndices - 1, i1 = 0; i1 < numOuterIndices; i0 = i1++)
737   Объявляет — Vector2<ComputeType> diff0 = mComputePoints[outerIndices[i0]] - M;
738   Если (diff0[1] > zero)
740     Переходит к следующей итерации — continue;
742   Объявляет — Vector2<ComputeType> diff1 = mComputePoints[outerIndices[i1]] - M;
743   Если (diff1[1] < zero)
745     Переходит к следующей итерации — continue;
749   Объявляет — int currentEndMin = -1;
750   Если (diff0[1] < zero)
752     Если (diff1[1] > zero)
756       Записывает в s значение diff0[1] / (diff0[1] - diff1[1])
757       Записывает в t значение diff0[0] + s * (diff1[0] - diff0[0])
759     Иначе
763       Записывает в t значение diff1[0]
764       Записывает в currentEndMin значение i1
767   Иначе
769     Если (diff1[1] > zero)
773       Записывает в t значение diff0[0]
774       Записывает в currentEndMin значение i0
776     Иначе
778       Если (diff0[0] < diff1[0])
780         Записывает в t значение diff0[0]
781         Записывает в currentEndMin значение i0
783       Иначе
785         Записывает в t значение diff1[0]
786         Записывает в currentEndMin значение i1
791   Если (zero <= t && t < intr[0])
793     Записывает в intr[0] значение t
794     Записывает в v0min значение i0
795     Записывает в v1min значение i1
796     Если (currentEndMin == -1)
799       Записывает в endMin значение -1
801     Иначе
804       Записывает в endMin значение currentEndMin
807   Иначе
807     Если (t == intr[0])
811       Если (endMin == -1 || currentEndMin == -1)
813         Вызывает LogError("Unexpected condition.")
814         Возвращает false
820       Объявляет — Vector2<ComputeType> shared = mComputePoints[outerIndices[i1]];
824       Объявляет — int other = (endMin == v0min ? v1min : v0min);
828       Записывает в diff0 значение mComputePoints[outerIndices[i0]] - shared
829       Записывает в diff1 значение mComputePoints[outerIndices[other]] - shared
830       Объявляет — ComputeType dotperp = DotPerp(diff0, diff1);
831       Если (dotperp > zero)
834         Записывает в v0min значение i0
835         Записывает в v1min значение i1
836         Записывает в endMin значение currentEndMin
843 Обновляет intr[0] операцией += с M[0]
845 Объявляет — int maxCosIndex;
846 Если (endMin == -1)
850   Если (v0min < 0 || v1min < 0)
852     Вызывает LogError("Is this an invalid nested polygon?")
853     Возвращает false
860   Объявляет — Vector2<ComputeType> sTriangle[3];
861   Объявляет — int pIndex;
862   Если (mComputePoints[outerIndices[v0min]][0] > mComputePoints[outerIndices[v1min]][0])
864     Записывает в sTriangle[0] значение mComputePoints[outerIndices[v0min]]
865     Записывает в sTriangle[1] значение intr
866     Записывает в sTriangle[2] значение M
867     Записывает в pIndex значение v0min
869   Иначе
871     Записывает в sTriangle[0] значение mComputePoints[outerIndices[v1min]]
872     Записывает в sTriangle[1] значение M
873     Записывает в sTriangle[2] значение intr
874     Записывает в pIndex значение v1min
882   Объявляет — Vector2<ComputeType> diff = sTriangle[0] - M;
883   Объявляет — ComputeType maxSqrLen = Dot(diff, diff);
884   Объявляет — ComputeType maxCos = diff[0] * diff[0] / maxSqrLen;
885   Объявляет — PrimalQuery2<ComputeType> localQuery(3, sTriangle);
886   Записывает в maxCosIndex значение pIndex
887   Цикл — for (int i = 0; i < numOuterIndices; ++i)
889     Если (i == pIndex)
891       Переходит к следующей итерации — continue;
894     Объявляет — int curr = outerIndices[i];
895     Объявляет — int prev = outerIndices[(i + numOuterIndices - 1) % numOuterIndices];
896     Объявляет — int next = outerIndices[(i + 1) % numOuterIndices];
897     Если (mQuery.ToLine(curr, prev, next) <= 0 && localQuery.ToTriangle(mComputePoints[curr], 0, 1, 2) <= 0)
901       Записывает в diff значение mComputePoints[curr] - M
902       Объявляет — ComputeType sqrLen = Dot(diff, diff);
903       Объявляет — ComputeType cs = diff[0] * diff[0] / sqrLen;
904       Если (cs > maxCos)
909         Записывает в maxSqrLen значение sqrLen
910         Записывает в maxCos значение cs
911         Записывает в maxCosIndex значение i
913       Иначе
913         Если (cs == maxCos && sqrLen < maxSqrLen)
918           Записывает в maxSqrLen значение sqrLen
919           Записывает в maxCosIndex значение i
924 Иначе
926   Записывает в maxCosIndex значение endMin
936 Вызывает combined.resize(numOuterIndices + numInnerIndices + 2)
937 Объявляет — int cIndex = 0;
938 Цикл — for (int i = 0; i <= maxCosIndex; ++i, ++cIndex)
940   Записывает в combined[cIndex] значение outerIndices[i]
943 Цикл — for (int i = 0; i < numInnerIndices; ++i, ++cIndex)
945   Объявляет — int j = (xmaxIndex + i) % numInnerIndices;
946   Записывает в combined[cIndex] значение innerIndices[j]
949 Объявляет — int innerIndex = innerIndices[xmaxIndex];
950 Записывает в mComputePoints[nextElement] значение mComputePoints[innerIndex]
951 Записывает в combined[cIndex] значение nextElement
952 Объявляет — auto iter = indexMap.find(innerIndex);
953 Если (iter != indexMap.end())
955   Записывает в innerIndex значение iter->second
957 Записывает в indexMap[nextElement] значение innerIndex
958 Операция — ++cIndex
959 Операция — ++nextElement
961 Объявляет — int outerIndex = outerIndices[maxCosIndex];
962 Записывает в mComputePoints[nextElement] значение mComputePoints[outerIndex]
963 Записывает в combined[cIndex] значение nextElement
964 Записывает в iter значение indexMap.find(outerIndex)
965 Если (iter != indexMap.end())
967   Записывает в outerIndex значение iter->second
969 Записывает в indexMap[nextElement] значение outerIndex
970 Операция — ++cIndex
971 Операция — ++nextElement
973 Цикл — for (int i = maxCosIndex + 1; i < numOuterIndices; ++i, ++cIndex)
975   Записывает в combined[cIndex] значение outerIndices[i]
977 Возвращает true
```

<a id="sym-645368"></a>

## gte::TriangulateEC::ProcessOuterAndInners

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 981 · function

```
bool gte::TriangulateEC::ProcessOuterAndInners(int & nextElement,Polygon const & outer,std::vector<Polygon> const & inners,std::map<int,int> & indexMap,std::vector<int> & combined)
```

AST · строки 981–1025

```
986 Объявляет — int numInners = static_cast<int>(inners.size());
987 Объявляет — std::vector<std::pair<ComputeType, int>> pairs(numInners);
988 Цикл — for (int p = 0; p < numInners; ++p)
990   Объявляет — int numIndices = static_cast<int>(inners[p].size());
991   Объявляет — int const* indices = inners[p].data();
992   Объявляет — ComputeType xmax = mComputePoints[indices[0]][0];
993   Цикл — for (int j = 1; j < numIndices; ++j)
995     Объявляет — ComputeType x = mComputePoints[indices[j]][0];
996     Если (x > xmax)
998       Записывает в xmax значение x
1001   Записывает в pairs[p].first значение xmax
1002   Записывает в pairs[p].second значение p
1004 Вызывает std::sort(pairs.begin(), pairs.end())
1007 Объявляет — Polygon currentPolygon = outer;
1008 Цикл — for (int p = numInners - 1; p >= 0; --p)
1010   Объявляет — Polygon const& polygon = inners[pairs[p].second];
1011   Объявляет — Polygon currentCombined;
1012   Если (!CombinePolygons(nextElement, currentPolygon, polygon, indexMap, currentCombined))
1014     Возвращает false
1016   Записывает в currentPolygon значение std::move(currentCombined)
1017   Обновляет nextElement операцией += с 2
1020 Перебор — for (auto index : currentPolygon)
1022   Вызывает combined.push_back(index)
1024 Возвращает true
```

<a id="sym-645369"></a>

## gte::TriangulateEC::RemapIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1028 · function

```
void gte::TriangulateEC::RemapIndices(std::map<int,int> const & indexMap)
```

AST · строки 1028–1043

```
1032 Перебор — for (auto& tri : mTriangles)
1034   Цикл — for (int i = 0; i < 3; ++i)
1036     Объявляет — auto iter = indexMap.find(tri[i]);
1037     Если (iter != indexMap.end())
1039       Записывает в tri[i] значение iter->second
```

<a id="sym-645370"></a>

## gte::TriangulateEC::InitializeFromTree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1046 · function

```
int gte::TriangulateEC::InitializeFromTree(std::shared_ptr<Tree> const & tree)
```

AST · строки 1046–1112

```
1050 Объявляет — int numExtraPoints = 0;
1052 Объявляет — std::queue<std::shared_ptr<Tree>> treeQueue;
1053 Вызывает treeQueue.push(tree)
1054 Цикл с условием — while (treeQueue.size() > 0)
1057   Объявляет — std::shared_ptr<Tree> outer = treeQueue.front();
1058   Вызывает treeQueue.pop()
1061   Объявляет — int numChildren = static_cast<int>(outer->child.size());
1062   Обновляет numExtraPoints операцией += с 2 * numChildren
1065   Объявляет — int const numOuterIndices = static_cast<int>(outer->polygon.size());
1066   Объявляет — int const* outerIndices = outer->polygon.data();
1067   Цикл — for (int i = 0; i < numOuterIndices; ++i)
1069     Объявляет — int index = outerIndices[i];
1070     Если (!mIsConverted[index])
1072       Записывает в mIsConverted[index] значение true
1073       Цикл — for (int j = 0; j < 2; ++j)
1075         Записывает в mComputePoints[index][j] значение mPoints[index][j]
1082   Цикл — for (int c = 0; c < numChildren; ++c)
1085     Объявляет — std::shared_ptr<Tree> inner = outer->child[c];
1088     Объявляет — int const numInnerIndices = static_cast<int>(inner->polygon.size());
1089     Объявляет — int const* innerIndices = inner->polygon.data();
1090     Цикл — for (int i = 0; i < numInnerIndices; ++i)
1092       Объявляет — int index = innerIndices[i];
1093       Если (!mIsConverted[index])
1095         Записывает в mIsConverted[index] значение true
1096         Цикл — for (int j = 0; j < 2; ++j)
1098           Записывает в mComputePoints[index][j] значение mPoints[index][j]
1103     Объявляет — int numGrandChildren = static_cast<int>(inner->child.size());
1104     Цикл — for (int g = 0; g < numGrandChildren; ++g)
1106       Вызывает treeQueue.push(inner->child[g])
1111 Возвращает numExtraPoints
```

<a id="sym-645371"></a>

## gte::TriangulateEC::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1115 · function

```
gte::TriangulateEC::Vertex::Vertex()
```

Границы Ctags · строки 1115–1127

```
1126 Пустое тело функции.
```

<a id="sym-645372"></a>

## gte::TriangulateEC::V

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1130 · function

```
TriangulateEC<InputType,ComputeType>::Vertex & gte::TriangulateEC::V(int i)
```

Возвращает результат индексирования mVertices значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mVertices.

Границы Ctags · строки 1130–1133

```
1132 Возвращает mVertices[i]
```

<a id="sym-645373"></a>

## gte::TriangulateEC::IsConvex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1136 · function

```
bool gte::TriangulateEC::IsConvex(int i)
```

AST · строки 1136–1144

```
1138 Объявляет — Vertex& vertex = V(i);
1139 Объявляет — int curr = vertex.index;
1140 Объявляет — int prev = V(vertex.vPrev).index;
1141 Объявляет — int next = V(vertex.vNext).index;
1142 Записывает в vertex.isConvex значение (mQuery.ToLine(curr, prev, next) > 0)
1143 Возвращает vertex.isConvex
```

<a id="sym-645374"></a>

## gte::TriangulateEC::IsEar

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1147 · function

```
bool gte::TriangulateEC::IsEar(int i)
```

AST · строки 1147–1194

```
1149 Объявляет — Vertex& vertex = V(i);
1151 Если (mRFirst == -1)
1154   Записывает в vertex.isEar значение true
1155   Возвращает true
1160 Объявляет — int prev = V(vertex.vPrev).index;
1161 Объявляет — int curr = vertex.index;
1162 Объявляет — int next = V(vertex.vNext).index;
1163 Записывает в vertex.isEar значение true
1164 Цикл — for (int j = mRFirst; j != -1; j = V(j).sNext)
1167   Если (j == vertex.vPrev || j == i || j == vertex.vNext)
1169     Переходит к следующей итерации — continue;
1176   Объявляет — int test = V(j).index;
1177   Если (mComputePoints[test] == mComputePoints[prev] || mComputePoints[test] == mComputePoints[curr] || mComputePoints[test] == mComputePoints[next])
1181     Переходит к следующей итерации — continue;
1186   Если (mQuery.ToTriangle(test, prev, curr, next) <= 0)
1188     Записывает в vertex.isEar значение false
1189     Выходит из ближайшего цикла или switch — break;
1193 Возвращает vertex.isEar
```

<a id="sym-645375"></a>

## gte::TriangulateEC::InsertAfterC

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1197 · function

```
void gte::TriangulateEC::InsertAfterC(int i)
```

AST · строки 1197–1210

```
1199 Если (mCFirst == -1)
1202   Записывает в mCFirst значение i
1204 Иначе
1206   Записывает в V(mCLast).sNext значение i
1207   Записывает в V(i).sPrev значение mCLast
1209 Записывает в mCLast значение i
```

<a id="sym-645376"></a>

## gte::TriangulateEC::InsertAfterR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1213 · function

```
void gte::TriangulateEC::InsertAfterR(int i)
```

AST · строки 1213–1226

```
1215 Если (mRFirst == -1)
1218   Записывает в mRFirst значение i
1220 Иначе
1222   Записывает в V(mRLast).sNext значение i
1223   Записывает в V(i).sPrev значение mRLast
1225 Записывает в mRLast значение i
```

<a id="sym-645377"></a>

## gte::TriangulateEC::InsertEndE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1229 · function

```
void gte::TriangulateEC::InsertEndE(int i)
```

AST · строки 1229–1240

```
1231 Если (mEFirst == -1)
1234   Записывает в mEFirst значение i
1235   Записывает в mELast значение i
1237 Записывает в V(mELast).eNext значение i
1238 Записывает в V(i).ePrev значение mELast
1239 Записывает в mELast значение i
```

<a id="sym-645378"></a>

## gte::TriangulateEC::InsertAfterE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1243 · function

```
void gte::TriangulateEC::InsertAfterE(int i)
```

AST · строки 1243–1252

```
1245 Объявляет — Vertex& first = V(mEFirst);
1246 Объявляет — int currENext = first.eNext;
1247 Объявляет — Vertex& vertex = V(i);
1248 Записывает в vertex.ePrev значение mEFirst
1249 Записывает в vertex.eNext значение currENext
1250 Записывает в first.eNext значение i
1251 Записывает в V(currENext).ePrev значение i
```

<a id="sym-645379"></a>

## gte::TriangulateEC::InsertBeforeE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1255 · function

```
void gte::TriangulateEC::InsertBeforeE(int i)
```

AST · строки 1255–1264

```
1257 Объявляет — Vertex& first = V(mEFirst);
1258 Объявляет — int currEPrev = first.ePrev;
1259 Объявляет — Vertex& vertex = V(i);
1260 Записывает в vertex.ePrev значение currEPrev
1261 Записывает в vertex.eNext значение mEFirst
1262 Записывает в first.ePrev значение i
1263 Записывает в V(currEPrev).eNext значение i
```

<a id="sym-645380"></a>

## gte::TriangulateEC::RemoveV

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1267 · function

```
void gte::TriangulateEC::RemoveV(int i)
```

AST · строки 1267–1273

```
1269 Объявляет — int currVPrev = V(i).vPrev;
1270 Объявляет — int currVNext = V(i).vNext;
1271 Записывает в V(currVPrev).vNext значение currVNext
1272 Записывает в V(currVNext).vPrev значение currVPrev
```

<a id="sym-645381"></a>

## gte::TriangulateEC::RemoveE

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1276 · function

```
int gte::TriangulateEC::RemoveE(int i)
```

AST · строки 1276–1283

```
1278 Объявляет — int currEPrev = V(i).ePrev;
1279 Объявляет — int currENext = V(i).eNext;
1280 Записывает в V(currEPrev).eNext значение currENext
1281 Записывает в V(currENext).ePrev значение currEPrev
1282 Возвращает currENext
```

<a id="sym-645382"></a>

## gte::TriangulateEC::RemoveR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTriangulateEC.h, строка 1286 · function

```
void gte::TriangulateEC::RemoveR(int i)
```

AST · строки 1286–1317

```
1288 Вызывает LogAssert(mRFirst != -1 && mRLast != -1, "Reflex vertices must exist.")
1290 Если (i == mRFirst)
1292   Записывает в mRFirst значение V(i).sNext
1293   Если (mRFirst != -1)
1295     Записывает в V(mRFirst).sPrev значение -1
1297   Записывает в V(i).sNext значение -1
1299 Иначе
1299   Если (i == mRLast)
1301     Записывает в mRLast значение V(i).sPrev
1302     Если (mRLast != -1)
1304       Записывает в V(mRLast).sNext значение -1
1306     Записывает в V(i).sPrev значение -1
1308   Иначе
1310     Объявляет — int currSPrev = V(i).sPrev;
1311     Объявляет — int currSNext = V(i).sNext;
1312     Записывает в V(currSPrev).sNext значение currSNext
1313     Записывает в V(currSNext).sPrev значение currSPrev
1314     Записывает в V(i).sNext значение -1
1315     Записывает в V(i).sPrev значение -1
```

<a id="sym-645383"></a>

## gte::TubeMesh::TubeMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 30 · prototype

```
gte::TubeMesh::TubeMesh(MeshDescription const & description,std::shared_ptr<ParametricCurve<3,Real>> const & medial,std::function<Real (Real)> const & radial,bool closed,bool sampleByArcLength,Vector3<Real> upVector)
```

[Разбор связанной реализации](symbols-0646.md#sym-645391)

Комментарий исходника

```
Create a mesh (x(u,v),y(u,v),z(u,v)) defined by the specified medial
curve and radial function.  The mesh has torus topology when 'closed'
is true and has cylinder topology when 'closed' is false.  The client
is responsible for setting the topology correctly in the 'description'
input.  The rows correspond to medial samples and the columns
correspond to radial samples. The medial curve is sampled according
to its natural t-parameter when 'sampleByArcLength' is false;
otherwise, it is sampled uniformly in arclength.
```

<a id="sym-645384"></a>

## gte::TubeMesh::GetMedial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 36 · prototype

```
std::shared_ptr<ParametricCurve<3,Real>> const & gte::TubeMesh::GetMedial() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645396)

Комментарий исходника

```
Member access.
```

<a id="sym-645385"></a>

## gte::TubeMesh::GetRadial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 37 · prototype

```
std::function<Real (Real)> const & gte::TubeMesh::GetRadial() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645397)

<a id="sym-645386"></a>

## gte::TubeMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 38 · prototype

```
bool gte::TubeMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645398)

<a id="sym-645387"></a>

## gte::TubeMesh::IsSampleByArcLength

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 39 · prototype

```
bool gte::TubeMesh::IsSampleByArcLength() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645399)

<a id="sym-645388"></a>

## gte::TubeMesh::GetUpVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 40 · prototype

```
Vector3<Real> const & gte::TubeMesh::GetUpVector() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645400)

<a id="sym-645389"></a>

## gte::TubeMesh::InitializeTCoords

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 43 · prototype

```
void gte::TubeMesh::InitializeTCoords()
```

[Разбор связанной реализации](symbols-0646.md#sym-645401)

<a id="sym-645390"></a>

## gte::TubeMesh::UpdatePositions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 44 · prototype

```
void gte::TubeMesh::UpdatePositions()
```

[Разбор связанной реализации](symbols-0646.md#sym-645402)

<a id="sym-645391"></a>

## gte::TubeMesh::TubeMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 62 · function

```
gte::TubeMesh::TubeMesh(MeshDescription const & description,std::shared_ptr<ParametricCurve<3,Real>> const & medial,std::function<Real (Real)> const & radial,bool closed,bool sampleByArcLength,Vector3<Real> upVector)
```

AST · строки 62–183

```
66 Инициализирует — : Mesh<Real>(description, { MeshTopology::CYLINDER }), // TODO: Allow TORUS and remove the 'closed' input mMedial(medial), mRadial(radial), mClosed(closed), mSampleByArcLength(sampleByArcLength), mUpVector(upVector)
74 Если (!this->mDescription.constructed)
77   Записывает в mMedial значение nullptr
78   Завершает вызов без значения
81 Если (!mMedial)
83   Вызывает LogWarning("A nonnull medial curve is required.")
84   Записывает в this->mDescription.constructed значение false
85   Завершает вызов без значения
88 Вызывает mCosAngle.resize(this->mDescription.numCols)
89 Вызывает mSinAngle.resize(this->mDescription.numCols)
90 Объявляет — Real invRadialSamples = (Real)1 / (Real)(this->mDescription.numCols - 1);
91 Цикл — for (unsigned int i = 0; i < this->mDescription.numCols - 1; ++i)
93   Объявляет — Real angle = i * invRadialSamples * (Real)GTE_C_TWO_PI;
94   Записывает в mCosAngle[i] значение std::cos(angle)
95   Записывает в mSinAngle[i] значение std::sin(angle)
97 Записывает в mCosAngle[this->mDescription.numCols - 1] значение mCosAngle[0]
98 Записывает в mSinAngle[this->mDescription.numCols - 1] значение mSinAngle[0]
100 Объявляет — Real invDenom;
101 Если (mClosed)
103   Записывает в invDenom значение ((Real)1) / (Real)this->mDescription.numRows
105 Иначе
107   Записывает в invDenom значение ((Real)1) / (Real)(this->mDescription.numRows - 1)
110 Объявляет — Real factor;
111 Если (mSampleByArcLength)
113   Записывает в factor значение mMedial->GetTotalLength() * invDenom
114   Записывает в mTSampler значение [this, factor](unsigned int row) { return mMedial->GetTime(row * factor); }
119 Иначе
121   Записывает в factor значение (mMedial->GetTMax() - mMedial->GetTMin()) * invDenom
122   Записывает в mTSampler значение [this, factor](unsigned int row) { return mMedial->GetTMin() + row * factor; }
128 Если (mUpVector != Vector3<Real>::Zero())
130   Записывает в mFSampler значение [this](Real t) { std::array<Vector3<Real>, 4> frame; frame[0] = mMedial->GetPosition(t); frame[1] = mMedial->GetTangent(t); frame[3] = UnitCross(frame[1], mUpVector); frame[2] = UnitCross(frame[3], frame[1]); return frame; }
140 Иначе
142   Записывает в mFrenet значение std::make_unique<FrenetFrame3<Real>>(mMedial)
143   Записывает в mFSampler значение [this](Real t) { std::array<Vector3<Real>, 4> frame; (*mFrenet)(t, frame[0], frame[1], frame[2], frame[3]); return frame; }
151 Если (!this->mTCoords)
153   Вызывает mDefaultTCoords.resize(this->mDescription.numVertices)
154   Записывает в this->mTCoords значение mDefaultTCoords.data()
155   Записывает в this->mTCoordStride значение sizeof(Vector2<Real>)
157   Записывает в this->mDescription.allowUpdateFrame значение this->mDescription.wantDynamicTangentSpaceUpdate
158   Если (this->mDescription.allowUpdateFrame)
160     Если (!this->mDescription.hasTangentSpaceVectors)
162       Записывает в this->mDescription.allowUpdateFrame значение false
165     Если (!this->mNormals)
167       Записывает в this->mDescription.allowUpdateFrame значение false
172 Вызывает this->ComputeIndices()
173 Вызывает InitializeTCoords()
174 Вызывает UpdatePositions()
175 Если (this->mDescription.allowUpdateFrame)
177   Вызывает this->UpdateFrame()
179 Иначе
179   Если (this->mNormals)
181     Вызывает this->UpdateNormals()
```

<a id="sym-645392"></a>

## gte::TubeMesh::TubeMesh::__anonc2414aec0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 115 · function

```
gte::TubeMesh::TubeMesh::__anonc2414aec0102(unsigned int row)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this, factor]
116 Возвращает mMedial->GetTime(row * factor)
```

<a id="sym-645393"></a>

## gte::TubeMesh::TubeMesh::__anonc2414aec0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 123 · function

```
gte::TubeMesh::TubeMesh::__anonc2414aec0202(unsigned int row)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this, factor]
124 Возвращает mMedial->GetTMin() + row * factor
```

<a id="sym-645394"></a>

## gte::TubeMesh::TubeMesh::__anonc2414aec0302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 131 · function

```
gte::TubeMesh::TubeMesh::__anonc2414aec0302(Real t)
```

Лямбда AST · строки 131–138

```
130 Захват лямбды — [this]
132 Объявляет — std::array<Vector3<Real>, 4> frame;
133 Записывает в frame[0] значение mMedial->GetPosition(t)
134 Записывает в frame[1] значение mMedial->GetTangent(t)
135 Записывает в frame[3] значение UnitCross(frame[1], mUpVector)
136 Записывает в frame[2] значение UnitCross(frame[3], frame[1])
137 Возвращает frame
```

<a id="sym-645395"></a>

## gte::TubeMesh::TubeMesh::__anonc2414aec0402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 144 · function

```
gte::TubeMesh::TubeMesh::__anonc2414aec0402(Real t)
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this]
145 Объявляет — std::array<Vector3<Real>, 4> frame;
146 Вызывает (*mFrenet)(t, frame[0], frame[1], frame[2], frame[3])
147 Возвращает frame
```

<a id="sym-645396"></a>

## gte::TubeMesh::GetMedial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 186 · function

```
std::shared_ptr<ParametricCurve<3,Real>> const & gte::TubeMesh::GetMedial() const
```

Границы Ctags · строки 186–189

```
188 Возвращает mMedial
```

<a id="sym-645397"></a>

## gte::TubeMesh::GetRadial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 192 · function

```
std::function<Real (Real)> const & gte::TubeMesh::GetRadial() const
```

Границы Ctags · строки 192–195

```
194 Возвращает mRadial
```

<a id="sym-645398"></a>

## gte::TubeMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 198 · function

```
bool gte::TubeMesh::IsClosed() const
```

AST · строки 198–201

```
200 Возвращает mClosed
```

<a id="sym-645399"></a>

## gte::TubeMesh::IsSampleByArcLength

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 204 · function

```
bool gte::TubeMesh::IsSampleByArcLength() const
```

AST · строки 204–207

```
206 Возвращает mSampleByArcLength
```

<a id="sym-645400"></a>

## gte::TubeMesh::GetUpVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 210 · function

```
Vector3<Real> const & gte::TubeMesh::GetUpVector() const
```

Границы Ctags · строки 210–213

```
212 Возвращает mUpVector
```

<a id="sym-645401"></a>

## gte::TubeMesh::InitializeTCoords

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 216 · function

```
void gte::TubeMesh::InitializeTCoords()
```

AST · строки 216–228

```
218 Объявляет — Vector2<Real>tcoord;
219 Цикл — for (unsigned int r = 0, i = 0; r < this->mDescription.numRows; ++r)
221   Записывает в tcoord[1] значение (Real)r / (Real)this->mDescription.rMax
222   Цикл — for (unsigned int c = 0; c <= this->mDescription.numCols; ++c, ++i)
224     Записывает в tcoord[0] значение (Real)c / (Real)this->mDescription.numCols
225     Записывает в this->TCoord(i) значение tcoord
```

<a id="sym-645402"></a>

## gte::TubeMesh::UpdatePositions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteTubeMesh.h, строка 231 · function

```
void gte::TubeMesh::UpdatePositions()
```

AST · строки 231–257

```
233 Объявляет — uint32_t row, col, v, save;
234 Цикл — for (row = 0, v = 0; row < this->mDescription.numRows; ++row, ++v)
236   Объявляет — Real t = mTSampler(row);
237   Объявляет — Real radius = mRadial(t);
239   Объявляет — std::array<Vector3<Real>, 4> frame = mFSampler(t);
240   Цикл — for (col = 0, save = v; col < this->mDescription.numCols; ++col, ++v)
242     Записывает в this->Position(v) значение frame[0] + radius * (mCosAngle[col] * frame[2] + mSinAngle[col] * frame[3])
245   Записывает в this->Position(v) значение this->Position(save)
248 Если (mClosed)
250   Цикл — for (col = 0; col < this->mDescription.numCols; ++col)
252     Объявляет — uint32_t i0 = col;
253     Объявляет — uint32_t i1 = col + this->mDescription.numCols * (this->mDescription.numRows - 1);
254     Записывает в this->Position(i1) значение this->Position(i0)
```

<a id="sym-645403"></a>

## gte::UIntegerALU32::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 28 · prototype

```
bool gte::UIntegerALU32::operator ==(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645415)

Комментарий исходника

```
Comparisons.  These are not generic.  They rely on their being caled
when the two BSNumber arguments to BSNumber::operatorX() are of the
form 1.u*2^p and 1.v*2^p.  The comparisons apply to 1.u and 1.v as
unsigned integers with their leading 1-bits aligned.
```

<a id="sym-645404"></a>

## gte::UIntegerALU32::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 29 · prototype

```
bool gte::UIntegerALU32::operator !=(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645416)

<a id="sym-645405"></a>

## gte::UIntegerALU32::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 30 · prototype

```
bool gte::UIntegerALU32::operator <(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645417)

<a id="sym-645406"></a>

## gte::UIntegerALU32::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 31 · prototype

```
bool gte::UIntegerALU32::operator <=(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645418)

<a id="sym-645407"></a>

## gte::UIntegerALU32::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 32 · prototype

```
bool gte::UIntegerALU32::operator >(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645419)

<a id="sym-645408"></a>

## gte::UIntegerALU32::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 33 · prototype

```
bool gte::UIntegerALU32::operator >=(UInteger const & number) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645420)

<a id="sym-645409"></a>

## gte::UIntegerALU32::Add

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 39 · prototype

```
void gte::UIntegerALU32::Add(UInteger const & n0,UInteger const & n1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645421)

Комментарий исходника

```
Arithmetic operations.  These are performed in-place; that is, the
result is stored in 'this' object.  The goal is to reduce the number of
object copies, much like the goal is for std::move.  The Sub function
requires the inputs to satisfy n0 > n1.
```

<a id="sym-645410"></a>

## gte::UIntegerALU32::Sub

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 40 · prototype

```
void gte::UIntegerALU32::Sub(UInteger const & n0,UInteger const & n1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645422)

<a id="sym-645411"></a>

## gte::UIntegerALU32::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 41 · prototype

```
void gte::UIntegerALU32::Mul(UInteger const & n0,UInteger const & n1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645423)

<a id="sym-645412"></a>

## gte::UIntegerALU32::ShiftLeft

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 45 · prototype

```
void gte::UIntegerALU32::ShiftLeft(UInteger const & number,int32_t shift)
```

[Разбор связанной реализации](symbols-0646.md#sym-645424)

Комментарий исходника

```
The shift is performed in-place; that is, the result is stored in
'this' object.
```

<a id="sym-645413"></a>

## gte::UIntegerALU32::ShiftRightToOdd

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 50 · prototype

```
int32_t gte::UIntegerALU32::ShiftRightToOdd(UInteger const & number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645425)

Комментарий исходника

```
The 'number' is even and positive.  It is shifted right to become an
odd number and the return value is the amount shifted.  The operation
is performed in-place; that is, the result is stored in 'this' object.
```

<a id="sym-645414"></a>

## gte::UIntegerALU32::GetPrefix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 57 · prototype

```
uint64_t gte::UIntegerALU32::GetPrefix(int32_t numRequested) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645426)

Комментарий исходника

```
Get a block of numRequested bits starting with the leading 1-bit of the
nonzero number.  The returned number has the prefix stored in the
high-order bits.  Additional bits are copied and used by the caller for
rounding.  This function supports conversions from 'float' and 'double'.
The input 'numRequested' is smaller than 64.
```

<a id="sym-645415"></a>

## gte::UIntegerALU32::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 62 · function

```
bool gte::UIntegerALU32::operator ==(UInteger const & number) const
```

AST · строки 62–85

```
64 Объявляет — UInteger const& self = *(UInteger const*)this;
65 Объявляет — int32_t numBits = self.GetNumBits();
66 Если (numBits != number.GetNumBits())
68   Возвращает false
71 Если (numBits > 0)
73   Объявляет — auto const& bits = self.GetBits();
74   Объявляет — auto const& nBits = number.GetBits();
75   Объявляет — int32_t const last = self.GetSize() - 1;
76   Цикл — for (int32_t i = last; i >= 0; --i)
78     Если (bits[i] != nBits[i])
80       Возвращает false
84 Возвращает true
```

<a id="sym-645416"></a>

## gte::UIntegerALU32::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 88 · function

```
bool gte::UIntegerALU32::operator !=(UInteger const & number) const
```

AST · строки 88–91

```
90 Возвращает !operator==(number)
```

<a id="sym-645417"></a>

## gte::UIntegerALU32::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 94 · function

```
bool gte::UIntegerALU32::operator <(UInteger const & number) const
```

AST · строки 94–152

```
96 Объявляет — UInteger const& self = *(UInteger const*)this;
97 Объявляет — int32_t nNumBits = number.GetNumBits();
98 Объявляет — auto const& nBits = number.GetBits();
100 Объявляет — int32_t numBits = self.GetNumBits();
101 Если (numBits > 0 && nNumBits > 0)
108   Объявляет — auto const& bits = self.GetBits();
109   Объявляет — int bitIndex0 = numBits - 1;
110   Объявляет — int bitIndex1 = nNumBits - 1;
111   Объявляет — int block0 = bitIndex0 / 32;
112   Объявляет — int block1 = bitIndex1 / 32;
113   Объявляет — int numBlockBits0 = 1 + (bitIndex0 % 32);
114   Объявляет — int numBlockBits1 = 1 + (bitIndex1 % 32);
115   Объявляет — uint64_t n0shift = bits[block0];
116   Объявляет — uint64_t n1shift = nBits[block1];
117   Цикл с условием — while (block0 >= 0 && block1 >= 0)
120     Объявляет — uint32_t value0 = (uint32_t)((n0shift << (32 - numBlockBits0)) & 0x00000000FFFFFFFFull);
121     Объявляет — uint32_t value1 = (uint32_t)((n1shift << (32 - numBlockBits1)) & 0x00000000FFFFFFFFull);
125     Если (--block0 >= 0)
127       Записывает в n0shift значение bits[block0]
128       Обновляет value0 операцией |= с (uint32_t)((n0shift >> numBlockBits0) & 0x00000000FFFFFFFFull)
130     Если (--block1 >= 0)
132       Записывает в n1shift значение nBits[block1]
133       Обновляет value1 операцией |= с (uint32_t)((n1shift >> numBlockBits1) & 0x00000000FFFFFFFFull)
135     Если (value0 < value1)
137       Возвращает true
139     Если (value0 > value1)
141       Возвращает false
144   Возвращает block0 < block1
146 Иначе
150   Возвращает (nNumBits > 0)
```

<a id="sym-645418"></a>

## gte::UIntegerALU32::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 155 · function

```
bool gte::UIntegerALU32::operator <=(UInteger const & number) const
```

AST · строки 155–158

```
157 Возвращает operator<(number) || operator==(number)
```

<a id="sym-645419"></a>

## gte::UIntegerALU32::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 161 · function

```
bool gte::UIntegerALU32::operator >(UInteger const & number) const
```

AST · строки 161–164

```
163 Возвращает !operator<=(number)
```

<a id="sym-645420"></a>

## gte::UIntegerALU32::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 167 · function

```
bool gte::UIntegerALU32::operator >=(UInteger const & number) const
```

AST · строки 167–170

```
169 Возвращает !operator<(number)
```

<a id="sym-645421"></a>

## gte::UIntegerALU32::Add

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 173 · function

```
void gte::UIntegerALU32::Add(UInteger const & n0,UInteger const & n1)
```

AST · строки 173–237

```
175 Объявляет — UInteger& self = *(UInteger*)this;
176 Объявляет — int32_t n0NumBits = n0.GetNumBits();
177 Объявляет — int32_t n1NumBits = n1.GetNumBits();
181 Объявляет — int numBits = std::max(n0NumBits, n1NumBits) + 1;
182 Вызывает self.SetNumBits(numBits)
183 Вызывает self.SetBack(0)
186 Объявляет — int32_t numElements0 = n0.GetSize();
187 Объявляет — int32_t numElements1 = n1.GetSize();
190 Объявляет — auto const& u0 = (numElements0 >= numElements1 ? n0.GetBits() : n1.GetBits());
192 Объявляет — auto const& u1 = (numElements0 >= numElements1 ? n1.GetBits() : n0.GetBits());
194 Объявляет — auto numElements = std::minmax(numElements0, numElements1);
197 Объявляет — auto& bits = self.GetBits();
198 Объявляет — uint64_t carry = 0, sum;
199 Объявляет — int32_t i;
200 Цикл — for (i = 0; i < numElements.first; ++i)
202   Записывает в sum значение u0[i] + (u1[i] + carry)
203   Записывает в bits[i] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
204   Записывает в carry значение (sum >> 32)
209 Если (carry > 0)
211   Цикл — for (/**/; i < numElements.second; ++i)
213     Записывает в sum значение u0[i] + carry
214     Записывает в bits[i] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
215     Записывает в carry значение (sum >> 32)
217   Если (carry > 0)
219     Записывает в bits[i] значение (uint32_t)(carry & 0x00000000FFFFFFFFull)
222 Иначе
224   Цикл — for (/**/; i < numElements.second; ++i)
226     Записывает в bits[i] значение u0[i]
231 Объявляет — uint32_t firstBitIndex = (numBits - 1) % 32;
232 Объявляет — uint32_t mask = (1 << firstBitIndex);
233 Если ((mask & self.GetBack()) == 0)
235   Вызывает self.SetNumBits(--numBits)
```

<a id="sym-645422"></a>

## gte::UIntegerALU32::Sub

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 240 · function

```
void gte::UIntegerALU32::Sub(UInteger const & n0,UInteger const & n1)
```

AST · строки 240–313

```
242 Объявляет — UInteger& self = *(UInteger*)this;
243 Объявляет — int32_t n0NumBits = n0.GetNumBits();
244 Объявляет — auto const& n0Bits = n0.GetBits();
245 Объявляет — auto const& n1Bits = n1.GetBits();
254 Объявляет — int32_t numElements0 = n0.GetSize();
255 Объявляет — int32_t numElements1 = n1.GetSize();
259 Объявляет — UInteger n2(n0NumBits);
260 Объявляет — auto& n2Bits = n2.GetBits();
261 Объявляет — int32_t i;
262 Цикл — for (i = 0; i < numElements1; ++i)
264   Записывает в n2Bits[i] значение ~n1Bits[i]
266 Цикл — for (/**/; i < numElements0; ++i)
268   Записывает в n2Bits[i] значение ~0u
272 Объявляет — uint64_t carry = 1, sum;
273 Цикл — for (i = 0; i < numElements0; ++i)
275   Записывает в sum значение n2Bits[i] + carry
276   Записывает в n2Bits[i] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
277   Записывает в carry значение (sum >> 32)
282 Вызывает self.SetNumBits(n0NumBits + 1)
283 Вызывает self.SetBack(0)
286 Объявляет — auto& bits = self.GetBits();
287 Цикл — for (i = 0, carry = 0; i < numElements0; ++i)
289   Записывает в sum значение n2Bits[i] + (n0Bits[i] + carry)
290   Записывает в bits[i] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
291   Записывает в carry значение (sum >> 32)
295 Объявляет — int32_t block;
296 Цикл — for (block = numElements0 - 1; block >= 0; --block)
298   Если (bits[block] > 0)
300     Выходит из ближайшего цикла или switch — break;
305 Если (block < 0)
307   Записывает в self значение 0
309 Иначе
311   Вызывает self.SetNumBits(32 * block + GetLeadingBit(bits[block]) + 1)
```

<a id="sym-645423"></a>

## gte::UIntegerALU32::Mul

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 316 · function

```
void gte::UIntegerALU32::Mul(UInteger const & n0,UInteger const & n1)
```

AST · строки 316–397

```
318 Объявляет — UInteger& self = *(UInteger*)this;
319 Объявляет — int32_t n0NumBits = n0.GetNumBits();
320 Объявляет — int32_t n1NumBits = n1.GetNumBits();
321 Объявляет — auto const& n0Bits = n0.GetBits();
322 Объявляет — auto const& n1Bits = n1.GetBits();
325 Объявляет — int numBits = n0NumBits + n1NumBits;
326 Вызывает self.SetNumBits(numBits)
327 Объявляет — auto& bits = self.GetBits();
330 Объявляет — UInteger product(numBits);
331 Объявляет — auto& pBits = product.GetBits();
334 Объявляет — int32_t const numElements0 = n0.GetSize();
335 Объявляет — int32_t const numElements1 = n1.GetSize();
336 Объявляет — int32_t const numElements = self.GetSize();
339 Объявляет — int32_t i0, i1, i2;
340 Объявляет — uint64_t term, sum;
346 Объявляет — uint64_t block0 = n0Bits[0];
347 Объявляет — uint64_t carry = 0;
348 Цикл — for (i1 = 0; i1 < numElements1; ++i1)
350   Записывает в term значение block0 * n1Bits[i1] + carry
351   Записывает в bits[i1] значение (uint32_t)(term & 0x00000000FFFFFFFFull)
352   Записывает в carry значение (term >> 32)
354 Если (i1 < numElements)
356   Записывает в bits[i1] значение (uint32_t)(carry & 0x00000000FFFFFFFFull)
359 Цикл — for (i0 = 1; i0 < numElements0; ++i0)
362   Записывает в block0 значение n0Bits[i0]
363   Записывает в carry значение 0
364   Цикл — for (i1 = 0, i2 = i0; i1 < numElements1; ++i1, ++i2)
366     Записывает в term значение block0 * n1Bits[i1] + carry
367     Записывает в pBits[i2] значение (uint32_t)(term & 0x00000000FFFFFFFFull)
368     Записывает в carry значение (term >> 32)
370   Если (i2 < numElements)
372     Записывает в pBits[i2] значение (uint32_t)(carry & 0x00000000FFFFFFFFull)
376   Записывает в carry значение 0
377   Цикл — for (i1 = 0, i2 = i0; i1 < numElements1; ++i1, ++i2)
379     Записывает в sum значение pBits[i2] + (bits[i2] + carry)
380     Записывает в bits[i2] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
381     Записывает в carry значение (sum >> 32)
383   Если (i2 < numElements)
385     Записывает в sum значение pBits[i2] + carry
386     Записывает в bits[i2] значение (uint32_t)(sum & 0x00000000FFFFFFFFull)
391 Объявляет — uint32_t firstBitIndex = (numBits - 1) % 32;
392 Объявляет — uint32_t mask = (1 << firstBitIndex);
393 Если ((mask & self.GetBack()) == 0)
395   Вызывает self.SetNumBits(--numBits)
```

<a id="sym-645424"></a>

## gte::UIntegerALU32::ShiftLeft

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 400 · function

```
void gte::UIntegerALU32::ShiftLeft(UInteger const & number,int32_t shift)
```

AST · строки 400–452

```
402 Объявляет — UInteger& self = *(UInteger*)this;
403 Объявляет — int32_t nNumBits = number.GetNumBits();
404 Объявляет — auto const& nBits = number.GetBits();
407 Вызывает self.SetNumBits(nNumBits + shift)
410 Объявляет — auto& bits = self.GetBits();
411 Объявляет — int32_t const shiftBlock = shift / 32;
412 Цикл — for (int32_t i = 0; i < shiftBlock; ++i)
414   Записывает в bits[i] значение 0
418 Объявляет — int32_t const numInElements = number.GetSize();
419 Объявляет — int32_t const lshift = shift % 32;
420 Объявляет — int32_t i, j;
421 Если (lshift > 0)
427   Объявляет — int32_t const rshift = 32 - lshift;
428   Объявляет — uint32_t prev = 0, curr;
429   Цикл — for (i = shiftBlock, j = 0; j < numInElements; ++i, ++j)
431     Записывает в curr значение nBits[j]
432     Записывает в bits[i] значение (curr << lshift) | (prev >> rshift)
433     Записывает в prev значение curr
435   Если (i < self.GetSize())
440     Записывает в bits[i] значение (prev >> rshift)
443 Иначе
447   Цикл — for (i = shiftBlock, j = 0; j < numInElements; ++i, ++j)
449     Записывает в bits[i] значение nBits[j]
```

<a id="sym-645425"></a>

## gte::UIntegerALU32::ShiftRightToOdd

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 455 · function

```
int32_t gte::UIntegerALU32::ShiftRightToOdd(UInteger const & number)
```

AST · строки 455–510

```
457 Объявляет — UInteger& self = *(UInteger*)this;
458 Объявляет — auto const& nBits = number.GetBits();
461 Объявляет — int32_t const numElements = number.GetSize();
462 Объявляет — int32_t const numM1 = numElements - 1;
463 Объявляет — int32_t firstBitIndex = 32 * numM1 + GetLeadingBit(nBits[numM1]);
466 Объявляет — int32_t lastBitIndex = -1;
467 Цикл — for (int32_t block = 0; block < numElements; ++block)
469   Объявляет — uint32_t value = nBits[block];
470   Если (value > 0)
472     Записывает в lastBitIndex значение 32 * block + GetTrailingBit(value)
473     Выходит из ближайшего цикла или switch — break;
478 Вызывает self.SetNumBits(firstBitIndex - lastBitIndex + 1)
479 Объявляет — auto& bits = self.GetBits();
480 Объявляет — int32_t const numBlocks = self.GetSize();
483 Объявляет — int32_t const shiftBlock = lastBitIndex / 32;
484 Объявляет — int32_t rshift = lastBitIndex % 32;
485 Если (rshift > 0)
487   Объявляет — int32_t const lshift = 32 - rshift;
488   Объявляет — int32_t i, j = shiftBlock;
489   Объявляет — uint32_t curr = nBits[j++];
490   Цикл — for (i = 0; j < numElements; ++i, ++j)
492     Объявляет — uint32_t next = nBits[j];
493     Записывает в bits[i] значение (curr >> rshift) | (next << lshift)
494     Записывает в curr значение next
496   Если (i < numBlocks)
498     Записывает в bits[i] значение (curr >> rshift)
501 Иначе
503   Цикл — for (int32_t i = 0, j = shiftBlock; i < numBlocks; ++i, ++j)
505     Записывает в bits[i] значение nBits[j]
509 Возвращает rshift + 32 * shiftBlock
```

<a id="sym-645426"></a>

## gte::UIntegerALU32::GetPrefix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerALU32.h, строка 513 · function

```
uint64_t gte::UIntegerALU32::GetPrefix(int32_t numRequested) const
```

AST · строки 513–559

```
515 Объявляет — UInteger const& self = *(UInteger const*)this;
516 Объявляет — auto const& bits = self.GetBits();
519 Объявляет — int32_t bitIndex = self.GetNumBits() - 1;
520 Объявляет — int32_t blockIndex = bitIndex / 32;
521 Объявляет — uint64_t prefix = bits[blockIndex];
524 Объявляет — int32_t firstBitIndex = bitIndex % 32;
525 Объявляет — int32_t numBlockBits = firstBitIndex + 1;
529 Объявляет — int32_t targetIndex = 63;
530 Обновляет prefix операцией <<= с targetIndex - firstBitIndex
531 Обновляет numRequested операцией -= с numBlockBits
532 Обновляет targetIndex операцией -= с numBlockBits
534 Если (numRequested > 0 && --blockIndex >= 0)
540   Объявляет — uint64_t nextBlock = bits[blockIndex];
541   Обновляет nextBlock операцией <<= с targetIndex - 31
542   Обновляет prefix операцией |= с nextBlock
543   Обновляет numRequested операцией -= с 32
544   Обновляет targetIndex операцией -= с 32
546   Если (numRequested > 0 && --blockIndex >= 0)
552     Записывает в nextBlock значение bits[blockIndex]
553     Обновляет nextBlock операцией >>= с 31 - targetIndex
554     Обновляет prefix операцией |= с nextBlock
558 Возвращает prefix
```

<a id="sym-645427"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 19 · function

```
UIntegerAP32::UIntegerAP32()
```

AST · строки 19–23

```
20 Инициализирует — : mNumBits(0)
22 Пустое тело функции.
```

<a id="sym-645428"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 25 · function

```
UIntegerAP32::UIntegerAP32(UIntegerAP32 const & number)
```

AST · строки 25–28

```
27 Записывает в *this значение number
```

<a id="sym-645429"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 30 · function

```
UIntegerAP32::UIntegerAP32(uint32_t number)
```

AST · строки 30–48

```
32 Если (number > 0)
34   Объявляет — int32_t first = GetLeadingBit(number);
35   Объявляет — int32_t last = GetTrailingBit(number);
36   Записывает в mNumBits значение first - last + 1
37   Вызывает mBits.resize(1)
38   Записывает в mBits[0] значение (number >> last)
40 Иначе
42   Записывает в mNumBits значение 0
45 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERAP32_STATISTICS)
46   Вызывает AtomicMax(msMaxSize, mBits.size())
```

<a id="sym-645430"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 50 · function

```
UIntegerAP32::UIntegerAP32(uint64_t number)
```

AST · строки 50–73

```
52 Если (number > 0)
54   Объявляет — int32_t first = GetLeadingBit(number);
55   Объявляет — int32_t last = GetTrailingBit(number);
56   Обновляет number операцией >>= с last
57   Записывает в mNumBits значение first - last + 1
58   Вызывает mBits.resize(1 + (mNumBits - 1) / 32)
59   Записывает в mBits[0] значение (uint32_t)(number & 0x00000000FFFFFFFFull)
60   Если (mBits.size() > 1)
62     Записывает в mBits[1] значение (uint32_t)((number >> 32) & 0x00000000FFFFFFFFull)
65 Иначе
67   Записывает в mNumBits значение 0
70 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERAP32_STATISTICS)
71   Вызывает AtomicMax(msMaxSize, mBits.size())
```

<a id="sym-645431"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 75 · function

```
UIntegerAP32::UIntegerAP32(int numBits)
```

AST · строки 75–83

```
76 Инициализирует — : mNumBits(numBits), mBits(1 + (numBits - 1) / 32)
80 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERAP32_STATISTICS)
81   Вызывает AtomicMax(msMaxSize, mBits.size())
```

<a id="sym-645432"></a>

## UIntegerAP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 85 · function

```
UIntegerAP32 & UIntegerAP32::operator =(UIntegerAP32 const & number)
```

Границы Ctags · строки 85–90

```
87 Записывает в mNumBits значение number.mNumBits
88 Записывает в mBits значение number.mBits
89 Возвращает *this
```

<a id="sym-645433"></a>

## UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 92 · function

```
UIntegerAP32::UIntegerAP32(UIntegerAP32 && number)
```

AST · строки 92–95

```
94 Записывает в *this значение std::move(number)
```

<a id="sym-645434"></a>

## UIntegerAP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 97 · function

```
UIntegerAP32 & UIntegerAP32::operator =(UIntegerAP32 && number)
```

Границы Ctags · строки 97–103

```
99 Записывает в mNumBits значение number.mNumBits
100 Записывает в mBits значение std::move(number.mBits)
101 Записывает в number.mNumBits значение 0
102 Возвращает *this
```

<a id="sym-645435"></a>

## UIntegerAP32::SetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 105 · function

```
void UIntegerAP32::SetNumBits(uint32_t numBits)
```

AST · строки 105–120

```
107 Записывает в mNumBits значение numBits
108 Если (mNumBits > 0)
110   Вызывает mBits.resize(1 + (numBits - 1) / 32)
112 Иначе
114   Вызывает mBits.clear()
117 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERAP32_STATISTICS)
118   Вызывает AtomicMax(msMaxSize, mBits.size())
```

<a id="sym-645436"></a>

## UIntegerAP32::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 122 · function

```
bool UIntegerAP32::Write(std::ofstream & output) const
```

AST · строки 122–136

```
124 Если (output.write((char const*)&mNumBits, sizeof(mNumBits)).bad())
126   Возвращает false
129 Объявляет — std::size_t size = mBits.size();
130 Если (output.write((char const*)&size, sizeof(size)).bad())
132   Возвращает false
135 Возвращает output.write((char const*)&mBits[0], size*sizeof(mBits[0])).good()
```

<a id="sym-645437"></a>

## UIntegerAP32::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.cpp, строка 138 · function

```
bool UIntegerAP32::Read(std::ifstream & input)
```

AST · строки 138–153

```
140 Если (input.read((char*)&mNumBits, sizeof(mNumBits)).bad())
142   Возвращает false
145 Объявляет — std::size_t size;
146 Если (input.read((char*)&size, sizeof(size)).bad())
148   Возвращает false
151 Вызывает mBits.resize(size)
152 Возвращает input.read((char*)&mBits[0], size*sizeof(mBits[0])).good()
```

<a id="sym-645438"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 44 · prototype

```
gte::UIntegerAP32::UIntegerAP32()
```

[Разбор связанной реализации](symbols-0646.md#sym-645427)

Комментарий исходника

```
Construction.
```

<a id="sym-645439"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 45 · prototype

```
gte::UIntegerAP32::UIntegerAP32(UIntegerAP32 const & number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645428)

<a id="sym-645440"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 46 · prototype

```
gte::UIntegerAP32::UIntegerAP32(uint32_t number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645429)

<a id="sym-645441"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 47 · prototype

```
gte::UIntegerAP32::UIntegerAP32(uint64_t number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645430)

<a id="sym-645442"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 48 · prototype

```
gte::UIntegerAP32::UIntegerAP32(int numBits)
```

[Разбор связанной реализации](symbols-0646.md#sym-645431)

<a id="sym-645443"></a>

## gte::UIntegerAP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 51 · prototype

```
UIntegerAP32 & gte::UIntegerAP32::operator =(UIntegerAP32 const & number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645432)

Комментарий исходника

```
Assignment.
```

<a id="sym-645444"></a>

## gte::UIntegerAP32::UIntegerAP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 54 · prototype

```
gte::UIntegerAP32::UIntegerAP32(UIntegerAP32 && number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645433)

Комментарий исходника

```
Support for std::move.
```

<a id="sym-645445"></a>

## gte::UIntegerAP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 55 · prototype

```
UIntegerAP32 & gte::UIntegerAP32::operator =(UIntegerAP32 && number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645434)

<a id="sym-645446"></a>

## gte::UIntegerAP32::SetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 58 · prototype

```
void gte::UIntegerAP32::SetNumBits(uint32_t numBits)
```

[Разбор связанной реализации](symbols-0646.md#sym-645435)

Комментарий исходника

```
Member access.
```

<a id="sym-645447"></a>

## gte::UIntegerAP32::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 59 · prototype

```
int32_t gte::UIntegerAP32::GetNumBits() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645457)

<a id="sym-645448"></a>

## gte::UIntegerAP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 60 · prototype

```
std::vector<uint32_t> const & gte::UIntegerAP32::GetBits() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645458)

<a id="sym-645449"></a>

## gte::UIntegerAP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 61 · prototype

```
std::vector<uint32_t> & gte::UIntegerAP32::GetBits()
```

[Разбор связанной реализации](symbols-0646.md#sym-645459)

<a id="sym-645450"></a>

## gte::UIntegerAP32::SetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 62 · prototype

```
void gte::UIntegerAP32::SetBack(uint32_t value)
```

[Разбор связанной реализации](symbols-0646.md#sym-645460)

<a id="sym-645451"></a>

## gte::UIntegerAP32::GetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 63 · prototype

```
uint32_t gte::UIntegerAP32::GetBack() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645461)

<a id="sym-645452"></a>

## gte::UIntegerAP32::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 64 · prototype

```
int32_t gte::UIntegerAP32::GetSize() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645462)

<a id="sym-645453"></a>

## gte::UIntegerAP32::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 69 · prototype

```
bool gte::UIntegerAP32::Write(std::ofstream & output) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645436)

Комментарий исходника

```
Disk input/output.  The fstream objects should be created using
std::ios::binary.  The return value is 'true' iff the operation
was successful.
```

<a id="sym-645454"></a>

## gte::UIntegerAP32::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 70 · prototype

```
bool gte::UIntegerAP32::Read(std::ifstream & input)
```

[Разбор связанной реализации](symbols-0646.md#sym-645437)

<a id="sym-645455"></a>

## gte::UIntegerAP32::SetMaxSizeToZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 81 · function

```
void gte::UIntegerAP32::SetMaxSizeToZero()
```

Выполняет присваивание msMaxSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в msMaxSize значение 0
```

<a id="sym-645456"></a>

## gte::UIntegerAP32::GetMaxSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 82 · function

```
size_t gte::UIntegerAP32::GetMaxSize()
```

AST · строки 82–82

```
82 Возвращает msMaxSize
```

<a id="sym-645457"></a>

## gte::UIntegerAP32::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 87 · function

```
int32_t gte::UIntegerAP32::GetNumBits() const
```

AST · строки 87–90

```
89 Возвращает mNumBits
```

<a id="sym-645458"></a>

## gte::UIntegerAP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 92 · function

```
std::vector<uint32_t> const & gte::UIntegerAP32::GetBits() const
```

Границы Ctags · строки 92–95

```
94 Возвращает mBits
```

<a id="sym-645459"></a>

## gte::UIntegerAP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 97 · function

```
std::vector<uint32_t> & gte::UIntegerAP32::GetBits()
```

Границы Ctags · строки 97–100

```
99 Возвращает mBits
```

<a id="sym-645460"></a>

## gte::UIntegerAP32::SetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 102 · function

```
void gte::UIntegerAP32::SetBack(uint32_t value)
```

AST · строки 102–105

```
104 Записывает в mBits.back() значение value
```

<a id="sym-645461"></a>

## gte::UIntegerAP32::GetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 107 · function

```
uint32_t gte::UIntegerAP32::GetBack() const
```

Возвращает результат mBits.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает mBits.back()
```

<a id="sym-645462"></a>

## gte::UIntegerAP32::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerAP32.h, строка 112 · function

```
int32_t gte::UIntegerAP32::GetSize() const
```

AST · строки 112–115

```
114 Возвращает static_cast<int32_t>(mBits.size())
```

<a id="sym-645463"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 50 · prototype

```
gte::UIntegerFP32::UIntegerFP32()
```

[Разбор связанной реализации](symbols-0646.md#sym-645482)

Комментарий исходника

```
Construction.
```

<a id="sym-645464"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 51 · prototype

```
gte::UIntegerFP32::UIntegerFP32(UIntegerFP32 const & number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645483)

<a id="sym-645465"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 52 · prototype

```
gte::UIntegerFP32::UIntegerFP32(uint32_t number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645484)

<a id="sym-645466"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 53 · prototype

```
gte::UIntegerFP32::UIntegerFP32(uint64_t number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645485)

<a id="sym-645467"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 54 · prototype

```
gte::UIntegerFP32::UIntegerFP32(int numBits)
```

[Разбор связанной реализации](symbols-0646.md#sym-645486)

<a id="sym-645468"></a>

## gte::UIntegerFP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 57 · prototype

```
UIntegerFP32 & gte::UIntegerFP32::operator =(UIntegerFP32 const & number)
```

Комментарий исходника

```
Assignment.  Only mSize elements are copied.
```

<a id="sym-645469"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 66 · prototype

```
gte::UIntegerFP32::UIntegerFP32(UIntegerFP32 && number)
```

[Разбор связанной реализации](symbols-0646.md#sym-645488)

Комментарий исходника

```
Support for std::move.  The interface is required by BSNumber, but the
std::move of std::array is a copy (no pointer stealing).  Moreover,
a std::array object in this class typically uses smaller than N
elements, the actual size stored in mSize, so we do not want to move
everything.  Therefore, the move operator only copies the bits BUT
BUT 'number' is modified as if you have stolen the data (mNumBits and
mSize set to zero).
```

<a id="sym-645470"></a>

## gte::UIntegerFP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 67 · prototype

```
UIntegerFP32 & gte::UIntegerFP32::operator =(UIntegerFP32 && number)
```

Реализация для этой записи пока не установлена.

<a id="sym-645471"></a>

## gte::UIntegerFP32::SetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 70 · prototype

```
void gte::UIntegerFP32::SetNumBits(uint32_t numBits)
```

[Разбор связанной реализации](symbols-0646.md#sym-645490)

Комментарий исходника

```
Member access.
```

<a id="sym-645472"></a>

## gte::UIntegerFP32::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 71 · prototype

```
int32_t gte::UIntegerFP32::GetNumBits() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645491)

<a id="sym-645473"></a>

## gte::UIntegerFP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 72 · prototype

```
std::array<uint32_t,N> const & gte::UIntegerFP32::GetBits() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645492)

<a id="sym-645474"></a>

## gte::UIntegerFP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 73 · prototype

```
std::array<uint32_t,N> & gte::UIntegerFP32::GetBits()
```

[Разбор связанной реализации](symbols-0646.md#sym-645493)

<a id="sym-645475"></a>

## gte::UIntegerFP32::SetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 74 · prototype

```
void gte::UIntegerFP32::SetBack(uint32_t value)
```

[Разбор связанной реализации](symbols-0646.md#sym-645494)

<a id="sym-645476"></a>

## gte::UIntegerFP32::GetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 75 · prototype

```
uint32_t gte::UIntegerFP32::GetBack() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645495)

<a id="sym-645477"></a>

## gte::UIntegerFP32::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 76 · prototype

```
int32_t gte::UIntegerFP32::GetSize() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645496)

<a id="sym-645478"></a>

## gte::UIntegerFP32::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 81 · prototype

```
bool gte::UIntegerFP32::Write(std::ofstream & output) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645497)

Комментарий исходника

```
Disk input/output.  The fstream objects should be created using
std::ios::binary.  The return value is 'true' iff the operation
was successful.
```

<a id="sym-645479"></a>

## gte::UIntegerFP32::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 82 · prototype

```
bool gte::UIntegerFP32::Read(std::ifstream & input)
```

[Разбор связанной реализации](symbols-0646.md#sym-645498)

<a id="sym-645480"></a>

## gte::UIntegerFP32::SetMaxSizeToZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 93 · function

```
void gte::UIntegerFP32::SetMaxSizeToZero()
```

Выполняет присваивание msMaxSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в msMaxSize значение 0
```

<a id="sym-645481"></a>

## gte::UIntegerFP32::GetMaxSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 94 · function

```
int32_t gte::UIntegerFP32::GetMaxSize()
```

AST · строки 94–94

```
94 Возвращает msMaxSize
```

<a id="sym-645482"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 100 · function

```
gte::UIntegerFP32::UIntegerFP32()
```

AST · строки 100–106

```
101 Инициализирует — : mNumBits(0), mSize(0)
105 Операция — static_assert(N >= 1, "Invalid size N.");
```

<a id="sym-645483"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 109 · function

```
gte::UIntegerFP32::UIntegerFP32(UIntegerFP32 const & number)
```

AST · строки 109–114

```
111 Операция — static_assert(N >= 1, "Invalid size N.");
113 Записывает в *this значение number
```

<a id="sym-645484"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 117 · function

```
gte::UIntegerFP32::UIntegerFP32(uint32_t number)
```

AST · строки 117–138

```
119 Операция — static_assert(N >= 1, "Invalid size N.");
121 Если (number > 0)
123   Объявляет — int32_t first = GetLeadingBit(number);
124   Объявляет — int32_t last = GetTrailingBit(number);
125   Записывает в mNumBits значение first - last + 1
126   Записывает в mSize значение 1
127   Записывает в mBits[0] значение (number >> last)
129 Иначе
131   Записывает в mNumBits значение 0
132   Записывает в mSize значение 0
135 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERFP32_STATISTICS)
136   Вызывает AtomicMax(msMaxSize, mSize)
```

<a id="sym-645485"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 141 · function

```
gte::UIntegerFP32::UIntegerFP32(uint64_t number)
```

AST · строки 141–167

```
143 Операция — static_assert(N >= 2, "N not large enough to store 64-bit integers.");
145 Если (number > 0)
147   Объявляет — int32_t first = GetLeadingBit(number);
148   Объявляет — int32_t last = GetTrailingBit(number);
149   Обновляет number операцией >>= с last
150   Записывает в mNumBits значение first - last + 1
151   Записывает в mSize значение 1 + (mNumBits - 1) / 32
152   Записывает в mBits[0] значение (uint32_t)(number & 0x00000000FFFFFFFFull)
153   Если (mSize > 1)
155     Записывает в mBits[1] значение (uint32_t)((number >> 32) & 0x00000000FFFFFFFFull)
158 Иначе
160   Записывает в mNumBits значение 0
161   Записывает в mSize значение 0
164 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERFP32_STATISTICS)
165   Вызывает AtomicMax(msMaxSize, mSize)
```

<a id="sym-645486"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 170 · function

```
gte::UIntegerFP32::UIntegerFP32(int numBits)
```

AST · строки 170–184

```
171 Инициализирует — : mNumBits(numBits), mSize(1 + (numBits - 1) / 32)
175 Операция — static_assert(N >= 1, "Invalid size N.");
177 Ветка препроцессора — #if defined(GTE_ASSERT_ON_UINTEGERFP32_OUT_OF_RANGE)
178   Вызывает LogAssert(mSize <= N, "N not large enough to store number of bits.")
181 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERFP32_STATISTICS)
182   Вызывает AtomicMax(msMaxSize, mSize)
```

<a id="sym-645487"></a>

## gte::UIntegerFP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 187 · function

```
UIntegerFP32<N> & gte::UIntegerFP32::operator =(UIntegerFP32 const & number)
```

Границы Ctags · строки 187–196

```
189 Операция — static_assert(N >= 1, "Invalid size N.");
191 Записывает в mNumBits значение number.mNumBits
192 Записывает в mSize значение number.mSize
193 Вызывает std::copy(number.mBits.begin(), number.mBits.begin() + mSize, mBits.begin())
195 Возвращает *this
```

<a id="sym-645488"></a>

## gte::UIntegerFP32::UIntegerFP32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 199 · function

```
gte::UIntegerFP32::UIntegerFP32(UIntegerFP32 && number)
```

AST · строки 199–202

```
201 Записывает в *this значение std::move(number)
```

<a id="sym-645489"></a>

## gte::UIntegerFP32::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 205 · function

```
UIntegerFP32<N> & gte::UIntegerFP32::operator =(UIntegerFP32 && number)
```

Границы Ctags · строки 205–214

```
207 Записывает в mNumBits значение number.mNumBits
208 Записывает в mSize значение number.mSize
209 Вызывает std::copy(number.mBits.begin(), number.mBits.begin() + mSize, mBits.begin())
211 Записывает в number.mNumBits значение 0
212 Записывает в number.mSize значение 0
213 Возвращает *this
```

<a id="sym-645490"></a>

## gte::UIntegerFP32::SetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 217 · function

```
void gte::UIntegerFP32::SetNumBits(uint32_t numBits)
```

AST · строки 217–229

```
219 Записывает в mNumBits значение numBits
220 Записывает в mSize значение 1 + (numBits - 1) / 32
222 Ветка препроцессора — #if defined(GTE_ASSERT_ON_UINTEGERFP32_OUT_OF_RANGE)
223   Вызывает LogAssert(mSize <= N, "N not large enough to store number of bits.")
226 Ветка препроцессора — #if defined(GTE_COLLECT_UINTEGERFP32_STATISTICS)
227   Вызывает AtomicMax(msMaxSize, mSize)
```

<a id="sym-645491"></a>

## gte::UIntegerFP32::GetNumBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 232 · function

```
int32_t gte::UIntegerFP32::GetNumBits() const
```

AST · строки 232–235

```
234 Возвращает mNumBits
```

<a id="sym-645492"></a>

## gte::UIntegerFP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 238 · function

```
std::array<uint32_t,N> const & gte::UIntegerFP32::GetBits() const
```

Границы Ctags · строки 238–241

```
240 Возвращает mBits
```

<a id="sym-645493"></a>

## gte::UIntegerFP32::GetBits

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 244 · function

```
std::array<uint32_t,N> & gte::UIntegerFP32::GetBits()
```

Границы Ctags · строки 244–247

```
246 Возвращает mBits
```

<a id="sym-645494"></a>

## gte::UIntegerFP32::SetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 250 · function

```
void gte::UIntegerFP32::SetBack(uint32_t value)
```

AST · строки 250–253

```
252 Записывает в mBits[mSize - 1] значение value
```

<a id="sym-645495"></a>

## gte::UIntegerFP32::GetBack

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 256 · function

```
uint32_t gte::UIntegerFP32::GetBack() const
```

AST · строки 256–259

```
258 Возвращает mBits[mSize - 1]
```

<a id="sym-645496"></a>

## gte::UIntegerFP32::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 262 · function

```
int32_t gte::UIntegerFP32::GetSize() const
```

AST · строки 262–265

```
264 Возвращает mSize
```

<a id="sym-645497"></a>

## gte::UIntegerFP32::Write

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 268 · function

```
bool gte::UIntegerFP32::Write(std::ofstream & output) const
```

AST · строки 268–282

```
270 Если (output.write((char const*)&mNumBits, sizeof(mNumBits)).bad())
272   Возвращает false
275 Если (output.write((char const*)&mSize, sizeof(mSize)).bad())
277   Возвращает false
280 Возвращает output.write((char const*)&mBits[0], mSize*sizeof(mBits[0])).good()
```

<a id="sym-645498"></a>

## gte::UIntegerFP32::Read

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUIntegerFP32.h, строка 285 · function

```
bool gte::UIntegerFP32::Read(std::ifstream & input)
```

AST · строки 285–298

```
287 Если (input.read((char*)&mNumBits, sizeof(mNumBits)).bad())
289   Возвращает false
292 Если (input.read((char*)&mSize, sizeof(mSize)).bad())
294   Возвращает false
297 Возвращает input.read((char*)&mBits[0], mSize*sizeof(mBits[0])).good()
```

<a id="sym-645499"></a>

## gte::UniqueVerticesTriangles::UniqueVerticesTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 45 · prototype

```
gte::UniqueVerticesTriangles::UniqueVerticesTriangles(std::vector<VertexType> const & inVertices,std::vector<VertexType> & outVertices,std::vector<int> & outIndices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645503)

Комментарий исходника

```
Triangle soup.  The input vertex array consists of triples of vertices,
each triple representing a triangle.  The array 'inVertices' must have
a multiple of 3 elements.  An array 'outVertices' of unique vertices
and an array 'outIndices' of 'inVertices.size()/3' unique index triples
are computed.  The indices are relative to the array of unique vertices
and each index triple represents a triangle.
```

<a id="sym-645500"></a>

## gte::UniqueVerticesTriangles::UniqueVerticesTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 56 · prototype

```
gte::UniqueVerticesTriangles::UniqueVerticesTriangles(std::vector<VertexType> const & inVertices,std::vector<int> const & inIndices,std::vector<VertexType> & outVertices,std::vector<int> & outIndices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645504)

Комментарий исходника

```
Indexed triangles.  The input vertex array consists of all vertices
referenced by the input index array.  The array 'inIndices' must have a
multiple of 3 elements.  An array 'outVertices' of unique vertices and
an array 'outIndices' of 'indices.size()/3' unique index triples are
computed.  The indices are relative to the array of unique vertices and
each index triple represents a triangle.
```

<a id="sym-645501"></a>

## gte::UniqueVerticesTriangles::GetOutputIndexFor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 68 · prototype

```
int gte::UniqueVerticesTriangles::GetOutputIndexFor(int index) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645505)

Комментарий исходника

```
The input vertices have indices 0 <= i < VInNum.  The output vertices
have indices 0 <= j < VOutNum.  The construction leads to a mapping of
input indices i to output indices j.  Duplicate vertices have different
input indices but the same output index.  The following function gives
you access to the mapping.  If the input index is invalid (i < 0 or
i >= VINum), the return value is -1.
```

<a id="sym-645502"></a>

## gte::UniqueVerticesTriangles::ConstructUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 71 · prototype

```
void gte::UniqueVerticesTriangles::ConstructUniqueVertices(std::vector<VertexType> const & inVertices,std::vector<VertexType> & outVertices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645506)

<a id="sym-645503"></a>

## gte::UniqueVerticesTriangles::UniqueVerticesTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 80 · function

```
gte::UniqueVerticesTriangles::UniqueVerticesTriangles(std::vector<VertexType> const & inVertices,std::vector<VertexType> & outVertices,std::vector<int> & outIndices)
```

AST · строки 80–92

```
84 Вызывает ConstructUniqueVertices(inVertices, outVertices)
89 Вызывает outIndices.resize(inVertices.size())
90 Вызывает std::copy(mInToOutMapping.begin(), mInToOutMapping.end(), outIndices.begin())
```

<a id="sym-645504"></a>

## gte::UniqueVerticesTriangles::UniqueVerticesTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 95 · function

```
gte::UniqueVerticesTriangles::UniqueVerticesTriangles(std::vector<VertexType> const & inVertices,std::vector<int> const & inIndices,std::vector<VertexType> & outVertices,std::vector<int> & outIndices)
```

AST · строки 95–109

```
100 Вызывает ConstructUniqueVertices(inVertices, outVertices)
104 Вызывает outIndices.resize(inIndices.size())
105 Цикл — for (size_t i = 0; i < inIndices.size(); ++i)
107   Записывает в outIndices[i] значение mInToOutMapping[inIndices[i]]
```

<a id="sym-645505"></a>

## gte::UniqueVerticesTriangles::GetOutputIndexFor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 112 · function

```
int gte::UniqueVerticesTriangles::GetOutputIndexFor(int index) const
```

Возвращает результат индексирования mInToOutMapping значением index. Проверка допустимости индекса внутри оператора [] зависит от типа mInToOutMapping.

AST · строки 112–115

```
114 Возвращает mInToOutMapping[index]
```

<a id="sym-645506"></a>

## gte::UniqueVerticesTriangles::ConstructUniqueVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUniqueVerticesTriangles.h, строка 118 · function

```
void gte::UniqueVerticesTriangles::ConstructUniqueVertices(std::vector<VertexType> const & inVertices,std::vector<VertexType> & outVertices)
```

AST · строки 118–151

```
123 Записывает в mNumInVertices значение (int)inVertices.size()
124 Вызывает mInToOutMapping.resize(mNumInVertices)
125 Объявляет — std::map<VertexType, int> table;
126 Записывает в mNumOutVertices значение 0
127 Цикл — for (int i = 0; i < mNumInVertices; ++i)
129   Объявляет — auto const iter = table.find(inVertices[i]);
130   Если (iter != table.end())
134     Записывает в mInToOutMapping[i] значение iter->second
136   Иначе
139     Вызывает table.insert(std::make_pair(inVertices[i], mNumOutVertices))
140     Записывает в mInToOutMapping[i] значение mNumOutVertices
141     Операция — ++mNumOutVertices
146 Вызывает outVertices.resize(mNumOutVertices)
147 Перебор — for (auto const& element : table)
149   Записывает в outVertices[element.second] значение element.first
```

<a id="sym-645507"></a>

## gte::UnsymmetricEigenvalues::UnsymmetricEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 37 · prototype

```
gte::UnsymmetricEigenvalues::UnsymmetricEigenvalues(int32_t size,uint32_t maxIterations)
```

[Разбор связанной реализации](symbols-0646.md#sym-645518)

Комментарий исходника

```
The solver processes NxN matrices (not necessarily symmetric), where
N >= 3 ('size' is N) and the matrix is stored in row-major order.  The
maximum number of iterations ('maxIterations') must be specified for
reducing an upper Hessenberg matrix to an upper quasi-triangular
matrix (upper triangular matrix of blocks where the diagonal blocks
are 1x1 or 2x2).  The goal is to compute the real-valued eigenvalues.
```

<a id="sym-645508"></a>

## gte::UnsymmetricEigenvalues::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 45 · prototype

```
uint32_t gte::UnsymmetricEigenvalues::Solve(Real const * input,int32_t sortType)
```

[Разбор связанной реализации](symbols-0646.md#sym-645519)

Комментарий исходника

```
A copy of the NxN input is made internally.  The order of the
eigenvalues is specified by sortType: -1 (decreasing), 0 (no
sorting), or +1 (increasing).  When sorted, the eigenvectors are
ordered accordingly.  The return value is the number of iterations
consumed when convergence occurred, 0xFFFFFFFF when convergence did
not occur, or 0 when N <= 1 was passed to the constructor.
```

<a id="sym-645509"></a>

## gte::UnsymmetricEigenvalues::GetEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 49 · prototype

```
void gte::UnsymmetricEigenvalues::GetEigenvalues(uint32_t & numEigenvalues,Real * eigenvalues) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645520)

Комментарий исходника

```
Get the real-valued eigenvalues of the matrix passed to Solve(...).
The input 'eigenvalues' must have at least N elements.
```

<a id="sym-645510"></a>

## gte::UnsymmetricEigenvalues::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 53 · prototype

```
Real const & gte::UnsymmetricEigenvalues::A(int r,int c) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645521)

Комментарий исходника

```
2D accessors to elements of mMatrix[].
```

<a id="sym-645511"></a>

## gte::UnsymmetricEigenvalues::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 54 · prototype

```
Real & gte::UnsymmetricEigenvalues::A(int r,int c)
```

[Разбор связанной реализации](symbols-0646.md#sym-645522)

<a id="sym-645512"></a>

## gte::UnsymmetricEigenvalues::House

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 61 · prototype

```
void gte::UnsymmetricEigenvalues::House(int rmin,int rmax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645523)

Комментарий исходника

```
Compute the Householder vector for (X[rmin],...,x[rmax]).  The
input vector is stored in mX in the index range [rmin,rmax].  The
output vector V is stored in mV in the index range [rmin,rmax].  The
scaled vector is S = (-2/Dot(V,V))*V and is stored in mScaledV in
the index range [rmin,rmax].
```

<a id="sym-645513"></a>

## gte::UnsymmetricEigenvalues::RowHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 65 · prototype

```
void gte::UnsymmetricEigenvalues::RowHouse(int rmin,int rmax,int cmin,int cmax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645524)

Комментарий исходника

```
Support for replacing matrix A by P^T*A*P, where P is a Householder
reflection computed using House(...).
```

<a id="sym-645514"></a>

## gte::UnsymmetricEigenvalues::ColHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 66 · prototype

```
void gte::UnsymmetricEigenvalues::ColHouse(int rmin,int rmax,int cmin,int cmax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645525)

<a id="sym-645515"></a>

## gte::UnsymmetricEigenvalues::ReduceToUpperHessenberg

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 68 · prototype

```
void gte::UnsymmetricEigenvalues::ReduceToUpperHessenberg()
```

[Разбор связанной реализации](symbols-0646.md#sym-645526)

<a id="sym-645516"></a>

## gte::UnsymmetricEigenvalues::FrancisQRStep

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 69 · prototype

```
void gte::UnsymmetricEigenvalues::FrancisQRStep(int rmin,int rmax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645527)

<a id="sym-645517"></a>

## gte::UnsymmetricEigenvalues::GetBlock

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 70 · prototype

```
bool gte::UnsymmetricEigenvalues::GetBlock(std::array<int,2> & block)
```

[Разбор связанной реализации](symbols-0646.md#sym-645528)

<a id="sym-645518"></a>

## gte::UnsymmetricEigenvalues::UnsymmetricEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 99 · function

```
gte::UnsymmetricEigenvalues::UnsymmetricEigenvalues(int32_t size,uint32_t maxIterations)
```

AST · строки 99–121

```
100 Инициализирует — : mSize(0), mSizeM1(0), mMaxIterations(0), mNumEigenvalues(0)
106 Если (size >= 3 && maxIterations > 0)
108   Записывает в mSize значение size
109   Записывает в mSizeM1 значение size - 1
110   Записывает в mMaxIterations значение maxIterations
111   Вызывает mMatrix.resize(size * size)
112   Вызывает mX.resize(size)
113   Вызывает mV.resize(size)
114   Вызывает mScaledV.resize(size)
115   Вызывает mW.resize(size)
116   Вызывает mFlagStorage.resize(size + 1)
117   Вызывает std::fill(mFlagStorage.begin(), mFlagStorage.end(), 0)
118   Записывает в mSubdiagonalFlag значение &mFlagStorage[1]
119   Вызывает mEigenvalues.resize(mSize)
```

<a id="sym-645519"></a>

## gte::UnsymmetricEigenvalues::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 124 · function

```
uint32_t gte::UnsymmetricEigenvalues::Solve(Real const * input,int32_t sortType)
```

AST · строки 124–212

```
126 Если (mSize > 0)
128   Вызывает std::copy(input, input + mSize * mSize, mMatrix.begin())
129   Вызывает ReduceToUpperHessenberg()
131   Объявляет — std::array<int, 2> block;
132   Объявляет — bool found = GetBlock(block);
133   Объявляет — uint32_t numIterations;
134   Цикл — for (numIterations = 0; numIterations < mMaxIterations; ++numIterations)
136     Если (found)
139       Вызывает FrancisQRStep(block[0], block[1] + 1)
142       Записывает в found значение GetBlock(block)
144     Иначе
146       Выходит из ближайшего цикла или switch — break;
153   Записывает в mNumEigenvalues значение 0
154   Вызывает std::fill(mEigenvalues.begin(), mEigenvalues.end(), (Real)0)
155   Цикл — for (int i = 0; i < mSizeM1; ++i)
157     Если (mSubdiagonalFlag[i] == 0)
159       Если (mSubdiagonalFlag[i - 1] == 0)
162         Записывает в mEigenvalues[mNumEigenvalues++] значение A(i, i)
165     Иначе
167       Если (mSubdiagonalFlag[i - 1] == 0 && mSubdiagonalFlag[i + 1] == 0)
170         Объявляет — Real a00 = A(i, i);
171         Объявляет — Real a01 = A(i, i + 1);
172         Объявляет — Real a10 = A(i + 1, i);
173         Объявляет — Real a11 = A(i + 1, i + 1);
174         Объявляет — Real tr = a00 + a11;
175         Объявляет — Real det = a00 * a11 - a01 * a10;
176         Объявляет — Real halfTr = tr * (Real)0.5;
177         Объявляет — Real discr = halfTr * halfTr - det;
178         Если (discr >= (Real)0)
180           Объявляет — Real rootDiscr = std::sqrt(discr);
181           Записывает в mEigenvalues[mNumEigenvalues++] значение halfTr - rootDiscr
182           Записывает в mEigenvalues[mNumEigenvalues++] значение halfTr + rootDiscr
195   Если (sortType != 0 && mNumEigenvalues > 1)
197     Если (sortType > 0)
199       Вызывает std::sort(mEigenvalues.begin(), mEigenvalues.begin() + mNumEigenvalues, std::less<Real>())
202     Иначе
204       Вызывает std::sort(mEigenvalues.begin(), mEigenvalues.begin() + mNumEigenvalues, std::greater<Real>())
209   Возвращает numIterations
211 Возвращает 0
```

<a id="sym-645520"></a>

## gte::UnsymmetricEigenvalues::GetEigenvalues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 215 · function

```
void gte::UnsymmetricEigenvalues::GetEigenvalues(uint32_t & numEigenvalues,Real * eigenvalues) const
```

AST · строки 215–226

```
217 Если (mSize > 0)
219   Записывает в numEigenvalues значение mNumEigenvalues
220   Вызывает Memcpy(eigenvalues, mEigenvalues.data(), numEigenvalues * sizeof(Real))
222 Иначе
224   Записывает в numEigenvalues значение 0
```

<a id="sym-645521"></a>

## gte::UnsymmetricEigenvalues::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 229 · function

```
Real const & gte::UnsymmetricEigenvalues::A(int r,int c) const
```

Границы Ctags · строки 229–232

```
231 Возвращает mMatrix[c + r * mSize]
```

<a id="sym-645522"></a>

## gte::UnsymmetricEigenvalues::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 235 · function

```
Real & gte::UnsymmetricEigenvalues::A(int r,int c)
```

Границы Ctags · строки 235–238

```
237 Возвращает mMatrix[c + r * mSize]
```

<a id="sym-645523"></a>

## gte::UnsymmetricEigenvalues::House

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 241 · function

```
void gte::UnsymmetricEigenvalues::House(int rmin,int rmax)
```

AST · строки 241–270

```
243 Объявляет — Real length = (Real)0;
244 Цикл — for (int r = rmin; r <= rmax; ++r)
246   Обновляет length операцией += с mX[r] * mX[r]
248 Записывает в length значение std::sqrt(length)
249 Если (length != (Real)0)
251   Объявляет — Real sign = (mX[rmin] >= (Real)0 ? (Real)1 : (Real)-1);
252   Объявляет — Real invDenom = ((Real)1) / (mX[rmin] + sign * length);
253   Цикл — for (int r = rmin + 1; r <= rmax; ++r)
255     Записывает в mV[r] значение mX[r] * invDenom
258 Записывает в mV[rmin] значение (Real)1
260 Объявляет — Real dot = (Real)1;
261 Цикл — for (int r = rmin + 1; r <= rmax; ++r)
263   Обновляет dot операцией += с mV[r] * mV[r]
265 Объявляет — Real scale = ((Real)-2) / dot;
266 Цикл — for (int r = rmin; r <= rmax; ++r)
268   Записывает в mScaledV[r] значение scale * mV[r]
```

<a id="sym-645524"></a>

## gte::UnsymmetricEigenvalues::RowHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 273 · function

```
void gte::UnsymmetricEigenvalues::RowHouse(int rmin,int rmax,int cmin,int cmax)
```

AST · строки 273–291

```
275 Цикл — for (int c = cmin; c <= cmax; ++c)
277   Записывает в mW[c] значение (Real)0
278   Цикл — for (int r = rmin; r <= rmax; ++r)
280     Обновляет mW[c] операцией += с mScaledV[r] * A(r, c)
284 Цикл — for (int r = rmin; r <= rmax; ++r)
286   Цикл — for (int c = cmin; c <= cmax; ++c)
288     Обновляет A(r, c) операцией += с mV[r] * mW[c]
```

<a id="sym-645525"></a>

## gte::UnsymmetricEigenvalues::ColHouse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 294 · function

```
void gte::UnsymmetricEigenvalues::ColHouse(int rmin,int rmax,int cmin,int cmax)
```

AST · строки 294–312

```
296 Цикл — for (int r = rmin; r <= rmax; ++r)
298   Записывает в mW[r] значение (Real)0
299   Цикл — for (int c = cmin; c <= cmax; ++c)
301     Обновляет mW[r] операцией += с mScaledV[c] * A(r, c)
305 Цикл — for (int r = rmin; r <= rmax; ++r)
307   Цикл — for (int c = cmin; c <= cmax; ++c)
309     Обновляет A(r, c) операцией += с mW[r] * mV[c]
```

<a id="sym-645526"></a>

## gte::UnsymmetricEigenvalues::ReduceToUpperHessenberg

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 315 · function

```
void gte::UnsymmetricEigenvalues::ReduceToUpperHessenberg()
```

AST · строки 315–328

```
317 Цикл — for (int c = 0, cp1 = 1; c <= mSize - 3; ++c, ++cp1)
319   Цикл — for (int r = cp1; r <= mSizeM1; ++r)
321     Записывает в mX[r] значение A(r, c)
324   Вызывает House(cp1, mSizeM1)
325   Вызывает RowHouse(cp1, mSizeM1, c, mSizeM1)
326   Вызывает ColHouse(0, mSizeM1, cp1, mSizeM1)
```

<a id="sym-645527"></a>

## gte::UnsymmetricEigenvalues::FrancisQRStep

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 331 · function

```
void gte::UnsymmetricEigenvalues::FrancisQRStep(int rmin,int rmax)
```

AST · строки 331–370

```
334 Объявляет — int const i0 = rmax - 1, i1 = rmax;
335 Объявляет — Real a00 = A(i0, i0);
336 Объявляет — Real a01 = A(i0, i1);
337 Объявляет — Real a10 = A(i1, i0);
338 Объявляет — Real a11 = A(i1, i1);
339 Объявляет — Real tr = a00 + a11;
340 Объявляет — Real det = a00 * a11 - a01 * a10;
342 Объявляет — int const j0 = rmin, j1 = j0 + 1, j2 = j1 + 1;
343 Объявляет — Real b00 = A(j0, j0);
344 Объявляет — Real b01 = A(j0, j1);
345 Объявляет — Real b10 = A(j1, j0);
346 Объявляет — Real b11 = A(j1, j1);
347 Объявляет — Real b21 = A(j2, j1);
348 Записывает в mX[rmin] значение b00 * (b00 - tr) + b01 * b10 + det
349 Записывает в mX[rmin + 1] значение b10 * (b00 + b11 - tr)
350 Записывает в mX[rmin + 2] значение b10 * b21
352 Вызывает House(rmin, rmin + 2)
353 Вызывает RowHouse(rmin, rmin + 2, rmin, rmax)
354 Вызывает ColHouse(rmin, std::min(rmax, rmin + 3), rmin, rmin + 2)
358 Цикл — for (int c = 0, cp1 = 1; c <= mSize - 3; ++c, ++cp1)
360   Объявляет — int kmax = std::min(cp1 + 2, mSizeM1);
361   Цикл — for (int r = cp1; r <= kmax; ++r)
363     Записывает в mX[r] значение A(r, c)
366   Вызывает House(cp1, kmax)
367   Вызывает RowHouse(cp1, kmax, c, mSizeM1)
368   Вызывает ColHouse(0, mSizeM1, cp1, kmax)
```

<a id="sym-645528"></a>

## gte::UnsymmetricEigenvalues::GetBlock

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteUnsymmetricEigenvalues.h, строка 373 · function

```
bool gte::UnsymmetricEigenvalues::GetBlock(std::array<int,2> & block)
```

AST · строки 373–401

```
375 Цикл — for (int i = 0; i < mSizeM1; ++i)
377   Объявляет — Real a00 = A(i, i);
378   Объявляет — Real a11 = A(i + 1, i + 1);
379   Объявляет — Real a21 = A(i + 1, i);
380   Объявляет — Real sum0 = a00 + a11;
381   Объявляет — Real sum1 = sum0 + a21;
382   Записывает в mSubdiagonalFlag[i] значение (sum1 != sum0 ? 1 : 0)
385 Цикл — for (int i = 0; i < mSizeM1; ++i)
387   Если (mSubdiagonalFlag[i] == 1)
389     Записывает в block значение {{ i, -1 }}
390     Цикл с условием — while (i < mSizeM1 && mSubdiagonalFlag[i] == 1)
392       Записывает в block[1] значение i++
394     Если (block[1] != block[0])
396       Возвращает true
400 Возвращает false
```

<a id="sym-645529"></a>

## VEManifoldMesh::~VEManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 13 · function

```
VEManifoldMesh::~VEManifoldMesh()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-645530"></a>

## VEManifoldMesh::VEManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 17 · function

```
VEManifoldMesh::VEManifoldMesh(VCreator vCreator,ECreator eCreator)
```

AST · строки 17–23

```
18 Инициализирует — : mVCreator(vCreator ? vCreator : CreateVertex), mECreator(eCreator ? eCreator : CreateEdge), mAssertOnNonmanifoldInsertion(true)
22 Пустое тело функции.
```

<a id="sym-645531"></a>

## VEManifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 25 · function

```
VEManifoldMesh::VMap const & VEManifoldMesh::GetVertices() const
```

Границы Ctags · строки 25–28

```
27 Возвращает mVMap
```

<a id="sym-645532"></a>

## VEManifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 30 · function

```
VEManifoldMesh::EMap const & VEManifoldMesh::GetEdges() const
```

Границы Ctags · строки 30–33

```
32 Возвращает mEMap
```

<a id="sym-645533"></a>

## VEManifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 35 · function

```
std::shared_ptr<VEManifoldMesh::Vertex> VEManifoldMesh::CreateVertex(int v)
```

AST · строки 35–38

```
37 Возвращает std::make_shared<Vertex>(v)
```

<a id="sym-645534"></a>

## VEManifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 40 · function

```
std::shared_ptr<VEManifoldMesh::Edge> VEManifoldMesh::CreateEdge(int v0,int v1)
```

AST · строки 40–43

```
42 Возвращает std::make_shared<Edge>(v0, v1)
```

<a id="sym-645535"></a>

## VEManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 45 · function

```
void VEManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

Выполняет присваивание mAssertOnNonmanifoldInsertion из doAssert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в mAssertOnNonmanifoldInsertion значение doAssert
```

<a id="sym-645536"></a>

## VEManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 50 · function

```
std::shared_ptr<VEManifoldMesh::Edge> VEManifoldMesh::Insert(int v0,int v1)
```

AST · строки 50–122

```
52 Объявляет — std::pair<int,int> ekey(v0, v1);
53 Если (mEMap.find(ekey) != mEMap.end())
57   Возвращает nullptr
61 Объявляет — std::shared_ptr<Edge> edge = mECreator(v0, v1);
62 Записывает в mEMap[ekey] значение edge
65 Цикл — for (int i = 0; i < 2; ++i)
67   Объявляет — int v = edge->V[i];
68   Объявляет — std::shared_ptr<Vertex> vertex;
69   Объявляет — auto viter = mVMap.find(v);
70   Если (viter == mVMap.end())
73     Записывает в vertex значение mVCreator(v)
74     Записывает в mVMap[v] значение vertex
77     Записывает в vertex->E[0] значение edge
79   Иначе
82     Записывает в vertex значение viter->second
83     Если (!vertex)
85       Вызывает LogError("Unexpected condition.")
86       Возвращает nullptr
90     Если (vertex->E[1].lock())
92       Если (mAssertOnNonmanifoldInsertion)
94         Вызывает LogInformation("The mesh must be manifold.")
96       Возвращает nullptr
98     Записывает в vertex->E[1] значение edge
101     Объявляет — auto adjacent = vertex->E[0].lock();
102     Если (!adjacent)
104       Вызывает LogError("Unexpected condition.")
105       Возвращает nullptr
107     Цикл — for (int j = 0; j < 2; ++j)
109       Если (adjacent->V[j] == v)
111         Записывает в adjacent->E[j] значение edge
112         Выходит из ближайшего цикла или switch — break;
117     Записывает в edge->E[i] значение adjacent
121 Возвращает edge
```

<a id="sym-645537"></a>

## VEManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 124 · function

```
bool VEManifoldMesh::Remove(int v0,int v1)
```

AST · строки 124–196

```
126 Объявляет — std::pair<int,int> ekey(v0, v1);
127 Объявляет — auto eiter = mEMap.find(ekey);
128 Если (eiter == mEMap.end())
131   Возвращает false
135 Объявляет — std::shared_ptr<Edge> edge = eiter->second;
138 Цикл — for (int i = 0; i < 2; ++i)
141   Объявляет — auto viter = mVMap.find(edge->V[i]);
142   Если (viter == mVMap.end())
145     Вызывает LogError("Unexpected condition.")
146     Возвращает false
149   Объявляет — std::shared_ptr<Vertex> vertex = viter->second;
150   Если (!vertex)
154     Вызывает LogError("Unexpected condition.")
155     Возвращает false
157   Если (vertex->E[0].lock() == edge)
160     Записывает в vertex->E[0] значение vertex->E[1]
161     Вызывает vertex->E[1].reset()
163   Иначе
163     Если (vertex->E[1].lock() == edge)
165       Вызывает vertex->E[1].reset()
167     Иначе
169       Вызывает LogError("Unexpected condition.")
170       Возвращает false
174   Если (!vertex->E[0].lock() && !vertex->E[1].lock())
176     Вызывает mVMap.erase(vertex->V)
180   Объявляет — auto adjacent = edge->E[i].lock();
181   Если (adjacent)
183     Цикл — for (int j = 0; j < 2; ++j)
185       Если (adjacent->E[j].lock() == edge)
187         Вызывает adjacent->E[j].reset()
188         Выходит из ближайшего цикла или switch — break;
194 Вызывает mEMap.erase(ekey)
195 Возвращает true
```

<a id="sym-645538"></a>

## VEManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 198 · function

```
bool VEManifoldMesh::IsClosed() const
```

AST · строки 198–209

```
200 Перебор — for (auto const& element : mVMap)
202   Объявляет — auto vertex = element.second;
203   Если (!vertex->E[0].lock() || !vertex->E[1].lock())
205     Возвращает false
208 Возвращает true
```

<a id="sym-645539"></a>

## VEManifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 211 · function

```
VEManifoldMesh::Vertex::~Vertex()
```

Границы Ctags · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-645540"></a>

## VEManifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 215 · function

```
VEManifoldMesh::Vertex::Vertex(int v)
```

Выполняет присваивание V из v. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 215–218

```
217 Записывает в V значение v
```

<a id="sym-645541"></a>

## VEManifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 220 · function

```
VEManifoldMesh::Edge::~Edge()
```

Границы Ctags · строки 220–222

```
221 Пустое тело функции.
```

<a id="sym-645542"></a>

## VEManifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.cpp, строка 224 · function

```
VEManifoldMesh::Edge::Edge(int v0,int v1)
```

Границы Ctags · строки 224–228

```
226 Записывает в V[0] значение v0
227 Записывает в V[1] значение v1
```

<a id="sym-645543"></a>

## gte::VEManifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 34 · prototype

```
gte::VEManifoldMesh::Vertex::~Vertex()
```

Реализация для этой записи пока не установлена.

<a id="sym-645544"></a>

## gte::VEManifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 35 · prototype

```
gte::VEManifoldMesh::Vertex::Vertex(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-645545"></a>

## gte::VEManifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 48 · prototype

```
gte::VEManifoldMesh::Edge::~Edge()
```

Реализация для этой записи пока не установлена.

<a id="sym-645546"></a>

## gte::VEManifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 49 · prototype

```
gte::VEManifoldMesh::Edge::Edge(int v0,int v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-645547"></a>

## gte::VEManifoldMesh::~VEManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 60 · prototype

```
gte::VEManifoldMesh::~VEManifoldMesh()
```

[Разбор связанной реализации](symbols-0646.md#sym-645529)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-645548"></a>

## gte::VEManifoldMesh::VEManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 61 · prototype

```
gte::VEManifoldMesh::VEManifoldMesh(VCreator vCreator=nullptr,ECreator eCreator=nullptr)
```

[Разбор связанной реализации](symbols-0646.md#sym-645530)

<a id="sym-645549"></a>

## gte::VEManifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 64 · prototype

```
VMap const & gte::VEManifoldMesh::GetVertices() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645531)

Комментарий исходника

```
Member access.
```

<a id="sym-645550"></a>

## gte::VEManifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 65 · prototype

```
EMap const & gte::VEManifoldMesh::GetEdges() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645532)

<a id="sym-645551"></a>

## gte::VEManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 71 · prototype

```
void gte::VEManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

[Разбор связанной реализации](symbols-0646.md#sym-645535)

Комментарий исходника

```
If the insertion of an edge fails because the mesh would become
nonmanifold, the default behavior is to trigger a LogError message.
You can disable this behavior in situations where you want the Logger
system on but you want to continue gracefully without an assertion.
```

<a id="sym-645552"></a>

## gte::VEManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 77 · prototype

```
std::shared_ptr<Edge> gte::VEManifoldMesh::Insert(int v0,int v1)
```

Комментарий исходника

```
If <v0,v1> is not in the mesh, an Edge object is created and returned;
otherwise, <v0,v1> is in the mesh and nullptr is returned.  If the
insertion leads to a nonmanifold mesh, the call fails with a nullptr
returned.
```

<a id="sym-645553"></a>

## gte::VEManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 81 · prototype

```
bool gte::VEManifoldMesh::Remove(int v0,int v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645537)

Комментарий исходника

```
If <v0,v1> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1> is not in the mesh and 'false' is returned.
```

<a id="sym-645554"></a>

## gte::VEManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 84 · prototype

```
bool gte::VEManifoldMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645538)

Комментарий исходника

```
A manifold mesh is closed if each vertex is shared twice.
```

<a id="sym-645555"></a>

## gte::VEManifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 88 · prototype

```
std::shared_ptr<Vertex> gte::VEManifoldMesh::CreateVertex(int v0)
```

Комментарий исходника

```
The vertex data and default vertex creation.
```

<a id="sym-645556"></a>

## gte::VEManifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVEManifoldMesh.h, строка 93 · prototype

```
std::shared_ptr<Edge> gte::VEManifoldMesh::CreateEdge(int v0,int v1)
```

Комментарий исходника

```
The edge data and default edge creation.
```

<a id="sym-645557"></a>

## VETManifoldMesh::~VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 13 · function

```
VETManifoldMesh::~VETManifoldMesh()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-645558"></a>

## VETManifoldMesh::VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 17 · function

```
VETManifoldMesh::VETManifoldMesh(VCreator vCreator,ECreator eCreator,TCreator tCreator)
```

AST · строки 17–22

```
18 Инициализирует — : ETManifoldMesh(eCreator, tCreator), mVCreator(vCreator ? vCreator : CreateVertex)
21 Пустое тело функции.
```

<a id="sym-645559"></a>

## VETManifoldMesh::VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 24 · function

```
VETManifoldMesh::VETManifoldMesh(VETManifoldMesh const & mesh)
```

AST · строки 24–27

```
26 Записывает в *this значение mesh
```

<a id="sym-645560"></a>

## VETManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 29 · function

```
VETManifoldMesh & VETManifoldMesh::operator =(VETManifoldMesh const & mesh)
```

Границы Ctags · строки 29–35

```
31 Вызывает Clear()
32 Записывает в mVCreator значение mesh.mVCreator
33 Вызывает ETManifoldMesh::operator=(mesh)
34 Возвращает *this
```

<a id="sym-645561"></a>

## VETManifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 37 · function

```
VETManifoldMesh::VMap const & VETManifoldMesh::GetVertices() const
```

Границы Ctags · строки 37–40

```
39 Возвращает mVMap
```

<a id="sym-645562"></a>

## VETManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 42 · function

```
std::shared_ptr<VETManifoldMesh::Triangle> VETManifoldMesh::Insert(int v0,int v1,int v2)
```

AST · строки 42–92

```
44 Объявляет — std::shared_ptr<Triangle> tri = ETManifoldMesh::Insert(v0, v1, v2);
45 Если (!tri)
47   Возвращает nullptr
50 Цикл — for (int i = 0; i < 3; ++i)
52   Объявляет — int vIndex = tri->V[i];
53   Объявляет — auto vItem = mVMap.find(vIndex);
54   Объявляет — std::shared_ptr<Vertex> vertex;
55   Если (vItem == mVMap.end())
57     Записывает в vertex значение mVCreator(vIndex)
58     Записывает в mVMap[vIndex] значение vertex
60   Иначе
62     Записывает в vertex значение vItem->second
65   Вызывает vertex->TAdjacent.insert(tri)
67   Цикл — for (int j = 0; j < 3; ++j)
69     Объявляет — auto edge = tri->E[j].lock();
70     Если (edge)
72       Если (edge->V[0] == vIndex)
74         Вызывает vertex->VAdjacent.insert(edge->V[1])
75         Вызывает vertex->EAdjacent.insert(edge)
77       Иначе
77         Если (edge->V[1] == vIndex)
79           Вызывает vertex->VAdjacent.insert(edge->V[0])
80           Вызывает vertex->EAdjacent.insert(edge)
83     Иначе
85       Вызывает LogError("Malformed mesh: Triangle edges must not be null.")
86       Возвращает nullptr
91 Возвращает tri
```

<a id="sym-645563"></a>

## VETManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 94 · function

```
bool VETManifoldMesh::Remove(int v0,int v1,int v2)
```

AST · строки 94–154

```
96 Объявляет — auto tItem = mTMap.find(TriangleKey<true>(v0, v1, v2));
97 Если (tItem == mTMap.end())
99   Возвращает false
102 Объявляет — std::shared_ptr<Triangle> tri = tItem->second;
103 Цикл — for (int i = 0; i < 3; ++i)
105   Объявляет — int vIndex = tri->V[i];
106   Объявляет — auto vItem = mVMap.find(vIndex);
107   Если (vItem != mVMap.end())
109     Объявляет — std::shared_ptr<Vertex> vertex = vItem->second;
110     Цикл — for (int j = 0; j < 3; ++j)
112       Объявляет — auto edge = tri->E[j].lock();
113       Если (edge)
115         Если (edge->T[0].lock() && !edge->T[1].lock())
117           Если (edge->V[0] == vIndex)
119             Вызывает vertex->VAdjacent.erase(edge->V[1])
120             Вызывает vertex->EAdjacent.erase(edge)
122           Иначе
122             Если (edge->V[1] == vIndex)
124               Вызывает vertex->VAdjacent.erase(edge->V[0])
125               Вызывает vertex->EAdjacent.erase(edge)
129       Иначе
131         Вызывает LogError("Malformed mesh: Triangle edges must not be null.")
132         Возвращает false
136     Вызывает vertex->TAdjacent.erase(tri)
138     Если (vertex->TAdjacent.size() == 0)
140       Вызывает LogAssert(vertex->VAdjacent.size() == 0 && vertex->EAdjacent.size() == 0, "Malformed mesh: Inconsistent vertex adjacency information.")
143       Вызывает mVMap.erase(vItem)
146   Иначе
148     Вызывает LogError("Malformed mesh: Vertex must exist in the mesh.")
149     Возвращает false
153 Возвращает ETManifoldMesh::Remove(v0, v1, v2)
```

<a id="sym-645564"></a>

## VETManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 156 · function

```
void VETManifoldMesh::Clear()
```

AST · строки 156–160

```
158 Вызывает mVMap.clear()
159 Вызывает ETManifoldMesh::Clear()
```

<a id="sym-645565"></a>

## VETManifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 162 · function

```
std::shared_ptr<VETManifoldMesh::Vertex> VETManifoldMesh::CreateVertex(int vIndex)
```

AST · строки 162–165

```
164 Возвращает std::make_shared<Vertex>(vIndex)
```

<a id="sym-645566"></a>

## VETManifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 167 · function

```
VETManifoldMesh::Vertex::~Vertex()
```

Границы Ctags · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-645567"></a>

## VETManifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.cpp, строка 171 · function

```
VETManifoldMesh::Vertex::Vertex(int vIndex)
```

Границы Ctags · строки 171–175

```
174 Пустое тело функции.
```

<a id="sym-645568"></a>

## gte::VETManifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 31 · prototype

```
gte::VETManifoldMesh::Vertex::~Vertex()
```

Реализация для этой записи пока не установлена.

<a id="sym-645569"></a>

## gte::VETManifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 32 · prototype

```
gte::VETManifoldMesh::Vertex::Vertex(int vIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-645570"></a>

## gte::VETManifoldMesh::~VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 45 · prototype

```
gte::VETManifoldMesh::~VETManifoldMesh()
```

[Разбор связанной реализации](symbols-0646.md#sym-645557)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-645571"></a>

## gte::VETManifoldMesh::VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 46 · prototype

```
gte::VETManifoldMesh::VETManifoldMesh(VCreator vCreator=nullptr,ECreator eCreator=nullptr,TCreator tCreator=nullptr)
```

[Разбор связанной реализации](symbols-0646.md#sym-645558)

<a id="sym-645572"></a>

## gte::VETManifoldMesh::VETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 53 · prototype

```
gte::VETManifoldMesh::VETManifoldMesh(VETManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645559)

Комментарий исходника

```
Support for a deep copy of the mesh.  The mVMap, mEMap, and mTMap
objects have dynamically allocated memory for vertices, edges, and
triangles.  A shallow copy of the pointers to this memory is
problematic.  Allowing sharing, say, via std::shared_ptr, is an
option but not really the intent of copying the mesh graph.
```

<a id="sym-645573"></a>

## gte::VETManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 54 · prototype

```
VETManifoldMesh & gte::VETManifoldMesh::operator =(VETManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645560)

<a id="sym-645574"></a>

## gte::VETManifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 57 · prototype

```
VMap const & gte::VETManifoldMesh::GetVertices() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645561)

Комментарий исходника

```
Member access.
```

<a id="sym-645575"></a>

## gte::VETManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 63 · prototype

```
std::shared_ptr<Triangle> gte::VETManifoldMesh::Insert(int v0,int v1,int v2)
```

Комментарий исходника

```
If <v0,v1,v2> is not in the mesh, a Triangle object is created and
returned; otherwise, <v0,v1,v2> is in the mesh and nullptr is returned.
If the insertion leads to a nonmanifold mesh, the call fails with a
nullptr returned.
```

<a id="sym-645576"></a>

## gte::VETManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 67 · prototype

```
bool gte::VETManifoldMesh::Remove(int v0,int v1,int v2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645563)

Комментарий исходника

```
If <v0,v1,v2> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1,v2> is not in the mesh and 'false' is returned.
```

<a id="sym-645577"></a>

## gte::VETManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 70 · prototype

```
void gte::VETManifoldMesh::Clear()
```

[Разбор связанной реализации](symbols-0646.md#sym-645564)

Комментарий исходника

```
Destroy the vertices, edges, and triangles to obtain an empty mesh.
```

<a id="sym-645578"></a>

## gte::VETManifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETManifoldMesh.h, строка 74 · prototype

```
std::shared_ptr<Vertex> gte::VETManifoldMesh::CreateVertex(int vIndex)
```

Комментарий исходника

```
The vertex data and default vertex creation.
```

<a id="sym-645579"></a>

## VETNonmanifoldMesh::~VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 13 · function

```
VETNonmanifoldMesh::~VETNonmanifoldMesh()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-645580"></a>

## VETNonmanifoldMesh::VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 17 · function

```
VETNonmanifoldMesh::VETNonmanifoldMesh(VCreator vCreator,ECreator eCreator,TCreator tCreator)
```

AST · строки 17–22

```
18 Инициализирует — : ETNonmanifoldMesh(eCreator, tCreator), mVCreator(vCreator ? vCreator : CreateVertex)
21 Пустое тело функции.
```

<a id="sym-645581"></a>

## VETNonmanifoldMesh::VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 24 · function

```
VETNonmanifoldMesh::VETNonmanifoldMesh(VETNonmanifoldMesh const & mesh)
```

AST · строки 24–27

```
26 Записывает в *this значение mesh
```

<a id="sym-645582"></a>

## VETNonmanifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 29 · function

```
VETNonmanifoldMesh & VETNonmanifoldMesh::operator =(VETNonmanifoldMesh const & mesh)
```

Границы Ctags · строки 29–35

```
31 Вызывает Clear()
32 Записывает в mVCreator значение mesh.mVCreator
33 Вызывает ETNonmanifoldMesh::operator=(mesh)
34 Возвращает *this
```

<a id="sym-645583"></a>

## VETNonmanifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 37 · function

```
VETNonmanifoldMesh::VMap const & VETNonmanifoldMesh::GetVertices() const
```

Границы Ctags · строки 37–40

```
39 Возвращает mVMap
```

<a id="sym-645584"></a>

## VETNonmanifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 42 · function

```
std::shared_ptr<VETNonmanifoldMesh::Triangle> VETNonmanifoldMesh::Insert(int v0,int v1,int v2)
```

AST · строки 42–90

```
44 Объявляет — std::shared_ptr<Triangle> tri = ETNonmanifoldMesh::Insert(v0, v1, v2);
45 Если (!tri)
47   Возвращает nullptr
50 Цикл — for (int i = 0; i < 3; ++i)
52   Объявляет — int vIndex = tri->V[i];
53   Объявляет — auto vItem = mVMap.find(vIndex);
54   Объявляет — std::shared_ptr<Vertex> vertex;
55   Если (vItem == mVMap.end())
57     Записывает в vertex значение mVCreator(vIndex)
58     Записывает в mVMap[vIndex] значение vertex
60   Иначе
62     Записывает в vertex значение vItem->second
65   Вызывает vertex->TAdjacent.insert(tri)
67   Цикл — for (int j = 0; j < 3; ++j)
69     Объявляет — auto edge = tri->E[j].lock();
70     Если (!edge)
72       Вызывает LogError("Unexpected condition.")
73       Возвращает nullptr
76     Если (edge->V[0] == vIndex)
78       Вызывает vertex->VAdjacent.insert(edge->V[1])
79       Вызывает vertex->EAdjacent.insert(edge)
81     Иначе
81       Если (edge->V[1] == vIndex)
83         Вызывает vertex->VAdjacent.insert(edge->V[0])
84         Вызывает vertex->EAdjacent.insert(edge)
89 Возвращает tri
```

<a id="sym-645585"></a>

## VETNonmanifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 92 · function

```
bool VETNonmanifoldMesh::Remove(int v0,int v1,int v2)
```

AST · строки 92–161

```
94 Объявляет — auto tItem = mTMap.find(TriangleKey<true>(v0, v1, v2));
95 Если (tItem == mTMap.end())
97   Возвращает false
100 Объявляет — std::shared_ptr<Triangle> tri = tItem->second;
101 Цикл — for (int i = 0; i < 3; ++i)
103   Объявляет — int vIndex = tri->V[i];
104   Объявляет — auto vItem = mVMap.find(vIndex);
105   Если (vItem == mVMap.end())
107     Вызывает LogError("Unexpected condition.")
108     Возвращает false
111   Объявляет — std::shared_ptr<Vertex> vertex = vItem->second;
112   Цикл — for (int j = 0; j < 3; ++j)
114     Объявляет — auto edge = tri->E[j].lock();
115     Если (!edge)
117       Вызывает LogError("Unexpected condition.")
118       Возвращает false
123     Если (edge->T.size() == 1)
125       Перебор — for (auto const& adjw : edge->T)
127         Объявляет — auto adj = adjw.lock();
128         Если (!adj)
130           Вызывает LogError("Unexpected condition.")
131           Возвращает false
134         Если (edge->V[0] == vIndex)
136           Вызывает vertex->VAdjacent.erase(edge->V[1])
137           Вызывает vertex->EAdjacent.erase(edge)
139         Иначе
139           Если (edge->V[1] == vIndex)
141             Вызывает vertex->VAdjacent.erase(edge->V[0])
142             Вызывает vertex->EAdjacent.erase(edge)
148   Вызывает vertex->TAdjacent.erase(tri)
151   Если (vertex->TAdjacent.size() == 0)
153     Вызывает LogAssert(vertex->VAdjacent.size() == 0 && vertex->EAdjacent.size() == 0, "Malformed mesh: Inconsistent vertex adjacency information.")
156     Вызывает mVMap.erase(vItem)
160 Возвращает ETNonmanifoldMesh::Remove(v0, v1, v2)
```

<a id="sym-645586"></a>

## VETNonmanifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 163 · function

```
void VETNonmanifoldMesh::Clear()
```

AST · строки 163–167

```
165 Вызывает mVMap.clear()
166 Вызывает ETNonmanifoldMesh::Clear()
```

<a id="sym-645587"></a>

## VETNonmanifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 169 · function

```
std::shared_ptr<VETNonmanifoldMesh::Vertex> VETNonmanifoldMesh::CreateVertex(int vIndex)
```

AST · строки 169–172

```
171 Возвращает std::make_shared<Vertex>(vIndex)
```

<a id="sym-645588"></a>

## VETNonmanifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 174 · function

```
VETNonmanifoldMesh::Vertex::~Vertex()
```

Границы Ctags · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-645589"></a>

## VETNonmanifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.cpp, строка 178 · function

```
VETNonmanifoldMesh::Vertex::Vertex(int vIndex)
```

Границы Ctags · строки 178–182

```
181 Пустое тело функции.
```

<a id="sym-645590"></a>

## gte::VETNonmanifoldMesh::Vertex::~Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 30 · prototype

```
gte::VETNonmanifoldMesh::Vertex::~Vertex()
```

Реализация для этой записи пока не установлена.

<a id="sym-645591"></a>

## gte::VETNonmanifoldMesh::Vertex::Vertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 31 · prototype

```
gte::VETNonmanifoldMesh::Vertex::Vertex(int vIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-645592"></a>

## gte::VETNonmanifoldMesh::Vertex::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 36 · function

```
bool gte::VETNonmanifoldMesh::Vertex::operator <(Vertex const & other) const
```

Результат определяет оператор < для левого операнда V и правого операнда other.V.

AST · строки 36–39

```
38 Возвращает V < other.V
```

<a id="sym-645593"></a>

## gte::VETNonmanifoldMesh::~VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 49 · prototype

```
gte::VETNonmanifoldMesh::~VETNonmanifoldMesh()
```

[Разбор связанной реализации](symbols-0646.md#sym-645579)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-645594"></a>

## gte::VETNonmanifoldMesh::VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 50 · prototype

```
gte::VETNonmanifoldMesh::VETNonmanifoldMesh(VCreator vCreator=nullptr,ECreator eCreator=nullptr,TCreator tCreator=nullptr)
```

[Разбор связанной реализации](symbols-0646.md#sym-645580)

<a id="sym-645595"></a>

## gte::VETNonmanifoldMesh::VETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 57 · prototype

```
gte::VETNonmanifoldMesh::VETNonmanifoldMesh(VETNonmanifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645581)

Комментарий исходника

```
Support for a deep copy of the mesh.  The mVMap, mEMap, and mTMap
objects have dynamically allocated memory for vertices, edges, and
triangles.  A shallow copy of the pointers to this memory is
problematic.  Allowing sharing, say, via std::shared_ptr, is an
option but not really the intent of copying the mesh graph.
```

<a id="sym-645596"></a>

## gte::VETNonmanifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 58 · prototype

```
VETNonmanifoldMesh & gte::VETNonmanifoldMesh::operator =(VETNonmanifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0646.md#sym-645582)

<a id="sym-645597"></a>

## gte::VETNonmanifoldMesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 61 · prototype

```
VMap const & gte::VETNonmanifoldMesh::GetVertices() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645583)

Комментарий исходника

```
Member access.
```

<a id="sym-645598"></a>

## gte::VETNonmanifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 65 · prototype

```
std::shared_ptr<Triangle> gte::VETNonmanifoldMesh::Insert(int v0,int v1,int v2)
```

Комментарий исходника

```
If <v0,v1,v2> is not in the mesh, a Triangle object is created and
returned; otherwise, <v0,v1,v2> is in the mesh and nullptr is returned.
```

<a id="sym-645599"></a>

## gte::VETNonmanifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 69 · prototype

```
bool gte::VETNonmanifoldMesh::Remove(int v0,int v1,int v2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645585)

Комментарий исходника

```
If <v0,v1,v2> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1,v2> is not in the mesh and 'false' is returned.
```

<a id="sym-645600"></a>

## gte::VETNonmanifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 72 · prototype

```
void gte::VETNonmanifoldMesh::Clear()
```

[Разбор связанной реализации](symbols-0646.md#sym-645586)

Комментарий исходника

```
Destroy the vertices, edges, and triangles to obtain an empty mesh.
```

<a id="sym-645601"></a>

## gte::VETNonmanifoldMesh::CreateVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVETNonmanifoldMesh.h, строка 76 · prototype

```
std::shared_ptr<Vertex> gte::VETNonmanifoldMesh::CreateVertex(int vIndex)
```

Комментарий исходника

```
The vertex data and default vertex creation.
```

<a id="sym-645602"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 24 · prototype

```
gte::Vector::Vector()
```

[Разбор связанной реализации](symbols-0646.md#sym-645644)

Комментарий исходника

```
The tuple is uninitialized.
```

<a id="sym-645603"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 27 · prototype

```
gte::Vector::Vector(std::array<Real,N> const & values)
```

[Разбор связанной реализации](symbols-0646.md#sym-645645)

Комментарий исходника

```
The tuple is fully initialized by the inputs.
```

<a id="sym-645604"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 36 · prototype

```
gte::Vector::Vector(std::initializer_list<Real> values)
```

[Разбор связанной реализации](symbols-0646.md#sym-645646)

Комментарий исходника

```
At most N elements are copied from the initializer list, setting any
remaining elements to zero.  Create the zero vector using the syntax
Vector<N,Real> zero{(Real)0};
WARNING:  The C++ 11 specification states that
Vector<N,Real> zero{};
will lead to a call of the default constructor, not the initializer
constructor!
```

<a id="sym-645605"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 41 · prototype

```
gte::Vector::Vector(int d)
```

[Разбор связанной реализации](symbols-0646.md#sym-645647)

Комментарий исходника

```
For 0 <= d < N, element d is 1 and all others are 0.  If d is invalid,
the zero vector is created.  This is a convenience for creating the
standard Euclidean basis vectors; see also MakeUnit(int) and Unit(int).
```

<a id="sym-645606"></a>

## gte::Vector::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 49 · prototype

```
int gte::Vector::GetSize() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645648)

Комментарий исходника

```
Member access.  The first operator[] returns a const reference rather
than a Real value.  This supports writing via standard file operations
that require a const pointer to data.
```

<a id="sym-645607"></a>

## gte::Vector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 50 · prototype

```
Real const & gte::Vector::operator [](int i) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645649)

<a id="sym-645608"></a>

## gte::Vector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 51 · prototype

```
Real & gte::Vector::operator [](int i)
```

[Разбор связанной реализации](symbols-0646.md#sym-645650)

<a id="sym-645609"></a>

## gte::Vector::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 54 · prototype

```
bool gte::Vector::operator ==(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645651)

Комментарий исходника

```
Comparisons for sorted containers and geometric ordering.
```

<a id="sym-645610"></a>

## gte::Vector::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 55 · prototype

```
bool gte::Vector::operator !=(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645652)

<a id="sym-645611"></a>

## gte::Vector::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 56 · prototype

```
bool gte::Vector::operator <(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645653)

<a id="sym-645612"></a>

## gte::Vector::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 57 · prototype

```
bool gte::Vector::operator <=(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645654)

<a id="sym-645613"></a>

## gte::Vector::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 58 · prototype

```
bool gte::Vector::operator >(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645655)

<a id="sym-645614"></a>

## gte::Vector::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 59 · prototype

```
bool gte::Vector::operator >=(Vector const & vec) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645656)

<a id="sym-645615"></a>

## gte::Vector::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 62 · prototype

```
void gte::Vector::MakeZero()
```

[Разбор связанной реализации](symbols-0646.md#sym-645657)

Комментарий исходника

```
Special vectors.
```

<a id="sym-645616"></a>

## gte::Vector::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 63 · prototype

```
void gte::Vector::MakeUnit(int d)
```

[Разбор связанной реализации](symbols-0646.md#sym-645658)

<a id="sym-645617"></a>

## gte::Vector::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 64 · prototype

```
Vector gte::Vector::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-645618"></a>

## gte::Vector::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 65 · prototype

```
Vector gte::Vector::Unit(int d)
```

Реализация для этой записи пока не установлена.

<a id="sym-645619"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 75 · prototype

```
Vector<N,Real> gte::operator +(Vector<N,Real> const & v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645661)

Комментарий исходника

```
Unary operations.
```

<a id="sym-645620"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 78 · prototype

```
Vector<N,Real> gte::operator -(Vector<N,Real> const & v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645662)

<a id="sym-645621"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 83 · prototype

```
Vector<N,Real> gte::operator +(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645663)

<a id="sym-645622"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 87 · prototype

```
Vector<N,Real> gte::operator -(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645664)

<a id="sym-645623"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 90 · prototype

```
Vector<N,Real> gte::operator *(Vector<N,Real> const & v,Real scalar)
```

[Разбор связанной реализации](symbols-0646.md#sym-645665)

<a id="sym-645624"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 93 · prototype

```
Vector<N,Real> gte::operator *(Real scalar,Vector<N,Real> const & v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645666)

<a id="sym-645625"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 96 · prototype

```
Vector<N,Real> gte::operator /(Vector<N,Real> const & v,Real scalar)
```

[Разбор связанной реализации](symbols-0646.md#sym-645667)

<a id="sym-645626"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 99 · prototype

```
Vector<N,Real> & gte::operator +=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645668)

<a id="sym-645627"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 102 · prototype

```
Vector<N,Real> & gte::operator -=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645669)

<a id="sym-645628"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 105 · prototype

```
Vector<N,Real> & gte::operator *=(Vector<N,Real> & v,Real scalar)
```

[Разбор связанной реализации](symbols-0646.md#sym-645670)

<a id="sym-645629"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 108 · prototype

```
Vector<N,Real> & gte::operator /=(Vector<N,Real> & v,Real scalar)
```

[Разбор связанной реализации](symbols-0646.md#sym-645671)

<a id="sym-645630"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 113 · prototype

```
Vector<N,Real> gte::operator *(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645672)

<a id="sym-645631"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 117 · prototype

```
Vector<N,Real> gte::operator /(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645673)

<a id="sym-645632"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 120 · prototype

```
Vector<N,Real> & gte::operator *=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645674)

<a id="sym-645633"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 123 · prototype

```
Vector<N,Real> & gte::operator /=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645675)

<a id="sym-645634"></a>

## gte::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 132 · prototype

```
Real gte::Dot(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645676)

Комментарий исходника

```
Geometric operations.  The functions with 'robust' set to 'false' use the
standard algorithm for normalizing a vector by computing the length as a
square root of the squared length and dividing by it.  The results can be
infinite (or NaN) if the length is zero.  When 'robust' is set to 'true',
the algorithm is designed to avoid floating-point overflow and sets the
normalized vector to zero when the length is zero.
```

<a id="sym-645635"></a>

## gte::Length

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 135 · prototype

```
Real gte::Length(Vector<N,Real> const & v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645677)

<a id="sym-645636"></a>

## gte::Normalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 138 · prototype

```
Real gte::Normalize(Vector<N,Real> & v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645678)

<a id="sym-645637"></a>

## gte::Orthonormalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 148 · prototype

```
Real gte::Orthonormalize(int numElements,Vector<N,Real> * v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645679)

Комментарий исходника

```
Gram-Schmidt orthonormalization to generate orthonormal vectors from the
linearly independent inputs.  The function returns the smallest length of
the unnormalized vectors computed during the process.  If this value is
nearly zero, it is possible that the inputs are linearly dependent (within
numerical round-off errors).  On input, 1 <= numElements <= N and v[0]
through v[numElements-1] must be initialized.  On output, the vectors
v[0] through v[numElements-1] form an orthonormal set.
```

<a id="sym-645638"></a>

## gte::GetOrthogonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 155 · prototype

```
Vector<N,Real> gte::GetOrthogonal(Vector<N,Real> const & v,bool unitLength)
```

[Разбор связанной реализации](symbols-0646.md#sym-645680)

Комментарий исходника

```
Construct a single vector orthogonal to the nonzero input vector.  If the
maximum absolute component occurs at index i, then the orthogonal vector
U has u[i] = v[i+1], u[i+1] = -v[i], and all other components zero.  The
index addition i+1 is computed modulo N.
```

<a id="sym-645639"></a>

## gte::ComputeExtremes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 161 · prototype

```
bool gte::ComputeExtremes(int numVectors,Vector<N,Real> const * v,Vector<N,Real> & vmin,Vector<N,Real> & vmax)
```

[Разбор связанной реализации](symbols-0646.md#sym-645681)

Комментарий исходника

```
Compute the axis-aligned bounding box of the vectors.  The return value is
'true' iff the inputs are valid, in which case vmin and vmax have valid
values.
```

<a id="sym-645640"></a>

## gte::HLift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 166 · prototype

```
Vector<N+1,Real> gte::HLift(Vector<N,Real> const & v,Real last)
```

[Разбор связанной реализации](symbols-0646.md#sym-645682)

Комментарий исходника

```
Lift n-tuple v to homogeneous (n+1)-tuple (v,last).
```

<a id="sym-645641"></a>

## gte::HProject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 170 · prototype

```
Vector<N-1,Real> gte::HProject(Vector<N,Real> const & v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645683)

Комментарий исходника

```
Project homogeneous n-tuple v = (u,v[n-1]) to (n-1)-tuple u.
```

<a id="sym-645642"></a>

## gte::Lift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 176 · prototype

```
Vector<N+1,Real> gte::Lift(Vector<N,Real> const & v,int inject,Real value)
```

[Разбор связанной реализации](symbols-0646.md#sym-645684)

Комментарий исходника

```
Lift n-tuple v = (w0,w1) to (n+1)-tuple u = (w0,u[inject],w1).  By
inference, w0 is a (inject)-tuple [nonexistent when inject=0] and w1 is a
(n-inject)-tuple [nonexistent when inject=n].
```

<a id="sym-645643"></a>

## gte::Project

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 182 · prototype

```
Vector<N-1,Real> gte::Project(Vector<N,Real> const & v,int reject)
```

[Разбор связанной реализации](symbols-0646.md#sym-645685)

Комментарий исходника

```
Project n-tuple v = (w0,v[reject],w1) to (n-1)-tuple u = (w0,w1).  By
inference, w0 is a (reject)-tuple [nonexistent when reject=0] and w1 is a
(n-1-reject)-tuple [nonexistent when reject=n-1].
```

<a id="sym-645644"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 186 · function

```
gte::Vector::Vector()
```

AST · строки 186–189

```
187 Пустое тело функции.
```

<a id="sym-645645"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 192 · function

```
gte::Vector::Vector(std::array<Real,N> const & values)
```

AST · строки 192–196

```
193 Инициализирует — : mTuple(values)
195 Пустое тело функции.
```

<a id="sym-645646"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 198 · function

```
gte::Vector::Vector(std::initializer_list<Real> values)
```

AST · строки 198–214

```
200 Объявляет — int const numValues = static_cast<int>(values.size());
201 Если (N == numValues)
203   Вызывает std::copy(values.begin(), values.end(), mTuple.begin())
205 Иначе
205   Если (N > numValues)
207     Вызывает std::copy(values.begin(), values.end(), mTuple.begin())
208     Вызывает std::fill(mTuple.begin() + numValues, mTuple.end(), (Real)0)
210   Иначе
212     Вызывает std::copy(values.begin(), values.begin() + N, mTuple.begin())
```

<a id="sym-645647"></a>

## gte::Vector::Vector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 217 · function

```
gte::Vector::Vector(int d)
```

Передаёт управление MakeUnit с аргументами d. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает MakeUnit(d)
```

<a id="sym-645648"></a>

## gte::Vector::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 223 · function

```
int gte::Vector::GetSize() const
```

AST · строки 223–226

```
225 Возвращает N
```

<a id="sym-645649"></a>

## gte::Vector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 229 · function

```
Real const & gte::Vector::operator [](int i) const
```

Возвращает результат индексирования mTuple значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mTuple.

Границы Ctags · строки 229–232

```
231 Возвращает mTuple[i]
```

<a id="sym-645650"></a>

## gte::Vector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 235 · function

```
Real & gte::Vector::operator [](int i)
```

Возвращает результат индексирования mTuple значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mTuple.

Границы Ctags · строки 235–238

```
237 Возвращает mTuple[i]
```

<a id="sym-645651"></a>

## gte::Vector::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 241 · function

```
bool gte::Vector::operator ==(Vector const & vec) const
```

Результат определяет оператор == для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 241–244

```
243 Возвращает mTuple == vec.mTuple
```

<a id="sym-645652"></a>

## gte::Vector::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 247 · function

```
bool gte::Vector::operator !=(Vector const & vec) const
```

Результат определяет оператор != для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 247–250

```
249 Возвращает mTuple != vec.mTuple
```

<a id="sym-645653"></a>

## gte::Vector::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 253 · function

```
bool gte::Vector::operator <(Vector const & vec) const
```

Результат определяет оператор < для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 253–256

```
255 Возвращает mTuple < vec.mTuple
```

<a id="sym-645654"></a>

## gte::Vector::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 259 · function

```
bool gte::Vector::operator <=(Vector const & vec) const
```

Результат определяет оператор <= для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 259–262

```
261 Возвращает mTuple <= vec.mTuple
```

<a id="sym-645655"></a>

## gte::Vector::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 265 · function

```
bool gte::Vector::operator >(Vector const & vec) const
```

Результат определяет оператор > для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 265–268

```
267 Возвращает mTuple > vec.mTuple
```

<a id="sym-645656"></a>

## gte::Vector::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 271 · function

```
bool gte::Vector::operator >=(Vector const & vec) const
```

Результат определяет оператор >= для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 271–274

```
273 Возвращает mTuple >= vec.mTuple
```

<a id="sym-645657"></a>

## gte::Vector::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 277 · function

```
void gte::Vector::MakeZero()
```

AST · строки 277–280

```
279 Вызывает std::fill(mTuple.begin(), mTuple.end(), (Real)0)
```

<a id="sym-645658"></a>

## gte::Vector::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 283 · function

```
void gte::Vector::MakeUnit(int d)
```

AST · строки 283–290

```
285 Вызывает std::fill(mTuple.begin(), mTuple.end(), (Real)0)
286 Если (0 <= d && d < N)
288   Записывает в mTuple[d] значение (Real)1
```

<a id="sym-645659"></a>

## gte::Vector::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 293 · function

```
Vector<N,Real> gte::Vector::Zero()
```

AST · строки 293–298

```
295 Объявляет — Vector<N, Real> v;
296 Вызывает v.MakeZero()
297 Возвращает v
```

<a id="sym-645660"></a>

## gte::Vector::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 301 · function

```
Vector<N,Real> gte::Vector::Unit(int d)
```

AST · строки 301–306

```
303 Объявляет — Vector<N, Real> v;
304 Вызывает v.MakeUnit(d)
305 Возвращает v
```

<a id="sym-645661"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 311 · function

```
Vector<N,Real> gte::operator +(Vector<N,Real> const & v)
```

AST · строки 311–314

```
313 Возвращает v
```

<a id="sym-645662"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 317 · function

```
Vector<N,Real> gte::operator -(Vector<N,Real> const & v)
```

AST · строки 317–325

```
319 Объявляет — Vector<N, Real> result;
320 Цикл — for (int i = 0; i < N; ++i)
322   Записывает в result[i] значение -v[i]
324 Возвращает result
```

<a id="sym-645663"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 328 · function

```
Vector<N,Real> gte::operator +(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 328–333

```
331 Объявляет — Vector<N, Real> result = v0;
332 Возвращает result += v1
```

<a id="sym-645664"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 336 · function

```
Vector<N,Real> gte::operator -(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 336–341

```
339 Объявляет — Vector<N, Real> result = v0;
340 Возвращает result -= v1
```

<a id="sym-645665"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 344 · function

```
Vector<N,Real> gte::operator *(Vector<N,Real> const & v,Real scalar)
```

AST · строки 344–348

```
346 Объявляет — Vector<N, Real> result = v;
347 Возвращает result *= scalar
```

<a id="sym-645666"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 351 · function

```
Vector<N,Real> gte::operator *(Real scalar,Vector<N,Real> const & v)
```

AST · строки 351–355

```
353 Объявляет — Vector<N, Real> result = v;
354 Возвращает result *= scalar
```

<a id="sym-645667"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 358 · function

```
Vector<N,Real> gte::operator /(Vector<N,Real> const & v,Real scalar)
```

AST · строки 358–362

```
360 Объявляет — Vector<N, Real> result = v;
361 Возвращает result /= scalar
```

<a id="sym-645668"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 365 · function

```
Vector<N,Real> & gte::operator +=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

Границы Ctags · строки 365–372

```
367 Цикл — for (int i = 0; i < N; ++i)
369   Обновляет v0[i] операцией += с v1[i]
371 Возвращает v0
```

<a id="sym-645669"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 375 · function

```
Vector<N,Real> & gte::operator -=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

Границы Ctags · строки 375–382

```
377 Цикл — for (int i = 0; i < N; ++i)
379   Обновляет v0[i] операцией -= с v1[i]
381 Возвращает v0
```

<a id="sym-645670"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 385 · function

```
Vector<N,Real> & gte::operator *=(Vector<N,Real> & v,Real scalar)
```

Границы Ctags · строки 385–392

```
387 Цикл — for (int i = 0; i < N; ++i)
389   Обновляет v[i] операцией *= с scalar
391 Возвращает v
```

<a id="sym-645671"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 395 · function

```
Vector<N,Real> & gte::operator /=(Vector<N,Real> & v,Real scalar)
```

Границы Ctags · строки 395–413

```
397 Если (scalar != (Real)0)
399   Объявляет — Real invScalar = ((Real)1) / scalar;
400   Цикл — for (int i = 0; i < N; ++i)
402     Обновляет v[i] операцией *= с invScalar
405 Иначе
407   Цикл — for (int i = 0; i < N; ++i)
409     Записывает в v[i] значение (Real)0
412 Возвращает v
```

<a id="sym-645672"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 416 · function

```
Vector<N,Real> gte::operator *(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 416–421

```
419 Объявляет — Vector<N, Real> result = v0;
420 Возвращает result *= v1
```

<a id="sym-645673"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 424 · function

```
Vector<N,Real> gte::operator /(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 424–429

```
427 Объявляет — Vector<N, Real> result = v0;
428 Возвращает result /= v1
```

<a id="sym-645674"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 432 · function

```
Vector<N,Real> & gte::operator *=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

Границы Ctags · строки 432–439

```
434 Цикл — for (int i = 0; i < N; ++i)
436   Обновляет v0[i] операцией *= с v1[i]
438 Возвращает v0
```

<a id="sym-645675"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 442 · function

```
Vector<N,Real> & gte::operator /=(Vector<N,Real> & v0,Vector<N,Real> const & v1)
```

Границы Ctags · строки 442–449

```
444 Цикл — for (int i = 0; i < N; ++i)
446   Обновляет v0[i] операцией /= с v1[i]
448 Возвращает v0
```

<a id="sym-645676"></a>

## gte::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 452 · function

```
Real gte::Dot(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 452–460

```
454 Объявляет — Real dot = v0[0] * v1[0];
455 Цикл — for (int i = 1; i < N; ++i)
457   Обновляет dot операцией += с v0[i] * v1[i]
459 Возвращает dot
```

<a id="sym-645677"></a>

## gte::Length

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 463 · function

```
Real gte::Length(Vector<N,Real> const & v,bool robust)
```

AST · строки 463–493

```
465 Если (robust)
467   Объявляет — Real maxAbsComp = std::abs(v[0]);
468   Цикл — for (int i = 1; i < N; ++i)
470     Объявляет — Real absComp = std::abs(v[i]);
471     Если (absComp > maxAbsComp)
473       Записывает в maxAbsComp значение absComp
477   Объявляет — Real length;
478   Если (maxAbsComp > (Real)0)
480     Объявляет — Vector<N, Real> scaled = v / maxAbsComp;
481     Записывает в length значение maxAbsComp * std::sqrt(Dot(scaled, scaled))
483   Иначе
485     Записывает в length значение (Real)0
487   Возвращает length
489 Иначе
491   Возвращает std::sqrt(Dot(v, v))
```

<a id="sym-645678"></a>

## gte::Normalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 496 · function

```
Real gte::Normalize(Vector<N,Real> & v,bool robust)
```

AST · строки 496–544

```
498 Если (robust)
500   Объявляет — Real maxAbsComp = std::abs(v[0]);
501   Цикл — for (int i = 1; i < N; ++i)
503     Объявляет — Real absComp = std::abs(v[i]);
504     Если (absComp > maxAbsComp)
506       Записывает в maxAbsComp значение absComp
510   Объявляет — Real length;
511   Если (maxAbsComp > (Real)0)
513     Обновляет v операцией /= с maxAbsComp
514     Записывает в length значение std::sqrt(Dot(v, v))
515     Обновляет v операцией /= с length
516     Обновляет length операцией *= с maxAbsComp
518   Иначе
520     Записывает в length значение (Real)0
521     Цикл — for (int i = 0; i < N; ++i)
523       Записывает в v[i] значение (Real)0
526   Возвращает length
528 Иначе
530   Объявляет — Real length = std::sqrt(Dot(v, v));
531   Если (length > (Real)0)
533     Обновляет v операцией /= с length
535   Иначе
537     Цикл — for (int i = 0; i < N; ++i)
539       Записывает в v[i] значение (Real)0
542   Возвращает length
```

<a id="sym-645679"></a>

## gte::Orthonormalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 547 · function

```
Real gte::Orthonormalize(int numInputs,Vector<N,Real> * v,bool robust)
```

AST · строки 547–569

```
549 Если (v && 1 <= numInputs && numInputs <= N)
551   Объявляет — Real minLength = Normalize(v[0], robust);
552   Цикл — for (int i = 1; i < numInputs; ++i)
554     Цикл — for (int j = 0; j < i; ++j)
556       Объявляет — Real dot = Dot(v[i], v[j]);
557       Обновляет v[i] операцией -= с v[j] * dot
559     Объявляет — Real length = Normalize(v[i], robust);
560     Если (length < minLength)
562       Записывает в minLength значение length
565   Возвращает minLength
568 Возвращает (Real)0
```

<a id="sym-645680"></a>

## gte::GetOrthogonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 572 · function

```
Vector<N,Real> gte::GetOrthogonal(Vector<N,Real> const & v,bool unitLength)
```

AST · строки 572–603

```
574 Объявляет — Real cmax = std::abs(v[0]);
575 Объявляет — int imax = 0;
576 Цикл — for (int i = 1; i < N; ++i)
578   Объявляет — Real c = std::abs(v[i]);
579   Если (c > cmax)
581     Записывает в cmax значение c
582     Записывает в imax значение i
586 Объявляет — Vector<N, Real> result;
587 Вызывает result.MakeZero()
588 Объявляет — int inext = imax + 1;
589 Если (inext == N)
591   Записывает в inext значение 0
593 Записывает в result[imax] значение v[inext]
594 Записывает в result[inext] значение -v[imax]
595 Если (unitLength)
597   Объявляет — Real sqrDistance = result[imax] * result[imax] + result[inext] * result[inext];
598   Объявляет — Real invLength = ((Real)1) / std::sqrt(sqrDistance);
599   Обновляет result[imax] операцией *= с invLength
600   Обновляет result[inext] операцией *= с invLength
602 Возвращает result
```

<a id="sym-645681"></a>

## gte::ComputeExtremes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 606 · function

```
bool gte::ComputeExtremes(int numVectors,Vector<N,Real> const * v,Vector<N,Real> & vmin,Vector<N,Real> & vmax)
```

AST · строки 606–632

```
609 Если (v && numVectors > 0)
611   Записывает в vmin значение v[0]
612   Записывает в vmax значение vmin
613   Цикл — for (int j = 1; j < numVectors; ++j)
615     Объявляет — Vector<N, Real> const& vec = v[j];
616     Цикл — for (int i = 0; i < N; ++i)
618       Если (vec[i] < vmin[i])
620         Записывает в vmin[i] значение vec[i]
622       Иначе
622         Если (vec[i] > vmax[i])
624           Записывает в vmax[i] значение vec[i]
628   Возвращает true
631 Возвращает false
```

<a id="sym-645682"></a>

## gte::HLift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 635 · function

```
Vector<N+1,Real> gte::HLift(Vector<N,Real> const & v,Real last)
```

AST · строки 635–644

```
637 Объявляет — Vector<N + 1, Real> result;
638 Цикл — for (int i = 0; i < N; ++i)
640   Записывает в result[i] значение v[i]
642 Записывает в result[N] значение last
643 Возвращает result
```

<a id="sym-645683"></a>

## gte::HProject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 647 · function

```
Vector<N-1,Real> gte::HProject(Vector<N,Real> const & v)
```

AST · строки 647–656

```
649 Операция — static_assert(N >= 2, "Invalid dimension.");
650 Объявляет — Vector<N - 1, Real> result;
651 Цикл — for (int i = 0; i < N - 1; ++i)
653   Записывает в result[i] значение v[i]
655 Возвращает result
```

<a id="sym-645684"></a>

## gte::Lift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 659 · function

```
Vector<N+1,Real> gte::Lift(Vector<N,Real> const & v,int inject,Real value)
```

AST · строки 659–674

```
661 Объявляет — Vector<N + 1, Real> result;
662 Объявляет — int i;
663 Цикл — for (i = 0; i < inject; ++i)
665   Записывает в result[i] значение v[i]
667 Записывает в result[i] значение value
668 Объявляет — int j = i;
669 Цикл — for (++j; i < N; ++i, ++j)
671   Записывает в result[j] значение v[i]
673 Возвращает result
```

<a id="sym-645685"></a>

## gte::Project

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector.h, строка 677 · function

```
Vector<N-1,Real> gte::Project(Vector<N,Real> const & v,int reject)
```

AST · строки 677–690

```
679 Операция — static_assert(N >= 2, "Invalid dimension.");
680 Объявляет — Vector<N - 1, Real> result;
681 Цикл — for (int i = 0, j = 0; i < N - 1; ++i, ++j)
683   Если (j == reject)
685     Операция — ++j
687   Записывает в result[i] значение v[j]
689 Возвращает result
```

<a id="sym-645686"></a>

## gte::Perp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 23 · prototype

```
Vector2<Real> gte::Perp(Vector2<Real> const & v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645692)

Комментарий исходника

```
Compute the perpendicular using the formal determinant,
perp = det{{e0,e1},{x0,x1}} = (x1,-x0)
where e0 = (1,0), e1 = (0,1), and v = (x0,x1).
```

<a id="sym-645687"></a>

## gte::UnitPerp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 27 · prototype

```
Vector2<Real> gte::UnitPerp(Vector2<Real> const & v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645693)

Комментарий исходника

```
Compute the normalized perpendicular.
```

<a id="sym-645688"></a>

## gte::DotPerp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 32 · prototype

```
Real gte::DotPerp(Vector2<Real> const & v0,Vector2<Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645694)

Комментарий исходника

```
Compute Dot((x0,x1),Perp(y0,y1)) = x0*y1 - x1*y0, where v0 = (x0,x1)
and v1 = (y0,y1).
```

<a id="sym-645689"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 42 · prototype

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector2<Real> * v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645695)

Комментарий исходника

```
Compute a right-handed orthonormal basis for the orthogonal complement
of the input vectors.  The function returns the smallest length of the
unnormalized vectors computed during the process.  If this value is nearly
zero, it is possible that the inputs are linearly dependent (within
numerical round-off errors).  On input, numInputs must be 1 and v[0]
must be initialized.  On output, the vectors v[0] and v[1] form an
orthonormal set.
```

<a id="sym-645690"></a>

## gte::ComputeBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 51 · prototype

```
bool gte::ComputeBarycentrics(Vector2<Real> const & p,Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Real bary[3],Real epsilon=(Real)0)
```

[Разбор связанной реализации](symbols-0646.md#sym-645696)

Комментарий исходника

```
Compute the barycentric coordinates of the point P with respect to the
triangle <V0,V1,V2>, P = b0*V0 + b1*V1 + b2*V2, where b0 + b1 + b2 = 1.
The return value is 'true' iff {V0,V1,V2} is a linearly independent set.
Numerically, this is measured by |det[V0 V1 V2]| <= epsilon.  The values
bary[] are valid only when the return value is 'true' but set to zero when
the return value is 'false'.
```

<a id="sym-645691"></a>

## gte::IntrinsicsVector2::IntrinsicsVector2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 63 · prototype

```
gte::IntrinsicsVector2::IntrinsicsVector2(int numVectors,Vector2<Real> const * v,Real inEpsilon)
```

[Разбор связанной реализации](symbols-0646.md#sym-645697)

Комментарий исходника

```
The constructor sets the class members based on the input set.
```

<a id="sym-645692"></a>

## gte::Perp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 103 · function

```
Vector2<Real> gte::Perp(Vector2<Real> const & v)
```

AST · строки 103–106

```
105 Возвращает Vector2<Real>{ v[1], -v[0] }
```

<a id="sym-645693"></a>

## gte::UnitPerp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 109 · function

```
Vector2<Real> gte::UnitPerp(Vector2<Real> const & v,bool robust)
```

AST · строки 109–114

```
111 Объявляет — Vector2<Real> unitPerp{ v[1], -v[0] };
112 Вызывает Normalize(unitPerp, robust)
113 Возвращает unitPerp
```

<a id="sym-645694"></a>

## gte::DotPerp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 117 · function

```
Real gte::DotPerp(Vector2<Real> const & v0,Vector2<Real> const & v1)
```

AST · строки 117–120

```
119 Возвращает Dot(v0, Perp(v1))
```

<a id="sym-645695"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 123 · function

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector2<Real> * v,bool robust)
```

AST · строки 123–132

```
125 Если (numInputs == 1)
127   Записывает в v[1] значение -Perp(v[0])
128   Возвращает Orthonormalize<2, Real>(2, v, robust)
131 Возвращает (Real)0
```

<a id="sym-645696"></a>

## gte::ComputeBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 135 · function

```
bool gte::ComputeBarycentrics(Vector2<Real> const & p,Vector2<Real> const & v0,Vector2<Real> const & v1,Vector2<Real> const & v2,Real bary[3],Real epsilon)
```

AST · строки 135–157

```
140 Объявляет — Vector2<Real> diff[3] = { v0 - v2, v1 - v2, p - v2 };
142 Объявляет — Real det = DotPerp(diff[0], diff[1]);
143 Если (det < -epsilon || det > epsilon)
145   Объявляет — Real invDet = ((Real)1) / det;
146   Записывает в bary[0] значение DotPerp(diff[2], diff[1])*invDet
147   Записывает в bary[1] значение DotPerp(diff[0], diff[2])*invDet
148   Записывает в bary[2] значение (Real)1 - bary[0] - bary[1]
149   Возвращает true
152 Цикл — for (int i = 0; i < 3; ++i)
154   Записывает в bary[i] значение (Real)0
156 Возвращает false
```

<a id="sym-645697"></a>

## gte::IntrinsicsVector2::IntrinsicsVector2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector2.h, строка 160 · function

```
gte::IntrinsicsVector2::IntrinsicsVector2(int numVectors,Vector2<Real> const * v,Real inEpsilon)
```

AST · строки 160–273

```
162 Инициализирует — : epsilon(inEpsilon), dimension(0), maxRange((Real)0), origin({ (Real)0, (Real)0 }), extremeCCW(false)
169 Записывает в min[0] значение (Real)0
170 Записывает в min[1] значение (Real)0
171 Записывает в direction[0] значение { (Real)0, (Real)0 }
172 Записывает в direction[1] значение { (Real)0, (Real)0 }
173 Записывает в extreme[0] значение 0
174 Записывает в extreme[1] значение 0
175 Записывает в extreme[2] значение 0
177 Если (numVectors > 0 && v && epsilon >= (Real)0)
181   Объявляет — int j, indexMin[2], indexMax[2];
182   Цикл — for (j = 0; j < 2; ++j)
184     Записывает в min[j] значение v[0][j]
185     Записывает в max[j] значение min[j]
186     Записывает в indexMin[j] значение 0
187     Записывает в indexMax[j] значение 0
190   Объявляет — int i;
191   Цикл — for (i = 1; i < numVectors; ++i)
193     Цикл — for (j = 0; j < 2; ++j)
195       Если (v[i][j] < min[j])
197         Записывает в min[j] значение v[i][j]
198         Записывает в indexMin[j] значение i
200       Иначе
200         Если (v[i][j] > max[j])
202           Записывает в max[j] значение v[i][j]
203           Записывает в indexMax[j] значение i
209   Записывает в maxRange значение max[0] - min[0]
210   Записывает в extreme[0] значение indexMin[0]
211   Записывает в extreme[1] значение indexMax[0]
212   Объявляет — Real range = max[1] - min[1];
213   Если (range > maxRange)
215     Записывает в maxRange значение range
216     Записывает в extreme[0] значение indexMin[1]
217     Записывает в extreme[1] значение indexMax[1]
222   Записывает в origin значение v[extreme[0]]
225   Если (maxRange <= epsilon)
227     Записывает в dimension значение 0
228     Цикл — for (j = 0; j < 2; ++j)
230       Записывает в extreme[j + 1] значение extreme[0]
232     Завершает вызов без значения
237   Записывает в direction[0] значение v[extreme[1]] - origin
238   Вызывает Normalize(direction[0], false)
239   Записывает в direction[1] значение -Perp(direction[0])
243   Объявляет — Real maxDistance = (Real)0;
244   Объявляет — Real maxSign = (Real)0;
245   Записывает в extreme[2] значение extreme[0]
246   Цикл — for (i = 0; i < numVectors; ++i)
248     Объявляет — Vector2<Real> diff = v[i] - origin;
249     Объявляет — Real distance = Dot(direction[1], diff);
250     Объявляет — Real sign = (distance >(Real)0 ? (Real)1 : (distance < (Real)0 ? (Real)-1 : (Real)0));
252     Записывает в distance значение std::abs(distance)
253     Если (distance > maxDistance)
255       Записывает в maxDistance значение distance
256       Записывает в maxSign значение sign
257       Записывает в extreme[2] значение i
261   Если (maxDistance <= epsilon * maxRange)
264     Записывает в dimension значение 1
265     Записывает в extreme[2] значение extreme[1]
266     Завершает вызов без значения
269   Записывает в dimension значение 2
270   Записывает в extremeCCW значение (maxSign > (Real)0)
271   Завершает вызов без значения
```

<a id="sym-645698"></a>

## gte::Cross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 29 · prototype

```
Vector<N,Real> gte::Cross(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

[Разбор связанной реализации](symbols-0646.md#sym-645704)

Комментарий исходника

```
Compute the cross product using the formal determinant:
cross = det{{e0,e1,e2},{x0,x1,x2},{y0,y1,y2}}
= (x1*y2-x2*y1, x2*y0-x0*y2, x0*y1-x1*y0)
where e0 = (1,0,0), e1 = (0,1,0), e2 = (0,0,1), v0 = (x0,x1,x2), and
v1 = (y0,y1,y2).
```

<a id="sym-645699"></a>

## gte::UnitCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 33 · prototype

```
Vector<N,Real> gte::UnitCross(Vector<N,Real> const & v0,Vector<N,Real> const & v1,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645705)

Комментарий исходника

```
Compute the normalized cross product.
```

<a id="sym-645700"></a>

## gte::DotCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 40 · prototype

```
Real gte::DotCross(Vector<N,Real> const & v0,Vector<N,Real> const & v1,Vector<N,Real> const & v2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645706)

Комментарий исходника

```
Compute Dot((x0,x1,x2),Cross((y0,y1,y2),(z0,z1,z2)), the triple scalar
product of three vectors, where v0 = (x0,x1,x2), v1 = (y0,y1,y2), and
v2 is (z0,z1,z2).
```

<a id="sym-645701"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 51 · prototype

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector3<Real> * v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645707)

Комментарий исходника

```
Compute a right-handed orthonormal basis for the orthogonal complement
of the input vectors.  The function returns the smallest length of the
unnormalized vectors computed during the process.  If this value is nearly
zero, it is possible that the inputs are linearly dependent (within
numerical round-off errors).  On input, numInputs must be 1 or 2 and
v[0] through v[numInputs-1] must be initialized.  On output, the
vectors v[0] through v[2] form an orthonormal set.
```

<a id="sym-645702"></a>

## gte::ComputeBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 60 · prototype

```
bool gte::ComputeBarycentrics(Vector3<Real> const & p,Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Real bary[4],Real epsilon=(Real)0)
```

[Разбор связанной реализации](symbols-0646.md#sym-645708)

Комментарий исходника

```
Compute the barycentric coordinates of the point P with respect to the
tetrahedron <V0,V1,V2,V3>, P = b0*V0 + b1*V1 + b2*V2 + b3*V3, where
b0 + b1 + b2 + b3 = 1.  The return value is 'true' iff {V0,V1,V2,V3} is
a linearly independent set.  Numerically, this is measured by
|det[V0 V1 V2 V3]| <= epsilon.  The values bary[] are valid only when the
return value is 'true' but set to zero when the return value is 'false'.
```

<a id="sym-645703"></a>

## gte::IntrinsicsVector3::IntrinsicsVector3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 72 · prototype

```
gte::IntrinsicsVector3::IntrinsicsVector3(int numVectors,Vector3<Real> const * v,Real inEpsilon)
```

[Разбор связанной реализации](symbols-0646.md#sym-645709)

Комментарий исходника

```
The constructor sets the class members based on the input set.
```

<a id="sym-645704"></a>

## gte::Cross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 117 · function

```
Vector<N,Real> gte::Cross(Vector<N,Real> const & v0,Vector<N,Real> const & v1)
```

AST · строки 117–127

```
119 Операция — static_assert(N == 3 || N == 4, "Dimension must be 3 or 4.");
121 Объявляет — Vector<N, Real> result;
122 Вызывает result.MakeZero()
123 Записывает в result[0] значение v0[1] * v1[2] - v0[2] * v1[1]
124 Записывает в result[1] значение v0[2] * v1[0] - v0[0] * v1[2]
125 Записывает в result[2] значение v0[0] * v1[1] - v0[1] * v1[0]
126 Возвращает result
```

<a id="sym-645705"></a>

## gte::UnitCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 130 · function

```
Vector<N,Real> gte::UnitCross(Vector<N,Real> const & v0,Vector<N,Real> const & v1,bool robust)
```

AST · строки 130–137

```
132 Операция — static_assert(N == 3 || N == 4, "Dimension must be 3 or 4.");
134 Объявляет — Vector<N, Real> unitCross = Cross(v0, v1);
135 Вызывает Normalize(unitCross, robust)
136 Возвращает unitCross
```

<a id="sym-645706"></a>

## gte::DotCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 140 · function

```
Real gte::DotCross(Vector<N,Real> const & v0,Vector<N,Real> const & v1,Vector<N,Real> const & v2)
```

AST · строки 140–146

```
143 Операция — static_assert(N == 3 || N == 4, "Dimension must be 3 or 4.");
145 Возвращает Dot(v0, Cross(v1, v2))
```

<a id="sym-645707"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 149 · function

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector3<Real> * v,bool robust)
```

AST · строки 149–171

```
151 Если (numInputs == 1)
153   Если (std::abs(v[0][0]) > std::abs(v[0][1]))
155     Записывает в v[1] значение { -v[0][2], (Real)0, +v[0][0] }
157   Иначе
159     Записывает в v[1] значение { (Real)0, +v[0][2], -v[0][1] }
161   Записывает в numInputs значение 2
164 Если (numInputs == 2)
166   Записывает в v[2] значение Cross(v[0], v[1])
167   Возвращает Orthonormalize<3, Real>(3, v, robust)
170 Возвращает (Real)0
```

<a id="sym-645708"></a>

## gte::ComputeBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 174 · function

```
bool gte::ComputeBarycentrics(Vector3<Real> const & p,Vector3<Real> const & v0,Vector3<Real> const & v1,Vector3<Real> const & v2,Vector3<Real> const & v3,Real bary[4],Real epsilon)
```

AST · строки 174–197

```
179 Объявляет — Vector3<Real> diff[4] = { v0 - v3, v1 - v3, v2 - v3, p - v3 };
181 Объявляет — Real det = DotCross(diff[0], diff[1], diff[2]);
182 Если (det < -epsilon || det > epsilon)
184   Объявляет — Real invDet = ((Real)1) / det;
185   Записывает в bary[0] значение DotCross(diff[3], diff[1], diff[2]) * invDet
186   Записывает в bary[1] значение DotCross(diff[3], diff[2], diff[0]) * invDet
187   Записывает в bary[2] значение DotCross(diff[3], diff[0], diff[1]) * invDet
188   Записывает в bary[3] значение (Real)1 - bary[0] - bary[1] - bary[2]
189   Возвращает true
192 Цикл — for (int i = 0; i < 4; ++i)
194   Записывает в bary[i] значение (Real)0
196 Возвращает false
```

<a id="sym-645709"></a>

## gte::IntrinsicsVector3::IntrinsicsVector3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector3.h, строка 200 · function

```
gte::IntrinsicsVector3::IntrinsicsVector3(int numVectors,Vector3<Real> const * v,Real inEpsilon)
```

AST · строки 200–380

```
202 Инициализирует — : epsilon(inEpsilon), dimension(0), maxRange((Real)0), origin({ (Real)0, (Real)0, (Real)0 }), extremeCCW(false)
209 Записывает в min[0] значение (Real)0
210 Записывает в min[1] значение (Real)0
211 Записывает в min[2] значение (Real)0
212 Записывает в direction[0] значение { (Real)0, (Real)0, (Real)0 }
213 Записывает в direction[1] значение { (Real)0, (Real)0, (Real)0 }
214 Записывает в direction[2] значение { (Real)0, (Real)0, (Real)0 }
215 Записывает в extreme[0] значение 0
216 Записывает в extreme[1] значение 0
217 Записывает в extreme[2] значение 0
218 Записывает в extreme[3] значение 0
220 Если (numVectors > 0 && v && epsilon >= (Real)0)
224   Объявляет — int j, indexMin[3], indexMax[3];
225   Цикл — for (j = 0; j < 3; ++j)
227     Записывает в min[j] значение v[0][j]
228     Записывает в max[j] значение min[j]
229     Записывает в indexMin[j] значение 0
230     Записывает в indexMax[j] значение 0
233   Объявляет — int i;
234   Цикл — for (i = 1; i < numVectors; ++i)
236     Цикл — for (j = 0; j < 3; ++j)
238       Если (v[i][j] < min[j])
240         Записывает в min[j] значение v[i][j]
241         Записывает в indexMin[j] значение i
243       Иначе
243         Если (v[i][j] > max[j])
245           Записывает в max[j] значение v[i][j]
246           Записывает в indexMax[j] значение i
252   Записывает в maxRange значение max[0] - min[0]
253   Записывает в extreme[0] значение indexMin[0]
254   Записывает в extreme[1] значение indexMax[0]
255   Объявляет — Real range = max[1] - min[1];
256   Если (range > maxRange)
258     Записывает в maxRange значение range
259     Записывает в extreme[0] значение indexMin[1]
260     Записывает в extreme[1] значение indexMax[1]
262   Записывает в range значение max[2] - min[2]
263   Если (range > maxRange)
265     Записывает в maxRange значение range
266     Записывает в extreme[0] значение indexMin[2]
267     Записывает в extreme[1] значение indexMax[2]
272   Записывает в origin значение v[extreme[0]]
275   Если (maxRange <= epsilon)
277     Записывает в dimension значение 0
278     Цикл — for (j = 0; j < 3; ++j)
280       Записывает в extreme[j + 1] значение extreme[0]
282     Завершает вызов без значения
288   Записывает в direction[0] значение v[extreme[1]] - origin
289   Вызывает Normalize(direction[0], false)
290   Если (std::abs(direction[0][0]) > std::abs(direction[0][1]))
292     Записывает в direction[1][0] значение -direction[0][2]
293     Записывает в direction[1][1] значение (Real)0
294     Записывает в direction[1][2] значение +direction[0][0]
296   Иначе
298     Записывает в direction[1][0] значение (Real)0
299     Записывает в direction[1][1] значение +direction[0][2]
300     Записывает в direction[1][2] значение -direction[0][1]
302   Вызывает Normalize(direction[1], false)
303   Записывает в direction[2] значение Cross(direction[0], direction[1])
307   Объявляет — Real maxDistance = (Real)0;
308   Объявляет — Real distance, dot;
309   Записывает в extreme[2] значение extreme[0]
310   Цикл — for (i = 0; i < numVectors; ++i)
312     Объявляет — Vector3<Real> diff = v[i] - origin;
313     Записывает в dot значение Dot(direction[0], diff)
314     Объявляет — Vector3<Real> proj = diff - dot * direction[0];
315     Записывает в distance значение Length(proj, false)
316     Если (distance > maxDistance)
318       Записывает в maxDistance значение distance
319       Записывает в extreme[2] значение i
323   Если (maxDistance <= epsilon*maxRange)
326     Записывает в dimension значение 1
327     Записывает в extreme[2] значение extreme[1]
328     Записывает в extreme[3] значение extreme[1]
329     Завершает вызов без значения
338   Записывает в direction[1] значение v[extreme[2]] - origin
339   Записывает в dot значение Dot(direction[0], direction[1])
340   Обновляет direction[1] операцией -= с dot * direction[0]
341   Вызывает Normalize(direction[1], false)
345   Записывает в direction[2] значение Cross(direction[0], direction[1])
349   Записывает в maxDistance значение (Real)0
350   Объявляет — Real maxSign = (Real)0;
351   Записывает в extreme[3] значение extreme[0]
352   Цикл — for (i = 0; i < numVectors; ++i)
354     Объявляет — Vector3<Real> diff = v[i] - origin;
355     Записывает в distance значение Dot(direction[2], diff)
356     Объявляет — Real sign = (distance >(Real)0 ? (Real)1 : (distance < (Real)0 ? (Real)-1 : (Real)0));
358     Записывает в distance значение std::abs(distance)
359     Если (distance > maxDistance)
361       Записывает в maxDistance значение distance
362       Записывает в maxSign значение sign
363       Записывает в extreme[3] значение i
367   Если (maxDistance <= epsilon * maxRange)
371     Записывает в dimension значение 2
372     Записывает в extreme[3] значение extreme[2]
373     Завершает вызов без значения
376   Записывает в dimension значение 3
377   Записывает в extremeCCW значение (maxSign > (Real)0)
378   Завершает вызов без значения
```

<a id="sym-645710"></a>

## gte::HyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 29 · prototype

```
Vector4<Real> gte::HyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645714)

Комментарий исходника

```
Compute the hypercross product using the formal determinant:
hcross = det{{e0,e1,e2,e3},{x0,x1,x2,x3},{y0,y1,y2,y3},{z0,z1,z2,z3}}
where e0 = (1,0,0,0), e1 = (0,1,0,0), e2 = (0,0,1,0), e3 = (0,0,0,1),
v0 = (x0,x1,x2,x3), v1 = (y0,y1,y2,y3), and v2 = (z0,z1,z2,z3).
```

<a id="sym-645711"></a>

## gte::UnitHyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 34 · prototype

```
Vector4<Real> gte::UnitHyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645715)

Комментарий исходника

```
Compute the normalized hypercross product.
```

<a id="sym-645712"></a>

## gte::DotHyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 41 · prototype

```
Real gte::DotHyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2,Vector4<Real> const & v3)
```

[Разбор связанной реализации](symbols-0646.md#sym-645716)

Комментарий исходника

```
Compute Dot(HyperCross((x0,x1,x2,x3),(y0,y1,y2,y3),(z0,z1,z2,z3)),
(w0,w1,w2,w3)), where v0 = (x0,x1,x2,x3), v1 = (y0,y1,y2,y3),
v2 = (z0,z1,z2,z3), and v3 = (w0,w1,w2,w3).
```

<a id="sym-645713"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 52 · prototype

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector4<Real> * v,bool robust=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645717)

Комментарий исходника

```
Compute a right-handed orthonormal basis for the orthogonal complement
of the input vectors.  The function returns the smallest length of the
unnormalized vectors computed during the process.  If this value is nearly
zero, it is possible that the inputs are linearly dependent (within
numerical round-off errors).  On input, numInputs must be 1, 2, or 3 and
v[0] through v[numInputs-1] must be initialized.  On output, the vectors
v[0] through v[3] form an orthonormal set.
```

<a id="sym-645714"></a>

## gte::HyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 57 · function

```
Vector4<Real> gte::HyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2)
```

AST · строки 57–73

```
60 Объявляет — Real m01 = v0[0] * v1[1] - v0[1] * v1[0];
61 Объявляет — Real m02 = v0[0] * v1[2] - v0[2] * v1[0];
62 Объявляет — Real m03 = v0[0] * v1[3] - v0[3] * v1[0];
63 Объявляет — Real m12 = v0[1] * v1[2] - v0[2] * v1[1];
64 Объявляет — Real m13 = v0[1] * v1[3] - v0[3] * v1[1];
65 Объявляет — Real m23 = v0[2] * v1[3] - v0[3] * v1[2];
66 Возвращает Vector4<Real> { +m23*v2[1] - m13*v2[2] + m12*v2[3], // +m23*y2 - m13*z2 + m12*w2 -m23*v2[0] + m03*v2[2] - m02*v2[3], // -m23*x2 + m03*z2 - m02*w2 +m13*v2[0] - m03*v2[1] + m01*v2[3], // +m13*x2 - m03*y2 + m01*w2 -m12*v2[0] + m02*v2[1] - m01*v2[2] // -m12*x2 + m02*y2 - m01*z2 }
```

<a id="sym-645715"></a>

## gte::UnitHyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 76 · function

```
Vector4<Real> gte::UnitHyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2,bool robust)
```

AST · строки 76–82

```
79 Объявляет — Vector4<Real> unitHyperCross = HyperCross(v0, v1, v2);
80 Вызывает Normalize(unitHyperCross, robust)
81 Возвращает unitHyperCross
```

<a id="sym-645716"></a>

## gte::DotHyperCross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 85 · function

```
Real gte::DotHyperCross(Vector4<Real> const & v0,Vector4<Real> const & v1,Vector4<Real> const & v2,Vector4<Real> const & v3)
```

AST · строки 85–89

```
88 Возвращает Dot(HyperCross(v0, v1, v2), v3)
```

<a id="sym-645717"></a>

## gte::ComputeOrthogonalComplement

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVector4.h, строка 92 · function

```
Real gte::ComputeOrthogonalComplement(int numInputs,Vector4<Real> * v,bool robust)
```

AST · строки 92–184

```
94 Если (numInputs == 1)
96   Объявляет — int maxIndex = 0;
97   Объявляет — Real maxAbsValue = std::abs(v[0][0]);
98   Цикл — for (int i = 1; i < 4; ++i)
100     Объявляет — Real absValue = std::abs(v[0][i]);
101     Если (absValue > maxAbsValue)
103       Записывает в maxIndex значение i
104       Записывает в maxAbsValue значение absValue
108   Если (maxIndex < 2)
110     Записывает в v[1][0] значение -v[0][1]
111     Записывает в v[1][1] значение +v[0][0]
112     Записывает в v[1][2] значение (Real)0
113     Записывает в v[1][3] значение (Real)0
115   Иначе
115     Если (maxIndex == 3)
121       Записывает в v[1][0] значение (Real)0
122       Записывает в v[1][1] значение +v[0][2]
123       Записывает в v[1][2] значение -v[0][1]
124       Записывает в v[1][3] значение (Real)0
126     Иначе
128       Записывает в v[1][0] значение (Real)0
129       Записывает в v[1][1] значение (Real)0
130       Записывает в v[1][2] значение -v[0][3]
131       Записывает в v[1][3] значение +v[0][2]
134   Записывает в numInputs значение 2
137 Если (numInputs == 2)
139   Объявляет — Real det[6] = { v[0][0] * v[1][1] - v[1][0] * v[0][1], v[0][0] * v[1][2] - v[1][0] * v[0][2], v[0][0] * v[1][3] - v[1][0] * v[0][3], v[0][1] * v[1][2] - v[1][1] * v[0][2], v[0][1] * v[1][3] - v[1][1] * v[0][3], v[0][2] * v[1][3] - v[1][2] * v[0][3] };
149   Объявляет — int maxIndex = 0;
150   Объявляет — Real maxAbsValue = std::abs(det[0]);
151   Цикл — for (int i = 1; i < 6; ++i)
153     Объявляет — Real absValue = std::abs(det[i]);
154     Если (absValue > maxAbsValue)
156       Записывает в maxIndex значение i
157       Записывает в maxAbsValue значение absValue
161   Если (maxIndex == 0)
163     Записывает в v[2] значение { -det[4], +det[2], (Real)0, -det[0] }
165   Иначе
165     Если (maxIndex <= 2)
167       Записывает в v[2] значение { +det[5], (Real)0, -det[2], +det[1] }
169     Иначе
171       Записывает в v[2] значение { (Real)0, -det[5], +det[4], -det[3] }
174   Записывает в numInputs значение 3
177 Если (numInputs == 3)
179   Записывает в v[3] значение HyperCross(v[0], v[1], v[2])
180   Возвращает Orthonormalize<4, Real>(4, v, robust)
183 Возвращает (Real)0
```

<a id="sym-645718"></a>

## gte::VertexAttribute::VertexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexAttribute.h, строка 18 · prototype

```
gte::VertexAttribute::VertexAttribute()
```

[Разбор связанной реализации](symbols-0646.md#sym-645720)

<a id="sym-645719"></a>

## gte::VertexAttribute::VertexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexAttribute.h, строка 19 · prototype

```
gte::VertexAttribute::VertexAttribute(std::string const & inSemantic,void * inSource,size_t inStride)
```

[Разбор связанной реализации](symbols-0646.md#sym-645721)

<a id="sym-645720"></a>

## gte::VertexAttribute::VertexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexAttribute.h, строка 40 · function

```
gte::VertexAttribute::VertexAttribute()
```

AST · строки 40–46

```
41 Инициализирует — : semantic(""), source(nullptr), stride(0)
45 Пустое тело функции.
```

<a id="sym-645721"></a>

## gte::VertexAttribute::VertexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexAttribute.h, строка 48 · function

```
gte::VertexAttribute::VertexAttribute(std::string const & inSemantic,void * inSource,size_t inStride)
```

AST · строки 48–54

```
49 Инициализирует — : semantic(inSemantic), source(inSource), stride(inStride)
53 Пустое тело функции.
```

<a id="sym-645722"></a>

## gte::VertexCollapseMesh::VertexCollapseMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 26 · prototype

```
gte::VertexCollapseMesh::VertexCollapseMesh(int numPositions,Vector3<Real> const * positions,int numIndices,int const * indices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645730)

Комментарий исходника

```
Construction.
```

<a id="sym-645723"></a>

## gte::VertexCollapseMesh::DoCollapse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 48 · prototype

```
bool gte::VertexCollapseMesh::DoCollapse(Record & record)
```

[Разбор связанной реализации](symbols-0646.md#sym-645731)

Комментарий исходника

```
Return 'true' when a vertex collapse occurs.  Once the function returns
'false', no more vertex collapses are allowed so you may then stop
calling the function.  The implementation has several consistency tests
that should not fail with a theoretically correct implementation.  If a
test fails, the function returns 'false' and the record.vertex is set to
the invalid integer 0x80000000.  When the Logger system is enabled, the
failed tests are reported to any Logger listeners.
```

<a id="sym-645724"></a>

## gte::VertexCollapseMesh::GetMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 52 · prototype

```
ETManifoldMesh const & gte::VertexCollapseMesh::GetMesh() const
```

[Разбор связанной реализации](symbols-0646.md#sym-645732)

Комментарий исходника

```
Access the current state of the mesh, whether the original built in the
constructor or a decimated mesh during DoCollapse calls.
```

<a id="sym-645725"></a>

## gte::VertexCollapseMesh::VCVertex::VCVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 57 · prototype

```
gte::VertexCollapseMesh::VCVertex::VCVertex(int v)
```

[Разбор связанной реализации](symbols-0646.md#sym-645735)

<a id="sym-645726"></a>

## gte::VertexCollapseMesh::VCVertex::Create

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 58 · prototype

```
std::shared_ptr<Vertex> gte::VertexCollapseMesh::VCVertex::Create(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-645727"></a>

## gte::VertexCollapseMesh::VCVertex::ComputeWeight

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 64 · prototype

```
Real gte::VertexCollapseMesh::VCVertex::ComputeWeight(Vector3<Real> const * positions)
```

[Разбор связанной реализации](symbols-0646.md#sym-645737)

Комментарий исходника

```
The weight depends on the area of the triangles sharing the vertex
and the lengths of the projections of the adjacent vertices onto
the vertex normal line.  A side effect of the call is that the
vertex normal is computed and stored.
```

<a id="sym-645728"></a>

## gte::VertexCollapseMesh::TriangulateLink

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 111 · prototype

```
int gte::VertexCollapseMesh::TriangulateLink(std::shared_ptr<VCVertex> const & vertex,std::vector<TriangleKey<true>> & removed,std::vector<TriangleKey<true>> & inserted,std::vector<int> & linkVertices) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645733)

<a id="sym-645729"></a>

## gte::VertexCollapseMesh::Collapsed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 114 · prototype

```
int gte::VertexCollapseMesh::Collapsed(std::vector<TriangleKey<true>> const & removed,std::vector<TriangleKey<true>> const & inserted,std::vector<int> const & linkVertices)
```

[Разбор связанной реализации](symbols-0646.md#sym-645734)

<a id="sym-645730"></a>

## gte::VertexCollapseMesh::VertexCollapseMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 127 · function

```
gte::VertexCollapseMesh::VertexCollapseMesh(int numPositions,Vector3<Real> const * positions,int numIndices,int const * indices)
```

AST · строки 127–187

```
129 Инициализирует — : mNumPositions(numPositions), mPositions(positions), mMesh(VCVertex::Create)
134 Если (numPositions <= 0 || !positions || numIndices < 3 || !indices)
136   Записывает в mNumPositions значение 0
137   Записывает в mPositions значение nullptr
138   Завершает вызов без значения
142 Объявляет — int numTriangles = numIndices / 3;
143 Объявляет — int const* current = indices;
144 Цикл — for (int t = 0; t < numTriangles; ++t)
146   Объявляет — int v0 = *current++;
147   Объявляет — int v1 = *current++;
148   Объявляет — int v2 = *current++;
149   Вызывает mMesh.Insert(v0, v1, v2)
153 Объявляет — auto const& vmap = mMesh.GetVertices();
154 Перебор — for (auto const& eelement : mMesh.GetEdges())
156   Объявляет — auto edge = eelement.second;
157   Если (!edge->T[1].lock())
159     Цикл — for (int i = 0; i < 2; ++i)
161       Объявляет — auto velement = vmap.find(edge->V[i]);
162       Объявляет — auto vertex = std::static_pointer_cast<VCVertex>(velement->second);
163       Записывает в vertex->isBoundary значение true
169 Вызывает mMinHeap.Reset((int)vmap.size())
170 Перебор — for (auto const& velement : vmap)
172   Объявляет — auto vertex = std::static_pointer_cast<VCVertex>(velement.second);
174   Объявляет — Real weight;
175   Если (vertex->isBoundary)
177     Записывает в weight значение std::numeric_limits<Real>::max()
179   Иначе
181     Записывает в weight значение vertex->ComputeWeight(mPositions)
184   Объявляет — auto record = mMinHeap.Insert(velement.first, weight);
185   Вызывает mHeapRecords.insert(std::make_pair(velement.first, record))
```

<a id="sym-645731"></a>

## gte::VertexCollapseMesh::DoCollapse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 190 · function

```
bool gte::VertexCollapseMesh::DoCollapse(Record & record)
```

AST · строки 190–294

```
192 Записывает в record.vertex значение 0x80000000
193 Вызывает record.removed.clear()
194 Вызывает record.inserted.clear()
196 Если (mNumPositions == 0)
199   Возвращает false
202 Цикл с условием — while (mMinHeap.GetNumElements() > 0)
204   Объявляет — int v = -1;
205   Объявляет — Real weight = std::numeric_limits<Real>::max();
206   Вызывает mMinHeap.GetMinimum(v, weight)
207   Если (weight == std::numeric_limits<Real>::max())
210     Возвращает false
213   Объявляет — auto const& vmap = mMesh.GetVertices();
214   Объявляет — auto velement = vmap.find(v);
215   Если (velement == vmap.end())
217     Вызывает LogError("Unexpected condition.")
218     Возвращает false
221   Объявляет — auto vertex = std::static_pointer_cast<VCVertex>(velement->second);
222   Объявляет — std::vector<TriangleKey<true>> removed, inserted;
223   Объявляет — std::vector<int> linkVertices;
224   Объявляет — int result = TriangulateLink(vertex, removed, inserted, linkVertices);
225   Если (result == VCM_UNEXPECTED_ERROR)
227     Возвращает false
230   Если (result == VCM_ALLOWED)
232     Записывает в result значение Collapsed(removed, inserted, linkVertices)
233     Если (result == VCM_UNEXPECTED_ERROR)
235       Возвращает false
238     Если (result == VCM_ALLOWED)
241       Вызывает mMinHeap.Remove(v, weight)
242       Вызывает mHeapRecords.erase(v)
245       Перебор — for (auto vlink : linkVertices)
247         Записывает в velement значение vmap.find(vlink)
248         Если (velement == vmap.end())
250           Вызывает LogError("Unexpected condition.")
251           Возвращает false
254         Записывает в vertex значение std::static_pointer_cast<VCVertex>(velement->second)
255         Если (!vertex->isBoundary)
257           Объявляет — auto iter = mHeapRecords.find(vlink);
258           Если (iter == mHeapRecords.end())
260             Вызывает LogError("Unexpected condition.")
261             Возвращает false
264           Записывает в weight значение vertex->ComputeWeight(mPositions)
265           Вызывает mMinHeap.Update(iter->second, weight)
269       Записывает в record.vertex значение v
270       Записывает в record.removed значение std::move(removed)
271       Записывает в record.inserted значение std::move(inserted)
272       Возвращает true
282   Объявляет — auto iter = mHeapRecords.find(v);
283   Если (iter == mHeapRecords.end())
285     Вызывает LogError("Unexpected condition.")
286     Возвращает false
288   Вызывает mMinHeap.Update(iter->second, std::numeric_limits<Real>::max())
293 Возвращает false
```

<a id="sym-645732"></a>

## gte::VertexCollapseMesh::GetMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 297 · function

```
ETManifoldMesh const & gte::VertexCollapseMesh::GetMesh() const
```

Границы Ctags · строки 297–300

```
299 Возвращает mMesh
```

<a id="sym-645733"></a>

## gte::VertexCollapseMesh::TriangulateLink

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 303 · function

```
int gte::VertexCollapseMesh::TriangulateLink(std::shared_ptr<VCVertex> const & vertex,std::vector<TriangleKey<true>> & removed,std::vector<TriangleKey<true>> & inserted,std::vector<int> & linkVertices) const
```

AST · строки 303–400

```
314 Объявляет — int const numVertices = static_cast<int>(vertex->TAdjacent.size());
315 Вызывает removed.resize(numVertices)
316 Объявляет — int j = 0;
317 Объявляет — std::map<int, int> edgeMap;
318 Перебор — for (auto tri : vertex->TAdjacent)
320   Цикл — for (int i = 0; i < 3; ++i)
322     Если (tri->V[i] == vertex->V)
324       Вызывает edgeMap.insert(std::make_pair(tri->V[(i + 1) % 3], tri->V[(i + 2) % 3]))
325       Выходит из ближайшего цикла или switch — break;
328   Записывает в removed[j++] значение TriangleKey<true>(tri->V[0], tri->V[1], tri->V[2])
330 Если (edgeMap.size() != vertex->TAdjacent.size())
332   Вызывает LogError("Unexpected condition.")
333   Возвращает VCM_UNEXPECTED_ERROR
337 Вызывает linkVertices.resize(numVertices)
338 Объявляет — auto iter = edgeMap.begin();
339 Цикл — for (int i = 0; i < numVertices; ++i)
341   Записывает в linkVertices[i] значение iter->first
342   Записывает в iter значение edgeMap.find(iter->second)
343   Если (iter == edgeMap.end())
345     Вызывает LogError("Unexpected condition.")
346     Возвращает VCM_UNEXPECTED_ERROR
349 Если (iter->first != linkVertices[0])
351   Вызывает LogError("Unexpected condition.")
352   Возвращает VCM_UNEXPECTED_ERROR
358 Объявляет — Vector3<Real> center = mPositions[vertex->V];
359 Объявляет — Vector3<Real> basis[3];
360 Записывает в basis[0] значение vertex->normal
361 Вызывает ComputeOrthogonalComplement(1, basis)
362 Объявляет — std::vector<Vector2<Real>> projected(numVertices);
363 Объявляет — std::vector<int> indices(numVertices);
364 Цикл — for (int i = 0; i < numVertices; ++i)
366   Объявляет — Vector3<Real> diff = mPositions[linkVertices[i]] - center;
367   Записывает в projected[i][0] значение Dot(basis[1], diff)
368   Записывает в projected[i][1] значение Dot(basis[2], diff)
369   Записывает в indices[i] значение i
373 Объявляет — Polygon2<Real> polygon(projected.data(), numVertices, indices.data(), true);
374 Если (polygon.IsSimple())
376   Объявляет — TriangulateEC<Real, Real> triangulator(numVertices, projected.data());
377   Вызывает triangulator()
378   Объявляет — auto const& triangles = triangulator.GetTriangles();
379   Если (triangles.size() == 0)
381     Вызывает LogError("Unexpected condition.")
382     Возвращает VCM_UNEXPECTED_ERROR
385   Объявляет — int const numTriangles = static_cast<int>(triangles.size());
386   Вызывает inserted.resize(numTriangles)
387   Цикл — for (int t = 0; t < numTriangles; ++t)
389     Записывает в inserted[t] значение TriangleKey<true>( linkVertices[triangles[t][0]], linkVertices[triangles[t][1]], linkVertices[triangles[t][2]])
394   Возвращает VCM_ALLOWED
396 Иначе
398   Возвращает VCM_DEFERRED
```

<a id="sym-645734"></a>

## gte::VertexCollapseMesh::Collapsed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 403 · function

```
int gte::VertexCollapseMesh::Collapsed(std::vector<TriangleKey<true>> const & removed,std::vector<TriangleKey<true>> const & inserted,std::vector<int> const & linkVertices)
```

AST · строки 403–504

```
413 Объявляет — bool isCollapsible = true;
414 Объявляет — auto const& emap = mMesh.GetEdges();
415 Объявляет — std::set<EdgeKey<false>> edges;
416 Перебор — for (auto const& tri : inserted)
418   Цикл — for (int k0 = 2, k1 = 0; k1 < 3; k0 = k1++)
420     Объявляет — EdgeKey<false> edge(tri.V[k0], tri.V[k1]);
421     Если (edges.find(edge) == edges.end())
423       Вызывает edges.insert(edge)
425     Иначе
430       Объявляет — auto eelement = emap.find(edge);
431       Если (eelement != emap.end())
433         Если (eelement->second->T[1].lock())
436           Записывает в isCollapsible значение false
437           Выходит из ближайшего цикла или switch — break;
441       Вызывает edges.erase(edge)
443   Операция — ;
445   Если (!isCollapsible)
447     Возвращает VCM_DEFERRED
453 Перебор — for (auto tri : removed)
455   Вызывает mMesh.Remove(tri.V[0], tri.V[1], tri.V[2])
459 Перебор — for (auto const& tri : inserted)
461   Вызывает mMesh.Insert(tri.V[0], tri.V[1], tri.V[2])
467 Объявляет — auto const& vmap = mMesh.GetVertices();
468 Объявляет — size_t const numVertices = linkVertices.size();
469 Цикл — for (size_t i0 = numVertices - 1, i1 = 0; i1 < numVertices; i0 = i1++)
471   Объявляет — EdgeKey<false> ekey(linkVertices[i0], linkVertices[i1]);
472   Объявляет — auto eelement = emap.find(ekey);
473   Если (eelement == emap.end())
475     Вызывает LogError("Unexpected condition.")
476     Возвращает VCM_UNEXPECTED_ERROR
479   Объявляет — auto edge = eelement->second;
480   Если (!edge)
482     Вызывает LogError("Unexpected condition.")
483     Возвращает VCM_UNEXPECTED_ERROR
486   Если (edge->T[0].lock() && !edge->T[1].lock())
488     Цикл — for (int k = 0; k < 2; ++k)
490       Объявляет — auto velement = vmap.find(edge->V[k]);
491       Если (velement == vmap.end())
493         Вызывает LogError("Unexpected condition.")
494         Возвращает VCM_UNEXPECTED_ERROR
497       Объявляет — auto vertex = std::static_pointer_cast<VCVertex>(velement->second);
498       Записывает в vertex->isBoundary значение true
503 Возвращает VCM_ALLOWED
```

<a id="sym-645735"></a>

## gte::VertexCollapseMesh::VCVertex::VCVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 507 · function

```
gte::VertexCollapseMesh::VCVertex::VCVertex(int v)
```

Границы Ctags · строки 507–513

```
512 Пустое тело функции.
```

<a id="sym-645736"></a>

## gte::VertexCollapseMesh::VCVertex::Create

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 516 · function

```
std::shared_ptr<VETManifoldMesh::Vertex> gte::VertexCollapseMesh::VCVertex::Create(int v)
```

Границы Ctags · строки 516–519

```
518 Возвращает std::make_shared<VCVertex>(v)
```

<a id="sym-645737"></a>

## gte::VertexCollapseMesh::VCVertex::ComputeWeight

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteVertexCollapseMesh.h, строка 522 · function

```
Real gte::VertexCollapseMesh::VCVertex::ComputeWeight(Vector3<Real> const * positions)
```

Границы Ctags · строки 522–544

```
524 Объявляет — Real weight = (Real)0;
526 Записывает в normal значение { (Real)0, (Real)0, (Real)0 }
527 Перебор — for (auto const& tri : TAdjacent)
529   Объявляет — Vector3<Real> E0 = positions[tri->V[1]] - positions[tri->V[0]];
530   Объявляет — Vector3<Real> E1 = positions[tri->V[2]] - positions[tri->V[0]];
531   Объявляет — Vector3<Real> N = Cross(E0, E1);
532   Обновляет normal операцией += с N
533   Обновляет weight операцией += с Length(N)
535 Вызывает Normalize(normal)
537 Перебор — for (int index : VAdjacent)
539   Объявляет — Vector3<Real> diff = positions[index] - positions[V];
540   Обновляет weight операцией += с std::abs(Dot(normal, diff))
543 Возвращает weight
```

<a id="sym-645738"></a>

## Clipper2Lib::Point::Init

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 49 · function

```
void Clipper2Lib::Point::Init(const T2 x_=0,const T2 y_=0)
```

AST · строки 49–62

```
51 Если (std::numeric_limits<T>::is_integer && !std::numeric_limits<T2>::is_integer)
54   Записывает в x значение static_cast<T>(std::round(x_))
55   Записывает в y значение static_cast<T>(std::round(y_))
57 Иначе
59   Записывает в x значение static_cast<T>(x_)
60   Записывает в y значение static_cast<T>(y_)
```

<a id="sym-645739"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 66 · function

```
Clipper2Lib::Point::Point()
```

AST · строки 66–66

```
66 Инициализирует — : x(0), y(0), z(0)
66 Пустое тело функции.
```

<a id="sym-645740"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 69 · function

```
Clipper2Lib::Point::Point(const T2 x_,const T2 y_,const int64 z_=0)
```

AST · строки 69–73

```
71 Вызывает Init(x_, y_)
72 Записывает в z значение z_
```

<a id="sym-645741"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 76 · function

```
Clipper2Lib::Point::Point(const Point<T2> & p)
```

AST · строки 76–80

```
78 Вызывает Init(p.x, p.y)
79 Записывает в z значение 0
```

<a id="sym-645742"></a>

## Clipper2Lib::Point::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 82 · function

```
Point Clipper2Lib::Point::operator *(const double scale) const
```

Возвращает результат Point с аргументами x * scale, y * scale, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Point(x * scale, y * scale, z)
```

<a id="sym-645743"></a>

## Clipper2Lib::operator <<

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 88 · function

```
std::ostream & Clipper2Lib::operator <<(std::ostream & os,const Point & point)
```

Границы Ctags · строки 88–92

```
90 Операция — os << point.x << "," << point.y << "," << point.z
91 Возвращает os
```

<a id="sym-645744"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 96 · function

```
Clipper2Lib::Point::Point()
```

AST · строки 96–96

```
96 Инициализирует — : x(0), y(0)
96 Пустое тело функции.
```

<a id="sym-645745"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 99 · function

```
Clipper2Lib::Point::Point(const T2 x_,const T2 y_)
```

Передаёт управление Init с аргументами x_, y_. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает Init(x_, y_)
```

<a id="sym-645746"></a>

## Clipper2Lib::Point::Point

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 102 · function

```
Clipper2Lib::Point::Point(const Point<T2> & p)
```

Передаёт управление Init с аргументами p.x, p.y. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает Init(p.x, p.y)
```

<a id="sym-645747"></a>

## Clipper2Lib::Point::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 104 · function

```
Point Clipper2Lib::Point::operator *(const double scale) const
```

Возвращает результат Point с аргументами x * scale, y * scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Point(x * scale, y * scale)
```

<a id="sym-645748"></a>

## Clipper2Lib::operator <<

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 109 · function

```
std::ostream & Clipper2Lib::operator <<(std::ostream & os,const Point & point)
```

Границы Ctags · строки 109–113

```
111 Операция — os << point.x << "," << point.y << " "
112 Возвращает os
```

<a id="sym-645749"></a>

## Clipper2Lib::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 117 · function

```
bool Clipper2Lib::operator ==(const Point & a,const Point & b)
```

AST · строки 117–120

```
119 Возвращает a.x == b.x && a.y == b.y
```

<a id="sym-645750"></a>

## Clipper2Lib::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 122 · function

```
bool Clipper2Lib::operator !=(const Point & a,const Point & b)
```

AST · строки 122–125

```
124 Возвращает !(a == b)
```

<a id="sym-645751"></a>

## Clipper2Lib::Point::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 127 · function

```
Point<T> Clipper2Lib::Point::operator -() const
```

AST · строки 127–130

```
129 Возвращает Point<T>(-x,-y)
```

<a id="sym-645752"></a>

## Clipper2Lib::Point::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 132 · function

```
Point Clipper2Lib::Point::operator +(const Point & b) const
```

Возвращает результат Point с аргументами x+b.x, y+b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Point(x+b.x, y+b.y)
```

<a id="sym-645753"></a>

## Clipper2Lib::Point::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 137 · function

```
Point Clipper2Lib::Point::operator -(const Point & b) const
```

Возвращает результат Point с аргументами x-b.x, y-b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Point(x-b.x, y-b.y)
```

<a id="sym-645754"></a>

## Clipper2Lib::Point::Negate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 142 · function

```
void Clipper2Lib::Point::Negate()
```

AST · строки 142–142

```
142 Записывает в x значение -x
142 Записывает в y значение -y
```

<a id="sym-645755"></a>

## Clipper2Lib::operator <<

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 161 · function

```
std::ostream & Clipper2Lib::operator <<(std::ostream & outstream,const Path<T> & path)
```

Границы Ctags · строки 161–171

```
163 Если (!path.empty())
165   Объявляет — auto pt = path.cbegin(), last = path.cend() - 1;
166   Цикл с условием — while (pt != last)
167     Операция — outstream << *pt++ << ", "
168   Операция — outstream << *last << std::endl
170 Возвращает outstream
```

<a id="sym-645756"></a>

## Clipper2Lib::operator <<

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 174 · function

```
std::ostream & Clipper2Lib::operator <<(std::ostream & outstream,const Paths<T> & paths)
```

Границы Ctags · строки 174–179

```
176 Перебор — for (auto p : paths)
177   Операция — outstream << p
178 Возвращает outstream
```

<a id="sym-645757"></a>

## Clipper2Lib::ScalePath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.core.h, строка 182 · function

```
Path<T1> Clipper2Lib::ScalePath(const Path<T2> & path,double scale)
```

AST файла с фрагментами · строки 182–588

```
184 Объявляет — Path<T1> result;
185 Вызывает result.reserve(path.size())
186 Ветка препроцессора — #ifdef USINGZ
187   Перебор — for (const Point<T2>& pt : path)
188     Вызывает result.push_back(Point<T1>(static_cast<T1>(static_cast<double>(pt.x) * scale, static_cast<T1>(static_cast<double>(pt.y) * scale, static_cast<T1>(static_cast<double>(pt.z))); #else for (const Point<T2>& pt : path) // @UE BEGIN // explicit casts result.push_back(Point<T1>(static_cast<T1>(static_cast<double>(pt.x) * scale), static_cast<T1>(static_cast<double>(pt.y) * scale))); // @UE END #endif return result; } template <typename T1, typename T2> inline Paths<T1> ScalePaths(const Paths<T2>& paths, double scale) { Paths<T1> result; result.reserve(paths.size()); for (const Path<T2>& path : paths) result.push_back(ScalePath<T1, T2>(path, scale)); return result; } template <typename T1, typename T2> inline Path<T1> TransformPath(const Path<T2>& path) { Path<T1> result; result.reserve(path.size()); std::transform(path.cbegin(), path.cend(), std::back_inserter(result), [](const Point<T2>& pt) {return Point<T1>(pt); }); return result; } template <typename T1, typename T2> inline Paths<T1> TransformPaths(const Paths<T2>& paths) { Paths<T1> result; std::transform(paths.cbegin(), paths.cend(), std::back_inserter(result), [](const Path<T2>& path) {return TransformPath<T1, T2>(path); }); return result; } inline PathD Path64ToPathD(const Path64& path) { return TransformPath<double, int64>(path); } inline PathsD Paths64ToPathsD(const Paths64& paths) { return TransformPaths<double, int64>(paths); } inline Path64 PathDToPath64(const PathD& path) { return TransformPath<int64, double>(path)
241   Фрагмент с неоднозначным синтаксисом — }
243   Вложенное определение — inline Paths64 PathsDToPaths64(const PathsD& paths)
248   Операция — template<typename T> inline double Sqr(T val) { return static_cast<double>(val) * static_cast<double>(val); }
254   Операция — template<typename T> inline bool NearEqual(const Point<T>& p1, const Point<T>& p2, double max_dist_sqrd) { return Sqr(p1.x - p2.x) + Sqr(p1.y - p2.y) < max_dist_sqrd; }
261   Операция — template<typename T> inline Path<T> StripNearEqual(const Path<T>& path, double max_dist_sqrd, bool is_closed_path) { if (path.size() == 0) return Path<T>(); Path<T> result; result.reserve(path.size()); typename Path<T>::const_iterator path_iter = path.cbegin(); Point<T> first_pt = *path_iter++, last_pt = first_pt; result.push_back(first_pt); for (; path_iter != path.cend(); ++path_iter) { if (!NearEqual(*path_iter, last_pt, max_dist_sqrd)) { last_pt = *path_iter; result.push_back(last_pt); } } if (!is_closed_path) return result; while (result.size() > 1 && NearEqual(result.back(), first_pt, max_dist_sqrd)) result.pop_back(); return result; }
285   Операция — template<typename T> inline Paths<T> StripNearEqual(const Paths<T>& paths, double max_dist_sqrd, bool is_closed_path) { Paths<T> result; result.reserve(paths.size()); for (typename Paths<T>::const_iterator paths_citer = paths.cbegin(); paths_citer != paths.cend(); ++paths_citer) { result.push_back(StripNearEqual(*paths_citer, max_dist_sqrd, is_closed_path)); } return result; }
299   Операция — template<typename T> inline Path<T> StripDuplicates(const Path<T>& path, bool is_closed_path) { if (path.size() == 0) return Path<T>(); Path<T> result; result.reserve(path.size()); typename Path<T>::const_iterator path_iter = path.cbegin(); Point<T> first_pt = *path_iter++, last_pt = first_pt; result.push_back(first_pt); for (; path_iter != path.cend(); ++path_iter) { if (*path_iter != last_pt) { last_pt = *path_iter; result.push_back(last_pt); } } if (!is_closed_path) return result; while (result.size() > 1 && result.back() == first_pt) result.pop_back(); return result; }
321   Операция — template<typename T> inline Paths<T> StripDuplicates(const Paths<T>& paths, bool is_closed_path) { Paths<T> result; result.reserve(paths.size()); for (typename Paths<T>::const_iterator paths_citer = paths.cbegin(); paths_citer != paths.cend(); ++paths_citer) { result.push_back(StripDuplicates(*paths_citer, is_closed_path)); } return result; }
336   Операция — template <typename T> struct Rect;
339   Операция — using Rect64 = Rect<int64>;
340   Операция — using RectD = Rect<double>;
342   Операция — template <typename T> struct Rect { T left; T top; T right; T bottom; Rect() : left(0), top(0), right(0), bottom(0) {} Rect(T l, T t, T r, T b) : left(l), top(t), right(r), bottom(b) {} T Width() const { return right - left; } T Height() const { return bottom - top; } void Width(T width) { right = left + width; } void Height(T height) { bottom = top + height; } Point<T> MidPoint() const { return Point<T>((left + right) / 2, (top + bottom) / 2); } Path<T> AsPath() const { Path<T> result; result.reserve(4); result.push_back(Point<T>(left, top)); result.push_back(Point<T>(right, top)); result.push_back(Point<T>(right, bottom)); result.push_back(Point<T>(left, bottom)); return result; } bool Contains(const Point<T> pt) { return pt.x > left && pt.x < right&& pt.y > top && pt.y < bottom; } bool Contains(const Rect<T> rec) { return rec.left >= left && rec.right <= right && rec.top >= top && rec.bottom <= bottom; } void Scale(double scale) { left *= scale; top *= scale; right *= scale; bottom *= scale; } bool IsEmpty() const { return bottom <= top || right <= left; }; friend std::ostream &operator<<(std::ostream &os, const Rect<T> &rect) { os << "(" << rect.left << "," << rect.top << "," << rect.right << "," << rect.bottom << ")"; return os; } };
413   Операция — class Clipper2Exception : public std::exception { public: explicit Clipper2Exception(const char *description) : m_descr(description) {} // @UE BEGIN // Add override specifier virtual const char *what() const noexcept override { return m_descr.c_str(); } // @UE END private: std::string m_descr; }
428   Операция — template <typename T> inline double CrossProduct(const Point<T>& pt1, const Point<T>& pt2, const Point<T>& pt3) { return (static_cast<double>(pt2.x - pt1.x) * static_cast<double>(pt3.y - pt2.y) - static_cast<double>(pt2.y - pt1.y) * static_cast<double>(pt3.x - pt2.x)); }
434   Операция — template <typename T> inline double CrossProduct(const Point<T>& vec1, const Point<T>& vec2) { return static_cast<double>(vec1.y * vec2.x) - static_cast<double>(vec2.y * vec1.x); }
440   Операция — template <typename T> inline double DotProduct(const Point<T>& pt1, const Point<T>& pt2, const Point<T>& pt3) { return (static_cast<double>(pt2.x - pt1.x) * static_cast<double>(pt3.x - pt2.x) + static_cast<double>(pt2.y - pt1.y) * static_cast<double>(pt3.y - pt2.y)); }
446   Операция — template <typename T> inline double DotProduct(const Point<T>& vec1, const Point<T>& vec2) { return static_cast<double>(vec1.x * vec2.x) + static_cast<double>(vec1.y * vec2.y); }
452   Операция — template <typename T> inline double DistanceSqr(const Point<T> pt1, const Point<T> pt2) { return Sqr(pt1.x - pt2.x) + Sqr(pt1.y - pt2.y); }
458   Операция — template <typename T> inline double DistanceFromLineSqrd(const Point<T>& pt, const Point<T>& ln1, const Point<T>& ln2) { //perpendicular distance of point (x³,y³) = (Ax³ + By³ + C)/Sqrt(A² + B²) //see http://en.wikipedia.org/wiki/Perpendicular_distance // @UE BEGIN // explicit casts double A = static_cast<double>(ln1.y - ln2.y); double B = static_cast<double>(ln2.x - ln1.x); double C = A * static_cast<double>(ln1.x) + B * static_cast<double>(ln1.y); C = A * static_cast<double>(pt.x) + B * static_cast<double>(pt.y) - C; // @UE END return (C * C) / (A * A + B * B); }
473   Операция — template <typename T> inline double Area(const Path<T>& path) { size_t cnt = path.size(); if (cnt < 3) return 0.0; double a = 0.0; typename Path<T>::const_iterator it1, it2 = path.cend() - 1, stop = it2; if (!(cnt & 1)) ++stop; for (it1 = path.cbegin(); it1 != stop;) { // @UE BEGIN // explicit casts a += static_cast<double>(it2->y + it1->y) * static_cast<double>(it2->x - it1->x); it2 = it1 + 1; a += static_cast<double>(it1->y + it2->y) * static_cast<double>(it1->x - it2->x); it1 += 2; // @UE END } if (cnt & 1) // @UE BEGIN // explicit casts a += static_cast<double>(it2->y + it1->y) * static_cast<double>(it2->x - it1->x); // @UE END return a * 0.5; }
499   Операция — template <typename T> inline double Area(const Paths<T>& paths) { double a = 0.0; for (typename Paths<T>::const_iterator paths_iter = paths.cbegin(); paths_iter != paths.cend(); ++paths_iter) { // @UE BEGIN // explicit casts a += static_cast<double>(Area<T>(*paths_iter)); // @UE END } return a; }
514   Операция — template <typename T> inline bool IsPositive(const Path<T>& poly) { // A curve has positive orientation [and area] if a region 'R' // is on the left when traveling around the outside of 'R'. //https://mathworld.wolfram.com/CurveOrientation.html //nb: This statement is premised on using Cartesian coordinates return Area<T>(poly) >= 0; }
525   Операция — enum class PointInPolygonResult { IsOn, IsInside, IsOutside }
527   Операция — template <typename T> inline PointInPolygonResult PointInPolygon(const Point<T>& pt, const Path<T>& polygon) { if (polygon.size() < 3) return PointInPolygonResult::IsOutside; int val = 0; typename Path<T>::const_iterator start = polygon.cbegin(), cit = start; typename Path<T>::const_iterator cend = polygon.cend(), pit = cend - 1; while (pit->y == pt.y) { if (pit == start) return PointInPolygonResult::IsOutside; --pit; } bool is_above = pit->y < pt.y; while (cit != cend) { if (is_above) { while (cit != cend && cit->y < pt.y) ++cit; if (cit == cend) break; } else { while (cit != cend && cit->y > pt.y) ++cit; if (cit == cend) break; } if (cit == start) pit = cend - 1; else pit = cit - 1; if (cit->y == pt.y) { if (cit->x == pt.x || (cit->y == pit->y && ((pt.x < pit->x) != (pt.x < cit->x)))) return PointInPolygonResult::IsOn; ++cit; continue; } if (pt.x < cit->x && pt.x < pit->x) { // we're only interested in edges crossing on the left } else if (pt.x > pit->x && pt.x > cit->x) val = 1 - val; // toggle val else { double d = CrossProduct(*pit, *cit, pt); if (d == 0) return PointInPolygonResult::IsOn; if ((d < 0) == is_above) val = 1 - val; } is_above = !is_above; ++cit; } return (val == 0) ? PointInPolygonResult::IsOutside : PointInPolygonResult::IsInside; }
```

<a id="sym-645758"></a>

## Clipper2Lib::Scanline::Scanline

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 46 · function

```
Clipper2Lib::Scanline::Scanline(int64 y_)
```

AST · строки 46–46

```
46 Инициализирует — : y(y_)
46 Пустое тело функции.
```

<a id="sym-645759"></a>

## Clipper2Lib::Joiner::Joiner

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 57 · function

```
Clipper2Lib::Joiner::Joiner(OutPt * op1_,OutPt * op2_,Joiner * nexth)
```

AST · строки 57–71

```
57 Инициализирует — : op1(op1_), op2(op2_), nextH(nexth)
60 Записывает в idx значение -1
61 Записывает в next1 значение op1->joiner
62 Записывает в op1->joiner значение this
64 Если (op2)
66   Записывает в next2 значение op2->joiner
67   Записывает в op2->joiner значение this
69 Иначе
70   Записывает в next2 значение nullptr
```

<a id="sym-645760"></a>

## Clipper2Lib::LocMinSorter::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 76 · function

```
bool Clipper2Lib::LocMinSorter::operator ()(const LocalMinima * locMin1,const LocalMinima * locMin2)
```

AST · строки 76–82

```
78 Если (locMin2->vertex->pt.y != locMin1->vertex->pt.y)
79   Возвращает locMin2->vertex->pt.y < locMin1->vertex->pt.y
80 Иначе
81   Возвращает locMin2->vertex->pt.x < locMin1->vertex->pt.x
```

<a id="sym-645761"></a>

## Clipper2Lib::IsOdd

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 85 · function

```
bool Clipper2Lib::IsOdd(int val)
```

AST · строки 85–88

```
87 Возвращает (val & 1) ? true : false
```

<a id="sym-645762"></a>

## Clipper2Lib::IsHotEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 91 · function

```
bool Clipper2Lib::IsHotEdge(const Active & e)
```

AST · строки 91–97

```
95 Возвращает (e.outrec != nullptr)
```

<a id="sym-645763"></a>

## Clipper2Lib::IsOpen

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 100 · function

```
bool Clipper2Lib::IsOpen(const Active & e)
```

AST · строки 100–103

```
102 Возвращает (e.local_min->is_open)
```

<a id="sym-645764"></a>

## Clipper2Lib::IsOpenEnd

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 106 · function

```
bool Clipper2Lib::IsOpenEnd(const Vertex & v)
```

AST · строки 106–110

```
108 Возвращает (v.flags & (VertexFlags::OpenStart | VertexFlags::OpenEnd)) != VertexFlags::None
```

<a id="sym-645765"></a>

## Clipper2Lib::IsOpenEnd

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 113 · function

```
bool Clipper2Lib::IsOpenEnd(const Active & ae)
```

Возвращает результат IsOpenEnd с аргументами *ae.vertex_top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает IsOpenEnd(*ae.vertex_top)
```

<a id="sym-645766"></a>

## Clipper2Lib::GetPrevHotEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 119 · function

```
Active * Clipper2Lib::GetPrevHotEdge(const Active & e)
```

AST · строки 119–125

```
121 Объявляет — Active* prev = e.prev_in_ael;
122 Цикл с условием — while (prev && (IsOpen(*prev) || !IsHotEdge(*prev)))
123   Записывает в prev значение prev->prev_in_ael
124 Возвращает prev
```

<a id="sym-645767"></a>

## Clipper2Lib::IsFront

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 128 · function

```
bool Clipper2Lib::IsFront(const Active & e)
```

AST · строки 128–131

```
130 Возвращает (&e == e.outrec->front_edge)
```

<a id="sym-645768"></a>

## Clipper2Lib::IsInvalidPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 134 · function

```
bool Clipper2Lib::IsInvalidPath(OutPt * op)
```

AST · строки 134–137

```
136 Возвращает (!op || op->next == op)
```

<a id="sym-645769"></a>

## Clipper2Lib::GetDx

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 146 · function

```
double Clipper2Lib::GetDx(const Point64 & pt1,const Point64 & pt2)
```

AST · строки 146–155

```
148 Объявляет — double dy = double(pt2.y - pt1.y);
149 Если (dy != 0)
150   Возвращает double(pt2.x - pt1.x) / dy
151 Иначе
151   Если (pt2.x > pt1.x)
152     Возвращает -std::numeric_limits<double>::max()
153   Иначе
154     Возвращает std::numeric_limits<double>::max()
```

<a id="sym-645770"></a>

## Clipper2Lib::TopX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 158 · function

```
int64 Clipper2Lib::TopX(const Active & ae,const int64 currentY)
```

AST · строки 158–166

```
160 Если ((currentY == ae.top.y) || (ae.top.x == ae.bot.x))
160   Возвращает ae.top.x
161 Иначе
161   Если (currentY == ae.bot.y)
161     Возвращает ae.bot.x
164   Иначе
164     Возвращает ae.bot.x + static_cast<int64>(std::round(ae.dx * static_cast<double>(currentY - ae.bot.y)))
```

<a id="sym-645771"></a>

## Clipper2Lib::IsHorizontal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 169 · function

```
bool Clipper2Lib::IsHorizontal(const Active & e)
```

AST · строки 169–172

```
171 Возвращает (e.top.y == e.bot.y)
```

<a id="sym-645772"></a>

## Clipper2Lib::IsHeadingRightHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 175 · function

```
bool Clipper2Lib::IsHeadingRightHorz(const Active & e)
```

AST · строки 175–178

```
177 Возвращает e.dx == -std::numeric_limits<double>::max()
```

<a id="sym-645773"></a>

## Clipper2Lib::IsHeadingLeftHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 181 · function

```
bool Clipper2Lib::IsHeadingLeftHorz(const Active & e)
```

AST · строки 181–184

```
183 Возвращает e.dx == std::numeric_limits<double>::max()
```

<a id="sym-645774"></a>

## Clipper2Lib::SwapActives

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 187 · function

```
void Clipper2Lib::SwapActives(Active * & e1,Active * & e2)
```

AST · строки 187–192

```
189 Объявляет — Active* e = e1;
190 Записывает в e1 значение e2
191 Записывает в e2 значение e
```

<a id="sym-645775"></a>

## Clipper2Lib::GetPolyType

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 195 · function

```
PathType Clipper2Lib::GetPolyType(const Active & e)
```

AST · строки 195–198

```
197 Возвращает e.local_min->polytype
```

<a id="sym-645776"></a>

## Clipper2Lib::IsSamePolyType

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 201 · function

```
bool Clipper2Lib::IsSamePolyType(const Active & e1,const Active & e2)
```

Результат определяет оператор == для левого операнда e1.local_min->polytype и правого операнда e2.local_min->polytype.

AST · строки 201–204

```
203 Возвращает e1.local_min->polytype == e2.local_min->polytype
```

<a id="sym-645777"></a>

## Clipper2Lib::GetIntersectPoint

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 207 · function

```
Point64 Clipper2Lib::GetIntersectPoint(const Active & e1,const Active & e2)
```

AST · строки 207–246

```
209 Объявляет — double b1, b2;
210 Если (e1.dx == e2.dx)
210   Возвращает e1.top
212 Если (e1.dx == 0)
214   Если (IsHorizontal(e2))
214     Возвращает Point64(e1.bot.x, e2.bot.y)
217   Записывает в b2 значение static_cast<double>(e2.bot.y) - (static_cast<double>(e2.bot.x) / e2.dx)
218   Возвращает Point64(e1.bot.x, static_cast<int64>(std::round(static_cast<double>(e1.bot.x) / e2.dx + b2)))
222 Иначе
222   Если (e2.dx == 0)
224     Если (IsHorizontal(e1))
224       Возвращает Point64(e2.bot.x, e1.bot.y)
227     Записывает в b1 значение static_cast<double>(e1.bot.y) - (static_cast<double>(e1.bot.x) / e1.dx)
228     Возвращает Point64(e2.bot.x, static_cast<int64>(std::round(static_cast<double>(e2.bot.x) / e1.dx + b1)))
232   Иначе
236     Записывает в b1 значение static_cast<double>(e1.bot.x) - static_cast<double>(e1.bot.y) * e1.dx
237     Записывает в b2 значение static_cast<double>(e2.bot.x) - static_cast<double>(e2.bot.y) * e2.dx
238     Объявляет — double q = (b2 - b1) / (e1.dx - e2.dx);
239     Возвращает (abs(e1.dx) < abs(e2.dx)) ? Point64(static_cast<int64>(std::round(e1.dx * q + b1)), static_cast<int64>(std::round(q))) : Point64(static_cast<int64>(std::round(e2.dx * q + b2)), static_cast<int64>(std::round(q)))
```

<a id="sym-645778"></a>

## Clipper2Lib::GetIntersectPoint

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 249 · function

```
bool Clipper2Lib::GetIntersectPoint(const Point64 & ln1a,const Point64 & ln1b,const Point64 & ln2a,const Point64 & ln2b,PointD & ip)
```

AST · строки 249–294

```
252 Записывает в ip значение PointD(0, 0)
253 Объявляет — double m1, b1, m2, b2;
256 Если (ln1b.x == ln1a.x)
258   Если (ln2b.x == ln2a.x)
258     Возвращает false
259   Записывает в m2 значение static_cast<double>(ln2b.y - ln2a.y) / static_cast<double>(ln2b.x - ln2a.x)
261   Записывает в b2 значение static_cast<double>(ln2a.y) - m2 * static_cast<double>(ln2a.x)
262   Записывает в ip.x значение static_cast<double>(ln1a.x)
263   Записывает в ip.y значение m2 * static_cast<double>(ln1a.x) + b2
265 Иначе
265   Если (ln2b.x == ln2a.x)
267     Записывает в m1 значение static_cast<double>(ln1b.y - ln1a.y) / static_cast<double>(ln1b.x - ln1a.x)
269     Записывает в b1 значение static_cast<double>(ln1a.y) - m1 * static_cast<double>(ln1a.x)
270     Записывает в ip.x значение static_cast<double>(ln2a.x)
271     Записывает в ip.y значение m1 * static_cast<double>(ln2a.x) + b1
273   Иначе
275     Записывает в m1 значение static_cast<double>(ln1b.y - ln1a.y) / static_cast<double>(ln1b.x - ln1a.x)
277     Записывает в b1 значение static_cast<double>(ln1a.y) - m1 * static_cast<double>(ln1a.x)
278     Записывает в m2 значение static_cast<double>(ln2b.y - ln2a.y) / static_cast<double>(ln2b.x - ln2a.x)
280     Записывает в b2 значение static_cast<double>(ln2a.y) - m2 * static_cast<double>(ln2a.x)
281     Если (std::abs(m1 - m2) > FloatingPointTolerance)
283       Записывает в ip.x значение (b2 - b1) / (m1 - m2)
284       Записывает в ip.y значение m1 * ip.x + b1
286     Иначе
288       Записывает в ip.x значение static_cast<double>(ln1a.x + ln1b.x) / 2
289       Записывает в ip.y значение static_cast<double>(ln1a.y + ln1b.y) / 2
293 Возвращает true
```

<a id="sym-645779"></a>

## Clipper2Lib::SetDx

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 297 · function

```
void Clipper2Lib::SetDx(Active & e)
```

AST · строки 297–300

```
299 Записывает в e.dx значение GetDx(e.bot, e.top)
```

<a id="sym-645780"></a>

## Clipper2Lib::NextVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 303 · function

```
Vertex * Clipper2Lib::NextVertex(const Active & e)
```

AST · строки 303–309

```
305 Если (e.wind_dx > 0)
306   Возвращает e.vertex_top->next
307 Иначе
308   Возвращает e.vertex_top->prev
```

<a id="sym-645781"></a>

## Clipper2Lib::PrevPrevVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 314 · function

```
Vertex * Clipper2Lib::PrevPrevVertex(const Active & ae)
```

AST · строки 314–320

```
316 Если (ae.wind_dx > 0)
317   Возвращает ae.vertex_top->prev->prev
318 Иначе
319   Возвращает ae.vertex_top->next->next
```

<a id="sym-645782"></a>

## Clipper2Lib::ExtractFromSEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 323 · function

```
Active * Clipper2Lib::ExtractFromSEL(Active * ae)
```

AST · строки 323–330

```
325 Объявляет — Active* res = ae->next_in_sel;
326 Если (res)
327   Записывает в res->prev_in_sel значение ae->prev_in_sel
328 Записывает в ae->prev_in_sel->next_in_sel значение res
329 Возвращает res
```

<a id="sym-645783"></a>

## Clipper2Lib::Insert1Before2InSEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 333 · function

```
void Clipper2Lib::Insert1Before2InSEL(Active * ae1,Active * ae2)
```

AST · строки 333–340

```
335 Записывает в ae1->prev_in_sel значение ae2->prev_in_sel
336 Если (ae1->prev_in_sel)
337   Записывает в ae1->prev_in_sel->next_in_sel значение ae1
338 Записывает в ae1->next_in_sel значение ae2
339 Записывает в ae2->prev_in_sel значение ae1
```

<a id="sym-645784"></a>

## Clipper2Lib::IsMaxima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 342 · function

```
bool Clipper2Lib::IsMaxima(const Vertex & v)
```

AST · строки 342–345

```
344 Возвращает ((v.flags & VertexFlags::LocalMax) != VertexFlags::None)
```

<a id="sym-645785"></a>

## Clipper2Lib::IsMaxima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 348 · function

```
bool Clipper2Lib::IsMaxima(const Active & e)
```

Возвращает результат IsMaxima с аргументами *e.vertex_top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает IsMaxima(*e.vertex_top)
```

<a id="sym-645786"></a>

## Clipper2Lib::GetCurrYMaximaVertex

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 353 · function

```
Vertex * Clipper2Lib::GetCurrYMaximaVertex(const Active & e)
```

AST · строки 353–362

```
355 Объявляет — Vertex* result = e.vertex_top;
356 Если (e.wind_dx > 0)
357   Цикл с условием — while (result->next->pt.y == result->pt.y)
357     Записывает в result значение result->next
358 Иначе
359   Цикл с условием — while (result->prev->pt.y == result->pt.y)
359     Записывает в result значение result->prev
360 Если (!IsMaxima(*result))
360   Записывает в result значение nullptr
361 Возвращает result
```

<a id="sym-645787"></a>

## Clipper2Lib::GetMaximaPair

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 364 · function

```
Active * Clipper2Lib::GetMaximaPair(const Active & e)
```

AST · строки 364–374

```
366 Объявляет — Active* e2;
367 Записывает в e2 значение e.next_in_ael
368 Цикл с условием — while (e2)
370   Если (e2->vertex_top == e.vertex_top)
370     Возвращает e2
371   Записывает в e2 значение e2->next_in_ael
373 Возвращает nullptr
```

<a id="sym-645788"></a>

## Clipper2Lib::GetHorzMaximaPair

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 376 · function

```
Active * Clipper2Lib::GetHorzMaximaPair(const Active & horz,const Vertex * vert_max)
```

AST · строки 376–392

```
379 Объявляет — Active* result = horz.prev_in_ael;
380 Цикл с условием — while (result && result->curr_x >= vert_max->pt.x)
382   Если (result->vertex_top == vert_max)
382     Возвращает result
383   Записывает в result значение result->prev_in_ael
385 Записывает в result значение horz.next_in_ael
386 Цикл с условием — while (result && TopX(*result, horz.top.y) <= vert_max->pt.x)
388   Если (result->vertex_top == vert_max)
388     Возвращает result
389   Записывает в result значение result->next_in_ael
391 Возвращает nullptr
```

<a id="sym-645789"></a>

## Clipper2Lib::PointCount

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 394 · function

```
int Clipper2Lib::PointCount(OutPt * op)
```

AST · строки 394–404

```
396 Объявляет — OutPt* op2 = op;
397 Объявляет — int cnt = 0;
398 Тело цикла — do
400   Записывает в op2 значение op2->next
401   Операция — ++cnt
398 Условие продолжения — (op2 != op)
403 Возвращает cnt
```

<a id="sym-645790"></a>

## Clipper2Lib::InsertOp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 407 · function

```
OutPt * Clipper2Lib::InsertOp(const Point64 & pt,OutPt * insertAfter)
```

AST · строки 407–415

```
409 Объявляет — OutPt* result = new OutPt(pt, insertAfter->outrec);
410 Записывает в result->next значение insertAfter->next
411 Записывает в insertAfter->next->prev значение result
412 Записывает в insertAfter->next значение result
413 Записывает в result->prev значение insertAfter
414 Возвращает result
```

<a id="sym-645791"></a>

## Clipper2Lib::DisposeOutPt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 418 · function

```
OutPt * Clipper2Lib::DisposeOutPt(OutPt * op)
```

AST · строки 418–425

```
420 Объявляет — OutPt* result = op->next;
421 Записывает в op->prev->next значение op->next
422 Записывает в op->next->prev значение op->prev
423 Операция — delete op
424 Возвращает result
```

<a id="sym-645792"></a>

## Clipper2Lib::DisposeOutPts

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 428 · function

```
void Clipper2Lib::DisposeOutPts(OutRec & outrec)
```

AST · строки 428–440

```
430 Если (!outrec.pts)
430   Завершает вызов без значения
431 Объявляет — OutPt* op2 = outrec.pts->next;
432 Цикл с условием — while (op2 != outrec.pts)
434   Объявляет — OutPt* tmp = op2->next;
435   Операция — delete op2
436   Записывает в op2 значение tmp
438 Операция — delete outrec.pts
439 Записывает в outrec.pts значение nullptr
```

<a id="sym-645793"></a>

## Clipper2Lib::IntersectListSort

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 443 · function

```
bool Clipper2Lib::IntersectListSort(const IntersectNode & a,const IntersectNode & b)
```

AST · строки 443–447

```
446 Возвращает (a.pt.y == b.pt.y) ? (a.pt.x < b.pt.x) : (a.pt.y > b.pt.y)
```

<a id="sym-645794"></a>

## Clipper2Lib::SetSides

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 450 · function

```
void Clipper2Lib::SetSides(OutRec & outrec,Active & start_edge,Active & end_edge)
```

AST · строки 450–454

```
452 Записывает в outrec.front_edge значение &start_edge
453 Записывает в outrec.back_edge значение &end_edge
```

<a id="sym-645795"></a>

## Clipper2Lib::SwapOutrecs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 457 · function

```
void Clipper2Lib::SwapOutrecs(Active & e1,Active & e2)
```

AST · строки 457–484

```
459 Объявляет — OutRec* or1 = e1.outrec;
460 Объявляет — OutRec* or2 = e2.outrec;
461 Если (or1 == or2)
463   Объявляет — Active* e = or1->front_edge;
464   Записывает в or1->front_edge значение or1->back_edge
465   Записывает в or1->back_edge значение e
466   Завершает вызов без значения
468 Если (or1)
470   Если (&e1 == or1->front_edge)
471     Записывает в or1->front_edge значение &e2
472   Иначе
473     Записывает в or1->back_edge значение &e2
475 Если (or2)
477   Если (&e2 == or2->front_edge)
478     Записывает в or2->front_edge значение &e1
479   Иначе
480     Записывает в or2->back_edge значение &e1
482 Записывает в e1.outrec значение or2
483 Записывает в e2.outrec значение or1
```

<a id="sym-645796"></a>

## Clipper2Lib::Area

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 487 · function

```
double Clipper2Lib::Area(OutPt * op)
```

AST · строки 487–499

```
490 Объявляет — double result = 0.0;
491 Объявляет — OutPt* op2 = op;
492 Тело цикла — do
494   Обновляет result операцией += с static_cast<double>(op2->prev->pt.y + op2->pt.y) * static_cast<double>(op2->prev->pt.x - op2->pt.x)
496   Записывает в op2 значение op2->next
492 Условие продолжения — (op2 != op)
498 Возвращает result * 0.5
```

<a id="sym-645797"></a>

## Clipper2Lib::AreaTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 501 · function

```
double Clipper2Lib::AreaTriangle(const Point64 & pt1,const Point64 & pt2,const Point64 & pt3)
```

AST · строки 501–507

```
504 Возвращает (static_cast<double>(pt3.y + pt1.y) * static_cast<double>(pt3.x - pt1.x) + static_cast<double>(pt1.y + pt2.y) * static_cast<double>(pt1.x - pt2.x) + static_cast<double>(pt2.y + pt3.y) * static_cast<double>(pt2.x - pt3.x))
```

<a id="sym-645798"></a>

## Clipper2Lib::ReverseOutPts

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 509 · function

```
void Clipper2Lib::ReverseOutPts(OutPt * op)
```

AST · строки 509–523

```
511 Если (!op)
511   Завершает вызов без значения
513 Объявляет — OutPt* op1 = op;
514 Объявляет — OutPt* op2;
516 Тело цикла — do
518   Записывает в op2 значение op1->next
519   Записывает в op1->next значение op1->prev
520   Записывает в op1->prev значение op2
521   Записывает в op1 значение op2
516 Условие продолжения — (op1 != op)
```

<a id="sym-645799"></a>

## Clipper2Lib::SwapSides

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 526 · function

```
void Clipper2Lib::SwapSides(OutRec & outrec)
```

AST · строки 526–532

```
528 Объявляет — Active* e2 = outrec.front_edge;
529 Записывает в outrec.front_edge значение outrec.back_edge
530 Записывает в outrec.back_edge значение e2
531 Записывает в outrec.pts значение outrec.pts->next
```

<a id="sym-645800"></a>

## Clipper2Lib::GetRealOutRec

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 535 · function

```
OutRec * Clipper2Lib::GetRealOutRec(OutRec * outrec)
```

AST · строки 535–539

```
537 Цикл с условием — while (outrec && !outrec->pts)
537   Записывает в outrec значение outrec->owner
538 Возвращает outrec
```

<a id="sym-645801"></a>

## Clipper2Lib::UncoupleOutRec

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 542 · function

```
void Clipper2Lib::UncoupleOutRec(Active ae)
```

AST · строки 542–550

```
544 Объявляет — OutRec* outrec = ae.outrec;
545 Если (!outrec)
545   Завершает вызов без значения
546 Записывает в outrec->front_edge->outrec значение nullptr
547 Записывает в outrec->back_edge->outrec значение nullptr
548 Записывает в outrec->front_edge значение nullptr
549 Записывает в outrec->back_edge значение nullptr
```

<a id="sym-645802"></a>

## Clipper2Lib::AreReallyClose

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 553 · function

```
bool Clipper2Lib::AreReallyClose(const Point64 & pt1,const Point64 & pt2)
```

AST · строки 553–556

```
555 Возвращает (std::llabs(pt1.x - pt2.x) < 2) && (std::llabs(pt1.y - pt2.y) < 2)
```

<a id="sym-645803"></a>

## Clipper2Lib::IsValidClosedPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 559 · function

```
bool Clipper2Lib::IsValidClosedPath(const OutPt * op)
```

AST · строки 559–566

```
561 Возвращает (op && op->next != op && op->next != op->prev && //also treat inconsequential polygons as invalid !(op->next->next == op->prev && (AreReallyClose(op->pt, op->next->pt) || AreReallyClose(op->pt, op->prev->pt))))
```

<a id="sym-645804"></a>

## Clipper2Lib::OutrecIsAscending

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 568 · function

```
bool Clipper2Lib::OutrecIsAscending(const Active * hotEdge)
```

AST · строки 568–571

```
570 Возвращает (hotEdge == hotEdge->outrec->front_edge)
```

<a id="sym-645805"></a>

## Clipper2Lib::SwapFrontBackSides

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 573 · function

```
void Clipper2Lib::SwapFrontBackSides(OutRec & outrec)
```

AST · строки 573–579

```
575 Объявляет — Active* tmp = outrec.front_edge;
576 Записывает в outrec.front_edge значение outrec.back_edge
577 Записывает в outrec.back_edge значение tmp
578 Записывает в outrec.pts значение outrec.pts->next
```

<a id="sym-645806"></a>

## Clipper2Lib::EdgesAdjacentInAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 581 · function

```
bool Clipper2Lib::EdgesAdjacentInAEL(const IntersectNode & inode)
```

AST · строки 581–584

```
583 Возвращает (inode.edge1->next_in_ael == inode.edge2) || (inode.edge1->prev_in_ael == inode.edge2)
```

<a id="sym-645807"></a>

## Clipper2Lib::TestJoinWithPrev1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 586 · function

```
bool Clipper2Lib::TestJoinWithPrev1(const Active & e)
```

AST · строки 586–594

```
590 Возвращает IsHotEdge(e) && !IsOpen(e) && e.prev_in_ael && e.prev_in_ael->curr_x == e.curr_x && IsHotEdge(*e.prev_in_ael) && !IsOpen(*e.prev_in_ael) && (CrossProduct(e.prev_in_ael->top, e.bot, e.top) == 0)
```

<a id="sym-645808"></a>

## Clipper2Lib::TestJoinWithPrev2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 596 · function

```
bool Clipper2Lib::TestJoinWithPrev2(const Active & e,const Point64 & curr_pt)
```

AST · строки 596–603

```
598 Возвращает IsHotEdge(e) && !IsOpen(e) && e.prev_in_ael && !IsOpen(*e.prev_in_ael) && IsHotEdge(*e.prev_in_ael) && (e.prev_in_ael->top.y < e.bot.y) && (std::llabs(TopX(*e.prev_in_ael, curr_pt.y) - curr_pt.x) < 2) && (CrossProduct(e.prev_in_ael->top, curr_pt, e.top) == 0)
```

<a id="sym-645809"></a>

## Clipper2Lib::TestJoinWithNext1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 605 · function

```
bool Clipper2Lib::TestJoinWithNext1(const Active & e)
```

AST · строки 605–613

```
609 Возвращает IsHotEdge(e) && !IsOpen(e) && e.next_in_ael && (e.next_in_ael->curr_x == e.curr_x) && IsHotEdge(*e.next_in_ael) && !IsOpen(*e.next_in_ael) && (CrossProduct(e.next_in_ael->top, e.bot, e.top) == 0)
```

<a id="sym-645810"></a>

## Clipper2Lib::TestJoinWithNext2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 615 · function

```
bool Clipper2Lib::TestJoinWithNext2(const Active & e,const Point64 & curr_pt)
```

AST · строки 615–622

```
617 Возвращает IsHotEdge(e) && !IsOpen(e) && e.next_in_ael && !IsOpen(*e.next_in_ael) && IsHotEdge(*e.next_in_ael) && (e.next_in_ael->top.y < e.bot.y) && (std::llabs(TopX(*e.next_in_ael, curr_pt.y) - curr_pt.x) < 2) && (CrossProduct(e.next_in_ael->top, curr_pt, e.top) == 0)
```

<a id="sym-645811"></a>

## Clipper2Lib::ClipperBase::~ClipperBase

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 628 · function

```
Clipper2Lib::ClipperBase::~ClipperBase()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает Clear()
```

<a id="sym-645812"></a>

## Clipper2Lib::ClipperBase::CleanUp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 634 · function

```
void Clipper2Lib::ClipperBase::CleanUp()
```

AST · строки 634–640

```
636 Цикл с условием — while (actives_)
636   Вызывает DeleteFromAEL(*actives_)
637 Записывает в scanline_list_ значение std::priority_queue<int64>()
638 Вызывает intersect_nodes_.clear()
639 Вызывает DisposeAllOutRecs()
```

<a id="sym-645813"></a>

## Clipper2Lib::ClipperBase::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 643 · function

```
void Clipper2Lib::ClipperBase::Clear()
```

AST · строки 643–650

```
645 Вызывает CleanUp()
646 Вызывает DisposeVerticesAndLocalMinima()
647 Записывает в current_locmin_iter_ значение minima_list_.begin()
648 Записывает в minima_list_sorted_ значение false
649 Записывает в has_open_paths_ значение false
```

<a id="sym-645814"></a>

## Clipper2Lib::ClipperBase::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 653 · function

```
void Clipper2Lib::ClipperBase::Reset()
```

AST · строки 653–668

```
655 Если (!minima_list_sorted_)
657   Вызывает std::sort(minima_list_.begin(), minima_list_.end(), LocMinSorter())
658   Записывает в minima_list_sorted_ значение true
660 Объявляет — std::vector<LocalMinima*>::const_reverse_iterator i;
661 Цикл — for (i = minima_list_.rbegin(); i != minima_list_.rend(); ++i)
662   Вызывает InsertScanline((*i)->vertex->pt.y)
664 Записывает в current_locmin_iter_ значение minima_list_.begin()
665 Записывает в actives_ значение nullptr
666 Записывает в sel_ значение nullptr
667 Записывает в succeeded_ значение true
```

<a id="sym-645815"></a>

## Clipper2Lib::ClipperBase::SetZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 672 · function

```
void Clipper2Lib::ClipperBase::SetZ(const Active & e1,const Active & e2,Point64 & ip)
```

AST · строки 672–693

```
674 Если (!zCallback_)
674   Завершает вызов без значения
677 Если (GetPolyType(e1) == PathType::Subject)
679   Если (ip == e1.bot)
679     Записывает в ip.z значение e1.bot.z
680   Иначе
680     Если (ip == e1.top)
680       Записывает в ip.z значение e1.top.z
681     Иначе
681       Если (ip == e2.bot)
681         Записывает в ip.z значение e2.bot.z
682       Иначе
682         Если (ip == e2.top)
682           Записывает в ip.z значение e2.top.z
683   Вызывает zCallback_(e1.bot, e1.top, e2.bot, e2.top, ip)
685 Иначе
687   Если (ip == e2.bot)
687     Записывает в ip.z значение e2.bot.z
688   Иначе
688     Если (ip == e2.top)
688       Записывает в ip.z значение e2.top.z
689     Иначе
689       Если (ip == e1.bot)
689         Записывает в ip.z значение e1.bot.z
690       Иначе
690         Если (ip == e1.top)
690           Записывает в ip.z значение e1.top.z
691   Вызывает zCallback_(e2.bot, e2.top, e1.bot, e1.top, ip)
```

<a id="sym-645816"></a>

## Clipper2Lib::ClipperBase::AddPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 696 · function

```
void Clipper2Lib::ClipperBase::AddPath(const Path64 & path,PathType polytype,bool is_open)
```

AST · строки 696–701

```
698 Объявляет — Paths64 tmp;
699 Вызывает tmp.push_back(path)
700 Вызывает AddPaths(tmp, polytype, is_open)
```

<a id="sym-645817"></a>

## Clipper2Lib::ClipperBase::AddPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 704 · function

```
void Clipper2Lib::ClipperBase::AddPaths(const Paths64 & paths,PathType polytype,bool is_open)
```

AST · строки 704–802

```
706 Если (is_open)
706   Записывает в has_open_paths_ значение true
707 Записывает в minima_list_sorted_ значение false
709 Объявляет — Path64::size_type total_vertex_count = 0;
710 Перебор — for (const Path64& path : paths)
710   Обновляет total_vertex_count операцией += с path.size()
711 Если (total_vertex_count == 0)
711   Завершает вызов без значения
712 Объявляет — Vertex* vertices = new Vertex[total_vertex_count], *v = vertices;
713 Перебор — for (const Path64& path : paths)
716   Объявляет — Vertex *v0 = v, *curr_v = v, *prev_v = nullptr;
718   Записывает в v->prev значение nullptr
719   Объявляет — int cnt = 0;
720   Перебор — for (const Point64& pt : path)
722     Если (prev_v)
724       Если (prev_v->pt == pt)
724         Переходит к следующей итерации — continue;
725       Записывает в prev_v->next значение curr_v
727     Записывает в curr_v->prev значение prev_v
728     Записывает в curr_v->pt значение pt
729     Записывает в curr_v->flags значение VertexFlags::None
730     Записывает в prev_v значение curr_v++
731     Операция — cnt++
733   Если (!prev_v || !prev_v->prev)
733     Переходит к следующей итерации — continue;
734   Если (!is_open && prev_v->pt == v0->pt)
735     Записывает в prev_v значение prev_v->prev
736   Записывает в prev_v->next значение v0
737   Записывает в v0->prev значение prev_v
738   Записывает в v значение curr_v
739   Если (cnt < 2 || (cnt == 2 && !is_open))
739     Переходит к следующей итерации — continue;
742   Объявляет — bool going_up, going_up0;
743   Если (is_open)
745     Записывает в curr_v значение v0->next
746     Цикл с условием — while (curr_v != v0 && curr_v->pt.y == v0->pt.y)
747       Записывает в curr_v значение curr_v->next
748     Записывает в going_up значение curr_v->pt.y <= v0->pt.y
749     Если (going_up)
751       Записывает в v0->flags значение VertexFlags::OpenStart
752       Вызывает AddLocMin(*v0, polytype, true)
754     Иначе
755       Записывает в v0->flags значение VertexFlags::OpenStart | VertexFlags::LocalMax
757   Иначе
759     Записывает в prev_v значение v0->prev
760     Цикл с условием — while (prev_v != v0 && prev_v->pt.y == v0->pt.y)
761       Записывает в prev_v значение prev_v->prev
762     Если (prev_v == v0)
763       Переходит к следующей итерации — continue;
764     Записывает в going_up значение prev_v->pt.y > v0->pt.y
767   Записывает в going_up0 значение going_up
768   Записывает в prev_v значение v0
769   Записывает в curr_v значение v0->next
770   Цикл с условием — while (curr_v != v0)
772     Если (curr_v->pt.y > prev_v->pt.y && going_up)
774       Записывает в prev_v->flags значение (prev_v->flags | VertexFlags::LocalMax)
775       Записывает в going_up значение false
777     Иначе
777       Если (curr_v->pt.y < prev_v->pt.y && !going_up)
779         Записывает в going_up значение true
780         Вызывает AddLocMin(*prev_v, polytype, is_open)
782     Записывает в prev_v значение curr_v
783     Записывает в curr_v значение curr_v->next
786   Если (is_open)
788     Записывает в prev_v->flags значение prev_v->flags | VertexFlags::OpenEnd
789     Если (going_up)
790       Записывает в prev_v->flags значение prev_v->flags | VertexFlags::LocalMax
791     Иначе
792       Вызывает AddLocMin(*prev_v, polytype, is_open)
794   Иначе
794     Если (going_up != going_up0)
796       Если (going_up0)
796         Вызывает AddLocMin(*prev_v, polytype, false)
797       Иначе
797         Записывает в prev_v->flags значение prev_v->flags | VertexFlags::LocalMax
801 Вызывает vertex_lists_.emplace_back(vertices)
```

<a id="sym-645818"></a>

## Clipper2Lib::ClipperBase::InsertScanline

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 805 · function

```
void Clipper2Lib::ClipperBase::InsertScanline(int64 y)
```

Передаёт управление scanline_list_.push с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 805–808

```
807 Вызывает scanline_list_.push(y)
```

<a id="sym-645819"></a>

## Clipper2Lib::ClipperBase::PopScanline

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 811 · function

```
bool Clipper2Lib::ClipperBase::PopScanline(int64 & y)
```

AST · строки 811–819

```
813 Если (scanline_list_.empty())
813   Возвращает false
814 Записывает в y значение scanline_list_.top()
815 Вызывает scanline_list_.pop()
816 Цикл с условием — while (!scanline_list_.empty() && y == scanline_list_.top())
817   Вызывает scanline_list_.pop()
818 Возвращает true
```

<a id="sym-645820"></a>

## Clipper2Lib::ClipperBase::PopLocalMinima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 822 · function

```
bool Clipper2Lib::ClipperBase::PopLocalMinima(int64 y,LocalMinima * & local_minima)
```

AST · строки 822–827

```
824 Если (current_locmin_iter_ == minima_list_.end() || (*current_locmin_iter_)->vertex->pt.y != y)
824   Возвращает false
825 Записывает в local_minima значение (*current_locmin_iter_++)
826 Возвращает true
```

<a id="sym-645821"></a>

## Clipper2Lib::ClipperBase::DisposeAllOutRecs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 830 · function

```
void Clipper2Lib::ClipperBase::DisposeAllOutRecs()
```

AST · строки 830–838

```
832 Перебор — for (auto outrec : outrec_list_)
834   Если (outrec->pts)
834     Вызывает DisposeOutPts(*outrec)
835   Операция — delete outrec
837 Вызывает outrec_list_.resize(0)
```

<a id="sym-645822"></a>

## Clipper2Lib::ClipperBase::DisposeVerticesAndLocalMinima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 841 · function

```
void Clipper2Lib::ClipperBase::DisposeVerticesAndLocalMinima()
```

AST · строки 841–847

```
843 Перебор — for (auto lm : minima_list_)
843   Операция — delete lm
844 Вызывает minima_list_.clear()
845 Перебор — for (auto v : vertex_lists_)
845   Операция — delete[] v
846 Вызывает vertex_lists_.clear()
```

<a id="sym-645823"></a>

## Clipper2Lib::ClipperBase::AddLocMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 850 · function

```
void Clipper2Lib::ClipperBase::AddLocMin(Vertex & vert,PathType polytype,bool is_open)
```

AST · строки 850–857

```
853 Если ((VertexFlags::LocalMin & vert.flags) != VertexFlags::None)
853   Завершает вызов без значения
855 Записывает в vert.flags значение (vert.flags | VertexFlags::LocalMin)
856 Вызывает minima_list_.push_back(new LocalMinima(&vert, polytype, is_open))
```

<a id="sym-645824"></a>

## Clipper2Lib::ClipperBase::IsContributingClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 859 · function

```
bool Clipper2Lib::ClipperBase::IsContributingClosed(const Active & e) const
```

AST · строки 859–923

```
861 Выбор ветви — switch (fillrule_)
863   Ветка FillRule::EvenOdd
864     Выходит из ближайшего цикла или switch — break;
865   Ветка FillRule::NonZero
866     Если (abs(e.wind_cnt) != 1)
866       Возвращает false
867     Выходит из ближайшего цикла или switch — break;
868   Ветка FillRule::Positive
869     Если (e.wind_cnt != 1)
869       Возвращает false
870     Выходит из ближайшего цикла или switch — break;
871   Ветка FillRule::Negative
872     Если (e.wind_cnt != -1)
872       Возвращает false
873     Выходит из ближайшего цикла или switch — break;
876 Выбор ветви — switch (cliptype_)
878   Ветка ClipType::None
879     Возвращает false
880   Ветка ClipType::Intersection
881     Выбор ветви — switch (fillrule_)
883       Ветка FillRule::Positive
884         Возвращает (e.wind_cnt2 > 0)
885       Ветка FillRule::Negative
886         Возвращает (e.wind_cnt2 < 0)
887       Ветка default
888         Возвращает (e.wind_cnt2 != 0)
891   Ветка ClipType::Union
892     Выбор ветви — switch (fillrule_)
894       Ветка FillRule::Positive
895         Возвращает (e.wind_cnt2 <= 0)
896       Ветка FillRule::Negative
897         Возвращает (e.wind_cnt2 >= 0)
898       Ветка default
899         Возвращает (e.wind_cnt2 == 0)
902   Ветка ClipType::Difference
903     Объявляет — bool result;
904     Выбор ветви — switch (fillrule_)
906       Ветка FillRule::Positive
907         Записывает в result значение (e.wind_cnt2 <= 0)
908         Выходит из ближайшего цикла или switch — break;
909       Ветка FillRule::Negative
910         Записывает в result значение (e.wind_cnt2 >= 0)
911         Выходит из ближайшего цикла или switch — break;
912       Ветка default
913         Записывает в result значение (e.wind_cnt2 == 0)
915     Если (GetPolyType(e) == PathType::Subject)
916       Возвращает result
917     Иначе
918       Возвращает !result
920   Ветка ClipType::Xor
920     Возвращает true
922 Возвращает false
```

<a id="sym-645825"></a>

## Clipper2Lib::ClipperBase::IsContributingOpen

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 926 · function

```
bool Clipper2Lib::ClipperBase::IsContributingOpen(const Active & e) const
```

AST · строки 926–950

```
928 Объявляет — bool is_in_clip, is_in_subj;
929 Выбор ветви — switch (fillrule_)
931   Ветка FillRule::Positive
932     Записывает в is_in_clip значение e.wind_cnt2 > 0
933     Записывает в is_in_subj значение e.wind_cnt > 0
934     Выходит из ближайшего цикла или switch — break;
935   Ветка FillRule::Negative
936     Записывает в is_in_clip значение e.wind_cnt2 < 0
937     Записывает в is_in_subj значение e.wind_cnt < 0
938     Выходит из ближайшего цикла или switch — break;
939   Ветка default
940     Записывает в is_in_clip значение e.wind_cnt2 != 0
941     Записывает в is_in_subj значение e.wind_cnt != 0
944 Выбор ветви — switch (cliptype_)
946   Ветка ClipType::Intersection
946     Возвращает is_in_clip
947   Ветка ClipType::Union
947     Возвращает (!is_in_subj && !is_in_clip)
948   Ветка default
948     Возвращает !is_in_clip
```

<a id="sym-645826"></a>

## Clipper2Lib::ClipperBase::SetWindCountForClosedPathEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 953 · function

```
void Clipper2Lib::ClipperBase::SetWindCountForClosedPathEdge(Active & e)
```

AST · строки 953–1028

```
960 Объявляет — Active* e2 = e.prev_in_ael;
962 Объявляет — PathType pt = GetPolyType(e);
963 Цикл с условием — while (e2 && (GetPolyType(*e2) != pt || IsOpen(*e2)))
963   Записывает в e2 значение e2->prev_in_ael
965 Если (!e2)
967   Записывает в e.wind_cnt значение e.wind_dx
968   Записывает в e2 значение actives_
970 Иначе
970   Если (fillrule_ == FillRule::EvenOdd)
972     Записывает в e.wind_cnt значение e.wind_dx
973     Записывает в e.wind_cnt2 значение e2->wind_cnt2
974     Записывает в e2 значение e2->next_in_ael
976   Иначе
982     Если (e2->wind_cnt * e2->wind_dx < 0)
985       Если (abs(e2->wind_cnt) > 1)
988         Если (e2->wind_dx * e.wind_dx < 0)
990           Записывает в e.wind_cnt значение e2->wind_cnt
991         Иначе
993           Записывает в e.wind_cnt значение e2->wind_cnt + e.wind_dx
995       Иначе
997         Записывает в e.wind_cnt значение (IsOpen(e) ? 1 : e.wind_dx)
999     Иначе
1002       Если (e2->wind_dx * e.wind_dx < 0)
1004         Записывает в e.wind_cnt значение e2->wind_cnt
1005       Иначе
1007         Записывает в e.wind_cnt значение e2->wind_cnt + e.wind_dx
1009     Записывает в e.wind_cnt2 значение e2->wind_cnt2
1010     Записывает в e2 значение e2->next_in_ael
1014 Если (fillrule_ == FillRule::EvenOdd)
1015   Цикл с условием — while (e2 != &e)
1017     Если (GetPolyType(*e2) != pt && !IsOpen(*e2))
1018       Записывает в e.wind_cnt2 значение (e.wind_cnt2 == 0 ? 1 : 0)
1019     Записывает в e2 значение e2->next_in_ael
1021 Иначе
1022   Цикл с условием — while (e2 != &e)
1024     Если (GetPolyType(*e2) != pt && !IsOpen(*e2))
1025       Обновляет e.wind_cnt2 операцией += с e2->wind_dx
1026     Записывает в e2 значение e2->next_in_ael
```

<a id="sym-645827"></a>

## Clipper2Lib::ClipperBase::SetWindCountForOpenPathEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1031 · function

```
void Clipper2Lib::ClipperBase::SetWindCountForOpenPathEdge(Active & e)
```

AST · строки 1031–1059

```
1033 Объявляет — Active* e2 = actives_;
1034 Если (fillrule_ == FillRule::EvenOdd)
1036   Объявляет — int cnt1 = 0, cnt2 = 0;
1037   Цикл с условием — while (e2 != &e)
1039     Если (GetPolyType(*e2) == PathType::Clip)
1040       Операция — cnt2++
1041     Иначе
1041       Если (!IsOpen(*e2))
1042         Операция — cnt1++
1043     Записывает в e2 значение e2->next_in_ael
1045   Записывает в e.wind_cnt значение (IsOdd(cnt1) ? 1 : 0)
1046   Записывает в e.wind_cnt2 значение (IsOdd(cnt2) ? 1 : 0)
1048 Иначе
1050   Цикл с условием — while (e2 != &e)
1052     Если (GetPolyType(*e2) == PathType::Clip)
1053       Обновляет e.wind_cnt2 операцией += с e2->wind_dx
1054     Иначе
1054       Если (!IsOpen(*e2))
1055         Обновляет e.wind_cnt операцией += с e2->wind_dx
1056     Записывает в e2 значение e2->next_in_ael
```

<a id="sym-645828"></a>

## Clipper2Lib::IsValidAelOrder

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1062 · function

```
bool Clipper2Lib::IsValidAelOrder(const Active & resident,const Active & newcomer)
```

AST · строки 1062–1099

```
1064 Если (newcomer.curr_x != resident.curr_x)
1065   Возвращает newcomer.curr_x > resident.curr_x
1068 Объявляет — double d = CrossProduct(resident.top, newcomer.bot, newcomer.top);
1069 Если (d != 0)
1069   Возвращает d < 0
1074 Если (!IsMaxima(resident) && (resident.top.y > newcomer.top.y))
1076   Возвращает CrossProduct(newcomer.bot, resident.top, NextVertex(resident)->pt) <= 0
1079 Иначе
1079   Если (!IsMaxima(newcomer) && (newcomer.top.y > resident.top.y))
1081     Возвращает CrossProduct(newcomer.bot, newcomer.top, NextVertex(newcomer)->pt) >= 0
1085 Объявляет — int64 y = newcomer.bot.y;
1086 Объявляет — bool newcomerIsLeft = newcomer.is_left_bound;
1088 Если (resident.bot.y != y || resident.local_min->vertex->pt.y != y)
1089   Возвращает newcomer.is_left_bound
1091 Иначе
1091   Если (resident.is_left_bound != newcomerIsLeft)
1092     Возвращает newcomerIsLeft
1093   Иначе
1093     Если (CrossProduct(PrevPrevVertex(resident)->pt, resident.bot, resident.top) == 0)
1094       Возвращает true
1095     Иначе
1097       Возвращает (CrossProduct(PrevPrevVertex(resident)->pt, newcomer.bot, PrevPrevVertex(newcomer)->pt) > 0) == newcomerIsLeft
```

<a id="sym-645829"></a>

## Clipper2Lib::ClipperBase::InsertLeftEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1102 · function

```
void Clipper2Lib::ClipperBase::InsertLeftEdge(Active & e)
```

AST · строки 1102–1128

```
1104 Объявляет — Active* e2;
1105 Если (!actives_)
1107   Записывает в e.prev_in_ael значение nullptr
1108   Записывает в e.next_in_ael значение nullptr
1109   Записывает в actives_ значение &e
1111 Иначе
1111   Если (!IsValidAelOrder(*actives_, e))
1113     Записывает в e.prev_in_ael значение nullptr
1114     Записывает в e.next_in_ael значение actives_
1115     Записывает в actives_->prev_in_ael значение &e
1116     Записывает в actives_ значение &e
1118   Иначе
1120     Записывает в e2 значение actives_
1121     Цикл с условием — while (e2->next_in_ael && IsValidAelOrder(*e2->next_in_ael, e))
1122       Записывает в e2 значение e2->next_in_ael
1123     Записывает в e.next_in_ael значение e2->next_in_ael
1124     Если (e2->next_in_ael)
1124       Записывает в e2->next_in_ael->prev_in_ael значение &e
1125     Записывает в e.prev_in_ael значение e2
1126     Записывает в e2->next_in_ael значение &e
```

<a id="sym-645830"></a>

## Clipper2Lib::InsertRightEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1131 · function

```
void Clipper2Lib::InsertRightEdge(Active & e,Active & e2)
```

AST · строки 1131–1137

```
1133 Записывает в e2.next_in_ael значение e.next_in_ael
1134 Если (e.next_in_ael)
1134   Записывает в e.next_in_ael->prev_in_ael значение &e2
1135 Записывает в e2.prev_in_ael значение &e
1136 Записывает в e.next_in_ael значение &e2
```

<a id="sym-645831"></a>

## Clipper2Lib::ClipperBase::InsertLocalMinimaIntoAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1140 · function

```
void Clipper2Lib::ClipperBase::InsertLocalMinimaIntoAEL(int64 bot_y)
```

AST · строки 1140–1264

```
1142 Объявляет — LocalMinima* local_minima;
1143 Объявляет — Active* left_bound, * right_bound;
1147 Цикл с условием — while (PopLocalMinima(bot_y, local_minima))
1149   Если ((local_minima->vertex->flags & VertexFlags::OpenStart) != VertexFlags::None)
1151     Записывает в left_bound значение nullptr
1153   Иначе
1155     Записывает в left_bound значение new Active()
1156     Записывает в left_bound->bot значение local_minima->vertex->pt
1157     Записывает в left_bound->curr_x значение left_bound->bot.x
1158     Операция — left_bound->wind_dx = -1, left_bound->vertex_top = local_minima->vertex->prev
1160     Записывает в left_bound->top значение left_bound->vertex_top->pt
1161     Записывает в left_bound->outrec значение nullptr
1162     Записывает в left_bound->local_min значение local_minima
1163     Вызывает SetDx(*left_bound)
1166   Если ((local_minima->vertex->flags & VertexFlags::OpenEnd) != VertexFlags::None)
1168     Записывает в right_bound значение nullptr
1170   Иначе
1172     Записывает в right_bound значение new Active()
1173     Записывает в right_bound->bot значение local_minima->vertex->pt
1174     Записывает в right_bound->curr_x значение right_bound->bot.x
1175     Операция — right_bound->wind_dx = 1, right_bound->vertex_top = local_minima->vertex->next
1177     Записывает в right_bound->top значение right_bound->vertex_top->pt
1178     Записывает в right_bound->outrec значение nullptr
1179     Записывает в right_bound->local_min значение local_minima
1180     Вызывает SetDx(*right_bound)
1185   Если (left_bound && right_bound)
1187     Если (IsHorizontal(*left_bound))
1189       Если (IsHeadingRightHorz(*left_bound))
1189         Вызывает SwapActives(left_bound, right_bound)
1191     Иначе
1191       Если (IsHorizontal(*right_bound))
1193         Если (IsHeadingLeftHorz(*right_bound))
1193           Вызывает SwapActives(left_bound, right_bound)
1195       Иначе
1195         Если (left_bound->dx < right_bound->dx)
1196           Вызывает SwapActives(left_bound, right_bound)
1198   Иначе
1198     Если (!left_bound)
1200       Записывает в left_bound значение right_bound
1201       Записывает в right_bound значение nullptr
1204   Объявляет — bool contributing;
1205   Записывает в left_bound->is_left_bound значение true
1206   Вызывает InsertLeftEdge(*left_bound)
1208   Если (IsOpen(*left_bound))
1210     Вызывает SetWindCountForOpenPathEdge(*left_bound)
1211     Записывает в contributing значение IsContributingOpen(*left_bound)
1213   Иначе
1215     Вызывает SetWindCountForClosedPathEdge(*left_bound)
1216     Записывает в contributing значение IsContributingClosed(*left_bound)
1219   Если (right_bound)
1221     Записывает в right_bound->is_left_bound значение false
1222     Записывает в right_bound->wind_cnt значение left_bound->wind_cnt
1223     Записывает в right_bound->wind_cnt2 значение left_bound->wind_cnt2
1224     Вызывает InsertRightEdge(*left_bound, *right_bound)
1225     Если (contributing)
1227       Вызывает AddLocalMinPoly(*left_bound, *right_bound, left_bound->bot, true)
1228       Если (!IsHorizontal(*left_bound) && TestJoinWithPrev1(*left_bound))
1230         Объявляет — OutPt* op = AddOutPt(*left_bound->prev_in_ael, left_bound->bot);
1231         Вызывает AddJoin(op, left_bound->outrec->pts)
1235     Цикл с условием — while (right_bound->next_in_ael && IsValidAelOrder(*right_bound->next_in_ael, *right_bound))
1238       Вызывает IntersectEdges(*right_bound, *right_bound->next_in_ael, right_bound->bot)
1239       Вызывает SwapPositionsInAEL(*right_bound, *right_bound->next_in_ael)
1242     Если (!IsHorizontal(*right_bound) && TestJoinWithNext1(*right_bound))
1245       Объявляет — OutPt* op = AddOutPt(*right_bound->next_in_ael, right_bound->bot);
1246       Вызывает AddJoin(right_bound->outrec->pts, op)
1249     Если (IsHorizontal(*right_bound))
1250       Вызывает PushHorz(*right_bound)
1251     Иначе
1252       Вызывает InsertScanline(right_bound->top.y)
1254   Иначе
1254     Если (contributing)
1256       Вызывает StartOpenPath(*left_bound, left_bound->bot)
1259   Если (IsHorizontal(*left_bound))
1260     Вызывает PushHorz(*left_bound)
1261   Иначе
1262     Вызывает InsertScanline(left_bound->top.y)
```

<a id="sym-645832"></a>

## Clipper2Lib::ClipperBase::PushHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1267 · function

```
void Clipper2Lib::ClipperBase::PushHorz(Active & e)
```

AST · строки 1267–1271

```
1269 Записывает в e.next_in_sel значение (sel_ ? sel_ : nullptr)
1270 Записывает в sel_ значение &e
```

<a id="sym-645833"></a>

## Clipper2Lib::ClipperBase::PopHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1274 · function

```
bool Clipper2Lib::ClipperBase::PopHorz(Active * & e)
```

AST · строки 1274–1280

```
1276 Записывает в e значение sel_
1277 Если (!e)
1277   Возвращает false
1278 Записывает в sel_ значение sel_->next_in_sel
1279 Возвращает true
```

<a id="sym-645834"></a>

## Clipper2Lib::ClipperBase::AddLocalMinPoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1283 · function

```
OutPt * Clipper2Lib::ClipperBase::AddLocalMinPoly(Active & e1,Active & e2,const Point64 & pt,bool is_new)
```

AST · строки 1283–1335

```
1286 Объявляет — OutRec* outrec = new OutRec();
1287 Записывает в outrec->idx значение (unsigned)outrec_list_.size()
1288 Вызывает outrec_list_.push_back(outrec)
1289 Записывает в outrec->pts значение nullptr
1290 Записывает в outrec->polypath значение nullptr
1291 Записывает в e1.outrec значение outrec
1292 Записывает в e2.outrec значение outrec
1298 Если (IsOpen(e1))
1300   Записывает в outrec->owner значение nullptr
1301   Записывает в outrec->is_open значение true
1302   Если (e1.wind_dx > 0)
1303     Вызывает SetSides(*outrec, e1, e2)
1304   Иначе
1305     Вызывает SetSides(*outrec, e2, e1)
1307 Иначе
1309   Объявляет — Active* prevHotEdge = GetPrevHotEdge(e1);
1314   Если (prevHotEdge)
1316     Записывает в outrec->owner значение prevHotEdge->outrec
1317     Если (OutrecIsAscending(prevHotEdge) == is_new)
1318       Вызывает SetSides(*outrec, e2, e1)
1319     Иначе
1320       Вызывает SetSides(*outrec, e1, e2)
1322   Иначе
1324     Записывает в outrec->owner значение nullptr
1325     Если (is_new)
1326       Вызывает SetSides(*outrec, e1, e2)
1327     Иначе
1328       Вызывает SetSides(*outrec, e2, e1)
1332 Объявляет — OutPt* op = new OutPt(pt, outrec);
1333 Записывает в outrec->pts значение op
1334 Возвращает op
```

<a id="sym-645835"></a>

## Clipper2Lib::ClipperBase::AddLocalMaxPoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1338 · function

```
OutPt * Clipper2Lib::ClipperBase::AddLocalMaxPoly(Active & e1,Active & e2,const Point64 & pt)
```

AST · строки 1338–1379

```
1340 Если (IsFront(e1) == IsFront(e2))
1342   Если (IsOpenEnd(e1))
1343     Вызывает SwapFrontBackSides(*e1.outrec)
1344   Иначе
1344     Если (IsOpenEnd(e2))
1345       Вызывает SwapFrontBackSides(*e2.outrec)
1346     Иначе
1348       Записывает в succeeded_ значение false
1349       Возвращает nullptr
1353 Объявляет — OutPt* result = AddOutPt(e1, pt);
1354 Если (e1.outrec == e2.outrec)
1356   Объявляет — OutRec& outrec = *e1.outrec;
1357   Записывает в outrec.pts значение result
1359   Вызывает UncoupleOutRec(e1)
1360   Если (!IsOpen(e1))
1360     Вызывает CleanCollinear(&outrec)
1361   Записывает в result значение outrec.pts
1362   Если (using_polytree_ && outrec.owner && !outrec.owner->front_edge)
1363     Записывает в outrec.owner значение GetRealOutRec(outrec.owner->owner)
1366 Иначе
1366   Если (IsOpen(e1))
1368     Если (e1.wind_dx < 0)
1369       Вызывает JoinOutrecPaths(e1, e2)
1370     Иначе
1371       Вызывает JoinOutrecPaths(e2, e1)
1373   Иначе
1373     Если (e1.outrec->idx < e2.outrec->idx)
1374       Вызывает JoinOutrecPaths(e1, e2)
1375     Иначе
1376       Вызывает JoinOutrecPaths(e2, e1)
1378 Возвращает result
```

<a id="sym-645836"></a>

## Clipper2Lib::ClipperBase::JoinOutrecPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1381 · function

```
void Clipper2Lib::ClipperBase::JoinOutrecPaths(Active & e1,Active & e2)
```

AST · строки 1381–1434

```
1385 Объявляет — OutPt* p1_st = e1.outrec->pts;
1386 Объявляет — OutPt* p2_st = e2.outrec->pts;
1387 Объявляет — OutPt* p1_end = p1_st->next;
1388 Объявляет — OutPt* p2_end = p2_st->next;
1389 Если (IsFront(e1))
1391   Записывает в p2_end->prev значение p1_st
1392   Записывает в p1_st->next значение p2_end
1393   Записывает в p2_st->next значение p1_end
1394   Записывает в p1_end->prev значение p2_st
1395   Записывает в e1.outrec->pts значение p2_st
1396   Записывает в e1.outrec->front_edge значение e2.outrec->front_edge
1397   Если (e1.outrec->front_edge)
1398     Записывает в e1.outrec->front_edge->outrec значение e1.outrec
1400 Иначе
1402   Записывает в p1_end->prev значение p2_st
1403   Записывает в p2_st->next значение p1_end
1404   Записывает в p1_st->next значение p2_end
1405   Записывает в p2_end->prev значение p1_st
1406   Записывает в e1.outrec->back_edge значение e2.outrec->back_edge
1407   Если (e1.outrec->back_edge)
1408     Записывает в e1.outrec->back_edge->outrec значение e1.outrec
1413 Если (e2.outrec->owner && e2.outrec->owner->idx < e1.outrec->idx)
1415   Если (!e1.outrec->owner || e2.outrec->owner->idx < e1.outrec->owner->idx)
1416     Записывает в e1.outrec->owner значение e2.outrec->owner
1420 Записывает в e2.outrec->front_edge значение nullptr
1421 Записывает в e2.outrec->back_edge значение nullptr
1422 Записывает в e2.outrec->pts значение nullptr
1423 Записывает в e2.outrec->owner значение e1.outrec
1425 Если (IsOpenEnd(e1))
1427   Записывает в e2.outrec->pts значение e1.outrec->pts
1428   Записывает в e1.outrec->pts значение nullptr
1432 Записывает в e1.outrec значение nullptr
1433 Записывает в e2.outrec значение nullptr
```

<a id="sym-645837"></a>

## Clipper2Lib::ClipperBase::AddOutPt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1437 · function

```
OutPt * Clipper2Lib::ClipperBase::AddOutPt(const Active & e,const Point64 & pt)
```

AST · строки 1437–1462

```
1439 Объявляет — OutPt* new_op = nullptr;
1443 Объявляет — OutRec* outrec = e.outrec;
1444 Объявляет — bool to_front = IsFront(e);
1445 Объявляет — OutPt* op_front = outrec->pts;
1446 Объявляет — OutPt* op_back = op_front->next;
1448 Если (to_front && (pt == op_front->pt))
1449   Записывает в new_op значение op_front
1450 Иначе
1450   Если (!to_front && (pt == op_back->pt))
1451     Записывает в new_op значение op_back
1452   Иначе
1454     Записывает в new_op значение new OutPt(pt, outrec)
1455     Записывает в op_back->prev значение new_op
1456     Записывает в new_op->prev значение op_front
1457     Записывает в new_op->next значение op_back
1458     Записывает в op_front->next значение new_op
1459     Если (to_front)
1459       Записывает в outrec->pts значение new_op
1461 Возвращает new_op
```

<a id="sym-645838"></a>

## Clipper2Lib::ClipperBase::ValidateClosedPathEx

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1465 · function

```
bool Clipper2Lib::ClipperBase::ValidateClosedPathEx(OutPt * & outpt)
```

AST · строки 1465–1470

```
1467 Если (IsValidClosedPath(outpt))
1467   Возвращает true
1468 Если (outpt)
1468   Вызывает SafeDisposeOutPts(outpt)
1469 Возвращает false
```

<a id="sym-645839"></a>

## Clipper2Lib::ClipperBase::CleanCollinear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1473 · function

```
void Clipper2Lib::ClipperBase::CleanCollinear(OutRec * outrec)
```

AST · строки 1473–1506

```
1475 Записывает в outrec значение GetRealOutRec(outrec)
1476 Если (!outrec || outrec->is_open || outrec->front_edge || !ValidateClosedPathEx(outrec->pts))
1477   Завершает вызов без значения
1479 Объявляет — OutPt* startOp = outrec->pts, * op2 = startOp;
1480 Цикл — for (; ; )
1482   Если (op2->joiner)
1482     Завершает вызов без значения
1485   Если ((CrossProduct(op2->prev->pt, op2->pt, op2->next->pt) == 0) && (op2->pt == op2->prev->pt || op2->pt == op2->next->pt || !PreserveCollinear || DotProduct(op2->prev->pt, op2->pt, op2->next->pt) < 0))
1491     Если (op2 == outrec->pts)
1491       Записывает в outrec->pts значение op2->prev
1493     Записывает в op2 значение DisposeOutPt(op2)
1494     Если (!ValidateClosedPathEx(op2))
1496       Записывает в outrec->pts значение nullptr
1497       Завершает вызов без значения
1499     Записывает в startOp значение op2
1500     Переходит к следующей итерации — continue;
1502   Записывает в op2 значение op2->next
1503   Если (op2 == startOp)
1503     Выходит из ближайшего цикла или switch — break;
1505 Вызывает FixSelfIntersects(outrec)
```

<a id="sym-645840"></a>

## Clipper2Lib::SegmentsIntersect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1509 · function

```
bool Clipper2Lib::SegmentsIntersect(const Point64 & seg1a,const Point64 & seg1b,const Point64 & seg2a,const Point64 & seg2b)
```

AST · строки 1509–1523

```
1512 Объявляет — double dx1 = static_cast<double>(seg1a.x - seg1b.x);
1513 Объявляет — double dy1 = static_cast<double>(seg1a.y - seg1b.y);
1514 Объявляет — double dx2 = static_cast<double>(seg2a.x - seg2b.x);
1515 Объявляет — double dy2 = static_cast<double>(seg2a.y - seg2b.y);
1518 Возвращает (((dy1 * static_cast<double>(seg2a.x - seg1a.x) - dx1 * static_cast<double>(seg2a.y - seg1a.y)) * (dy1 * static_cast<double>(seg2b.x - seg1a.x) - dx1 * static_cast<double>(seg2b.y - seg1a.y)) < 0) && ((dy2 * static_cast<double>(seg1a.x - seg2a.x) - dx2 * static_cast<double>(seg1a.y - seg2a.y)) * (dy2 * static_cast<double>(seg1b.x - seg2a.x) - dx2 * static_cast<double>(seg1b.y - seg2a.y)) < 0))
```

<a id="sym-645841"></a>

## Clipper2Lib::ClipperBase::DoSplitOp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1526 · function

```
OutPt * Clipper2Lib::ClipperBase::DoSplitOp(OutPt * outRecOp,OutPt * splitOp)
```

AST · строки 1526–1584

```
1528 Объявляет — OutPt* prevOp = splitOp->prev;
1529 Объявляет — OutPt* nextNextOp = splitOp->next->next;
1530 Объявляет — OutPt* result = prevOp;
1531 Объявляет — PointD ipD;
1532 Вызывает GetIntersectPoint(prevOp->pt, splitOp->pt, splitOp->next->pt, nextNextOp->pt, ipD)
1534 Объявляет — Point64 ip = Point64(ipD);
1535 Ветка препроцессора — #ifdef USINGZ
1536   Если (zCallback_)
1537     Вызывает zCallback_(prevOp->pt, splitOp->pt, splitOp->next->pt, nextNextOp->pt, ip)
1539 Объявляет — double area1 = Area(outRecOp);
1540 Объявляет — double area2 = AreaTriangle(ip, splitOp->pt, splitOp->next->pt);
1542 Если (ip == prevOp->pt || ip == nextNextOp->pt)
1544   Записывает в nextNextOp->prev значение prevOp
1545   Записывает в prevOp->next значение nextNextOp
1547 Иначе
1549   Объявляет — OutPt* newOp2 = new OutPt(ip, prevOp->outrec);
1550   Записывает в newOp2->prev значение prevOp
1551   Записывает в newOp2->next значение nextNextOp
1552   Записывает в nextNextOp->prev значение newOp2
1553   Записывает в prevOp->next значение newOp2
1556 Вызывает SafeDeleteOutPtJoiners(splitOp->next)
1557 Вызывает SafeDeleteOutPtJoiners(splitOp)
1559 Объявляет — double absArea2 = std::abs(area2);
1560 Если ((absArea2 >= 1) && ((absArea2 > std::abs(area1) || ((area2 > 0) == (area1 > 0)))))
1563   Объявляет — OutRec* newOutRec = new OutRec();
1564   Записывает в newOutRec->idx значение outrec_list_.size()
1565   Вызывает outrec_list_.push_back(newOutRec)
1566   Записывает в newOutRec->owner значение prevOp->outrec->owner
1567   Записывает в newOutRec->polypath значение nullptr
1568   Записывает в splitOp->outrec значение newOutRec
1569   Записывает в splitOp->next->outrec значение newOutRec
1571   Объявляет — OutPt* newOp = new OutPt(ip, newOutRec);
1572   Записывает в newOp->prev значение splitOp->next
1573   Записывает в newOp->next значение splitOp
1574   Записывает в newOutRec->pts значение newOp
1575   Записывает в splitOp->prev значение newOp
1576   Записывает в splitOp->next->next значение newOp
1578 Иначе
1580   Операция — delete splitOp->next
1581   Операция — delete splitOp
1583 Возвращает result
```

<a id="sym-645842"></a>

## Clipper2Lib::ClipperBase::FixSelfIntersects

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1587 · function

```
void Clipper2Lib::ClipperBase::FixSelfIntersects(OutRec * outrec)
```

AST · строки 1587–1608

```
1589 Объявляет — OutPt* op2 = outrec->pts;
1590 Цикл — for (; ; )
1593   Если (op2->prev == op2->next->next)
1593     Выходит из ближайшего цикла или switch — break;
1594   Если (SegmentsIntersect(op2->prev->pt, op2->pt, op2->next->pt, op2->next->next->pt))
1597     Если (op2 == outrec->pts || op2->next == outrec->pts)
1598       Записывает в outrec->pts значение outrec->pts->prev
1599     Записывает в op2 значение DoSplitOp(outrec->pts, op2)
1600     Записывает в outrec->pts значение op2
1601     Переходит к следующей итерации — continue;
1603   Иначе
1604     Записывает в op2 значение op2->next
1606   Если (op2 == outrec->pts)
1606     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-645843"></a>

## Clipper2Lib::UpdateOutrecOwner

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1611 · function

```
void Clipper2Lib::UpdateOutrecOwner(OutRec * outrec)
```

AST · строки 1611–1620

```
1613 Объявляет — OutPt* opCurr = outrec->pts;
1614 Цикл — for (; ; )
1616   Записывает в opCurr->outrec значение outrec
1617   Записывает в opCurr значение opCurr->next
1618   Если (opCurr == outrec->pts)
1618     Завершает вызов без значения
```

<a id="sym-645844"></a>

## Clipper2Lib::ClipperBase::SafeDisposeOutPts

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1623 · function

```
void Clipper2Lib::ClipperBase::SafeDisposeOutPts(OutPt * & op)
```

AST · строки 1623–1640

```
1625 Объявляет — OutRec* outrec = GetRealOutRec(op->outrec);
1626 Если (outrec->front_edge)
1627   Записывает в outrec->front_edge->outrec значение nullptr
1628 Если (outrec->back_edge)
1629   Записывает в outrec->back_edge->outrec значение nullptr
1631 Записывает в op->prev->next значение nullptr
1632 Цикл с условием — while (op)
1634   Вызывает SafeDeleteOutPtJoiners(op)
1635   Объявляет — OutPt* tmp = op->next;
1636   Операция — delete op
1637   Записывает в op значение tmp
1639 Записывает в outrec->pts значение nullptr
```

<a id="sym-645845"></a>

## Clipper2Lib::ClipperBase::CompleteSplit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1643 · function

```
void Clipper2Lib::ClipperBase::CompleteSplit(OutPt * op1,OutPt * op2,OutRec & outrec)
```

AST · строки 1643–1691

```
1645 Объявляет — double area1 = Area(op1);
1646 Объявляет — double area2 = Area(op2);
1647 Объявляет — bool signs_change = (area1 > 0) == (area2 < 0);
1649 Если (area1 == 0 || (signs_change && std::abs(area1) < 2))
1651   Вызывает SafeDisposeOutPts(op1)
1652   Записывает в outrec.pts значение op2
1654 Иначе
1654   Если (area2 == 0 || (signs_change && std::abs(area2) < 2))
1656     Вызывает SafeDisposeOutPts(op2)
1657     Записывает в outrec.pts значение op1
1659   Иначе
1661     Объявляет — OutRec* newOr = new OutRec();
1662     Записывает в newOr->idx значение outrec_list_.size()
1663     Вызывает outrec_list_.push_back(newOr)
1664     Записывает в newOr->polypath значение nullptr
1666     Если (using_polytree_)
1668       Если (!outrec.splits)
1668         Записывает в outrec.splits значение new OutRecList()
1669       Вызывает outrec.splits->push_back(newOr)
1672     Если (std::abs(area1) >= std::abs(area2))
1674       Записывает в outrec.pts значение op1
1675       Записывает в newOr->pts значение op2
1677     Иначе
1679       Записывает в outrec.pts значение op2
1680       Записывает в newOr->pts значение op1
1683     Если ((area1 > 0) == (area2 > 0))
1684       Записывает в newOr->owner значение outrec.owner
1685     Иначе
1686       Записывает в newOr->owner значение &outrec
1688     Вызывает UpdateOutrecOwner(newOr)
1689     Вызывает CleanCollinear(newOr)
```

<a id="sym-645846"></a>

## Clipper2Lib::ClipperBase::StartOpenPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1694 · function

```
OutPt * Clipper2Lib::ClipperBase::StartOpenPath(Active & e,const Point64 & pt)
```

AST · строки 1694–1720

```
1696 Объявляет — OutRec* outrec = new OutRec();
1697 Записывает в outrec->idx значение outrec_list_.size()
1698 Вызывает outrec_list_.push_back(outrec)
1699 Записывает в outrec->owner значение nullptr
1700 Записывает в outrec->is_open значение true
1701 Записывает в outrec->pts значение nullptr
1702 Записывает в outrec->polypath значение nullptr
1704 Если (e.wind_dx > 0)
1706   Записывает в outrec->front_edge значение &e
1707   Записывает в outrec->back_edge значение nullptr
1709 Иначе
1711   Записывает в outrec->front_edge значение nullptr
1712   Записывает в outrec->back_edge значение & e
1715 Записывает в e.outrec значение outrec
1717 Объявляет — OutPt* op = new OutPt(pt, outrec);
1718 Записывает в outrec->pts значение op
1719 Возвращает op
```

<a id="sym-645847"></a>

## Clipper2Lib::ClipperBase::UpdateEdgeIntoAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1723 · function

```
void Clipper2Lib::ClipperBase::UpdateEdgeIntoAEL(Active * e)
```

AST · строки 1723–1738

```
1725 Записывает в e->bot значение e->top
1726 Записывает в e->vertex_top значение NextVertex(*e)
1727 Записывает в e->top значение e->vertex_top->pt
1728 Записывает в e->curr_x значение e->bot.x
1729 Вызывает SetDx(*e)
1730 Если (IsHorizontal(*e))
1730   Завершает вызов без значения
1731 Вызывает InsertScanline(e->top.y)
1732 Если (TestJoinWithPrev1(*e))
1734   Объявляет — OutPt* op1 = AddOutPt(*e->prev_in_ael, e->bot);
1735   Объявляет — OutPt* op2 = AddOutPt(*e, e->bot);
1736   Вызывает AddJoin(op1, op2)
```

<a id="sym-645848"></a>

## Clipper2Lib::FindEdgeWithMatchingLocMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1741 · function

```
Active * Clipper2Lib::FindEdgeWithMatchingLocMin(Active * e)
```

AST · строки 1741–1758

```
1743 Объявляет — Active* result = e->next_in_ael;
1744 Цикл с условием — while (result)
1746   Если (result->local_min == e->local_min)
1746     Возвращает result
1747   Иначе
1747     Если (!IsHorizontal(*result) && e->bot != result->bot)
1747       Записывает в result значение nullptr
1748     Иначе
1748       Записывает в result значение result->next_in_ael
1750 Записывает в result значение e->prev_in_ael
1751 Цикл с условием — while (result)
1753   Если (result->local_min == e->local_min)
1753     Возвращает result
1754   Иначе
1754     Если (!IsHorizontal(*result) && e->bot != result->bot)
1754       Возвращает nullptr
1755     Иначе
1755       Записывает в result значение result->prev_in_ael
1757 Возвращает result
```

<a id="sym-645849"></a>

## Clipper2Lib::ClipperBase::IntersectEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 1761 · function

```
OutPt * Clipper2Lib::ClipperBase::IntersectEdges(Active & e1,Active & e2,const Point64 & pt)
```

AST · строки 1761–2026

```
1764 Если (has_open_paths_ && (IsOpen(e1) || IsOpen(e2)))
1766   Если (IsOpen(e1) && IsOpen(e2))
1766     Возвращает nullptr
1768   Объявляет — Active* edge_o, * edge_c;
1769   Если (IsOpen(e1))
1771     Записывает в edge_o значение &e1
1772     Записывает в edge_c значение &e2
1774   Иначе
1776     Записывает в edge_o значение &e2
1777     Записывает в edge_c значение &e1
1780   Если (abs(edge_c->wind_cnt) != 1)
1780     Возвращает nullptr
1781   Выбор ветви — switch (cliptype_)
1783     Ветка ClipType::Union
1784       Если (!IsHotEdge(*edge_c))
1784         Возвращает nullptr
1785       Выходит из ближайшего цикла или switch — break;
1786     Ветка default
1787       Если (edge_c->local_min->polytype == PathType::Subject)
1788         Возвращает nullptr
1791   Выбор ветви — switch (fillrule_)
1793     Ветка FillRule::Positive
1793       Если (edge_c->wind_cnt != 1)
1793         Возвращает nullptr
1793       Выходит из ближайшего цикла или switch — break;
1794     Ветка FillRule::Negative
1794       Если (edge_c->wind_cnt != -1)
1794         Возвращает nullptr
1794       Выходит из ближайшего цикла или switch — break;
1795     Ветка default
1795       Если (std::abs(edge_c->wind_cnt) != 1)
1795         Возвращает nullptr
1795       Выходит из ближайшего цикла или switch — break;
1799   Если (IsHotEdge(*edge_o))
1801     Объявляет — OutPt* resultOp = AddOutPt(*edge_o, pt);
1802     Ветка препроцессора — #ifdef USINGZ
1803       Если (zCallback_)
1803         Вызывает SetZ(e1, e2, resultOp->pt)
1805     Если (IsFront(*edge_o))
1805       Записывает в edge_o->outrec->front_edge значение nullptr
1806     Иначе
1806       Записывает в edge_o->outrec->back_edge значение nullptr
1807     Записывает в edge_o->outrec значение nullptr
1808     Возвращает resultOp
1812   Иначе
1812     Если (pt == edge_o->local_min->vertex->pt && !IsOpenEnd(*edge_o->local_min->vertex))
1817       Объявляет — Active* e3 = FindEdgeWithMatchingLocMin(edge_o);
1818       Если (e3 && IsHotEdge(*e3))
1820         Записывает в edge_o->outrec значение e3->outrec
1821         Если (edge_o->wind_dx > 0)
1822           Вызывает SetSides(*e3->outrec, *edge_o, *e3)
1823         Иначе
1824           Вызывает SetSides(*e3->outrec, *e3, *edge_o)
1825         Возвращает e3->outrec->pts
1827       Иначе
1828         Возвращает StartOpenPath(*edge_o, pt)
1830     Иначе
1831       Возвращает StartOpenPath(*edge_o, pt)
1839 Объявляет — int old_e1_windcnt, old_e2_windcnt;
1840 Если (e1.local_min->polytype == e2.local_min->polytype)
1842   Если (fillrule_ == FillRule::EvenOdd)
1844     Записывает в old_e1_windcnt значение e1.wind_cnt
1845     Записывает в e1.wind_cnt значение e2.wind_cnt
1846     Записывает в e2.wind_cnt значение old_e1_windcnt
1848   Иначе
1850     Если (e1.wind_cnt + e2.wind_dx == 0)
1851       Записывает в e1.wind_cnt значение -e1.wind_cnt
1852     Иначе
1853       Обновляет e1.wind_cnt операцией += с e2.wind_dx
1854     Если (e2.wind_cnt - e1.wind_dx == 0)
1855       Записывает в e2.wind_cnt значение -e2.wind_cnt
1856     Иначе
1857       Обновляет e2.wind_cnt операцией -= с e1.wind_dx
1860 Иначе
1862   Если (fillrule_ != FillRule::EvenOdd)
1864     Обновляет e1.wind_cnt2 операцией += с e2.wind_dx
1865     Обновляет e2.wind_cnt2 операцией -= с e1.wind_dx
1867   Иначе
1869     Записывает в e1.wind_cnt2 значение (e1.wind_cnt2 == 0 ? 1 : 0)
1870     Записывает в e2.wind_cnt2 значение (e2.wind_cnt2 == 0 ? 1 : 0)
1874 Выбор ветви — switch (fillrule_)
1876   Ветка FillRule::EvenOdd
1877   Ветка FillRule::NonZero
1878     Записывает в old_e1_windcnt значение abs(e1.wind_cnt)
1879     Записывает в old_e2_windcnt значение abs(e2.wind_cnt)
1880     Выходит из ближайшего цикла или switch — break;
1881   Ветка default
1882     Если (fillrule_ == fillpos)
1884       Записывает в old_e1_windcnt значение e1.wind_cnt
1885       Записывает в old_e2_windcnt значение e2.wind_cnt
1887     Иначе
1889       Записывает в old_e1_windcnt значение -e1.wind_cnt
1890       Записывает в old_e2_windcnt значение -e2.wind_cnt
1892     Выходит из ближайшего цикла или switch — break;
1895 Объявляет — const bool e1_windcnt_in_01 = old_e1_windcnt == 0 || old_e1_windcnt == 1;
1896 Объявляет — const bool e2_windcnt_in_01 = old_e2_windcnt == 0 || old_e2_windcnt == 1;
1898 Если ((!IsHotEdge(e1) && !e1_windcnt_in_01) || (!IsHotEdge(e2) && !e2_windcnt_in_01))
1900   Возвращает nullptr
1904 Объявляет — OutPt* resultOp = nullptr;
1906 Если (IsHotEdge(e1) && IsHotEdge(e2))
1908   Если ((old_e1_windcnt != 0 && old_e1_windcnt != 1) || (old_e2_windcnt != 0 && old_e2_windcnt != 1) || (e1.local_min->polytype != e2.local_min->polytype && cliptype_ != ClipType::Xor))
1911     Записывает в resultOp значение AddLocalMaxPoly(e1, e2, pt)
1912     Ветка препроцессора — #ifdef USINGZ
1913       Если (zCallback_ && resultOp)
1913         Вызывает SetZ(e1, e2, resultOp->pt)
1916   Иначе
1916     Если (IsFront(e1) || (e1.outrec == e2.outrec))
1922       Записывает в resultOp значение AddLocalMaxPoly(e1, e2, pt)
1923       Объявляет — OutPt* op2 = AddLocalMinPoly(e1, e2, pt);
1924       Ветка препроцессора — #ifdef USINGZ
1925         Если (zCallback_ && resultOp)
1925           Вызывает SetZ(e1, e2, resultOp->pt)
1926         Если (zCallback_)
1926           Вызывает SetZ(e1, e2, op2->pt)
1928       Если (resultOp && resultOp->pt == op2->pt && !IsHorizontal(e1) && !IsHorizontal(e2) && (CrossProduct(e1.bot, resultOp->pt, e2.bot) == 0))
1931         Вызывает AddJoin(resultOp, op2)
1933     Иначе
1935       Записывает в resultOp значение AddOutPt(e1, pt)
1936       Ветка препроцессора — #ifdef USINGZ
1937         Объявляет — OutPt* op2 = AddOutPt(e2, pt);
1938         Если (zCallback_)
1940           Вызывает SetZ(e1, e2, resultOp->pt)
1941           Вызывает SetZ(e1, e2, op2->pt)
1943         Ветка препроцессора — #else
1944           Вызывает AddOutPt(e2, pt)
1946       Вызывает SwapOutrecs(e1, e2)
1949 Иначе
1949   Если (IsHotEdge(e1))
1951     Записывает в resultOp значение AddOutPt(e1, pt)
1952     Ветка препроцессора — #ifdef USINGZ
1953       Если (zCallback_)
1953         Вызывает SetZ(e1, e2, resultOp->pt)
1955     Вызывает SwapOutrecs(e1, e2)
1957   Иначе
1957     Если (IsHotEdge(e2))
1959       Записывает в resultOp значение AddOutPt(e2, pt)
1960       Ветка препроцессора — #ifdef USINGZ
1961         Если (zCallback_)
1961           Вызывает SetZ(e1, e2, resultOp->pt)
1963       Вызывает SwapOutrecs(e1, e2)
1965     Иначе
1967       Объявляет — int64 e1Wc2, e2Wc2;
1968       Выбор ветви — switch (fillrule_)
1970         Ветка FillRule::EvenOdd
1971         Ветка FillRule::NonZero
1972           Записывает в e1Wc2 значение abs(e1.wind_cnt2)
1973           Записывает в e2Wc2 значение abs(e2.wind_cnt2)
1974           Выходит из ближайшего цикла или switch — break;
1975         Ветка default
1976           Если (fillrule_ == fillpos)
1978             Записывает в e1Wc2 значение e1.wind_cnt2
1979             Записывает в e2Wc2 значение e2.wind_cnt2
1981           Иначе
1983             Записывает в e1Wc2 значение -e1.wind_cnt2
1984             Записывает в e2Wc2 значение -e2.wind_cnt2
1986           Выходит из ближайшего цикла или switch — break;
1989       Если (!IsSamePolyType(e1, e2))
1991         Записывает в resultOp значение AddLocalMinPoly(e1, e2, pt, false)
1992         Ветка препроцессора — #ifdef USINGZ
1993           Если (zCallback_)
1993             Вызывает SetZ(e1, e2, resultOp->pt)
1996       Иначе
1996         Если (old_e1_windcnt == 1 && old_e2_windcnt == 1)
1998           Записывает в resultOp значение nullptr
1999           Выбор ветви — switch (cliptype_)
2001             Ветка ClipType::Union
2002               Если (e1Wc2 <= 0 && e2Wc2 <= 0)
2003                 Записывает в resultOp значение AddLocalMinPoly(e1, e2, pt, false)
2004               Выходит из ближайшего цикла или switch — break;
2005             Ветка ClipType::Difference
2006               Если (((GetPolyType(e1) == PathType::Clip) && (e1Wc2 > 0) && (e2Wc2 > 0)) || ((GetPolyType(e1) == PathType::Subject) && (e1Wc2 <= 0) && (e2Wc2 <= 0)))
2009                 Записывает в resultOp значение AddLocalMinPoly(e1, e2, pt, false)
2011               Выходит из ближайшего цикла или switch — break;
2012             Ветка ClipType::Xor
2013               Записывает в resultOp значение AddLocalMinPoly(e1, e2, pt, false)
2014               Выходит из ближайшего цикла или switch — break;
2015             Ветка default
2016               Если (e1Wc2 > 0 && e2Wc2 > 0)
2017                 Записывает в resultOp значение AddLocalMinPoly(e1, e2, pt, false)
2018               Выходит из ближайшего цикла или switch — break;
2020           Ветка препроцессора — #ifdef USINGZ
2021             Если (resultOp && zCallback_)
2021               Вызывает SetZ(e1, e2, resultOp->pt)
2025 Возвращает resultOp
```

<a id="sym-645850"></a>

## Clipper2Lib::ClipperBase::DeleteFromAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2029 · function

```
void Clipper2Lib::ClipperBase::DeleteFromAEL(Active & e)
```

AST · строки 2029–2040

```
2031 Объявляет — Active* prev = e.prev_in_ael;
2032 Объявляет — Active* next = e.next_in_ael;
2033 Если (!prev && !next && (&e != actives_))
2033   Завершает вызов без значения
2034 Если (prev)
2035   Записывает в prev->next_in_ael значение next
2036 Иначе
2037   Записывает в actives_ значение next
2038 Если (next)
2038   Записывает в next->prev_in_ael значение prev
2039 Операция — delete& e
```

<a id="sym-645851"></a>

## Clipper2Lib::ClipperBase::AdjustCurrXAndCopyToSEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2043 · function

```
void Clipper2Lib::ClipperBase::AdjustCurrXAndCopyToSEL(const int64 top_y)
```

AST · строки 2043–2055

```
2045 Объявляет — Active* e = actives_;
2046 Записывает в sel_ значение e
2047 Цикл с условием — while (e)
2049   Записывает в e->prev_in_sel значение e->prev_in_ael
2050   Записывает в e->next_in_sel значение e->next_in_ael
2051   Записывает в e->jump значение e->next_in_sel
2052   Записывает в e->curr_x значение TopX(*e, top_y)
2053   Записывает в e значение e->next_in_ael
```

<a id="sym-645852"></a>

## Clipper2Lib::ClipperBase::ExecuteInternal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2058 · function

```
bool Clipper2Lib::ClipperBase::ExecuteInternal(ClipType ct,FillRule fillrule,bool use_polytrees)
```

AST · строки 2058–2081

```
2060 Записывает в cliptype_ значение ct
2061 Записывает в fillrule_ значение fillrule
2062 Записывает в using_polytree_ значение use_polytrees
2063 Вызывает Reset()
2064 Объявляет — int64 y;
2065 Если (ct == ClipType::None || !PopScanline(y))
2065   Возвращает true
2067 Цикл с условием — while (succeeded_)
2069   Вызывает InsertLocalMinimaIntoAEL(y)
2070   Объявляет — Active* e;
2071   Цикл с условием — while (PopHorz(e))
2071     Вызывает DoHorizontal(*e)
2072   Если (horz_joiners_)
2072     Вызывает ConvertHorzTrialsToJoins()
2073   Записывает в bot_y_ значение y
2074   Если (!PopScanline(y))
2074     Выходит из ближайшего цикла или switch — break;
2075   Вызывает DoIntersections(y)
2076   Вызывает DoTopOfScanbeam(y)
2077   Цикл с условием — while (PopHorz(e))
2077     Вызывает DoHorizontal(*e)
2079 Вызывает ProcessJoinerList()
2080 Возвращает succeeded_
```

<a id="sym-645853"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2084 · function

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & solution_closed)
```

AST · строки 2084–2092

```
2087 Вызывает solution_closed.clear()
2088 Если (ExecuteInternal(clip_type, fill_rule, false))
2089   Вызывает BuildPaths(solution_closed, nullptr)
2090 Вызывает CleanUp()
2091 Возвращает succeeded_
```

<a id="sym-645854"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2095 · function

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & solution_closed,Paths64 & solution_open)
```

AST · строки 2095–2104

```
2098 Вызывает solution_closed.clear()
2099 Вызывает solution_open.clear()
2100 Если (ExecuteInternal(clip_type, fill_rule, false))
2101   Вызывает BuildPaths(solution_closed, &solution_open)
2102 Вызывает CleanUp()
2103 Возвращает succeeded_
```

<a id="sym-645855"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2107 · function

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree)
```

AST · строки 2107–2115

```
2109 Объявляет — Paths64 dummy;
2110 Вызывает polytree.Clear()
2111 Если (ExecuteInternal(clip_type, fill_rule, true))
2112   Вызывает BuildTree(polytree, dummy)
2113 Вызывает CleanUp()
2114 Возвращает succeeded_
```

<a id="sym-645856"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2117 · function

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree,Paths64 & solution_open)
```

AST · строки 2117–2126

```
2120 Вызывает polytree.Clear()
2121 Вызывает solution_open.clear()
2122 Если (ExecuteInternal(clip_type, fill_rule, true))
2123   Вызывает BuildTree(polytree, solution_open)
2124 Вызывает CleanUp()
2125 Возвращает succeeded_
```

<a id="sym-645857"></a>

## Clipper2Lib::ClipperBase::DoIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2129 · function

```
void Clipper2Lib::ClipperBase::DoIntersections(const int64 top_y)
```

AST · строки 2129–2136

```
2131 Если (BuildIntersectList(top_y))
2133   Вызывает ProcessIntersectList()
2134   Вызывает intersect_nodes_.clear()
```

<a id="sym-645858"></a>

## Clipper2Lib::ClipperBase::AddNewIntersectNode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2138 · function

```
void Clipper2Lib::ClipperBase::AddNewIntersectNode(Active & e1,Active & e2,int64 top_y)
```

AST · строки 2138–2169

```
2140 Объявляет — Point64 pt = GetIntersectPoint(e1, e2);
2144 Если (pt.y > bot_y_)
2147   Записывает в pt.y значение bot_y_
2149   Если (abs(e1.dx) < abs(e2.dx))
2150     Записывает в pt.x значение TopX(e1, bot_y_)
2151   Иначе
2152     Записывает в pt.x значение TopX(e2, bot_y_)
2154 Иначе
2154   Если (pt.y < top_y)
2157     Записывает в pt.y значение top_y
2158     Если (e1.top.y == top_y)
2159       Записывает в pt.x значение e1.top.x
2160     Иначе
2160       Если (e2.top.y == top_y)
2161         Записывает в pt.x значение e2.top.x
2162       Иначе
2162         Если (abs(e1.dx) < abs(e2.dx))
2163           Записывает в pt.x значение e1.curr_x
2164         Иначе
2165           Записывает в pt.x значение e2.curr_x
2168 Вызывает intersect_nodes_.push_back(IntersectNode(&e1, &e2, pt))
```

<a id="sym-645859"></a>

## Clipper2Lib::ClipperBase::BuildIntersectList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2172 · function

```
bool Clipper2Lib::ClipperBase::BuildIntersectList(const int64 top_y)
```

AST · строки 2172–2228

```
2174 Если (!actives_ || !actives_->next_in_ael)
2174   Возвращает false
2178 Вызывает AdjustCurrXAndCopyToSEL(top_y)
2184 Объявляет — Active* left = sel_, * right, * l_end, * r_end, * curr_base, * tmp;
2186 Цикл с условием — while (left && left->jump)
2188   Объявляет — Active* prev_base = nullptr;
2189   Цикл с условием — while (left && left->jump)
2191     Записывает в curr_base значение left
2192     Записывает в right значение left->jump
2193     Записывает в l_end значение right
2194     Записывает в r_end значение right->jump
2195     Записывает в left->jump значение r_end
2196     Цикл с условием — while (left != l_end && right != r_end)
2198       Если (right->curr_x < left->curr_x)
2200         Записывает в tmp значение right->prev_in_sel
2201         Цикл — for (; ; )
2203           Вызывает AddNewIntersectNode(*tmp, *right, top_y)
2204           Если (tmp == left)
2204             Выходит из ближайшего цикла или switch — break;
2205           Записывает в tmp значение tmp->prev_in_sel
2208         Записывает в tmp значение right
2209         Записывает в right значение ExtractFromSEL(tmp)
2210         Записывает в l_end значение right
2211         Вызывает Insert1Before2InSEL(tmp, left)
2212         Если (left == curr_base)
2214           Записывает в curr_base значение tmp
2215           Записывает в curr_base->jump значение r_end
2216           Если (!prev_base)
2216             Записывает в sel_ значение curr_base
2217           Иначе
2217             Записывает в prev_base->jump значение curr_base
2220       Иначе
2220         Записывает в left значение left->next_in_sel
2222     Записывает в prev_base значение curr_base
2223     Записывает в left значение r_end
2225   Записывает в left значение sel_
2227 Возвращает intersect_nodes_.size() > 0
```

<a id="sym-645860"></a>

## Clipper2Lib::ClipperBase::ProcessIntersectList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2230 · function

```
void Clipper2Lib::ClipperBase::ProcessIntersectList()
```

AST · строки 2230–2270

```
2238 Вызывает std::sort(intersect_nodes_.begin(), intersect_nodes_.end(), IntersectListSort)
2242 Объявляет — std::vector<IntersectNode>::iterator node_iter, node_iter2;
2243 Цикл — for (node_iter = intersect_nodes_.begin(); node_iter != intersect_nodes_.end(); ++node_iter)
2246   Если (!EdgesAdjacentInAEL(*node_iter))
2248     Записывает в node_iter2 значение node_iter + 1
2249     Цикл с условием — while (!EdgesAdjacentInAEL(*node_iter2))
2249       Операция — ++node_iter2
2250     Вызывает std::swap(*node_iter, *node_iter2)
2253   Объявляет — IntersectNode& node = *node_iter;
2254   Вызывает IntersectEdges(*node.edge1, *node.edge2, node.pt)
2255   Вызывает SwapPositionsInAEL(*node.edge1, *node.edge2)
2257   Если (TestJoinWithPrev2(*node.edge2, node.pt))
2259     Объявляет — OutPt* op1 = AddOutPt(*node.edge2->prev_in_ael, node.pt);
2260     Объявляет — OutPt* op2 = AddOutPt(*node.edge2, node.pt);
2261     Если (op1 != op2)
2261       Вызывает AddJoin(op1, op2)
2263   Иначе
2263     Если (TestJoinWithNext2(*node.edge1, node.pt))
2265       Объявляет — OutPt* op1 = AddOutPt(*node.edge1, node.pt);
2266       Объявляет — OutPt* op2 = AddOutPt(*node.edge1->next_in_ael, node.pt);
2267       Если (op1 != op2)
2267         Вызывает AddJoin(op1, op2)
```

<a id="sym-645861"></a>

## Clipper2Lib::ClipperBase::SwapPositionsInAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2273 · function

```
void Clipper2Lib::ClipperBase::SwapPositionsInAEL(Active & e1,Active & e2)
```

AST · строки 2273–2285

```
2276 Объявляет — Active* next = e2.next_in_ael;
2277 Если (next)
2277   Записывает в next->prev_in_ael значение &e1
2278 Объявляет — Active* prev = e1.prev_in_ael;
2279 Если (prev)
2279   Записывает в prev->next_in_ael значение &e2
2280 Записывает в e2.prev_in_ael значение prev
2281 Записывает в e2.next_in_ael значение &e1
2282 Записывает в e1.prev_in_ael значение &e2
2283 Записывает в e1.next_in_ael значение next
2284 Если (!e2.prev_in_ael)
2284   Записывает в actives_ значение &e2
```

<a id="sym-645862"></a>

## Clipper2Lib::ClipperBase::ResetHorzDirection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2288 · function

```
bool Clipper2Lib::ClipperBase::ResetHorzDirection(const Active & horz,const Active * max_pair,int64 & horz_left,int64 & horz_right)
```

AST · строки 2288–2312

```
2291 Если (horz.bot.x == horz.top.x)
2294   Записывает в horz_left значение horz.curr_x
2295   Записывает в horz_right значение horz.curr_x
2296   Объявляет — Active* e = horz.next_in_ael;
2297   Цикл с условием — while (e && e != max_pair)
2297     Записывает в e значение e->next_in_ael
2298   Возвращает e != nullptr
2300 Иначе
2300   Если (horz.curr_x < horz.top.x)
2302     Записывает в horz_left значение horz.curr_x
2303     Записывает в horz_right значение horz.top.x
2304     Возвращает true
2306   Иначе
2308     Записывает в horz_left значение horz.top.x
2309     Записывает в horz_right значение horz.curr_x
2310     Возвращает false
```

<a id="sym-645863"></a>

## Clipper2Lib::HorzIsSpike

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2314 · function

```
bool Clipper2Lib::HorzIsSpike(const Active & horzEdge)
```

AST · строки 2314–2319

```
2316 Объявляет — Point64 nextPt = NextVertex(horzEdge)->pt;
2317 Возвращает (nextPt.y == horzEdge.bot.y) && (horzEdge.bot.x < horzEdge.top.x) != (horzEdge.top.x < nextPt.x)
```

<a id="sym-645864"></a>

## Clipper2Lib::TrimHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2321 · function

```
void Clipper2Lib::TrimHorz(Active & horzEdge,bool preserveCollinear)
```

AST · строки 2321–2341

```
2323 Объявляет — bool wasTrimmed = false;
2324 Объявляет — Point64 pt = NextVertex(horzEdge)->pt;
2325 Цикл с условием — while (pt.y == horzEdge.top.y)
2329   Если (preserveCollinear && ((pt.x < horzEdge.top.x) != (horzEdge.bot.x < horzEdge.top.x)))
2331     Выходит из ближайшего цикла или switch — break;
2333   Записывает в horzEdge.vertex_top значение NextVertex(horzEdge)
2334   Записывает в horzEdge.top значение pt
2335   Записывает в wasTrimmed значение true
2336   Если (IsMaxima(horzEdge))
2336     Выходит из ближайшего цикла или switch — break;
2337   Записывает в pt значение NextVertex(horzEdge)->pt
2340 Если (wasTrimmed)
2340   Вызывает SetDx(horzEdge)
```

<a id="sym-645865"></a>

## Clipper2Lib::ClipperBase::DoHorizontal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2344 · function

```
void Clipper2Lib::ClipperBase::DoHorizontal(Active & horz)
```

AST · строки 2344–2558

```
2360 Объявляет — Point64 pt;
2361 Объявляет — bool horzIsOpen = IsOpen(horz);
2362 Объявляет — int64 y = horz.bot.y;
2363 Объявляет — Vertex* vertex_max = nullptr;
2364 Объявляет — Active* max_pair = nullptr;
2366 Если (!horzIsOpen)
2368   Записывает в vertex_max значение GetCurrYMaximaVertex(horz)
2369   Если (vertex_max)
2371     Записывает в max_pair значение GetHorzMaximaPair(horz, vertex_max)
2374     Если (vertex_max != horz.vertex_top)
2375       Вызывает TrimHorz(horz, PreserveCollinear)
2379 Объявляет — int64 horz_left, horz_right;
2380 Объявляет — bool is_left_to_right = ResetHorzDirection(horz, max_pair, horz_left, horz_right);
2383 Если (IsHotEdge(horz))
2384   Вызывает AddOutPt(horz, Point64(horz.curr_x, y))
2386 Объявляет — OutPt* op;
2387 Цикл с условием — while (true) // loop through consec. horizontal edges
2389   Если (horzIsOpen && IsMaxima(horz) && !IsOpenEnd(horz))
2391     Записывает в vertex_max значение GetCurrYMaximaVertex(horz)
2392     Если (vertex_max)
2393       Записывает в max_pair значение GetHorzMaximaPair(horz, vertex_max)
2396   Объявляет — Active* e;
2397   Если (is_left_to_right)
2397     Записывает в e значение horz.next_in_ael
2398   Иначе
2398     Записывает в e значение horz.prev_in_ael
2400   Цикл с условием — while (e)
2403     Если (e == max_pair)
2405       Если (IsHotEdge(horz))
2407         Цикл с условием — while (horz.vertex_top != e->vertex_top)
2409           Вызывает AddOutPt(horz, horz.top)
2410           Вызывает UpdateEdgeIntoAEL(&horz)
2412         Записывает в op значение AddLocalMaxPoly(horz, *e, horz.top)
2413         Если (op && !IsOpen(horz) && op->pt == horz.top)
2414           Вызывает AddTrialHorzJoin(op)
2416       Вызывает DeleteFromAEL(*e)
2417       Вызывает DeleteFromAEL(horz)
2418       Завершает вызов без значения
2423     Если (vertex_max != horz.vertex_top || IsOpenEnd(horz))
2426       Если ((is_left_to_right && e->curr_x > horz_right) || (!is_left_to_right && e->curr_x < horz_left))
2427         Выходит из ближайшего цикла или switch — break;
2429       Если (e->curr_x == horz.top.x && !IsHorizontal(*e))
2431         Записывает в pt значение NextVertex(horz)->pt
2432         Если (is_left_to_right)
2435           Если (IsOpen(*e) && !IsSamePolyType(*e, horz) && !IsHotEdge(*e))
2437             Если (TopX(*e, pt.y) > pt.x)
2437               Выходит из ближайшего цикла или switch — break;
2440           Иначе
2440             Если (TopX(*e, pt.y) >= pt.x)
2440               Выходит из ближайшего цикла или switch — break;
2442         Иначе
2444           Если (IsOpen(*e) && !IsSamePolyType(*e, horz) && !IsHotEdge(*e))
2446             Если (TopX(*e, pt.y) < pt.x)
2446               Выходит из ближайшего цикла или switch — break;
2448           Иначе
2448             Если (TopX(*e, pt.y) <= pt.x)
2448               Выходит из ближайшего цикла или switch — break;
2453     Записывает в pt значение Point64(e->curr_x, horz.bot.y)
2455     Если (is_left_to_right)
2457       Записывает в op значение IntersectEdges(horz, *e, pt)
2458       Вызывает SwapPositionsInAEL(horz, *e)
2461       Если (IsHotEdge(horz) && op && !IsOpen(horz) && op->pt == pt)
2462         Вызывает AddTrialHorzJoin(op)
2464       Если (!IsHorizontal(*e) && TestJoinWithPrev1(*e))
2466         Записывает в op значение AddOutPt(*e->prev_in_ael, pt)
2467         Объявляет — OutPt* op2 = AddOutPt(*e, pt);
2468         Вызывает AddJoin(op, op2)
2471       Записывает в horz.curr_x значение e->curr_x
2472       Записывает в e значение horz.next_in_ael
2474     Иначе
2476       Записывает в op значение IntersectEdges(*e, horz, pt)
2477       Вызывает SwapPositionsInAEL(*e, horz)
2479       Если (IsHotEdge(horz) && op && !IsOpen(horz) && op->pt == pt)
2481         Вызывает AddTrialHorzJoin(op)
2483       Если (!IsHorizontal(*e) && TestJoinWithNext1(*e))
2485         Записывает в op значение AddOutPt(*e, pt)
2486         Объявляет — OutPt* op2 = AddOutPt(*e->next_in_ael, pt);
2487         Вызывает AddJoin(op, op2)
2490       Записывает в horz.curr_x значение e->curr_x
2491       Записывает в e значение horz.prev_in_ael
2496   Если (horzIsOpen && IsOpenEnd(horz))
2498     Если (IsHotEdge(horz))
2500       Вызывает AddOutPt(horz, horz.top)
2501       Если (IsFront(horz))
2502         Записывает в horz.outrec->front_edge значение nullptr
2503       Иначе
2504         Записывает в horz.outrec->back_edge значение nullptr
2505       Записывает в horz.outrec значение nullptr
2507     Вызывает DeleteFromAEL(horz)
2508     Завершает вызов без значения
2510   Иначе
2510     Если (NextVertex(horz)->pt.y != horz.top.y)
2511       Выходит из ближайшего цикла или switch — break;
2514   Если (IsHotEdge(horz))
2515     Вызывает AddOutPt(horz, horz.top)
2516   Вызывает UpdateEdgeIntoAEL(&horz)
2518   Если (PreserveCollinear && !horzIsOpen && HorzIsSpike(horz))
2519     Вызывает TrimHorz(horz, true)
2521   Записывает в is_left_to_right значение ResetHorzDirection(horz, max_pair, horz_left, horz_right)
2525 Если (IsHotEdge(horz))
2527   Записывает в op значение AddOutPt(horz, horz.top)
2528   Если (!IsOpen(horz))
2529     Вызывает AddTrialHorzJoin(op)
2531 Иначе
2532   Записывает в op значение nullptr
2534 Если ((horzIsOpen && !IsOpenEnd(horz)) || (!horzIsOpen && vertex_max != horz.vertex_top))
2537   Вызывает UpdateEdgeIntoAEL(&horz)
2538   Если (IsOpen(horz))
2538     Завершает вызов без значения
2540   Если (is_left_to_right && TestJoinWithNext1(horz))
2542     Объявляет — OutPt* op2 = AddOutPt(*horz.next_in_ael, horz.bot);
2543     Вызывает AddJoin(op, op2)
2545   Иначе
2545     Если (!is_left_to_right && TestJoinWithPrev1(horz))
2547       Объявляет — OutPt* op2 = AddOutPt(*horz.prev_in_ael, horz.bot);
2548       Вызывает AddJoin(op2, op)
2551 Иначе
2551   Если (IsHotEdge(horz))
2552     Вызывает AddLocalMaxPoly(horz, *max_pair, horz.top)
2553   Иначе
2555     Вызывает DeleteFromAEL(*max_pair)
2556     Вызывает DeleteFromAEL(horz)
```

<a id="sym-645866"></a>

## Clipper2Lib::ClipperBase::DoTopOfScanbeam

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2561 · function

```
void Clipper2Lib::ClipperBase::DoTopOfScanbeam(const int64 y)
```

AST · строки 2561–2590

```
2563 Записывает в sel_ значение nullptr
2564 Объявляет — Active* e = actives_;
2565 Цикл с условием — while (e)
2568   Если (e->top.y == y)
2570     Записывает в e->curr_x значение e->top.x
2571     Если (IsMaxima(*e))
2573       Записывает в e значение DoMaxima(*e)
2574       Переходит к следующей итерации — continue;
2576     Иначе
2579       Если (IsHotEdge(*e))
2579         Вызывает AddOutPt(*e, e->top)
2580       Вызывает UpdateEdgeIntoAEL(e)
2581       Если (IsHorizontal(*e))
2582         Вызывает PushHorz(*e)
2585   Иначе
2586     Записывает в e->curr_x значение TopX(*e, y)
2588   Записывает в e значение e->next_in_ael
```

<a id="sym-645867"></a>

## Clipper2Lib::ClipperBase::DoMaxima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2593 · function

```
Active * Clipper2Lib::ClipperBase::DoMaxima(Active & e)
```

AST · строки 2593–2646

```
2595 Объявляет — Active* next_e, * prev_e, * max_pair;
2596 Записывает в prev_e значение e.prev_in_ael
2597 Записывает в next_e значение e.next_in_ael
2598 Если (IsOpenEnd(e))
2600   Если (IsHotEdge(e))
2600     Вызывает AddOutPt(e, e.top)
2601   Если (!IsHorizontal(e))
2603     Если (IsHotEdge(e))
2605       Если (IsFront(e))
2606         Записывает в e.outrec->front_edge значение nullptr
2607       Иначе
2608         Записывает в e.outrec->back_edge значение nullptr
2609       Записывает в e.outrec значение nullptr
2611     Вызывает DeleteFromAEL(e)
2613   Возвращает next_e
2615 Иначе
2617   Записывает в max_pair значение GetMaximaPair(e)
2618   Если (!max_pair)
2618     Возвращает next_e
2623 Цикл с условием — while (next_e != max_pair)
2625   Вызывает IntersectEdges(e, *next_e, e.top)
2626   Вызывает SwapPositionsInAEL(e, *next_e)
2627   Записывает в next_e значение e.next_in_ael
2630 Если (IsOpen(e))
2632   Если (IsHotEdge(e))
2633     Вызывает AddLocalMaxPoly(e, *max_pair, e.top)
2634   Вызывает DeleteFromAEL(*max_pair)
2635   Вызывает DeleteFromAEL(e)
2636   Возвращает (prev_e ? prev_e->next_in_ael : actives_)
2640 Если (IsHotEdge(e))
2641   Вызывает AddLocalMaxPoly(e, *max_pair, e.top)
2643 Вызывает DeleteFromAEL(e)
2644 Вызывает DeleteFromAEL(*max_pair)
2645 Возвращает (prev_e ? prev_e->next_in_ael : actives_)
```

<a id="sym-645868"></a>

## Clipper2Lib::ClipperBase::SafeDeleteOutPtJoiners

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2649 · function

```
void Clipper2Lib::ClipperBase::SafeDeleteOutPtJoiners(OutPt * op)
```

AST · строки 2649–2670

```
2651 Объявляет — Joiner* joiner = op->joiner;
2652 Если (!joiner)
2652   Завершает вызов без значения
2654 Цикл с условием — while (joiner)
2656   Если (joiner->idx < 0)
2657     Вызывает DeleteTrialHorzJoin(op)
2658   Иначе
2658     Если (horz_joiners_)
2660       Если (OutPtInTrialHorzList(joiner->op1))
2661         Вызывает DeleteTrialHorzJoin(joiner->op1)
2662       Если (OutPtInTrialHorzList(joiner->op2))
2663         Вызывает DeleteTrialHorzJoin(joiner->op2)
2664       Вызывает DeleteJoin(joiner)
2666     Иначе
2667       Вызывает DeleteJoin(joiner)
2668   Записывает в joiner значение op->joiner
```

<a id="sym-645869"></a>

## Clipper2Lib::ClipperBase::GetHorzTrialParent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2673 · function

```
Joiner * Clipper2Lib::ClipperBase::GetHorzTrialParent(const OutPt * op)
```

AST · строки 2673–2690

```
2675 Объявляет — Joiner* joiner = op->joiner;
2676 Цикл с условием — while (joiner)
2678   Если (joiner->op1 == op)
2680     Если (joiner->next1 && joiner->next1->idx < 0)
2680       Возвращает joiner
2681     Иначе
2681       Записывает в joiner значение joiner->next1
2683   Иначе
2685     Если (joiner->next2 && joiner->next2->idx < 0)
2685       Возвращает joiner
2686     Иначе
2686       Записывает в joiner значение joiner->next1
2689 Возвращает joiner
```

<a id="sym-645870"></a>

## Clipper2Lib::ClipperBase::OutPtInTrialHorzList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2693 · function

```
bool Clipper2Lib::ClipperBase::OutPtInTrialHorzList(OutPt * op)
```

AST · строки 2693–2696

```
2695 Возвращает op->joiner && ((op->joiner->idx < 0) || GetHorzTrialParent(op))
```

<a id="sym-645871"></a>

## Clipper2Lib::ClipperBase::AddTrialHorzJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2699 · function

```
void Clipper2Lib::ClipperBase::AddTrialHorzJoin(OutPt * op)
```

AST · строки 2699–2704

```
2702 Если (!op->outrec->is_open && !OutPtInTrialHorzList(op))
2703   Записывает в horz_joiners_ значение new Joiner(op, nullptr, horz_joiners_)
```

<a id="sym-645872"></a>

## Clipper2Lib::FindTrialJoinParent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2707 · function

```
Joiner * Clipper2Lib::FindTrialJoinParent(Joiner * & joiner,const OutPt * op)
```

AST · строки 2707–2732

```
2709 Объявляет — Joiner* parent = joiner;
2710 Цикл с условием — while (parent)
2712   Если (op == parent->op1)
2714     Если (parent->next1 && parent->next1->idx < 0)
2716       Записывает в joiner значение parent->next1
2717       Возвращает parent
2719     Записывает в parent значение parent->next1
2721   Иначе
2723     Если (parent->next2 && parent->next2->idx < 0)
2725       Записывает в joiner значение parent->next2
2726       Возвращает parent
2728     Записывает в parent значение parent->next2
2731 Возвращает nullptr
```

<a id="sym-645873"></a>

## Clipper2Lib::ClipperBase::DeleteTrialHorzJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2735 · function

```
void Clipper2Lib::ClipperBase::DeleteTrialHorzJoin(OutPt * op)
```

AST · строки 2735–2783

```
2737 Если (!horz_joiners_)
2737   Завершает вызов без значения
2739 Объявляет — Joiner* joiner = op->joiner;
2740 Объявляет — Joiner* parentH, * parentOp = nullptr;
2741 Цикл с условием — while (joiner)
2743   Если (joiner->idx < 0)
2746     Если (joiner == horz_joiners_)
2747       Записывает в horz_joiners_ значение joiner->nextH
2748     Иначе
2750       Записывает в parentH значение horz_joiners_
2751       Цикл с условием — while (parentH->nextH != joiner)
2752         Записывает в parentH значение parentH->nextH
2753       Записывает в parentH->nextH значение joiner->nextH
2757     Если (!parentOp)
2760       Записывает в op->joiner значение joiner->next1
2761       Операция — delete joiner
2762       Записывает в joiner значение op->joiner
2764     Иначе
2767       Если (op == parentOp->op1)
2768         Записывает в parentOp->next1 значение joiner->next1
2769       Иначе
2770         Записывает в parentOp->next2 значение joiner->next1
2771       Операция — delete joiner
2772       Записывает в joiner значение parentOp
2775   Иначе
2778     Записывает в parentOp значение FindTrialJoinParent(joiner, op)
2779     Если (!parentOp)
2779       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-645874"></a>

## Clipper2Lib::GetHorzExtendedHorzSeg

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2786 · function

```
bool Clipper2Lib::GetHorzExtendedHorzSeg(OutPt * & op,OutPt * & op2)
```

AST · строки 2786–2806

```
2788 Объявляет — OutRec* outrec = GetRealOutRec(op->outrec);
2789 Записывает в op2 значение op
2790 Если (outrec->front_edge)
2792   Цикл с условием — while (op->prev != outrec->pts && op->prev->pt.y == op->pt.y)
2793     Записывает в op значение op->prev
2794   Цикл с условием — while (op2 != outrec->pts && op2->next->pt.y == op2->pt.y)
2795     Записывает в op2 значение op2->next
2796   Возвращает op2 != op
2798 Иначе
2800   Цикл с условием — while (op->prev != op2 && op->prev->pt.y == op->pt.y)
2801     Записывает в op значение op->prev
2802   Цикл с условием — while (op2->next != op && op2->next->pt.y == op2->pt.y)
2803     Записывает в op2 значение op2->next
2804   Возвращает op2 != op && op2->next != op
```

<a id="sym-645875"></a>

## Clipper2Lib::HorzEdgesOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2809 · function

```
bool Clipper2Lib::HorzEdgesOverlap(int64 x1a,int64 x1b,int64 x2a,int64 x2b)
```

AST · строки 2809–2828

```
2811 Объявляет — const int64 minOverlap = 2;
2812 Если (x1a > x1b + minOverlap)
2814   Если (x2a > x2b + minOverlap)
2815     Возвращает !((x1a <= x2b) || (x2a <= x1b))
2816   Иначе
2817     Возвращает !((x1a <= x2a) || (x2b <= x1b))
2819 Иначе
2819   Если (x1b > x1a + minOverlap)
2821     Если (x2a > x2b + minOverlap)
2822       Возвращает !((x1b <= x2b) || (x2a <= x1a))
2823     Иначе
2824       Возвращает !((x1b <= x2a) || (x2b <= x1a))
2826   Иначе
2827     Возвращает false
```

<a id="sym-645876"></a>

## Clipper2Lib::ValueBetween

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2831 · function

```
bool Clipper2Lib::ValueBetween(int64 val,int64 end1,int64 end2)
```

AST · строки 2831–2836

```
2834 Возвращает ((val != end1) == (val != end2)) && ((val > end1) == (val < end2))
```

<a id="sym-645877"></a>

## Clipper2Lib::ValueEqualOrBetween

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2839 · function

```
bool Clipper2Lib::ValueEqualOrBetween(int64 val,int64 end1,int64 end2)
```

AST · строки 2839–2842

```
2841 Возвращает (val == end1) || (val == end2) || ((val > end1) == (val < end2))
```

<a id="sym-645878"></a>

## Clipper2Lib::PointBetween

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2845 · function

```
bool Clipper2Lib::PointBetween(Point64 pt,Point64 corner1,Point64 corner2)
```

AST · строки 2845–2850

```
2848 Возвращает ValueEqualOrBetween(pt.x, corner1.x, corner2.x) && ValueEqualOrBetween(pt.y, corner1.y, corner2.y)
```

<a id="sym-645879"></a>

## Clipper2Lib::FindJoinParent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2853 · function

```
Joiner * Clipper2Lib::FindJoinParent(const Joiner * joiner,OutPt * op)
```

AST · строки 2853–2869

```
2855 Объявляет — Joiner* result = op->joiner;
2856 Цикл — for (; ; )
2858   Если (op == result->op1)
2860     Если (result->next1 == joiner)
2860       Возвращает result
2861     Иначе
2861       Записывает в result значение result->next1
2863   Иначе
2865     Если (result->next2 == joiner)
2865       Возвращает result
2866     Иначе
2866       Записывает в result значение result->next2
```

<a id="sym-645880"></a>

## Clipper2Lib::ClipperBase::ConvertHorzTrialsToJoins

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2872 · function

```
void Clipper2Lib::ClipperBase::ConvertHorzTrialsToJoins()
```

AST · строки 2872–2933

```
2874 Цикл с условием — while (horz_joiners_)
2876   Объявляет — Joiner* joiner = horz_joiners_;
2877   Записывает в horz_joiners_ значение horz_joiners_->nextH
2878   Объявляет — OutPt* op1a = joiner->op1;
2879   Если (op1a->joiner == joiner)
2881     Записывает в op1a->joiner значение joiner->next1
2883   Иначе
2885     Объявляет — Joiner* joinerParent = FindJoinParent(joiner, op1a);
2886     Если (joinerParent->op1 == op1a)
2887       Записывает в joinerParent->next1 значение joiner->next1
2888     Иначе
2889       Записывает в joinerParent->next2 значение joiner->next1
2891   Операция — delete joiner
2893   Объявляет — OutPt* op1b;
2894   Если (!GetHorzExtendedHorzSeg(op1a, op1b))
2896     Вызывает CleanCollinear(op1a->outrec)
2897     Переходит к следующей итерации — continue;
2900   Объявляет — bool joined = false;
2901   Записывает в joiner значение horz_joiners_
2902   Цикл с условием — while (joiner)
2904     Объявляет — OutPt* op2a = joiner->op1, * op2b;
2905     Если (GetHorzExtendedHorzSeg(op2a, op2b) && HorzEdgesOverlap(op1a->pt.x, op1b->pt.x, op2a->pt.x, op2b->pt.x))
2909       Записывает в joined значение true
2910       Если (op1a->pt == op2b->pt)
2911         Вызывает AddJoin(op1a, op2b)
2912       Иначе
2912         Если (op1b->pt == op2a->pt)
2913           Вызывает AddJoin(op1b, op2a)
2914         Иначе
2914           Если (op1a->pt == op2a->pt)
2915             Вызывает AddJoin(op1a, op2a)
2916           Иначе
2916             Если (op1b->pt == op2b->pt)
2917               Вызывает AddJoin(op1b, op2b)
2918             Иначе
2918               Если (ValueBetween(op1a->pt.x, op2a->pt.x, op2b->pt.x))
2919                 Вызывает AddJoin(op1a, InsertOp(op1a->pt, op2a))
2920               Иначе
2920                 Если (ValueBetween(op1b->pt.x, op2a->pt.x, op2b->pt.x))
2921                   Вызывает AddJoin(op1b, InsertOp(op1b->pt, op2a))
2922                 Иначе
2922                   Если (ValueBetween(op2a->pt.x, op1a->pt.x, op1b->pt.x))
2923                     Вызывает AddJoin(op2a, InsertOp(op2a->pt, op1a))
2924                   Иначе
2924                     Если (ValueBetween(op2b->pt.x, op1a->pt.x, op1b->pt.x))
2925                       Вызывает AddJoin(op2b, InsertOp(op2b->pt, op1a))
2926       Выходит из ближайшего цикла или switch — break;
2928     Записывает в joiner значение joiner->nextH
2930   Если (!joined)
2931     Вызывает CleanCollinear(op1a->outrec)
```

<a id="sym-645881"></a>

## Clipper2Lib::ClipperBase::AddJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2936 · function

```
void Clipper2Lib::ClipperBase::AddJoin(OutPt * op1,OutPt * op2)
```

AST · строки 2936–2947

```
2938 Если ((op1->outrec == op2->outrec) && ((op1 == op2) || //unless op1.next or op1.prev crosses the start-end divide //don't waste time trying to join adjacent vertices ((op1->next == op2) && (op1 != op1->outrec->pts)) || ((op2->next == op1) && (op2 != op1->outrec->pts))))
2942   Завершает вызов без значения
2944 Объявляет — Joiner* j = new Joiner(op1, op2, nullptr);
2945 Записывает в j->idx значение static_cast<int>(joiner_list_.size())
2946 Вызывает joiner_list_.push_back(j)
```

<a id="sym-645882"></a>

## Clipper2Lib::ClipperBase::DeleteJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2950 · function

```
void Clipper2Lib::ClipperBase::DeleteJoin(Joiner * joiner)
```

AST · строки 2950–2981

```
2954 Объявляет — OutPt* op1 = joiner->op1, * op2 = joiner->op2;
2956 Объявляет — Joiner* parent_joiner;
2957 Если (op1->joiner != joiner)
2959   Записывает в parent_joiner значение FindJoinParent(joiner, op1)
2960   Если (parent_joiner->op1 == op1)
2961     Записывает в parent_joiner->next1 значение joiner->next1
2962   Иначе
2963     Записывает в parent_joiner->next2 значение joiner->next1
2965 Иначе
2966   Записывает в op1->joiner значение joiner->next1
2968 Если (op2->joiner != joiner)
2970   Записывает в parent_joiner значение FindJoinParent(joiner, op2)
2971   Если (parent_joiner->op1 == op2)
2972     Записывает в parent_joiner->next1 значение joiner->next2
2973   Иначе
2974     Записывает в parent_joiner->next2 значение joiner->next2
2976 Иначе
2977   Записывает в op2->joiner значение joiner->next2
2979 Записывает в joiner_list_[joiner->idx] значение nullptr
2980 Операция — delete joiner
```

<a id="sym-645883"></a>

## Clipper2Lib::ClipperBase::ProcessJoinerList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 2984 · function

```
void Clipper2Lib::ClipperBase::ProcessJoinerList()
```

AST · строки 2984–3003

```
2986 Перебор — for (Joiner* j : joiner_list_)
2988   Если (!j)
2990     Переходит к следующей итерации — continue;
2992   Иначе
2992     Если (!succeeded_)
2994       Операция — delete j
2996     Иначе
2998       Объявляет — OutRec* outrec = ProcessJoin(j);
2999       Вызывает CleanCollinear(outrec)
3002 Вызывает joiner_list_.resize(0)
```

<a id="sym-645884"></a>

## Clipper2Lib::CheckDisposeAdjacent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3006 · function

```
bool Clipper2Lib::CheckDisposeAdjacent(OutPt * & op,const OutPt * guard,OutRec & outRec)
```

AST · строки 3006–3035

```
3008 Объявляет — bool result = false;
3009 Цикл с условием — while (op->prev != op)
3011   Если (op->pt == op->prev->pt && op != guard && op->prev->joiner && !op->joiner)
3014     Если (op == outRec.pts)
3014       Записывает в outRec.pts значение op->prev
3015     Записывает в op значение DisposeOutPt(op)
3016     Записывает в op значение op->prev
3018   Иначе
3019     Выходит из ближайшего цикла или switch — break;
3022 Цикл с условием — while (op->next != op)
3024   Если (op->pt == op->next->pt && op != guard && op->next->joiner && !op->joiner)
3027     Если (op == outRec.pts)
3027       Записывает в outRec.pts значение op->prev
3028     Записывает в op значение DisposeOutPt(op)
3029     Записывает в op значение op->prev
3031   Иначе
3032     Выходит из ближайшего цикла или switch — break;
3034 Возвращает result
```

<a id="sym-645885"></a>

## Clipper2Lib::IsValidPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3038 · function

```
bool Clipper2Lib::IsValidPath(OutPt * op)
```

AST · строки 3038–3041

```
3040 Возвращает (op && op->next != op)
```

<a id="sym-645886"></a>

## Clipper2Lib::CollinearSegsOverlap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3044 · function

```
bool Clipper2Lib::CollinearSegsOverlap(const Point64 & seg1a,const Point64 & seg1b,const Point64 & seg2a,const Point64 & seg2b)
```

AST · строки 3044–3102

```
3048 Если (seg1a.x == seg1b.x)
3050   Если (seg2a.x != seg1a.x || seg2a.x != seg2b.x)
3050     Возвращает false
3052 Иначе
3052   Если (seg1a.x < seg1b.x)
3054     Если (seg2a.x < seg2b.x)
3056       Если (seg2a.x >= seg1b.x || seg2b.x <= seg1a.x)
3056         Возвращает false
3058     Иначе
3060       Если (seg2b.x >= seg1b.x || seg2a.x <= seg1a.x)
3060         Возвращает false
3063   Иначе
3065     Если (seg2a.x < seg2b.x)
3067       Если (seg2a.x >= seg1a.x || seg2b.x <= seg1b.x)
3067         Возвращает false
3069     Иначе
3071       Если (seg2b.x >= seg1a.x || seg2a.x <= seg1b.x)
3071         Возвращает false
3075 Если (seg1a.y == seg1b.y)
3077   Если (seg2a.y != seg1a.y || seg2a.y != seg2b.y)
3077     Возвращает false
3079 Иначе
3079   Если (seg1a.y < seg1b.y)
3081     Если (seg2a.y < seg2b.y)
3083       Если (seg2a.y >= seg1b.y || seg2b.y <= seg1a.y)
3083         Возвращает false
3085     Иначе
3087       Если (seg2b.y >= seg1b.y || seg2a.y <= seg1a.y)
3087         Возвращает false
3090   Иначе
3092     Если (seg2a.y < seg2b.y)
3094       Если (seg2a.y >= seg1a.y || seg2b.y <= seg1b.y)
3094         Возвращает false
3096     Иначе
3098       Если (seg2b.y >= seg1a.y || seg2a.y <= seg1b.y)
3098         Возвращает false
3101 Возвращает true
```

<a id="sym-645887"></a>

## Clipper2Lib::ClipperBase::ProcessJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3104 · function

```
OutRec * Clipper2Lib::ClipperBase::ProcessJoin(Joiner * joiner)
```

AST · строки 3104–3312

```
3106 Объявляет — OutPt* op1 = joiner->op1, * op2 = joiner->op2;
3107 Объявляет — OutRec* or1 = GetRealOutRec(op1->outrec);
3108 Объявляет — OutRec* or2 = GetRealOutRec(op2->outrec);
3109 Вызывает DeleteJoin(joiner)
3111 Если (or2->pts == nullptr)
3111   Возвращает or1
3112 Иначе
3112   Если (!IsValidClosedPath(op2))
3114     Вызывает SafeDisposeOutPts(op2)
3115     Возвращает or1
3117   Иначе
3117     Если ((or1->pts == nullptr) || !IsValidClosedPath(op1))
3119       Вызывает SafeDisposeOutPts(op1)
3120       Возвращает or2
3122     Иначе
3122       Если (or1 == or2 && ((op1 == op2) || (op1->next == op2) || (op1->prev == op2)))
3123         Возвращает or1
3125 Вызывает CheckDisposeAdjacent(op1, op2, *or1)
3126 Вызывает CheckDisposeAdjacent(op2, op1, *or2)
3127 Если (op1->next == op2 || op2->next == op1)
3127   Возвращает or1
3128 Объявляет — OutRec* result = or1;
3130 Цикл — for (; ; )
3132   Если (!IsValidPath(op1) || !IsValidPath(op2) || (or1 == or2 && (op1->prev == op2 || op1->next == op2)))
3133     Возвращает or1
3135   Если (op1->prev->pt == op2->next->pt || ((CrossProduct(op1->prev->pt, op1->pt, op2->next->pt) == 0) && CollinearSegsOverlap(op1->prev->pt, op1->pt, op2->pt, op2->next->pt)))
3139     Если (or1 == or2)
3144       Если (op1->prev->pt != op2->next->pt)
3146         Если (PointBetween(op1->prev->pt, op2->pt, op2->next->pt))
3147           Записывает в op2->next значение InsertOp(op1->prev->pt, op2)
3148         Иначе
3149           Записывает в op1->prev значение InsertOp(op2->next->pt, op1->prev)
3155       Объявляет — OutPt* opA = op1->prev, * opB = op2->next;
3156       Записывает в opA->next значение opB
3157       Записывает в opB->prev значение opA
3158       Записывает в op1->prev значение op2
3159       Записывает в op2->next значение op1
3160       Вызывает CompleteSplit(op1, opA, *or1)
3162     Иначе
3165       Объявляет — OutPt* opA = op1->prev, * opB = op2->next;
3166       Записывает в opA->next значение opB
3167       Записывает в opB->prev значение opA
3168       Записывает в op1->prev значение op2
3169       Записывает в op2->next значение op1
3174       Если (or1->idx < or2->idx)
3176         Записывает в or1->pts значение op1
3177         Записывает в or2->pts значение nullptr
3178         Если (or1->owner && (!or2->owner || or2->owner->idx < or1->owner->idx))
3180           Записывает в or1->owner значение or2->owner
3181         Записывает в or2->owner значение or1
3183       Иначе
3185         Записывает в result значение or2
3186         Записывает в or2->pts значение op1
3187         Записывает в or1->pts значение nullptr
3188         Если (or2->owner && (!or1->owner || or1->owner->idx < or2->owner->idx))
3190           Записывает в or2->owner значение or1->owner
3191         Записывает в or1->owner значение or2
3194     Выходит из ближайшего цикла или switch — break;
3196   Иначе
3196     Если (op1->next->pt == op2->prev->pt || ((CrossProduct(op1->next->pt, op2->pt, op2->prev->pt) == 0) && CollinearSegsOverlap(op1->next->pt, op1->pt, op2->pt, op2->prev->pt)))
3200       Если (or1 == or2)
3205         Если (op2->prev->pt != op1->next->pt)
3207           Если (PointBetween(op2->prev->pt, op1->pt, op1->next->pt))
3208             Записывает в op1->next значение InsertOp(op2->prev->pt, op1)
3209           Иначе
3210             Записывает в op2->prev значение InsertOp(op1->next->pt, op2->prev)
3216         Объявляет — OutPt* opA = op2->prev, * opB = op1->next;
3217         Записывает в opA->next значение opB
3218         Записывает в opB->prev значение opA
3219         Записывает в op2->prev значение op1
3220         Записывает в op1->next значение op2
3221         Вызывает CompleteSplit(op1, opA, *or1)
3223       Иначе
3226         Объявляет — OutPt* opA = op1->next, * opB = op2->prev;
3227         Записывает в opA->prev значение opB
3228         Записывает в opB->next значение opA
3229         Записывает в op1->next значение op2
3230         Записывает в op2->prev значение op1
3235         Если (or1->idx < or2->idx)
3237           Записывает в or1->pts значение op1
3238           Записывает в or2->pts значение nullptr
3239           Если (or1->owner && (!or2->owner || or2->owner->idx < or1->owner->idx))
3241             Записывает в or1->owner значение or2->owner
3242           Записывает в or2->owner значение or1
3244         Иначе
3246           Записывает в result значение or2
3247           Записывает в or2->pts значение op1
3248           Записывает в or1->pts значение nullptr
3249           Если (or2->owner && (!or1->owner || or1->owner->idx < or2->owner->idx))
3251             Записывает в or2->owner значение or1->owner
3252           Записывает в or1->owner значение or2
3255       Выходит из ближайшего цикла или switch — break;
3257     Иначе
3257       Если (PointBetween(op1->next->pt, op2->pt, op2->prev->pt) && DistanceFromLineSqrd(op1->next->pt, op2->pt, op2->prev->pt) < 2.01)
3260         Вызывает InsertOp(op1->next->pt, op2->prev)
3261         Переходит к следующей итерации — continue;
3263       Иначе
3263         Если (PointBetween(op2->next->pt, op1->pt, op1->prev->pt) && DistanceFromLineSqrd(op2->next->pt, op1->pt, op1->prev->pt) < 2.01)
3266           Вызывает InsertOp(op2->next->pt, op1->prev)
3267           Переходит к следующей итерации — continue;
3269         Иначе
3269           Если (PointBetween(op1->prev->pt, op2->pt, op2->next->pt) && DistanceFromLineSqrd(op1->prev->pt, op2->pt, op2->next->pt) < 2.01)
3272             Вызывает InsertOp(op1->prev->pt, op2)
3273             Переходит к следующей итерации — continue;
3275           Иначе
3275             Если (PointBetween(op2->prev->pt, op1->pt, op1->next->pt) && DistanceFromLineSqrd(op2->prev->pt, op1->pt, op1->next->pt) < 2.01)
3278               Вызывает InsertOp(op2->prev->pt, op1)
3279               Переходит к следующей итерации — continue;
3283   Если (CheckDisposeAdjacent(op1, op2, *or1))
3283     Переходит к следующей итерации — continue;
3284   Иначе
3284     Если (CheckDisposeAdjacent(op2, op1, *or1))
3284       Переходит к следующей итерации — continue;
3285     Иначе
3285       Если (op1->prev->pt != op2->next->pt && (DistanceSqr(op1->prev->pt, op2->next->pt) < 2.01))
3288         Записывает в op1->prev->pt значение op2->next->pt
3289         Переходит к следующей итерации — continue;
3291       Иначе
3291         Если (op1->next->pt != op2->prev->pt && (DistanceSqr(op1->next->pt, op2->prev->pt) < 2.01))
3294           Записывает в op2->prev->pt значение op1->next->pt
3295           Переходит к следующей итерации — continue;
3297         Иначе
3301           Записывает в or1->pts значение op1
3302           Если (or2 != or1)
3304             Записывает в or2->pts значение op2
3305             Вызывает CleanCollinear(or2)
3307           Выходит из ближайшего цикла или switch — break;
3310 Возвращает result
```

<a id="sym-645888"></a>

## Clipper2Lib::BuildPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3315 · function

```
bool Clipper2Lib::BuildPath(OutPt * op,bool reverse,bool isOpen,Path64 & path)
```

AST · строки 3315–3347

```
3317 Если (op->next == op || (!isOpen && op->next == op->prev))
3317   Возвращает false
3318 Вызывает path.resize(0)
3319 Объявляет — Point64 lastPt;
3320 Объявляет — OutPt* op2;
3321 Если (reverse)
3323   Записывает в lastPt значение op->pt
3324   Записывает в op2 значение op->prev
3326 Иначе
3328   Записывает в op значение op->next
3329   Записывает в lastPt значение op->pt
3330   Записывает в op2 значение op->next
3332 Вызывает path.push_back(lastPt)
3334 Цикл с условием — while (op2 != op)
3336   Если (op2->pt != lastPt)
3338     Записывает в lastPt значение op2->pt
3339     Вызывает path.push_back(lastPt)
3341   Если (reverse)
3342     Записывает в op2 значение op2->prev
3343   Иначе
3344     Записывает в op2 значение op2->next
3346 Возвращает true
```

<a id="sym-645889"></a>

## Clipper2Lib::ClipperBase::BuildPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3350 · function

```
void Clipper2Lib::ClipperBase::BuildPaths(Paths64 & solutionClosed,Paths64 * solutionOpen)
```

AST · строки 3350–3377

```
3352 Вызывает solutionClosed.resize(0)
3353 Вызывает solutionClosed.reserve(outrec_list_.size())
3354 Если (solutionOpen)
3356   Вызывает solutionOpen->resize(0)
3357   Вызывает solutionOpen->reserve(outrec_list_.size())
3360 Перебор — for (OutRec* outrec : outrec_list_)
3362   Если (outrec->pts == nullptr)
3362     Переходит к следующей итерации — continue;
3364   Объявляет — Path64 path;
3365   Если (solutionOpen && outrec->is_open)
3367     Если (BuildPath(outrec->pts, ReverseSolution, true, path))
3368       Вызывает solutionOpen->emplace_back(std::move(path))
3370   Иначе
3373     Если (BuildPath(outrec->pts, ReverseSolution, false, path))
3374       Вызывает solutionClosed.emplace_back(std::move(path))
```

<a id="sym-645890"></a>

## Clipper2Lib::Path1InsidePath2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3380 · function

```
bool Clipper2Lib::Path1InsidePath2(const OutRec * or1,const OutRec * or2)
```

AST · строки 3380–3394

```
3382 Объявляет — PointInPolygonResult result = PointInPolygonResult::IsOn;
3383 Объявляет — OutPt* op = or1->pts;
3384 Тело цикла — do
3386   Записывает в result значение PointInPolygon(op->pt, or2->path)
3387   Если (result != PointInPolygonResult::IsOn)
3387     Выходит из ближайшего цикла или switch — break;
3388   Записывает в op значение op->next
3384 Условие продолжения — (op != or1->pts)
3390 Если (result == PointInPolygonResult::IsOn)
3391   Возвращает Area(op) < Area(or2->pts)
3392 Иначе
3393   Возвращает result == PointInPolygonResult::IsInside
```

<a id="sym-645891"></a>

## Clipper2Lib::GetBounds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3396 · function

```
Rect64 Clipper2Lib::GetBounds(const Path64 & path)
```

AST · строки 3396–3408

```
3398 Если (path.empty())
3398   Возвращает Rect64()
3399 Объявляет — Rect64 result = invalid_rect;
3400 Перебор — for(const Point64& pt : path)
3402   Если (pt.x < result.left)
3402     Записывает в result.left значение pt.x
3403   Если (pt.x > result.right)
3403     Записывает в result.right значение pt.x
3404   Если (pt.y < result.top)
3404     Записывает в result.top значение pt.y
3405   Если (pt.y > result.bottom)
3405     Записывает в result.bottom значение pt.y
3407 Возвращает result
```

<a id="sym-645892"></a>

## Clipper2Lib::ClipperBase::DeepCheckOwner

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3411 · function

```
bool Clipper2Lib::ClipperBase::DeepCheckOwner(OutRec * outrec,OutRec * owner)
```

AST · строки 3411–3454

```
3413 Если (owner->bounds.IsEmpty())
3413   Записывает в owner->bounds значение GetBounds(owner->path)
3414 Объявляет — bool is_inside_owner_bounds = owner->bounds.Contains(outrec->bounds);
3420 Если (owner->splits)
3422   Перебор — for (OutRec* split : *owner->splits)
3424     Записывает в split значение GetRealOutRec(split)
3425     Если (!split || split->idx <= owner->idx || split == outrec)
3425       Переходит к следующей итерации — continue;
3427     Если (split->splits && DeepCheckOwner(outrec, split))
3427       Возвращает true
3429     Если (!split->path.size())
3430       Вызывает BuildPath(split->pts, ReverseSolution, false, split->path)
3431     Если (split->bounds.IsEmpty())
3431       Записывает в split->bounds значение GetBounds(split->path)
3433     Если (split->bounds.Contains(outrec->bounds) && Path1InsidePath2(outrec, split))
3436       Записывает в outrec->owner значение split
3437       Возвращает true
3443 Если (owner != outrec->owner)
3443   Возвращает false
3445 Цикл — for (;;)
3447   Если (is_inside_owner_bounds && Path1InsidePath2(outrec, outrec->owner))
3448     Возвращает true
3450   Записывает в outrec->owner значение outrec->owner->owner
3451   Если (!outrec->owner)
3451     Возвращает true
3452   Записывает в is_inside_owner_bounds значение outrec->owner->bounds.Contains(outrec->bounds)
```

<a id="sym-645893"></a>

## Clipper2Lib::ClipperBase::BuildTree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3457 · function

```
void Clipper2Lib::ClipperBase::BuildTree(PolyPath64 & polytree,Paths64 & open_paths)
```

AST · строки 3457–3505

```
3459 Вызывает polytree.Clear()
3460 Вызывает open_paths.resize(0)
3461 Если (has_open_paths_)
3462   Вызывает open_paths.reserve(outrec_list_.size())
3464 Перебор — for (OutRec* outrec : outrec_list_)
3466   Если (!outrec || !outrec->pts)
3466     Переходит к следующей итерации — continue;
3467   Если (outrec->is_open)
3469     Объявляет — Path64 path;
3470     Если (BuildPath(outrec->pts, ReverseSolution, true, path))
3471       Вызывает open_paths.push_back(path)
3472     Переходит к следующей итерации — continue;
3475   Если (!BuildPath(outrec->pts, ReverseSolution, false, outrec->path))
3476     Переходит к следующей итерации — continue;
3477   Если (outrec->bounds.IsEmpty())
3477     Записывает в outrec->bounds значение GetBounds(outrec->path)
3478   Записывает в outrec->owner значение GetRealOutRec(outrec->owner)
3479   Если (outrec->owner)
3479     Вызывает DeepCheckOwner(outrec, outrec->owner)
3483   Если (outrec->owner && outrec->idx < outrec->owner->idx)
3485     Объявляет — OutRec* tmp = outrec->owner;
3486     Записывает в outrec_list_[outrec->owner->idx] значение outrec
3487     Записывает в outrec_list_[outrec->idx] значение tmp
3488     Объявляет — size_t tmp_idx = outrec->idx;
3489     Записывает в outrec->idx значение tmp->idx
3490     Записывает в tmp->idx значение tmp_idx
3491     Записывает в outrec значение tmp
3492     Записывает в outrec->owner значение GetRealOutRec(outrec->owner)
3493     Вызывает BuildPath(outrec->pts, ReverseSolution, false, outrec->path)
3494     Если (outrec->bounds.IsEmpty())
3494       Записывает в outrec->bounds значение GetBounds(outrec->path)
3495     Если (outrec->owner)
3495       Вызывает DeepCheckOwner(outrec, outrec->owner)
3498   Объявляет — PolyPath64* owner_polypath;
3499   Если (outrec->owner && outrec->owner->polypath)
3500     Записывает в owner_polypath значение outrec->owner->polypath
3501   Иначе
3502     Записывает в owner_polypath значение &polytree
3503   Записывает в outrec->polypath значение owner_polypath->AddChild(outrec->path)
```

<a id="sym-645894"></a>

## Clipper2Lib::PolyPath64ToPolyPathD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3507 · function

```
void Clipper2Lib::PolyPath64ToPolyPathD(const PolyPath64 & polypath,PolyPathD & result)
```

AST · строки 3507–3515

```
3509 Перебор — for (auto child : polypath)
3511   Объявляет — PolyPathD* res_child = result.AddChild( Path64ToPathD(child->Polygon()));
3513   Вызывает PolyPath64ToPolyPathD(*child, *res_child)
```

<a id="sym-645895"></a>

## Clipper2Lib::Polytree64ToPolytreeD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.cpp, строка 3517 · function

```
void Clipper2Lib::Polytree64ToPolytreeD(const PolyPath64 & polytree,PolyPathD & result)
```

AST · строки 3517–3521

```
3519 Вызывает result.Clear()
3520 Вызывает PolyPath64ToPolyPathD(polytree, result)
```

<a id="sym-645896"></a>

## Clipper2Lib::operator &

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 50 · function

```
enum:VertexFlags Clipper2Lib::operator &(enum VertexFlags a,enum VertexFlags b)
```

AST · строки 50–53

```
52 Возвращает (enum VertexFlags)(uint32_t(a) & uint32_t(b))
```

<a id="sym-645897"></a>

## Clipper2Lib::operator |

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 55 · function

```
enum:VertexFlags Clipper2Lib::operator |(enum VertexFlags a,enum VertexFlags b)
```

AST · строки 55–58

```
57 Возвращает (enum VertexFlags)(uint32_t(a) | uint32_t(b))
```

<a id="sym-645898"></a>

## Clipper2Lib::OutPt::OutPt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 74 · function

```
Clipper2Lib::OutPt::OutPt(const Point64 & pt_,OutRec * outrec_)
```

AST · строки 74–77

```
74 Инициализирует — : pt(pt_), outrec(outrec_)
75 Записывает в next значение this
76 Записывает в prev значение this
```

<a id="sym-645899"></a>

## Clipper2Lib::OutRec::~OutRec

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 107 · function

```
Clipper2Lib::OutRec::~OutRec()
```

AST · строки 107–107

```
107 Если (splits)
107   Операция — delete splits
```

<a id="sym-645900"></a>

## Clipper2Lib::LocalMinima::LocalMinima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 145 · function

```
Clipper2Lib::LocalMinima::LocalMinima(Vertex * v,PathType pt,bool open)
```

AST · строки 145–146

```
145 Инициализирует — : vertex(v), polytype(pt), is_open(open)
146 Пустое тело функции.
```

<a id="sym-645901"></a>

## Clipper2Lib::IntersectNode::IntersectNode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 153 · function

```
Clipper2Lib::IntersectNode::IntersectNode()
```

AST · строки 153–153

```
153 Инициализирует — : pt(Point64(0, 0)), edge1(NULL), edge2(NULL)
153 Пустое тело функции.
```

<a id="sym-645902"></a>

## Clipper2Lib::IntersectNode::IntersectNode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 154 · function

```
Clipper2Lib::IntersectNode::IntersectNode(Active * e1,Active * e2,Point64 & pt_)
```

AST · строки 154–157

```
154 Инициализирует — : pt(pt_), edge1(e1), edge2(e2)
156 Пустое тело функции.
```

<a id="sym-645903"></a>

## Clipper2Lib::ClipperBase::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 190 · prototype

```
void Clipper2Lib::ClipperBase::Reset()
```

[Разбор связанной реализации](symbols-0646.md#sym-645814)

<a id="sym-645904"></a>

## Clipper2Lib::ClipperBase::InsertScanline

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 191 · prototype

```
void Clipper2Lib::ClipperBase::InsertScanline(int64 y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645818)

<a id="sym-645905"></a>

## Clipper2Lib::ClipperBase::PopScanline

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 192 · prototype

```
bool Clipper2Lib::ClipperBase::PopScanline(int64 & y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645819)

<a id="sym-645906"></a>

## Clipper2Lib::ClipperBase::PopLocalMinima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 193 · prototype

```
bool Clipper2Lib::ClipperBase::PopLocalMinima(int64 y,LocalMinima * & local_minima)
```

[Разбор связанной реализации](symbols-0646.md#sym-645820)

<a id="sym-645907"></a>

## Clipper2Lib::ClipperBase::DisposeAllOutRecs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 194 · prototype

```
void Clipper2Lib::ClipperBase::DisposeAllOutRecs()
```

[Разбор связанной реализации](symbols-0646.md#sym-645821)

<a id="sym-645908"></a>

## Clipper2Lib::ClipperBase::DisposeVerticesAndLocalMinima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 195 · prototype

```
void Clipper2Lib::ClipperBase::DisposeVerticesAndLocalMinima()
```

[Разбор связанной реализации](symbols-0646.md#sym-645822)

<a id="sym-645909"></a>

## Clipper2Lib::ClipperBase::AddLocMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 196 · prototype

```
void Clipper2Lib::ClipperBase::AddLocMin(Vertex & vert,PathType polytype,bool is_open)
```

[Разбор связанной реализации](symbols-0646.md#sym-645823)

<a id="sym-645910"></a>

## Clipper2Lib::ClipperBase::IsContributingClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 197 · prototype

```
bool Clipper2Lib::ClipperBase::IsContributingClosed(const Active & e) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645824)

<a id="sym-645911"></a>

## Clipper2Lib::ClipperBase::IsContributingOpen

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 198 · prototype

```
bool Clipper2Lib::ClipperBase::IsContributingOpen(const Active & e) const
```

[Разбор связанной реализации](symbols-0646.md#sym-645825)

<a id="sym-645912"></a>

## Clipper2Lib::ClipperBase::SetWindCountForClosedPathEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 199 · prototype

```
void Clipper2Lib::ClipperBase::SetWindCountForClosedPathEdge(Active & edge)
```

[Разбор связанной реализации](symbols-0646.md#sym-645826)

<a id="sym-645913"></a>

## Clipper2Lib::ClipperBase::SetWindCountForOpenPathEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 200 · prototype

```
void Clipper2Lib::ClipperBase::SetWindCountForOpenPathEdge(Active & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645827)

<a id="sym-645914"></a>

## Clipper2Lib::ClipperBase::InsertLocalMinimaIntoAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 201 · prototype

```
void Clipper2Lib::ClipperBase::InsertLocalMinimaIntoAEL(int64 bot_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645831)

<a id="sym-645915"></a>

## Clipper2Lib::ClipperBase::InsertLeftEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 202 · prototype

```
void Clipper2Lib::ClipperBase::InsertLeftEdge(Active & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645829)

<a id="sym-645916"></a>

## Clipper2Lib::ClipperBase::PushHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 203 · prototype

```
void Clipper2Lib::ClipperBase::PushHorz(Active & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645832)

<a id="sym-645917"></a>

## Clipper2Lib::ClipperBase::PopHorz

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 204 · prototype

```
bool Clipper2Lib::ClipperBase::PopHorz(Active * & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645833)

<a id="sym-645918"></a>

## Clipper2Lib::ClipperBase::StartOpenPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 205 · prototype

```
OutPt * Clipper2Lib::ClipperBase::StartOpenPath(Active & e,const Point64 & pt)
```

[Разбор связанной реализации](symbols-0646.md#sym-645846)

<a id="sym-645919"></a>

## Clipper2Lib::ClipperBase::UpdateEdgeIntoAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 206 · prototype

```
void Clipper2Lib::ClipperBase::UpdateEdgeIntoAEL(Active * e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645847)

<a id="sym-645920"></a>

## Clipper2Lib::ClipperBase::IntersectEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 207 · prototype

```
OutPt * Clipper2Lib::ClipperBase::IntersectEdges(Active & e1,Active & e2,const Point64 & pt)
```

[Разбор связанной реализации](symbols-0646.md#sym-645849)

<a id="sym-645921"></a>

## Clipper2Lib::ClipperBase::DeleteFromAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 208 · prototype

```
void Clipper2Lib::ClipperBase::DeleteFromAEL(Active & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645850)

<a id="sym-645922"></a>

## Clipper2Lib::ClipperBase::AdjustCurrXAndCopyToSEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 209 · prototype

```
void Clipper2Lib::ClipperBase::AdjustCurrXAndCopyToSEL(const int64 top_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645851)

<a id="sym-645923"></a>

## Clipper2Lib::ClipperBase::DoIntersections

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 210 · prototype

```
void Clipper2Lib::ClipperBase::DoIntersections(const int64 top_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645857)

<a id="sym-645924"></a>

## Clipper2Lib::ClipperBase::AddNewIntersectNode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 211 · prototype

```
void Clipper2Lib::ClipperBase::AddNewIntersectNode(Active & e1,Active & e2,const int64 top_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645858)

<a id="sym-645925"></a>

## Clipper2Lib::ClipperBase::BuildIntersectList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 212 · prototype

```
bool Clipper2Lib::ClipperBase::BuildIntersectList(const int64 top_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645859)

<a id="sym-645926"></a>

## Clipper2Lib::ClipperBase::ProcessIntersectList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 213 · prototype

```
void Clipper2Lib::ClipperBase::ProcessIntersectList()
```

[Разбор связанной реализации](symbols-0646.md#sym-645860)

<a id="sym-645927"></a>

## Clipper2Lib::ClipperBase::SwapPositionsInAEL

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 214 · prototype

```
void Clipper2Lib::ClipperBase::SwapPositionsInAEL(Active & edge1,Active & edge2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645861)

<a id="sym-645928"></a>

## Clipper2Lib::ClipperBase::AddOutPt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 215 · prototype

```
OutPt * Clipper2Lib::ClipperBase::AddOutPt(const Active & e,const Point64 & pt)
```

[Разбор связанной реализации](symbols-0646.md#sym-645837)

<a id="sym-645929"></a>

## Clipper2Lib::ClipperBase::AddLocalMinPoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 217 · prototype

```
OutPt * Clipper2Lib::ClipperBase::AddLocalMinPoly(Active & e1,Active & e2,const Point64 & pt,bool is_new=false)
```

[Разбор связанной реализации](symbols-0646.md#sym-645834)

<a id="sym-645930"></a>

## Clipper2Lib::ClipperBase::AddLocalMaxPoly

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 219 · prototype

```
OutPt * Clipper2Lib::ClipperBase::AddLocalMaxPoly(Active & e1,Active & e2,const Point64 & pt)
```

[Разбор связанной реализации](symbols-0646.md#sym-645835)

<a id="sym-645931"></a>

## Clipper2Lib::ClipperBase::DoHorizontal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 220 · prototype

```
void Clipper2Lib::ClipperBase::DoHorizontal(Active & horz)
```

[Разбор связанной реализации](symbols-0646.md#sym-645865)

<a id="sym-645932"></a>

## Clipper2Lib::ClipperBase::ResetHorzDirection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 221 · prototype

```
bool Clipper2Lib::ClipperBase::ResetHorzDirection(const Active & horz,const Active * max_pair,int64 & horz_left,int64 & horz_right)
```

[Разбор связанной реализации](symbols-0646.md#sym-645862)

<a id="sym-645933"></a>

## Clipper2Lib::ClipperBase::DoTopOfScanbeam

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 223 · prototype

```
void Clipper2Lib::ClipperBase::DoTopOfScanbeam(const int64 top_y)
```

[Разбор связанной реализации](symbols-0646.md#sym-645866)

<a id="sym-645934"></a>

## Clipper2Lib::ClipperBase::DoMaxima

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 224 · prototype

```
Active * Clipper2Lib::ClipperBase::DoMaxima(Active & e)
```

[Разбор связанной реализации](symbols-0646.md#sym-645867)

<a id="sym-645935"></a>

## Clipper2Lib::ClipperBase::JoinOutrecPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 225 · prototype

```
void Clipper2Lib::ClipperBase::JoinOutrecPaths(Active & e1,Active & e2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645836)

<a id="sym-645936"></a>

## Clipper2Lib::ClipperBase::CompleteSplit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 226 · prototype

```
void Clipper2Lib::ClipperBase::CompleteSplit(OutPt * op1,OutPt * op2,OutRec & outrec)
```

[Разбор связанной реализации](symbols-0646.md#sym-645845)

<a id="sym-645937"></a>

## Clipper2Lib::ClipperBase::ValidateClosedPathEx

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 227 · prototype

```
bool Clipper2Lib::ClipperBase::ValidateClosedPathEx(OutPt * & outrec)
```

[Разбор связанной реализации](symbols-0646.md#sym-645838)

<a id="sym-645938"></a>

## Clipper2Lib::ClipperBase::CleanCollinear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 228 · prototype

```
void Clipper2Lib::ClipperBase::CleanCollinear(OutRec * outrec)
```

[Разбор связанной реализации](symbols-0646.md#sym-645839)

<a id="sym-645939"></a>

## Clipper2Lib::ClipperBase::FixSelfIntersects

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 229 · prototype

```
void Clipper2Lib::ClipperBase::FixSelfIntersects(OutRec * outrec)
```

[Разбор связанной реализации](symbols-0646.md#sym-645842)

<a id="sym-645940"></a>

## Clipper2Lib::ClipperBase::DoSplitOp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 230 · prototype

```
OutPt * Clipper2Lib::ClipperBase::DoSplitOp(OutPt * outRecOp,OutPt * splitOp)
```

[Разбор связанной реализации](symbols-0646.md#sym-645841)

<a id="sym-645941"></a>

## Clipper2Lib::ClipperBase::GetHorzTrialParent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 231 · prototype

```
Joiner * Clipper2Lib::ClipperBase::GetHorzTrialParent(const OutPt * op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645869)

<a id="sym-645942"></a>

## Clipper2Lib::ClipperBase::OutPtInTrialHorzList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 232 · prototype

```
bool Clipper2Lib::ClipperBase::OutPtInTrialHorzList(OutPt * op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645870)

<a id="sym-645943"></a>

## Clipper2Lib::ClipperBase::SafeDisposeOutPts

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 233 · prototype

```
void Clipper2Lib::ClipperBase::SafeDisposeOutPts(OutPt * & op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645844)

<a id="sym-645944"></a>

## Clipper2Lib::ClipperBase::SafeDeleteOutPtJoiners

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 234 · prototype

```
void Clipper2Lib::ClipperBase::SafeDeleteOutPtJoiners(OutPt * op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645868)

<a id="sym-645945"></a>

## Clipper2Lib::ClipperBase::AddTrialHorzJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 235 · prototype

```
void Clipper2Lib::ClipperBase::AddTrialHorzJoin(OutPt * op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645871)

<a id="sym-645946"></a>

## Clipper2Lib::ClipperBase::DeleteTrialHorzJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 236 · prototype

```
void Clipper2Lib::ClipperBase::DeleteTrialHorzJoin(OutPt * op)
```

[Разбор связанной реализации](symbols-0646.md#sym-645873)

<a id="sym-645947"></a>

## Clipper2Lib::ClipperBase::ConvertHorzTrialsToJoins

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 237 · prototype

```
void Clipper2Lib::ClipperBase::ConvertHorzTrialsToJoins()
```

[Разбор связанной реализации](symbols-0646.md#sym-645880)

<a id="sym-645948"></a>

## Clipper2Lib::ClipperBase::AddJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 238 · prototype

```
void Clipper2Lib::ClipperBase::AddJoin(OutPt * op1,OutPt * op2)
```

[Разбор связанной реализации](symbols-0646.md#sym-645881)

<a id="sym-645949"></a>

## Clipper2Lib::ClipperBase::DeleteJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 239 · prototype

```
void Clipper2Lib::ClipperBase::DeleteJoin(Joiner * joiner)
```

[Разбор связанной реализации](symbols-0646.md#sym-645882)

<a id="sym-645950"></a>

## Clipper2Lib::ClipperBase::ProcessJoinerList

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 240 · prototype

```
void Clipper2Lib::ClipperBase::ProcessJoinerList()
```

[Разбор связанной реализации](symbols-0646.md#sym-645883)

<a id="sym-645951"></a>

## Clipper2Lib::ClipperBase::ProcessJoin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 241 · prototype

```
OutRec * Clipper2Lib::ClipperBase::ProcessJoin(Joiner * joiner)
```

[Разбор связанной реализации](symbols-0646.md#sym-645887)

<a id="sym-645952"></a>

## Clipper2Lib::ClipperBase::ExecuteInternal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 242 · prototype

```
bool Clipper2Lib::ClipperBase::ExecuteInternal(ClipType ct,FillRule ft,bool use_polytrees)
```

[Разбор связанной реализации](symbols-0646.md#sym-645852)

<a id="sym-645953"></a>

## Clipper2Lib::ClipperBase::DeepCheckOwner

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 243 · prototype

```
bool Clipper2Lib::ClipperBase::DeepCheckOwner(OutRec * outrec,OutRec * owner)
```

[Разбор связанной реализации](symbols-0646.md#sym-645892)

<a id="sym-645954"></a>

## Clipper2Lib::ClipperBase::BuildPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 244 · prototype

```
void Clipper2Lib::ClipperBase::BuildPaths(Paths64 & solutionClosed,Paths64 * solutionOpen)
```

[Разбор связанной реализации](symbols-0646.md#sym-645889)

<a id="sym-645955"></a>

## Clipper2Lib::ClipperBase::BuildTree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 245 · prototype

```
void Clipper2Lib::ClipperBase::BuildTree(PolyPath64 & polytree,Paths64 & open_paths)
```

[Разбор связанной реализации](symbols-0646.md#sym-645893)

<a id="sym-645956"></a>

## Clipper2Lib::ClipperBase::SetZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 249 · prototype

```
void Clipper2Lib::ClipperBase::SetZ(const Active & e1,const Active & e2,Point64 & pt)
```

[Разбор связанной реализации](symbols-0646.md#sym-645815)

<a id="sym-645957"></a>

## Clipper2Lib::ClipperBase::CleanUp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 251 · prototype

```
void Clipper2Lib::ClipperBase::CleanUp()
```

[Разбор связанной реализации](symbols-0646.md#sym-645812)

<a id="sym-645958"></a>

## Clipper2Lib::ClipperBase::AddPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 252 · prototype

```
void Clipper2Lib::ClipperBase::AddPath(const Path64 & path,PathType polytype,bool is_open)
```

[Разбор связанной реализации](symbols-0646.md#sym-645816)

<a id="sym-645959"></a>

## Clipper2Lib::ClipperBase::AddPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 253 · prototype

```
void Clipper2Lib::ClipperBase::AddPaths(const Paths64 & paths,PathType polytype,bool is_open)
```

[Разбор связанной реализации](symbols-0646.md#sym-645817)

<a id="sym-645960"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 255 · prototype

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & solution_closed)
```

[Разбор связанной реализации](symbols-0646.md#sym-645853)

<a id="sym-645961"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 257 · prototype

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & solution_closed,Paths64 & solution_open)
```

[Разбор связанной реализации](symbols-0646.md#sym-645854)

<a id="sym-645962"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 259 · prototype

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree)
```

[Разбор связанной реализации](symbols-0646.md#sym-645855)

<a id="sym-645963"></a>

## Clipper2Lib::ClipperBase::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 260 · prototype

```
bool Clipper2Lib::ClipperBase::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree,Paths64 & open_paths)
```

[Разбор связанной реализации](symbols-0646.md#sym-645856)

<a id="sym-645964"></a>

## Clipper2Lib::ClipperBase::~ClipperBase

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 263 · prototype

```
Clipper2Lib::ClipperBase::~ClipperBase()
```

[Разбор связанной реализации](symbols-0646.md#sym-645811)

<a id="sym-645965"></a>

## Clipper2Lib::ClipperBase::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 266 · prototype

```
void Clipper2Lib::ClipperBase::Clear()
```

[Разбор связанной реализации](symbols-0646.md#sym-645813)

<a id="sym-645966"></a>

## Clipper2Lib::PolyPath::PolyPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 284 · function

```
Clipper2Lib::PolyPath::PolyPath(const PolyPath<T> * parent,const Path<T> & path)
```

AST · строки 284–286

```
285 Инициализирует — : scale_(parent->scale_), polygon_(path), parent_(parent)
286 Пустое тело функции.
```

<a id="sym-645967"></a>

## Clipper2Lib::PolyPath::PolyPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 289 · function

```
Clipper2Lib::PolyPath::PolyPath(int precision=0)
```

AST · строки 289–293

```
291 Записывает в scale_ значение std::pow(10, precision)
292 Записывает в parent_ значение nullptr
```

<a id="sym-645968"></a>

## Clipper2Lib::PolyPath::~PolyPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 295 · function

```
Clipper2Lib::PolyPath::~PolyPath()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–295

```
295 Вызывает Clear()
```

<a id="sym-645969"></a>

## Clipper2Lib::PolyPath::PolyPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 298 · prototype

```
Clipper2Lib::PolyPath::PolyPath(const PolyPath &)
```

Явное объявление · строки 298–298

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-645970"></a>

## Clipper2Lib::PolyPath::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 299 · prototype

```
PolyPath & Clipper2Lib::PolyPath::operator =(const PolyPath &)
```

Явное объявление · строки 299–299

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-645971"></a>

## Clipper2Lib::PolyPath::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 301 · function

```
PolyPath<T> * Clipper2Lib::PolyPath::operator [] (size_t index)
```

Возвращает результат индексирования childs_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа childs_.

AST · строки 301–301

```
301 Возвращает childs_[index]
```

<a id="sym-645972"></a>

## Clipper2Lib::PolyPath::begin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 303 · function

```
std::vector<PolyPath * >::const_iterator Clipper2Lib::PolyPath::begin() const
```

Возвращает результат childs_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает childs_.cbegin()
```

<a id="sym-645973"></a>

## Clipper2Lib::PolyPath::end

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 304 · function

```
std::vector<PolyPath * >::const_iterator Clipper2Lib::PolyPath::end() const
```

Возвращает результат childs_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает childs_.cend()
```

<a id="sym-645974"></a>

## Clipper2Lib::PolyPath::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 306 · function

```
void Clipper2Lib::PolyPath::Clear()
```

AST · строки 306–309

```
307 Перебор — for (PolyPath<T>* child : childs_)
307   Операция — delete child
308 Вызывает childs_.resize(0)
```

<a id="sym-645975"></a>

## Clipper2Lib::PolyPath::reserve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 311 · function

```
void Clipper2Lib::PolyPath::reserve(size_t size)
```

AST · строки 311–314

```
313 Если (size > childs_.size())
313   Вызывает childs_.reserve(size)
```

<a id="sym-645976"></a>

## Clipper2Lib::PolyPath::AddChild

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 316 · function

```
PolyPath<T> * Clipper2Lib::PolyPath::AddChild(const Path<T> & path)
```

AST · строки 316–320

```
318 Вызывает childs_.push_back(new PolyPath<T>(this, path))
319 Возвращает childs_.back()
```

<a id="sym-645977"></a>

## Clipper2Lib::PolyPath::Count

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 322 · function

```
size_t Clipper2Lib::PolyPath::Count() const
```

Возвращает результат childs_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает childs_.size()
```

<a id="sym-645978"></a>

## Clipper2Lib::PolyPath::parent

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 324 · function

```
const PolyPath<T> * Clipper2Lib::PolyPath::parent() const
```

AST · строки 324–324

```
324 Возвращает parent_
```

<a id="sym-645979"></a>

## Clipper2Lib::PolyPath::IsHole

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 326 · function

```
bool Clipper2Lib::PolyPath::IsHole() const
```

AST · строки 326–335

```
328 Объявляет — const PolyPath* pp = parent_;
329 Объявляет — bool is_hole = pp != nullptr;
330 Цикл с условием — while (pp)
331   Записывает в is_hole значение !is_hole
332   Записывает в pp значение pp->parent_
334 Возвращает is_hole
```

<a id="sym-645980"></a>

## Clipper2Lib::PolyPath::Polygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 337 · function

```
const Path<T> & Clipper2Lib::PolyPath::Polygon() const
```

Границы Ctags · строки 337–337

```
337 Возвращает polygon_
```

<a id="sym-645981"></a>

## Clipper2Lib::PolyPath::Area

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 339 · function

```
double Clipper2Lib::PolyPath::Area() const
```

AST · строки 339–345

```
341 Объявляет — double result = Clipper2Lib::Area<T>(polygon_);
342 Перебор — for (const PolyPath<T>* child : childs_)
343   Обновляет result операцией += с child->Area()
344 Возвращает result
```

<a id="sym-645982"></a>

## Clipper2Lib::Polytree64ToPolytreeD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 350 · prototype

```
void Clipper2Lib::Polytree64ToPolytreeD(const PolyPath64 & polytree,PolyPathD & result)
```

[Разбор связанной реализации](symbols-0646.md#sym-645895)

<a id="sym-645983"></a>

## Clipper2Lib::Clipper64::SetZCallback

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 356 · function

```
void Clipper2Lib::Clipper64::SetZCallback(ZCallback64 cb)
```

Выполняет присваивание zCallback_ из cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–356

```
356 Записывает в zCallback_ значение cb
```

<a id="sym-645984"></a>

## Clipper2Lib::Clipper64::AddSubject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 359 · function

```
void Clipper2Lib::Clipper64::AddSubject(const Paths64 & subjects)
```

Передаёт управление AddPaths с аргументами subjects, PathType::Subject, false. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает AddPaths(subjects, PathType::Subject, false)
```

<a id="sym-645985"></a>

## Clipper2Lib::Clipper64::AddOpenSubject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 363 · function

```
void Clipper2Lib::Clipper64::AddOpenSubject(const Paths64 & open_subjects)
```

Передаёт управление AddPaths с аргументами open_subjects, PathType::Subject, true. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает AddPaths(open_subjects, PathType::Subject, true)
```

<a id="sym-645986"></a>

## Clipper2Lib::Clipper64::AddClip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 367 · function

```
void Clipper2Lib::Clipper64::AddClip(const Paths64 & clips)
```

Передаёт управление AddPaths с аргументами clips, PathType::Clip, false. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает AddPaths(clips, PathType::Clip, false)
```

<a id="sym-645987"></a>

## Clipper2Lib::Clipper64::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 372 · function

```
bool Clipper2Lib::Clipper64::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & closed_paths)
```

Возвращает результат ClipperBase::Execute с аргументами clip_type, fill_rule, closed_paths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–376

```
375 Возвращает ClipperBase::Execute(clip_type, fill_rule, closed_paths)
```

<a id="sym-645988"></a>

## Clipper2Lib::Clipper64::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 378 · function

```
bool Clipper2Lib::Clipper64::Execute(ClipType clip_type,FillRule fill_rule,Paths64 & closed_paths,Paths64 & open_paths)
```

Возвращает результат ClipperBase::Execute с аргументами clip_type, fill_rule, closed_paths, open_paths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–382

```
381 Возвращает ClipperBase::Execute(clip_type, fill_rule, closed_paths, open_paths)
```

<a id="sym-645989"></a>

## Clipper2Lib::Clipper64::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 384 · function

```
bool Clipper2Lib::Clipper64::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree)
```

Возвращает результат ClipperBase::Execute с аргументами clip_type, fill_rule, polytree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает ClipperBase::Execute(clip_type, fill_rule, polytree)
```

<a id="sym-645990"></a>

## Clipper2Lib::Clipper64::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 388 · function

```
bool Clipper2Lib::Clipper64::Execute(ClipType clip_type,FillRule fill_rule,PolyTree64 & polytree,Paths64 & open_paths)
```

Возвращает результат ClipperBase::Execute с аргументами clip_type, fill_rule, polytree, open_paths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–392

```
391 Возвращает ClipperBase::Execute(clip_type, fill_rule, polytree, open_paths)
```

<a id="sym-645991"></a>

## Clipper2Lib::ClipperD::ClipperD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 402 · function

```
Clipper2Lib::ClipperD::ClipperD(int precision=2)
```

AST · строки 402–406

```
402 Инициализирует — : ClipperBase()
404 Записывает в scale_ значение std::pow(10, precision)
405 Записывает в invScale_ значение 1 / scale_
```

<a id="sym-645992"></a>

## Clipper2Lib::ClipperD::SetZCallback

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 409 · function

```
void Clipper2Lib::ClipperD::SetZCallback(ZCallbackD cb)
```

Выполняет присваивание zCallback_ из cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–409

```
409 Записывает в zCallback_ значение cb
```

<a id="sym-645993"></a>

## Clipper2Lib::ClipperD::ZCB

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 411 · function

```
void Clipper2Lib::ClipperD::ZCB(const Point64 & e1bot,const Point64 & e1top,const Point64 & e2bot,const Point64 & e2top,Point64 & pt)
```

AST · строки 411–425

```
418 Объявляет — PointD tmp = PointD(pt) * invScale_;
419 Объявляет — PointD e1b = PointD(e1bot) * invScale_;
420 Объявляет — PointD e1t = PointD(e1top) * invScale_;
421 Объявляет — PointD e2b = PointD(e2bot) * invScale_;
422 Объявляет — PointD e2t = PointD(e2top) * invScale_;
423 Вызывает zCallback_(e1b,e1t, e2b, e2t, tmp)
424 Записывает в pt.z значение tmp.z
```

<a id="sym-645994"></a>

## Clipper2Lib::ClipperD::CheckCallback

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 427 · function

```
void Clipper2Lib::ClipperD::CheckCallback()
```

AST · строки 427–438

```
429 Если (zCallback_)
432   Записывает в ClipperBase::zCallback_ значение std::bind(&ClipperD::ZCB, this, std::placeholders::_1, std::placeholders::_2, std::placeholders::_3, std::placeholders::_4, std::placeholders::_5)
436 Иначе
437   Записывает в ClipperBase::zCallback_ значение nullptr
```

<a id="sym-645995"></a>

## Clipper2Lib::ClipperD::AddSubject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 442 · function

```
void Clipper2Lib::ClipperD::AddSubject(const PathsD & subjects)
```

AST · строки 442–445

```
444 Вызывает AddPaths(ScalePaths<int64, double>(subjects, scale_), PathType::Subject, false)
```

<a id="sym-645996"></a>

## Clipper2Lib::ClipperD::AddOpenSubject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 447 · function

```
void Clipper2Lib::ClipperD::AddOpenSubject(const PathsD & open_subjects)
```

AST · строки 447–450

```
449 Вызывает AddPaths(ScalePaths<int64, double>(open_subjects, scale_), PathType::Subject, true)
```

<a id="sym-645997"></a>

## Clipper2Lib::ClipperD::AddClip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 452 · function

```
void Clipper2Lib::ClipperD::AddClip(const PathsD & clips)
```

AST · строки 452–455

```
454 Вызывает AddPaths(ScalePaths<int64, double>(clips, scale_), PathType::Clip, false)
```

<a id="sym-645998"></a>

## Clipper2Lib::ClipperD::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 457 · function

```
bool Clipper2Lib::ClipperD::Execute(ClipType clip_type,FillRule fill_rule,PathsD & closed_paths)
```

AST · строки 457–466

```
459 Ветка препроцессора — #ifdef USINGZ
460   Вызывает CheckCallback()
462 Объявляет — Paths64 closed_paths64;
463 Если (!ClipperBase::Execute(clip_type, fill_rule, closed_paths64))
463   Возвращает false
464 Записывает в closed_paths значение ScalePaths<double, int64>(closed_paths64, invScale_)
465 Возвращает true
```

<a id="sym-645999"></a>

## Clipper2Lib::ClipperD::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 468 · function

```
bool Clipper2Lib::ClipperD::Execute(ClipType clip_type,FillRule fill_rule,PathsD & closed_paths,PathsD & open_paths)
```

AST · строки 468–481

```
471 Ветка препроцессора — #ifdef USINGZ
472   Вызывает CheckCallback()
474 Объявляет — Paths64 closed_paths64;
475 Объявляет — Paths64 open_paths64;
476 Если (!ClipperBase::Execute(clip_type, fill_rule, closed_paths64, open_paths64))
477   Возвращает false
478 Записывает в closed_paths значение ScalePaths<double, int64>(closed_paths64, invScale_)
479 Записывает в open_paths значение ScalePaths<double, int64>(open_paths64, invScale_)
480 Возвращает true
```

<a id="sym-646000"></a>

## Clipper2Lib::ClipperD::Execute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/clipper/clipper.engine.h, строка 483 · function

```
bool Clipper2Lib::ClipperD::Execute(ClipType clip_type,FillRule fill_rule,PolyTreeD & polytree)
```

AST · строки 483–492

```
485 Ветка препроцессора — #ifdef USINGZ
486   Вызывает CheckCallback()
488 Объявляет — PolyTree64 tree_result;
489 Если (!ClipperBase::Execute(clip_type, fill_rule, tree_result))
489   Возвращает false
489 Операция — ;
490 Вызывает Polytree64ToPolytreeD(tree_result, polytree)
491 Возвращает true
```

