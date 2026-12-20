# Записи 642001–643000

[По модулям](README.md) · [Предыдущий том](symbols-0642.md) · [Следующий том](symbols-0644.md)

<a id="sym-642001"></a>

## gte::Delaunay3Mesh::GetNumVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 53 · function

```
int gte::Delaunay3Mesh::GetNumVertices() const
```

Возвращает результат mDelaunay->GetNumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает mDelaunay->GetNumVertices()
```

<a id="sym-642002"></a>

## gte::Delaunay3Mesh::GetNumTetrahedra

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 60 · function

```
int gte::Delaunay3Mesh::GetNumTetrahedra() const
```

Возвращает результат mDelaunay->GetNumTetrahedra без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает mDelaunay->GetNumTetrahedra()
```

<a id="sym-642003"></a>

## gte::Delaunay3Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 68 · function

```
Vector3<InputType> const * gte::Delaunay3Mesh::GetVertices() const
```

Возвращает результат mDelaunay->GetVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает mDelaunay->GetVertices()
```

<a id="sym-642004"></a>

## gte::Delaunay3Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 75 · function

```
int const * gte::Delaunay3Mesh::GetIndices() const
```

AST · строки 75–78

```
77 Возвращает &mDelaunay->GetIndices()[0]
```

<a id="sym-642005"></a>

## gte::Delaunay3Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 82 · function

```
int const * gte::Delaunay3Mesh::GetAdjacencies() const
```

AST · строки 82–85

```
84 Возвращает &mDelaunay->GetAdjacencies()[0]
```

<a id="sym-642006"></a>

## gte::Delaunay3Mesh::GetContainingTetrahedron

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 89 · function

```
int gte::Delaunay3Mesh::GetContainingTetrahedron(Vector3<InputType> const & P) const
```

AST · строки 89–93

```
91 Объявляет — typename Delaunay3<InputType, ComputeType>::SearchInfo info;
92 Возвращает mDelaunay->GetContainingTetrahedron(P, info)
```

<a id="sym-642007"></a>

## gte::Delaunay3Mesh::GetVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 97 · function

```
bool gte::Delaunay3Mesh::GetVertices(int t,std::array<Vector3<InputType>,4> & vertices) const
```

AST · строки 97–118

```
99 Если (mDelaunay->GetDimension() == 3)
101   Объявляет — std::array<int, 4> indices;
102   Если (mDelaunay->GetIndices(t, indices))
104     Объявляет — PrimalQuery3<ComputeType> const& query = mDelaunay->GetQuery();
105     Объявляет — Vector3<ComputeType> const* ctVertices = query.GetVertices();
106     Цикл — for (int i = 0; i < 4; ++i)
108       Объявляет — Vector3<ComputeType> const& V = ctVertices[indices[i]];
109       Цикл — for (int j = 0; j < 3; ++j)
111         Записывает в vertices[i][j] значение (InputType)V[j]
114     Возвращает true
117 Возвращает false
```

<a id="sym-642008"></a>

## gte::Delaunay3Mesh::GetIndices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 122 · function

```
bool gte::Delaunay3Mesh::GetIndices(int t,std::array<int,4> & indices) const
```

Возвращает результат mDelaunay->GetIndices с аргументами t, indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает mDelaunay->GetIndices(t, indices)
```

<a id="sym-642009"></a>

## gte::Delaunay3Mesh::GetAdjacencies

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 129 · function

```
bool gte::Delaunay3Mesh::GetAdjacencies(int t,std::array<int,4> & indices) const
```

Возвращает результат mDelaunay->GetAdjacencies с аргументами t, indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает mDelaunay->GetAdjacencies(t, indices)
```

<a id="sym-642010"></a>

## gte::Delaunay3Mesh::GetBarycentrics

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDelaunay3Mesh.h, строка 136 · function

```
bool gte::Delaunay3Mesh::GetBarycentrics(int t,Vector3<InputType> const & P,std::array<InputType,4> & bary) const
```

AST · строки 136–166

```
139 Объявляет — std::array<int, 4> indices;
140 Если (mDelaunay->GetIndices(t, indices))
142   Объявляет — PrimalQuery3<ComputeType> const& query = mDelaunay->GetQuery();
143   Объявляет — Vector3<ComputeType> const* vertices = query.GetVertices();
144   Объявляет — Vector3<RationalType> rtP{ P[0], P[1], P[2] };
145   Объявляет — std::array<Vector3<RationalType>, 4> rtV;
146   Цикл — for (int i = 0; i < 4; ++i)
148     Объявляет — Vector3<ComputeType> const& V = vertices[indices[i]];
149     Цикл — for (int j = 0; j < 3; ++j)
151       Записывает в rtV[i][j] значение (RationalType)V[j]
153   Операция — ;
155   Объявляет — RationalType rtBary[4];
156   Если (ComputeBarycentrics(rtP, rtV[0], rtV[1], rtV[2], rtV[3], rtBary))
158     Цикл — for (int i = 0; i < 4; ++i)
160       Записывает в bary[i] значение (InputType)rtBary[i]
162     Возвращает true
165 Возвращает false
```

<a id="sym-642011"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBox3OrientedBox3.h, строка 41 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 144 (n = 12, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642012"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBox3OrientedBox3.h, строка 43 · prototype

```
Result gte::DCPQuery::operator ()(AlignedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642014)

<a id="sym-642013"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBox3OrientedBox3.h, строка 51 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642014"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBox3OrientedBox3.h, строка 58 · function

```
DCPQuery<Real,AlignedBox3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(AlignedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

AST · строки 58–152

```
61 Объявляет — Result result;
65 Объявляет — Vector3<Real> K = box0.max - box0.min;
66 Объявляет — Vector3<Real> delta = box1.center - box0.min;
67 Цикл — for (int i = 0; i < 3; ++i)
69   Обновляет delta операцией -= с box1.extent[i] * box1.axis[i]
72 Объявляет — Vector3<Real> rotDelta;
73 Цикл — for (int i = 0; i < 3; ++i)
75   Записывает в rotDelta[i] значение Dot(box1.axis[i], delta)
78 Объявляет — Vector3<Real> twoExtent = box1.extent * (Real)2;
81 Объявляет — std::array<Real, 12> q = { -delta[0], -delta[1], -delta[2], rotDelta[0], rotDelta[1], rotDelta[2], K[0], K[1], K[2], twoExtent[0], twoExtent[1], twoExtent[2] };
87 Объявляет — std::array<std::array<Real, 12>, 12> M;
89 Объявляет — Real const z = (Real)0;
90 Объявляет — Real const p = (Real)1;
91 Объявляет — Real const m = (Real)-1;
92 Объявляет — Vector3<Real> const& U0 = box1.axis[0];
93 Объявляет — Vector3<Real> const& U1 = box1.axis[1];
94 Объявляет — Vector3<Real> const& U2 = box1.axis[2];
95 Записывает в M[ 0] значение { p, z, z, -U0[0], -U1[0], -U1[2], p, z, z, z, z, z }
96 Записывает в M[ 1] значение { z, p, z, -U0[1], -U1[1], -U1[1], z, p, z, z, z, z }
97 Записывает в M[ 2] значение { z, z, p, -U0[2], -U1[2], -U1[2], z, z, p, z, z, z }
98 Записывает в M[ 3] значение { -U0[0], -U0[1], -U0[2], p, z, z, z, z, z, p, z, z }
99 Записывает в M[ 4] значение { -U1[0], -U1[1], -U1[2], z, p, z, z, z, z, z, p, z }
100 Записывает в M[ 5] значение { -U2[0], -U2[1], -U2[2], z, z, p, z, z, z, z, z, p }
101 Записывает в M[ 6] значение { m, z, z, z, z, z, z, z, z, z, z, z }
102 Записывает в M[ 7] значение { z, m, z, z, z, z, z, z, z, z, z, z }
103 Записывает в M[ 8] значение { z, z, m, z, z, z, z, z, z, z, z, z }
104 Записывает в M[ 9] значение { z, z, z, m, z, z, z, z, z, z, z, z }
105 Записывает в M[10] значение { z, z, z, z, m, z, z, z, z, z, z, z }
106 Записывает в M[11] значение { z, z, z, z, z, m, z, z, z, z, z, z }
109 Объявляет — std::array<Real, 12> w, z;
110 Если (mLCP.Solve(q, M, w, z))
112   Записывает в result.queryIsSuccessful значение true
114   Цикл — for (int i = 0; i < 3; ++i)
116     Записывает в result.box0Parameter[i] значение z[i] + box0.min[i]
117     Записывает в result.closestPoint[0][i] значение result.box0Parameter[i]
120   Записывает в result.closestPoint[1] значение box1.center
121   Цикл — for (int i = 0, j = 3; i < 3; ++i, ++j)
123     Записывает в result.box1Parameter[i] значение z[j] - box1.extent[i]
124     Обновляет result.closestPoint[1] операцией += с result.box1Parameter[i] * box1.axis[i]
127   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
128   Записывает в result.sqrDistance значение Dot(diff, diff)
129   Записывает в result.distance значение std::sqrt(result.sqrDistance)
131 Иначе
137   Записывает в result.queryIsSuccessful значение false
139   Цикл — for (int i = 0; i < 3; ++i)
141     Записывает в result.box0Parameter[i] значение (Real)0
142     Записывает в result.box1Parameter[i] значение (Real)0
143     Записывает в result.closestPoint[0][i] значение (Real)0
144     Записывает в result.closestPoint[1][i] значение (Real)0
146   Записывает в result.distance значение (Real)0
147   Записывает в result.sqrDistance значение (Real)0
150 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
151 Возвращает result
```

<a id="sym-642015"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBoxAlignedBox.h, строка 31 · prototype

```
Result gte::DCPQuery::operator ()(AlignedBox<N,Real> const & box0,AlignedBox<N,Real> const & box1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642016)

<a id="sym-642016"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistAlignedBoxAlignedBox.h, строка 37 · function

```
DCPQuery<Real,AlignedBox<N,Real>,AlignedBox<N,Real>>::Result gte::DCPQuery::operator ()(AlignedBox<N,Real> const & box0,AlignedBox<N,Real> const & box1)
```

AST · строки 37–77

```
40 Объявляет — Result result;
41 Записывает в result.sqrDistance значение (Real)0
42 Цикл — for (int i = 0; i < N; ++i)
44   Если (box0.min[i] >= box1.max[i])
46     Объявляет — Real delta = box0.min[i] - box1.min[i];
47     Обновляет result.sqrDistance операцией += с delta * delta
48     Записывает в result.closestPoints[0].min[i] значение box0.min[i]
49     Записывает в result.closestPoints[0].max[i] значение box0.min[i]
50     Записывает в result.closestPoints[1].min[i] значение box1.max[i]
51     Записывает в result.closestPoints[1].max[i] значение box1.max[i]
53   Иначе
53     Если (box1.min[i] >= box0.max[i])
55       Объявляет — Real delta = box1.min[i] - box0.max[i];
56       Обновляет result.sqrDistance операцией += с delta * delta
57       Записывает в result.closestPoints[0].min[i] значение box0.max[i]
58       Записывает в result.closestPoints[0].max[i] значение box0.max[i]
59       Записывает в result.closestPoints[1].min[i] значение box1.min[i]
60       Записывает в result.closestPoints[1].max[i] значение box1.min[i]
62     Иначе
64       Объявляет — std::array<Real, 2> intr0 = {{ box0.min[i], box0.max[i] }};
65       Объявляет — std::array<Real, 2> intr1 = {{ box1.min[i], box1.max[i] }};
66       Объявляет — FIQuery<Real, std::array<Real, 2>, std::array<Real, 2>> query;
67       Объявляет — auto iiResult = query(intr0, intr1);
68       Цикл — for (int j = 0; j < 2; ++j)
70         Записывает в result.closestPoints[j].min[i] значение iiResult.overlap[0]
71         Записывает в result.closestPoints[j].max[i] значение iiResult.overlap[1]
75 Записывает в result.distance значение std::sqrt(result.sqrDistance)
76 Возвращает result
```

<a id="sym-642017"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 35 · function

```
Result gte::DCPQuery::operator ()(Circle3<Real> const & circle0,Circle3<Real> const & circle1)
```

AST · строки 35–210

```
37 Объявляет — Result result;
38 Объявляет — Vector3<Real> const vzero = Vector3<Real>::Zero();
39 Объявляет — Real const zero = (Real)0;
41 Объявляет — Vector3<Real> N0 = circle0.normal, N1 = circle1.normal;
42 Объявляет — Real r0 = circle0.radius, r1 = circle1.radius;
43 Объявляет — Vector3<Real> D = circle1.center - circle0.center;
44 Объявляет — Vector3<Real> N0xN1 = Cross(N0, N1);
46 Если (N0xN1 != vzero)
49   Объявляет — Real const one = (Real)1, two = (Real)2;
50   Объявляет — Real r0sqr = r0 * r0, r1sqr = r1 * r1;
53   Объявляет — Vector3<Real> basis[3];
54   Записывает в basis[0] значение circle1.normal
55   Вызывает ComputeOrthogonalComplement(1, basis)
56   Объявляет — Vector3<Real> U1 = basis[1], V1 = basis[2];
59   Объявляет — Vector3<Real> N0xD = Cross(N0, D);
60   Объявляет — Vector3<Real> N0xU1 = Cross(N0, U1), N0xV1 = Cross(N0, V1);
61   Объявляет — Real a0 = r1 * Dot(D, U1), a1 = r1 * Dot(D, V1);
62   Объявляет — Real a2 = Dot(N0xD, N0xD), a3 = r1 * Dot(N0xD, N0xU1);
63   Объявляет — Real a4 = r1 * Dot(N0xD, N0xV1), a5 = r1sqr * Dot(N0xU1, N0xU1);
64   Объявляет — Real a6 = r1sqr * Dot(N0xU1, N0xV1), a7 = r1sqr * Dot(N0xV1, N0xV1);
65   Объявляет — Polynomial1<Real> p0{ a2 + a7, two * a3, a5 - a7 };
66   Объявляет — Polynomial1<Real> p1{ two * a4, two * a6 };
67   Объявляет — Polynomial1<Real> p2{ zero, a1 };
68   Объявляет — Polynomial1<Real> p3{ -a0 };
69   Объявляет — Polynomial1<Real> p4{ -a6, a4, two * a6 };
70   Объявляет — Polynomial1<Real> p5{ -a3, a7 - a5 };
71   Объявляет — Polynomial1<Real> tmp0{ one, zero, -one };
72   Объявляет — Polynomial1<Real> tmp1 = p2 * p2 + tmp0 * p3 * p3;
73   Объявляет — Polynomial1<Real> tmp2 = two * p2 * p3;
74   Объявляет — Polynomial1<Real> tmp3 = p4 * p4 + tmp0 * p5 * p5;
75   Объявляет — Polynomial1<Real> tmp4 = two * p4 * p5;
76   Объявляет — Polynomial1<Real> p6 = p0 * tmp1 + tmp0 * p1 * tmp2 - r0sqr * tmp3;
77   Объявляет — Polynomial1<Real> p7 = p0 * tmp2 + p1 * tmp1 - r0sqr * tmp4;
82   Объявляет — unsigned int const maxIterations = GTE_C_MAX_BISECTIONS_GENERIC;
83   Объявляет — Real roots[8], sn, temp;
84   Объявляет — int i, degree, numRoots;
88   Объявляет — std::set<Real> uniqueRoots;
90   Объявляет — std::array<std::pair<Real, Real>, 16> pairs;
91   Объявляет — int numPairs = 0;
92   Если (p7.GetDegree() > 0 || p7[0] != zero)
95     Объявляет — Polynomial1<Real> phi = p6 * p6 - tmp0 * p7 * p7;
96     Записывает в degree значение static_cast<int>(phi.GetDegree())
97     Вызывает LogAssert(degree > 0, "Unexpected degree for phi.")
98     Записывает в numRoots значение RootsPolynomial<Real>::Find(degree, &phi[0], maxIterations, roots)
100     Цикл — for (i = 0; i < numRoots; ++i)
102       Вызывает uniqueRoots.insert(roots[i])
105     Перебор — for (auto cs : uniqueRoots)
107       Если (std::abs(cs) <= one)
109         Записывает в temp значение p7(cs)
110         Если (temp != zero)
112           Записывает в sn значение -p6(cs) / temp
113           Записывает в pairs[numPairs++] значение std::make_pair(cs, sn)
115         Иначе
117           Записывает в temp значение std::max(one - cs * cs, zero)
118           Записывает в sn значение std::sqrt(temp)
119           Записывает в pairs[numPairs++] значение std::make_pair(cs, sn)
120           Если (sn != zero)
122             Записывает в pairs[numPairs++] значение std::make_pair(cs, -sn)
128   Иначе
131     Записывает в degree значение static_cast<int>(p6.GetDegree())
132     Вызывает LogAssert(degree > 0, "Unexpected degree for p6.")
133     Записывает в numRoots значение RootsPolynomial<Real>::Find(degree, &p6[0], maxIterations, roots)
135     Цикл — for (i = 0; i < numRoots; ++i)
137       Вызывает uniqueRoots.insert(roots[i])
140     Перебор — for (auto cs : uniqueRoots)
142       Если (std::abs(cs) <= one)
144         Записывает в temp значение std::max(one - cs * cs, zero)
145         Записывает в sn значение std::sqrt(temp)
146         Записывает в pairs[numPairs++] значение std::make_pair(cs, sn)
147         Если (sn != zero)
149           Записывает в pairs[numPairs++] значение std::make_pair(cs, -sn)
155   Объявляет — std::array<ClosestInfo, 16> candidates;
156   Цикл — for (i = 0; i < numPairs; ++i)
158     Объявляет — ClosestInfo& info = candidates[i];
159     Объявляет — Vector3<Real> delta = D + r1 * (pairs[i].first * U1 + pairs[i].second * V1);
161     Записывает в info.circle1Closest значение circle0.center + delta
162     Объявляет — Real N0dDelta = Dot(N0, delta);
163     Объявляет — Real lenN0xDelta = Length(Cross(N0, delta));
164     Если (lenN0xDelta > 0)
166       Объявляет — Real diff = lenN0xDelta - r0;
167       Записывает в info.sqrDistance значение N0dDelta * N0dDelta + diff * diff
168       Обновляет delta операцией -= с N0dDelta * circle0.normal
169       Вызывает Normalize(delta)
170       Записывает в info.circle0Closest значение circle0.center + r0 * delta
171       Записывает в info.equidistant значение false
173     Иначе
175       Объявляет — Vector3<Real> r0U0 = r0 * GetOrthogonal(N0, true);
176       Объявляет — Vector3<Real> diff = delta - r0U0;
177       Записывает в info.sqrDistance значение Dot(diff, diff)
178       Записывает в info.circle0Closest значение circle0.center + r0U0
179       Записывает в info.equidistant значение true
183   Вызывает std::sort(candidates.begin(), candidates.begin() + numPairs)
185   Записывает в result.numClosestPairs значение 1
186   Записывает в result.sqrDistance значение candidates[0].sqrDistance
187   Записывает в result.circle0Closest[0] значение candidates[0].circle0Closest
188   Записывает в result.circle1Closest[0] значение candidates[0].circle1Closest
189   Записывает в result.equidistant значение candidates[0].equidistant
190   Если (numRoots > 1 && candidates[1].sqrDistance == candidates[0].sqrDistance)
193     Записывает в result.numClosestPairs значение 2
194     Записывает в result.circle0Closest[1] значение candidates[1].circle0Closest
195     Записывает в result.circle1Closest[1] значение candidates[1].circle1Closest
198 Иначе
205   Вызывает DoQueryParallelPlanes(circle0, circle1, D, result)
208 Записывает в result.distance значение std::sqrt(result.sqrDistance)
209 Возвращает result
```

<a id="sym-642018"></a>

## gte::DCPQuery::SCPolynomial::SCPolynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 216 · function

```
gte::DCPQuery::SCPolynomial::SCPolynomial()
```

AST · строки 216–218

```
217 Пустое тело функции.
```

<a id="sym-642019"></a>

## gte::DCPQuery::SCPolynomial::SCPolynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 220 · function

```
gte::DCPQuery::SCPolynomial::SCPolynomial(Real oneTerm,Real cosTerm,Real sinTerm)
```

AST · строки 220–224

```
222 Записывает в mPoly[0] значение Polynomial1<Real>{ oneTerm, cosTerm }
223 Записывает в mPoly[1] значение Polynomial1<Real>{ sinTerm }
```

<a id="sym-642020"></a>

## gte::DCPQuery::SCPolynomial::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 226 · function

```
Polynomial1<Real> const & gte::DCPQuery::SCPolynomial::operator [] (unsigned int i) const
```

Возвращает результат индексирования mPoly значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mPoly.

Границы Ctags · строки 226–229

```
228 Возвращает mPoly[i]
```

<a id="sym-642021"></a>

## gte::DCPQuery::SCPolynomial::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 231 · function

```
Polynomial1<Real> & gte::DCPQuery::SCPolynomial::operator [] (unsigned int i)
```

Возвращает результат индексирования mPoly значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mPoly.

Границы Ctags · строки 231–234

```
233 Возвращает mPoly[i]
```

<a id="sym-642022"></a>

## gte::DCPQuery::SCPolynomial::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 236 · function

```
SCPolynomial gte::DCPQuery::SCPolynomial::operator +(SCPolynomial const & object) const
```

AST · строки 236–242

```
238 Объявляет — SCPolynomial result;
239 Записывает в result.mPoly[0] значение mPoly[0] + object.mPoly[0]
240 Записывает в result.mPoly[1] значение mPoly[1] + object.mPoly[1]
241 Возвращает result
```

<a id="sym-642023"></a>

## gte::DCPQuery::SCPolynomial::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 244 · function

```
SCPolynomial gte::DCPQuery::SCPolynomial::operator -(SCPolynomial const & object) const
```

AST · строки 244–250

```
246 Объявляет — SCPolynomial result;
247 Записывает в result.mPoly[0] значение mPoly[0] - object.mPoly[0]
248 Записывает в result.mPoly[1] значение mPoly[1] - object.mPoly[1]
249 Возвращает result
```

<a id="sym-642024"></a>

## gte::DCPQuery::SCPolynomial::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 252 · function

```
SCPolynomial gte::DCPQuery::SCPolynomial::operator *(SCPolynomial const & object) const
```

AST · строки 252–259

```
254 Объявляет — Polynomial1<Real> omcsqr{ (Real)1, (Real)0, (Real)-1 };
255 Объявляет — SCPolynomial result;
256 Записывает в result.mPoly[0] значение mPoly[0] * object.mPoly[0] + omcsqr * mPoly[1] * object.mPoly[1]
257 Записывает в result.mPoly[1] значение mPoly[0] * object.mPoly[1] + mPoly[1] * object.mPoly[0]
258 Возвращает result
```

<a id="sym-642025"></a>

## gte::DCPQuery::SCPolynomial::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 261 · function

```
SCPolynomial gte::DCPQuery::SCPolynomial::operator *(Real scalar) const
```

AST · строки 261–267

```
263 Объявляет — SCPolynomial result;
264 Записывает в result.mPoly[0] значение scalar * mPoly[0]
265 Записывает в result.mPoly[1] значение scalar * mPoly[1]
266 Возвращает result
```

<a id="sym-642026"></a>

## gte::DCPQuery::ClosestInfo::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 279 · function

```
bool gte::DCPQuery::ClosestInfo::operator <(ClosestInfo const & info) const
```

Результат определяет оператор < для левого операнда sqrDistance и правого операнда info.sqrDistance.

AST · строки 279–282

```
281 Возвращает sqrDistance < info.sqrDistance
```

<a id="sym-642027"></a>

## gte::DCPQuery::DoQueryParallelPlanes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistCircle3Circle3.h, строка 287 · function

```
void gte::DCPQuery::DoQueryParallelPlanes(Circle3<Real> const & circle0,Circle3<Real> const & circle1,Vector3<Real> const & D,Result & result)
```

AST · строки 287–380

```
290 Объявляет — Real N0dD = Dot(circle0.normal, D);
291 Объявляет — Vector3<Real> normProj = N0dD * circle0.normal;
292 Объявляет — Vector3<Real> compProj = D - normProj;
293 Объявляет — Vector3<Real> U = compProj;
294 Объявляет — Real d = Normalize(U);
299 Объявляет — Real r0 = circle0.radius, r1 = circle1.radius;
300 Объявляет — Real dmr1 = d - r1;
301 Объявляет — Real distance;
302 Если (dmr1 >= r0)
306   Записывает в distance значение dmr1 - r0
307   Записывает в result.numClosestPairs значение 1
308   Записывает в result.circle0Closest[0] значение circle0.center + r0 * U
309   Записывает в result.circle1Closest[0] значение circle1.center - r1 * U
310   Записывает в result.equidistant значение false
312 Иначе
315   Объявляет — Real dpr1 = d + r1;
316   Если (dpr1 <= r0)
319     Записывает в distance значение r0 - dpr1
320     Записывает в result.numClosestPairs значение 1
321     Если (d > (Real)0)
323       Записывает в result.circle0Closest[0] значение circle0.center + r0 * U
324       Записывает в result.circle1Closest[0] значение circle1.center + r1 * U
325       Записывает в result.equidistant значение false
327     Иначе
331       Записывает в U значение GetOrthogonal(circle0.normal, true)
332       Записывает в result.circle0Closest[0] значение circle0.center + r0 * U
333       Записывает в result.circle1Closest[0] значение circle1.center + r1 * U
334       Записывает в result.equidistant значение true
337   Иначе
337     Если (dmr1 <= -r0)
340       Записывает в distance значение -r0 - dmr1
341       Записывает в result.numClosestPairs значение 1
342       Если (d > (Real)0)
344         Записывает в result.circle0Closest[0] значение circle0.center - r0 * U
345         Записывает в result.circle1Closest[0] значение circle1.center - r1 * U
346         Записывает в result.equidistant значение false
348       Иначе
352         Записывает в U значение GetOrthogonal(circle0.normal, true)
353         Записывает в result.circle0Closest[0] значение circle0.center + r0 * U
354         Записывает в result.circle1Closest[0] значение circle1.center + r1 * U
355         Записывает в result.equidistant значение true
358     Иначе
363       Объявляет — Real r0sqr = r0 * r0, r1sqr = r1 * r1, dsqr = d * d;
364       Объявляет — Real s = ((Real)1 + (r0sqr - r1sqr) / dsqr) / (Real)2;
365       Объявляет — Real arg = std::max(r0sqr - dsqr * s * s, (Real)0);
366       Объявляет — Real h = std::sqrt(arg);
367       Объявляет — Vector3<Real> midpoint = circle0.center + s * compProj;
368       Объявляет — Vector3<Real> hNxU = h * Cross(circle0.normal, U);
369       Записывает в distance значение (Real)0
370       Записывает в result.numClosestPairs значение 2
371       Записывает в result.circle0Closest[0] значение midpoint + hNxU
372       Записывает в result.circle0Closest[1] значение midpoint - hNxU
373       Записывает в result.circle1Closest[0] значение result.circle0Closest[0] + normProj
374       Записывает в result.circle1Closest[1] значение result.circle0Closest[1] + normProj
375       Записывает в result.equidistant значение false
379 Записывает в result.sqrDistance значение distance * distance + N0dD * N0dD
```

<a id="sym-642028"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Line3<Real> const & line,AlignedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642035)

<a id="sym-642029"></a>

## gte::DCPQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 36 · prototype

```
void gte::DCPQuery::DoQuery(Vector3<Real> & point,Vector3<Real> & direction,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642036)

Комментарий исходника

```
Compute the distance and closest point between a line and an
axis-aligned box whose center is the origin.  On input, 'point' is the
line origin and 'direction' is the line direction.  On output, 'point'
is the point on the box closest to the line.  The 'direction' is
non-const to allow transforming the problem into the first octant.
```

<a id="sym-642030"></a>

## gte::DCPQuery::Face

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 40 · prototype

```
void gte::DCPQuery::Face(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & PmE,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642037)

<a id="sym-642031"></a>

## gte::DCPQuery::CaseNoZeros

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 44 · prototype

```
void gte::DCPQuery::CaseNoZeros(Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642038)

<a id="sym-642032"></a>

## gte::DCPQuery::Case0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 47 · prototype

```
void gte::DCPQuery::Case0(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642039)

<a id="sym-642033"></a>

## gte::DCPQuery::Case00

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 51 · prototype

```
void gte::DCPQuery::Case00(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642040)

<a id="sym-642034"></a>

## gte::DCPQuery::Case000

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 55 · prototype

```
void gte::DCPQuery::Case000(Vector3<Real> & pnt,Vector3<Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642041)

<a id="sym-642035"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 62 · function

```
DCPQuery<Real,Line3<Real>,AlignedBox3<Real>>::Result gte::DCPQuery::operator ()(Line3<Real> const & line,AlignedBox3<Real> const & box)
```

AST · строки 62–81

```
66 Объявляет — Vector3<Real> boxCenter, boxExtent;
67 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
68 Объявляет — Vector3<Real> point = line.origin - boxCenter;
69 Объявляет — Vector3<Real> direction = line.direction;
71 Объявляет — Result result;
72 Вызывает DoQuery(point, direction, boxExtent, result)
75 Записывает в result.closestPoint[0] значение line.origin + result.lineParameter*line.direction
79 Записывает в result.closestPoint[1] значение boxCenter + point
80 Возвращает result
```

<a id="sym-642036"></a>

## gte::DCPQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 84 · function

```
void gte::DCPQuery::DoQuery(Vector3<Real> & point,Vector3<Real> & direction,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 84–168

```
88 Записывает в result.sqrDistance значение (Real)0
89 Записывает в result.lineParameter значение (Real)0
92 Объявляет — bool reflect[3];
93 Цикл — for (int i = 0; i < 3; ++i)
95   Если (direction[i] < (Real)0)
97     Записывает в point[i] значение -point[i]
98     Записывает в direction[i] значение -direction[i]
99     Записывает в reflect[i] значение true
101   Иначе
103     Записывает в reflect[i] значение false
107 Если (direction[0] > (Real)0)
109   Если (direction[1] > (Real)0)
111     Если (direction[2] > (Real)0)
113       Вызывает CaseNoZeros(point, direction, boxExtent, result)
115     Иначе
117       Вызывает Case0(0, 1, 2, point, direction, boxExtent, result)
120   Иначе
122     Если (direction[2] > (Real)0)
124       Вызывает Case0(0, 2, 1, point, direction, boxExtent, result)
126     Иначе
128       Вызывает Case00(0, 1, 2, point, direction, boxExtent, result)
132 Иначе
134   Если (direction[1] > (Real)0)
136     Если (direction[2] > (Real)0)
138       Вызывает Case0(1, 2, 0, point, direction, boxExtent, result)
140     Иначе
142       Вызывает Case00(1, 0, 2, point, direction, boxExtent, result)
145   Иначе
147     Если (direction[2] > (Real)0)
149       Вызывает Case00(2, 0, 1, point, direction, boxExtent, result)
151     Иначе
153       Вызывает Case000(point, boxExtent, result)
159 Цикл — for (int i = 0; i < 3; ++i)
161   Если (reflect[i])
163     Записывает в point[i] значение -point[i]
167 Записывает в result.distance значение std::sqrt(result.sqrDistance)
```

<a id="sym-642037"></a>

## gte::DCPQuery::Face

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 171 · function

```
void gte::DCPQuery::Face(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & PmE,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 171–356

```
175 Объявляет — Vector3<Real> PpE;
176 Объявляет — Real lenSqr, inv, tmp, param, t, delta;
178 Записывает в PpE[i1] значение pnt[i1] + boxExtent[i1]
179 Записывает в PpE[i2] значение pnt[i2] + boxExtent[i2]
180 Если (dir[i0] * PpE[i1] >= dir[i1] * PmE[i0])
182   Если (dir[i0] * PpE[i2] >= dir[i2] * PmE[i0])
185     Записывает в pnt[i0] значение boxExtent[i0]
186     Записывает в inv значение ((Real)1) / dir[i0]
187     Обновляет pnt[i1] операцией -= с dir[i1] * PmE[i0] * inv
188     Обновляет pnt[i2] операцией -= с dir[i2] * PmE[i0] * inv
189     Записывает в result.lineParameter значение -PmE[i0] * inv
191   Иначе
194     Записывает в lenSqr значение dir[i0] * dir[i0] + dir[i2] * dir[i2]
195     Записывает в tmp значение lenSqr*PpE[i1] - dir[i1] * (dir[i0] * PmE[i0] + dir[i2] * PpE[i2])
197     Если (tmp <= ((Real)2)*lenSqr*boxExtent[i1])
199       Записывает в t значение tmp / lenSqr
200       Обновляет lenSqr операцией += с dir[i1] * dir[i1]
201       Записывает в tmp значение PpE[i1] - t
202       Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * tmp + dir[i2] * PpE[i2]
203       Записывает в param значение -delta / lenSqr
204       Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + tmp*tmp + PpE[i2] * PpE[i2] + delta*param
207       Записывает в result.lineParameter значение param
208       Записывает в pnt[i0] значение boxExtent[i0]
209       Записывает в pnt[i1] значение t - boxExtent[i1]
210       Записывает в pnt[i2] значение -boxExtent[i2]
212     Иначе
214       Обновляет lenSqr операцией += с dir[i1] * dir[i1]
215       Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PmE[i1] + dir[i2] * PpE[i2]
216       Записывает в param значение -delta / lenSqr
217       Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PmE[i1] * PmE[i1] + PpE[i2] * PpE[i2] + delta*param
220       Записывает в result.lineParameter значение param
221       Записывает в pnt[i0] значение boxExtent[i0]
222       Записывает в pnt[i1] значение boxExtent[i1]
223       Записывает в pnt[i2] значение -boxExtent[i2]
227 Иначе
229   Если (dir[i0] * PpE[i2] >= dir[i2] * PmE[i0])
232     Записывает в lenSqr значение dir[i0] * dir[i0] + dir[i1] * dir[i1]
233     Записывает в tmp значение lenSqr*PpE[i2] - dir[i2] * (dir[i0] * PmE[i0] + dir[i1] * PpE[i1])
235     Если (tmp <= ((Real)2)*lenSqr*boxExtent[i2])
237       Записывает в t значение tmp / lenSqr
238       Обновляет lenSqr операцией += с dir[i2] * dir[i2]
239       Записывает в tmp значение PpE[i2] - t
240       Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PpE[i1] + dir[i2] * tmp
241       Записывает в param значение -delta / lenSqr
242       Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PpE[i1] * PpE[i1] + tmp*tmp + delta*param
245       Записывает в result.lineParameter значение param
246       Записывает в pnt[i0] значение boxExtent[i0]
247       Записывает в pnt[i1] значение -boxExtent[i1]
248       Записывает в pnt[i2] значение t - boxExtent[i2]
250     Иначе
252       Обновляет lenSqr операцией += с dir[i2] * dir[i2]
253       Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PpE[i1] + dir[i2] * PmE[i2]
254       Записывает в param значение -delta / lenSqr
255       Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PpE[i1] * PpE[i1] + PmE[i2] * PmE[i2] + delta*param
258       Записывает в result.lineParameter значение param
259       Записывает в pnt[i0] значение boxExtent[i0]
260       Записывает в pnt[i1] значение -boxExtent[i1]
261       Записывает в pnt[i2] значение boxExtent[i2]
264   Иначе
267     Записывает в lenSqr значение dir[i0] * dir[i0] + dir[i2] * dir[i2]
268     Записывает в tmp значение lenSqr*PpE[i1] - dir[i1] * (dir[i0] * PmE[i0] + dir[i2] * PpE[i2])
270     Если (tmp >= (Real)0)
273       Если (tmp <= ((Real)2)*lenSqr*boxExtent[i1])
275         Записывает в t значение tmp / lenSqr
276         Обновляет lenSqr операцией += с dir[i1] * dir[i1]
277         Записывает в tmp значение PpE[i1] - t
278         Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * tmp + dir[i2] * PpE[i2]
279         Записывает в param значение -delta / lenSqr
280         Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + tmp*tmp + PpE[i2] * PpE[i2] + delta*param
283         Записывает в result.lineParameter значение param
284         Записывает в pnt[i0] значение boxExtent[i0]
285         Записывает в pnt[i1] значение t - boxExtent[i1]
286         Записывает в pnt[i2] значение -boxExtent[i2]
288       Иначе
290         Обновляет lenSqr операцией += с dir[i1] * dir[i1]
291         Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PmE[i1] + dir[i2] * PpE[i2]
293         Записывает в param значение -delta / lenSqr
294         Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PmE[i1] * PmE[i1] + PpE[i2] * PpE[i2] + delta*param
297         Записывает в result.lineParameter значение param
298         Записывает в pnt[i0] значение boxExtent[i0]
299         Записывает в pnt[i1] значение boxExtent[i1]
300         Записывает в pnt[i2] значение -boxExtent[i2]
302       Завершает вызов без значения
305     Записывает в lenSqr значение dir[i0] * dir[i0] + dir[i1] * dir[i1]
306     Записывает в tmp значение lenSqr*PpE[i2] - dir[i2] * (dir[i0] * PmE[i0] + dir[i1] * PpE[i1])
308     Если (tmp >= (Real)0)
311       Если (tmp <= ((Real)2)*lenSqr*boxExtent[i2])
313         Записывает в t значение tmp / lenSqr
314         Обновляет lenSqr операцией += с dir[i2] * dir[i2]
315         Записывает в tmp значение PpE[i2] - t
316         Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PpE[i1] + dir[i2] * tmp
317         Записывает в param значение -delta / lenSqr
318         Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PpE[i1] * PpE[i1] + tmp*tmp + delta*param
321         Записывает в result.lineParameter значение param
322         Записывает в pnt[i0] значение boxExtent[i0]
323         Записывает в pnt[i1] значение -boxExtent[i1]
324         Записывает в pnt[i2] значение t - boxExtent[i2]
326       Иначе
328         Обновляет lenSqr операцией += с dir[i2] * dir[i2]
329         Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PpE[i1] + dir[i2] * PmE[i2]
331         Записывает в param значение -delta / lenSqr
332         Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PpE[i1] * PpE[i1] + PmE[i2] * PmE[i2] + delta*param
335         Записывает в result.lineParameter значение param
336         Записывает в pnt[i0] значение boxExtent[i0]
337         Записывает в pnt[i1] значение -boxExtent[i1]
338         Записывает в pnt[i2] значение boxExtent[i2]
340       Завершает вызов без значения
344     Обновляет lenSqr операцией += с dir[i2] * dir[i2]
345     Записывает в delta значение dir[i0] * PmE[i0] + dir[i1] * PpE[i1] + dir[i2] * PpE[i2]
346     Записывает в param значение -delta / lenSqr
347     Обновляет result.sqrDistance операцией += с PmE[i0] * PmE[i0] + PpE[i1] * PpE[i1] + PpE[i2] * PpE[i2] + delta*param
350     Записывает в result.lineParameter значение param
351     Записывает в pnt[i0] значение boxExtent[i0]
352     Записывает в pnt[i1] значение -boxExtent[i1]
353     Записывает в pnt[i2] значение -boxExtent[i2]
```

<a id="sym-642038"></a>

## gte::DCPQuery::CaseNoZeros

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 359 · function

```
void gte::DCPQuery::CaseNoZeros(Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 359–398

```
363 Объявляет — Vector3<Real> PmE = pnt - boxExtent;
364 Объявляет — Real prodDxPy = dir[0] * PmE[1];
365 Объявляет — Real prodDyPx = dir[1] * PmE[0];
366 Объявляет — Real prodDzPx, prodDxPz, prodDzPy, prodDyPz;
368 Если (prodDyPx >= prodDxPy)
370   Записывает в prodDzPx значение dir[2] * PmE[0]
371   Записывает в prodDxPz значение dir[0] * PmE[2]
372   Если (prodDzPx >= prodDxPz)
375     Вызывает Face(0, 1, 2, pnt, dir, PmE, boxExtent, result)
377   Иначе
380     Вызывает Face(2, 0, 1, pnt, dir, PmE, boxExtent, result)
383 Иначе
385   Записывает в prodDzPy значение dir[2] * PmE[1]
386   Записывает в prodDyPz значение dir[1] * PmE[2]
387   Если (prodDzPy >= prodDyPz)
390     Вызывает Face(1, 2, 0, pnt, dir, PmE, boxExtent, result)
392   Иначе
395     Вызывает Face(2, 0, 1, pnt, dir, PmE, boxExtent, result)
```

<a id="sym-642039"></a>

## gte::DCPQuery::Case0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 401 · function

```
void gte::DCPQuery::Case0(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 401–466

```
405 Объявляет — Real PmE0 = pnt[i0] - boxExtent[i0];
406 Объявляет — Real PmE1 = pnt[i1] - boxExtent[i1];
407 Объявляет — Real prod0 = dir[i1] * PmE0;
408 Объявляет — Real prod1 = dir[i0] * PmE1;
409 Объявляет — Real delta, invLSqr, inv;
411 Если (prod0 >= prod1)
414   Записывает в pnt[i0] значение boxExtent[i0]
416   Объявляет — Real PpE1 = pnt[i1] + boxExtent[i1];
417   Записывает в delta значение prod0 - dir[i0] * PpE1
418   Если (delta >= (Real)0)
420     Записывает в invLSqr значение ((Real)1) / (dir[i0] * dir[i0] + dir[i1] * dir[i1])
421     Обновляет result.sqrDistance операцией += с delta*delta*invLSqr
422     Записывает в pnt[i1] значение -boxExtent[i1]
423     Записывает в result.lineParameter значение -(dir[i0] * PmE0 + dir[i1] * PpE1)*invLSqr
425   Иначе
427     Записывает в inv значение ((Real)1) / dir[i0]
428     Обновляет pnt[i1] операцией -= с prod0*inv
429     Записывает в result.lineParameter значение -PmE0*inv
432 Иначе
435   Записывает в pnt[i1] значение boxExtent[i1]
437   Объявляет — Real PpE0 = pnt[i0] + boxExtent[i0];
438   Записывает в delta значение prod1 - dir[i1] * PpE0
439   Если (delta >= (Real)0)
441     Записывает в invLSqr значение ((Real)1) / (dir[i0] * dir[i0] + dir[i1] * dir[i1])
442     Обновляет result.sqrDistance операцией += с delta*delta*invLSqr
443     Записывает в pnt[i0] значение -boxExtent[i0]
444     Записывает в result.lineParameter значение -(dir[i0] * PpE0 + dir[i1] * PmE1)*invLSqr
446   Иначе
448     Записывает в inv значение ((Real)1) / dir[i1]
449     Обновляет pnt[i0] операцией -= с prod1*inv
450     Записывает в result.lineParameter значение -PmE1*inv
454 Если (pnt[i2] < -boxExtent[i2])
456   Записывает в delta значение pnt[i2] + boxExtent[i2]
457   Обновляет result.sqrDistance операцией += с delta*delta
458   Записывает в pnt[i2] значение -boxExtent[i2]
460 Иначе
460   Если (pnt[i2] > boxExtent[i2])
462     Записывает в delta значение pnt[i2] - boxExtent[i2]
463     Обновляет result.sqrDistance операцией += с delta*delta
464     Записывает в pnt[i2] значение boxExtent[i2]
```

<a id="sym-642040"></a>

## gte::DCPQuery::Case00

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 469 · function

```
void gte::DCPQuery::Case00(int i0,int i1,int i2,Vector3<Real> & pnt,Vector3<Real> const & dir,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 469–504

```
473 Объявляет — Real delta;
475 Записывает в result.lineParameter значение (boxExtent[i0] - pnt[i0]) / dir[i0]
477 Записывает в pnt[i0] значение boxExtent[i0]
479 Если (pnt[i1] < -boxExtent[i1])
481   Записывает в delta значение pnt[i1] + boxExtent[i1]
482   Обновляет result.sqrDistance операцией += с delta*delta
483   Записывает в pnt[i1] значение -boxExtent[i1]
485 Иначе
485   Если (pnt[i1] > boxExtent[i1])
487     Записывает в delta значение pnt[i1] - boxExtent[i1]
488     Обновляет result.sqrDistance операцией += с delta*delta
489     Записывает в pnt[i1] значение boxExtent[i1]
492 Если (pnt[i2] < -boxExtent[i2])
494   Записывает в delta значение pnt[i2] + boxExtent[i2]
495   Обновляет result.sqrDistance операцией += с delta*delta
496   Записывает в pnt[i2] значение -boxExtent[i2]
498 Иначе
498   Если (pnt[i2] > boxExtent[i2])
500     Записывает в delta значение pnt[i2] - boxExtent[i2]
501     Обновляет result.sqrDistance операцией += с delta*delta
502     Записывает в pnt[i2] значение boxExtent[i2]
```

<a id="sym-642041"></a>

## gte::DCPQuery::Case000

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3AlignedBox3.h, строка 507 · function

```
void gte::DCPQuery::Case000(Vector3<Real> & pnt,Vector3<Real> const & boxExtent,Result & result)
```

AST · строки 507–550

```
510 Объявляет — Real delta;
512 Если (pnt[0] < -boxExtent[0])
514   Записывает в delta значение pnt[0] + boxExtent[0]
515   Обновляет result.sqrDistance операцией += с delta*delta
516   Записывает в pnt[0] значение -boxExtent[0]
518 Иначе
518   Если (pnt[0] > boxExtent[0])
520     Записывает в delta значение pnt[0] - boxExtent[0]
521     Обновляет result.sqrDistance операцией += с delta*delta
522     Записывает в pnt[0] значение boxExtent[0]
525 Если (pnt[1] < -boxExtent[1])
527   Записывает в delta значение pnt[1] + boxExtent[1]
528   Обновляет result.sqrDistance операцией += с delta*delta
529   Записывает в pnt[1] значение -boxExtent[1]
531 Иначе
531   Если (pnt[1] > boxExtent[1])
533     Записывает в delta значение pnt[1] - boxExtent[1]
534     Обновляет result.sqrDistance операцией += с delta*delta
535     Записывает в pnt[1] значение boxExtent[1]
538 Если (pnt[2] < -boxExtent[2])
540   Записывает в delta значение pnt[2] + boxExtent[2]
541   Обновляет result.sqrDistance операцией += с delta*delta
542   Записывает в pnt[2] значение -boxExtent[2]
544 Иначе
544   Если (pnt[2] > boxExtent[2])
546     Записывает в delta значение pnt[2] - boxExtent[2]
547     Обновляет result.sqrDistance операцией += с delta*delta
548     Записывает в pnt[2] значение boxExtent[2]
```

<a id="sym-642042"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 48 · prototype

```
Result gte::DCPQuery::operator ()(Line3<Real> const & line,Circle3<Real> const & circle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642047)

Комментарий исходника

```
The polynomial-based algorithm.  Type Real can be floating-point or
rational.
```

<a id="sym-642043"></a>

## gte::DCPQuery::Robust

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 55 · prototype

```
Result gte::DCPQuery::Robust(Line3<Real> const & line,Circle3<Real> const & circle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642048)

Комментарий исходника

```
The nonpolynomial-based algorithm that uses bisection.  Because the
bisection is iterative, you should choose Real to be a floating-point
type.  However, the algorithm will still work for a rational type, but
it is costly because of the increase in arbitrary-size integers used
during the bisection.
```

<a id="sym-642044"></a>

## gte::DCPQuery::ClosestInfo::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 65 · function

```
bool gte::DCPQuery::ClosestInfo::operator <(ClosestInfo const & info) const
```

Результат определяет оператор < для левого операнда sqrDistance и правого операнда info.sqrDistance.

AST · строки 65–68

```
67 Возвращает sqrDistance < info.sqrDistance
```

<a id="sym-642045"></a>

## gte::DCPQuery::GetPair

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 71 · prototype

```
void gte::DCPQuery::GetPair(Line3<Real> const & line,Circle3<Real> const & circle,Vector3<Real> const & D,Real t,Vector3<Real> & lineClosest,Vector3<Real> & circleClosest)
```

[Разбор связанной реализации](symbols-0643.md#sym-642049)

<a id="sym-642046"></a>

## gte::DCPQuery::Bisect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 78 · prototype

```
Real gte::DCPQuery::Bisect(Real m2b2,Real rm0sqr,Real m0sqr,Real b1sqr,Real smin,Real smax)
```

[Разбор связанной реализации](symbols-0643.md#sym-642050)

Комментарий исходника

```
Support for Robust(...).  Bisect the function
F(s) = s + m2b2 - r*m0sqr*s/sqrt(m0sqr*s*s + b1sqr)
on the specified interval [smin,smax].
```

<a id="sym-642047"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 85 · function

```
DCPQuery<Real,Line3<Real>,Circle3<Real>>::Result gte::DCPQuery::operator ()(Line3<Real> const & line,Circle3<Real> const & circle)
```

AST · строки 85–228

```
88 Объявляет — Result result;
89 Объявляет — Vector3<Real> const vzero = Vector3<Real>::Zero();
90 Объявляет — Real const zero = (Real)0;
92 Объявляет — Vector3<Real> D = line.origin - circle.center;
93 Объявляет — Vector3<Real> NxM = Cross(circle.normal, line.direction);
94 Объявляет — Vector3<Real> NxD = Cross(circle.normal, D);
95 Объявляет — Real t;
97 Если (NxM != vzero)
99   Если (NxD != vzero)
101     Объявляет — Real NdM = Dot(circle.normal, line.direction);
102     Если (NdM != zero)
106       Объявляет — Real a = Dot(NxM, NxM), b = Dot(NxM, NxD);
107       Объявляет — Real c = Dot(NxD, NxD), d = Dot(line.direction, D);
108       Объявляет — Real rsqr = circle.radius * circle.radius;
109       Объявляет — Real asqr = a * a, bsqr = b * b, dsqr = d * d;
110       Объявляет — Real h0 = c * dsqr - bsqr * rsqr;
111       Объявляет — Real h1 = 2 * (c * d + b * dsqr - a * b * rsqr);
112       Объявляет — Real h2 = c + 4 * b * d + a * dsqr - asqr * rsqr;
113       Объявляет — Real h3 = 2 * (b + a * d);
114       Объявляет — Real h4 = a;
116       Объявляет — std::map<Real, int> rmMap;
117       Вызывает RootsPolynomial<Real>::template SolveQuartic<Real>( h0, h1, h2, h3, h4, rmMap)
119       Объявляет — std::array<ClosestInfo, 4> candidates;
120       Объявляет — int numRoots = 0;
121       Перебор — for (auto const& rm : rmMap)
123         Записывает в t значение rm.first
124         Объявляет — ClosestInfo info;
125         Объявляет — Vector3<Real> NxDelta = NxD + t * NxM;
126         Если (NxDelta != vzero)
128           Вызывает GetPair(line, circle, D,t, info.lineClosest, info.circleClosest)
130           Записывает в info.equidistant значение false
132         Иначе
134           Объявляет — Vector3<Real> U = GetOrthogonal(circle.normal, true);
135           Записывает в info.lineClosest значение circle.center
136           Записывает в info.circleClosest значение circle.center + circle.radius * U
138           Записывает в info.equidistant значение true
140         Объявляет — Vector3<Real> diff = info.lineClosest - info.circleClosest;
141         Записывает в info.sqrDistance значение Dot(diff, diff)
142         Записывает в candidates[numRoots++] значение info
145       Вызывает std::sort(candidates.begin(), candidates.begin() + numRoots)
147       Записывает в result.numClosestPairs значение 1
148       Записывает в result.lineClosest[0] значение candidates[0].lineClosest
149       Записывает в result.circleClosest[0] значение candidates[0].circleClosest
150       Если (numRoots > 1 && candidates[1].sqrDistance == candidates[0].sqrDistance)
153         Записывает в result.numClosestPairs значение 2
154         Записывает в result.lineClosest[1] значение candidates[1].lineClosest
155         Записывает в result.circleClosest[1] значение candidates[1].circleClosest
158     Иначе
162       Объявляет — Real u = Dot(NxM, D), v = Dot(line.direction, D);
163       Объявляет — Real discr = circle.radius * circle.radius - u * u;
164       Если (discr > zero)
166         Записывает в result.numClosestPairs значение 2
167         Объявляет — Real rootDiscr = std::sqrt(discr);
168         Записывает в t значение -v + rootDiscr
169         Вызывает GetPair(line, circle, D, t, result.lineClosest[0], result.circleClosest[0])
171         Записывает в t значение -v - rootDiscr
172         Вызывает GetPair(line, circle, D, t, result.lineClosest[1], result.circleClosest[1])
175       Иначе
177         Записывает в result.numClosestPairs значение 1
178         Записывает в t значение -v
179         Вызывает GetPair(line, circle, D, t, result.lineClosest[0], result.circleClosest[0])
184   Иначе
190     Записывает в result.numClosestPairs значение 2
191     Записывает в t значение circle.radius * Length(NxM)
192     Вызывает GetPair(line, circle, D, t, result.lineClosest[0], result.circleClosest[0])
194     Записывает в t значение -t
195     Вызывает GetPair(line, circle, D, t, result.lineClosest[1], result.circleClosest[1])
198   Записывает в result.equidistant значение false
200 Иначе
202   Если (NxD != vzero)
206     Записывает в result.numClosestPairs значение 1
207     Записывает в t значение -Dot(line.direction, D)
208     Вызывает GetPair(line, circle, D, t, result.lineClosest[0], result.circleClosest[0])
210     Записывает в result.equidistant значение false
212   Иначе
216     Объявляет — Vector3<Real> U = GetOrthogonal(circle.normal, true);
217     Записывает в result.numClosestPairs значение 1
218     Записывает в result.lineClosest[0] значение circle.center
219     Записывает в result.circleClosest[0] значение circle.center + circle.radius * U
220     Записывает в result.equidistant значение true
224 Объявляет — Vector3<Real> diff = result.lineClosest[0] - result.circleClosest[0];
225 Записывает в result.sqrDistance значение Dot(diff, diff)
226 Записывает в result.distance значение std::sqrt(result.sqrDistance)
227 Возвращает result
```

<a id="sym-642048"></a>

## gte::DCPQuery::Robust

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 232 · function

```
DCPQuery<Real,Line3<Real>,Circle3<Real>>::Result gte::DCPQuery::Robust(Line3<Real> const & line,Circle3<Real> const & circle)
```

AST · строки 232–426

```
236 Объявляет — Result result;
237 Объявляет — Vector3<Real> vzero = Vector3<Real>::Zero();
238 Объявляет — Real const zero = (Real)0;
240 Объявляет — Vector3<Real> D = line.origin - circle.center;
241 Объявляет — Vector3<Real> MxN = Cross(line.direction, circle.normal);
242 Объявляет — Vector3<Real> DxN = Cross(D, circle.normal);
244 Объявляет — Real m0sqr = Dot(MxN, MxN);
245 Если (m0sqr > zero)
248   Объявляет — Vector3<Real> P0, P1;
249   Объявляет — Real s, t;
250   Объявляет — int numRoots = 0;
251   Объявляет — std::array<Real, 3> roots;
256   Объявляет — Real m0 = std::sqrt(m0sqr);
257   Объявляет — Real rm0 = circle.radius * m0;
258   Объявляет — Real lambda = -Dot(MxN, DxN) / m0sqr;
259   Объявляет — Vector3<Real> oldD = D;
260   Обновляет D операцией += с lambda * line.direction
261   Обновляет DxN операцией += с lambda * MxN
262   Объявляет — Real m2b2 = Dot(line.direction, D);
263   Объявляет — Real b1sqr = Dot(DxN, DxN);
264   Если (b1sqr > zero)
268     Объявляет — Real b1 = std::sqrt(b1sqr);
269     Объявляет — Real rm0sqr = circle.radius * m0sqr;
270     Если (rm0sqr > b1)
272       Объявляет — Real const twoThirds = (Real)2 / (Real)3;
273       Объявляет — Real sHat = std::sqrt(std::pow(rm0sqr * b1sqr, twoThirds) - b1sqr) / m0;
274       Объявляет — Real gHat = rm0sqr * sHat / std::sqrt(m0sqr * sHat * sHat + b1sqr);
275       Объявляет — Real cutoff = gHat - sHat;
276       Если (m2b2 <= -cutoff)
278         Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2, -m2b2 + rm0)
280         Записывает в roots[numRoots++] значение s
281         Если (m2b2 == -cutoff)
283           Записывает в roots[numRoots++] значение -sHat
286       Иначе
286         Если (m2b2 >= cutoff)
288           Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2 - rm0, -m2b2)
290           Записывает в roots[numRoots++] значение s
291           Если (m2b2 == cutoff)
293             Записывает в roots[numRoots++] значение sHat
296         Иначе
298           Если (m2b2 <= zero)
300             Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2, -m2b2 + rm0)
302             Записывает в roots[numRoots++] значение s
303             Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2 - rm0, -sHat)
305             Записывает в roots[numRoots++] значение s
307           Иначе
309             Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2 - rm0, -m2b2)
311             Записывает в roots[numRoots++] значение s
312             Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, sHat, -m2b2 + rm0)
314             Записывает в roots[numRoots++] значение s
318     Иначе
320       Если (m2b2 < zero)
322         Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2, -m2b2 + rm0)
325       Иначе
325         Если (m2b2 > zero)
327           Записывает в s значение Bisect(m2b2, rm0sqr, m0sqr, b1sqr, -m2b2 - rm0, -m2b2)
330         Иначе
332           Записывает в s значение zero
334       Записывает в roots[numRoots++] значение s
337   Иначе
340     Если (m2b2 < zero)
342       Записывает в s значение -m2b2 + rm0
343       Записывает в roots[numRoots++] значение s
345     Иначе
345       Если (m2b2 > zero)
347         Записывает в s значение -m2b2 - rm0
348         Записывает в roots[numRoots++] значение s
350       Иначе
352         Записывает в s значение -m2b2 + rm0
353         Записывает в roots[numRoots++] значение s
354         Записывает в s значение -m2b2 - rm0
355         Записывает в roots[numRoots++] значение s
359   Объявляет — std::array<ClosestInfo, 4> candidates;
360   Цикл — for (int i = 0; i < numRoots; ++i)
362     Записывает в t значение roots[i] + lambda
363     Объявляет — ClosestInfo info;
364     Объявляет — Vector3<Real> NxDelta = Cross(circle.normal, oldD + t * line.direction);
366     Если (NxDelta != vzero)
368       Вызывает GetPair(line, circle, oldD, t, info.lineClosest, info.circleClosest)
370       Записывает в info.equidistant значение false
372     Иначе
374       Объявляет — Vector3<Real> U = GetOrthogonal(circle.normal, true);
375       Записывает в info.lineClosest значение circle.center
376       Записывает в info.circleClosest значение circle.center + circle.radius * U
377       Записывает в info.equidistant значение true
379     Объявляет — Vector3<Real> diff = info.lineClosest - info.circleClosest;
380     Записывает в info.sqrDistance значение Dot(diff, diff)
381     Записывает в candidates[i] значение info
384   Вызывает std::sort(candidates.begin(), candidates.begin() + numRoots)
386   Записывает в result.numClosestPairs значение 1
387   Записывает в result.lineClosest[0] значение candidates[0].lineClosest
388   Записывает в result.circleClosest[0] значение candidates[0].circleClosest
389   Если (numRoots > 1 && candidates[1].sqrDistance == candidates[0].sqrDistance)
392     Записывает в result.numClosestPairs значение 2
393     Записывает в result.lineClosest[1] значение candidates[1].lineClosest
394     Записывает в result.circleClosest[1] значение candidates[1].circleClosest
397   Записывает в result.equidistant значение false
399 Иначе
402   Если (DxN != vzero)
405     Записывает в result.numClosestPairs значение 1
406     Вызывает GetPair(line, circle, D, -Dot(line.direction, D), result.lineClosest[0], result.circleClosest[0])
408     Записывает в result.equidistant значение false
410   Иначе
414     Объявляет — Vector3<Real> U = GetOrthogonal(circle.normal, true);
415     Записывает в result.numClosestPairs значение 1
416     Записывает в result.lineClosest[0] значение circle.center
417     Записывает в result.circleClosest[0] значение circle.center + circle.radius * U
418     Записывает в result.equidistant значение true
422 Объявляет — Vector3<Real> diff = result.lineClosest[0] - result.circleClosest[0];
423 Записывает в result.sqrDistance значение Dot(diff, diff)
424 Записывает в result.distance значение std::sqrt(result.sqrDistance)
425 Возвращает result
```

<a id="sym-642049"></a>

## gte::DCPQuery::GetPair

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 429 · function

```
void gte::DCPQuery::GetPair(Line3<Real> const & line,Circle3<Real> const & circle,Vector3<Real> const & D,Real t,Vector3<Real> & lineClosest,Vector3<Real> & circleClosest)
```

AST · строки 429–439

```
434 Объявляет — Vector3<Real> delta = D + t * line.direction;
435 Записывает в lineClosest значение circle.center + delta
436 Обновляет delta операцией -= с Dot(circle.normal, delta) * circle.normal
437 Вызывает Normalize(delta)
438 Записывает в circleClosest значение circle.center + circle.radius * delta
```

<a id="sym-642050"></a>

## gte::DCPQuery::Bisect

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 442 · function

```
Real gte::DCPQuery::Bisect(Real m2b2,Real rm0sqr,Real m0sqr,Real b1sqr,Real smin,Real smax)
```

AST · строки 442–462

```
445 Объявляет — std::function<Real(Real)> G = [&, m2b2, rm0sqr, m0sqr, b1sqr](Real s) { return s + m2b2 - rm0sqr*s / std::sqrt(m0sqr*s*s + b1sqr); };
455 Объявляет — unsigned int const maxIterations = GTE_C_MAX_BISECTIONS_GENERIC;
456 Объявляет — Real root;
457 Вызывает RootsBisection<Real>::Find(G, smin, smax, (Real)-1, (Real)+1, maxIterations, root)
459 Объявляет — Real gmin;
460 Записывает в gmin значение G(root)
461 Возвращает root
```

<a id="sym-642051"></a>

## gte::DCPQuery::Bisect::__anon4497d5c30102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Circle3.h, строка 446 · function

```
gte::DCPQuery::Bisect::__anon4497d5c30102(Real s)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [&, m2b2, rm0sqr, m0sqr, b1sqr]
447 Возвращает s + m2b2 - rm0sqr*s / std::sqrt(m0sqr*s*s + b1sqr)
```

<a id="sym-642052"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3OrientedBox3.h, строка 30 · prototype

```
Result gte::DCPQuery::operator ()(Line3<Real> const & line,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642053)

<a id="sym-642053"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3OrientedBox3.h, строка 36 · function

```
DCPQuery<Real,Line3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(Line3<Real> const & line,OrientedBox3<Real> const & box)
```

AST · строки 36–63

```
41 Объявляет — Vector3<Real> diff = line.origin - box.center;
42 Объявляет — Vector3<Real> point, direction;
43 Цикл — for (int i = 0; i < 3; ++i)
45   Записывает в point[i] значение Dot(diff, box.axis[i])
46   Записывает в direction[i] значение Dot(line.direction, box.axis[i])
49 Объявляет — Result result;
50 Вызывает this->DoQuery(point, direction, box.extent, result)
53 Записывает в result.closestPoint[0] значение line.origin + result.lineParameter*line.direction
57 Записывает в result.closestPoint[1] значение box.center
58 Цикл — for (int i = 0; i < 3; ++i)
60   Обновляет result.closestPoint[1] операцией += с point[i] * box.axis[i]
62 Возвращает result
```

<a id="sym-642054"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Rectangle3.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Line3<Real> const & line,Rectangle3<Real> const & rectangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642055)

<a id="sym-642055"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Rectangle3.h, строка 41 · function

```
DCPQuery<Real,Line3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Line3<Real> const & line,Rectangle3<Real> const & rectangle)
```

AST · строки 41–137

```
44 Объявляет — Result result;
48 Объявляет — Vector3<Real> N = Cross(rectangle.axis[0], rectangle.axis[1]);
49 Объявляет — Real NdD = Dot(N, line.direction);
50 Если (std::abs(NdD) > (Real)0)
54   Объявляет — Vector3<Real> diff = line.origin - rectangle.center;
55   Объявляет — Vector3<Real> basis[3];
56   Записывает в basis[0] значение line.direction
57   Вызывает ComputeOrthogonalComplement<Real>(1, basis)
58   Объявляет — Real UdD0 = Dot(basis[1], rectangle.axis[0]);
59   Объявляет — Real UdD1 = Dot(basis[1], rectangle.axis[1]);
60   Объявляет — Real UdPmC = Dot(basis[1], diff);
61   Объявляет — Real VdD0 = Dot(basis[2], rectangle.axis[0]);
62   Объявляет — Real VdD1 = Dot(basis[2], rectangle.axis[1]);
63   Объявляет — Real VdPmC = Dot(basis[2], diff);
64   Объявляет — Real invDet = ((Real)1) / (UdD0*VdD1 - UdD1*VdD0);
67   Объявляет — Real s0 = (VdD1*UdPmC - UdD1*VdPmC)*invDet;
68   Объявляет — Real s1 = (UdD0*VdPmC - VdD0*UdPmC)*invDet;
70   Если (std::abs(s0) <= rectangle.extent[0] && std::abs(s1) <= rectangle.extent[1])
74     Объявляет — Real DdD0 = Dot(line.direction, rectangle.axis[0]);
75     Объявляет — Real DdD1 = Dot(line.direction, rectangle.axis[1]);
76     Объявляет — Real DdDiff = Dot(line.direction, diff);
77     Записывает в result.lineParameter значение s0*DdD0 + s1*DdD1 - DdDiff
80     Записывает в result.rectangleParameter[0] значение s0
81     Записывает в result.rectangleParameter[1] значение s1
84     Записывает в result.closestPoint[0] значение line.origin + result.lineParameter*line.direction
87     Записывает в result.closestPoint[1] значение rectangle.center + s0*rectangle.axis[0] + s1*rectangle.axis[1]
90     Записывает в result.distance значение (Real)0
91     Записывает в result.sqrDistance значение (Real)0
92     Возвращает result
101 Записывает в result.distance значение std::numeric_limits<Real>::max()
102 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
103 Объявляет — Vector3<Real> scaledDir[2] = { rectangle.extent[0] * rectangle.axis[0], rectangle.extent[1] * rectangle.axis[1] };
108 Цикл — for (int i1 = 0, omi1 = 1; i1 <= 1; ++i1, --omi1)
110   Цикл — for (int i0 = -1; i0 <= 1; i0 += 2)
112     Объявляет — Vector3<Real> segCenter = rectangle.center + scaledDir[i1] * (Real)i0;
114     Объявляет — Vector3<Real> segDirection = rectangle.axis[omi1];
115     Объявляет — Real segExtent = rectangle.extent[omi1];
116     Объявляет — Segment3<Real> segment(segCenter, segDirection, segExtent);
118     Объявляет — DCPQuery<Real, Line3<Real>, Segment3<Real>> query;
119     Объявляет — auto lsResult = query(line, segment);
120     Если (lsResult.sqrDistance < result.sqrDistance)
122       Записывает в result.sqrDistance значение lsResult.sqrDistance
123       Записывает в result.distance значение lsResult.distance
124       Записывает в result.lineParameter значение lsResult.parameter[0]
125       Объявляет — Real ratio = lsResult.parameter[1] / segExtent;
126       Записывает в result.rectangleParameter[0] значение rectangle.extent[0] * (omi1 * i0 + i1 * ratio)
128       Записывает в result.rectangleParameter[1] значение rectangle.extent[1] * (i1 * i0 + omi1 * ratio)
130       Записывает в result.closestPoint[0] значение lsResult.closestPoint[0]
131       Записывает в result.closestPoint[1] значение lsResult.closestPoint[1]
136 Возвращает result
```

<a id="sym-642056"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Triangle3.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642057)

<a id="sym-642057"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLine3Triangle3.h, строка 36 · function

```
DCPQuery<Real,Line3<Real>,Triangle3<Real>>::Result gte::DCPQuery::operator ()(Line3<Real> const & line,Triangle3<Real> const & triangle)
```

AST · строки 36–124

```
39 Объявляет — Result result;
42 Объявляет — Vector3<Real> edge0 = triangle.v[1] - triangle.v[0];
43 Объявляет — Vector3<Real> edge1 = triangle.v[2] - triangle.v[0];
44 Объявляет — Vector3<Real> normal = UnitCross(edge0, edge1);
45 Объявляет — Real NdD = Dot(normal, line.direction);
46 Если (std::abs(NdD) > (Real)0)
50   Объявляет — Vector3<Real> diff = line.origin - triangle.v[0];
51   Объявляет — Vector3<Real> basis[3];
52   Записывает в basis[0] значение line.direction
53   Вызывает ComputeOrthogonalComplement<Real>(1, basis)
54   Объявляет — Real UdE0 = Dot(basis[1], edge0);
55   Объявляет — Real UdE1 = Dot(basis[1], edge1);
56   Объявляет — Real UdDiff = Dot(basis[1], diff);
57   Объявляет — Real VdE0 = Dot(basis[2], edge0);
58   Объявляет — Real VdE1 = Dot(basis[2], edge1);
59   Объявляет — Real VdDiff = Dot(basis[2], diff);
60   Объявляет — Real invDet = ((Real)1) / (UdE0*VdE1 - UdE1*VdE0);
63   Объявляет — Real b1 = (VdE1*UdDiff - UdE1*VdDiff)*invDet;
64   Объявляет — Real b2 = (UdE0*VdDiff - VdE0*UdDiff)*invDet;
65   Объявляет — Real b0 = (Real)1 - b1 - b2;
67   Если (b0 >= (Real)0 && b1 >= (Real)0 && b2 >= (Real)0)
70     Объявляет — Real DdE0 = Dot(line.direction, edge0);
71     Объявляет — Real DdE1 = Dot(line.direction, edge1);
72     Объявляет — Real DdDiff = Dot(line.direction, diff);
73     Записывает в result.lineParameter значение b1*DdE0 + b2*DdE1 - DdDiff
76     Записывает в result.triangleParameter[0] значение b0
77     Записывает в result.triangleParameter[1] значение b1
78     Записывает в result.triangleParameter[2] значение b2
81     Записывает в result.closestPoint[0] значение line.origin + result.lineParameter*line.direction
83     Записывает в result.closestPoint[1] значение triangle.v[0] + b1*edge0 + b2*edge1
85     Записывает в result.distance значение (Real)0
86     Записывает в result.sqrDistance значение (Real)0
87     Возвращает result
96 Записывает в result.distance значение std::numeric_limits<Real>::max()
97 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
98 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
100   Объявляет — Vector3<Real> segCenter = ((Real)0.5)*(triangle.v[i0] + triangle.v[i1]);
102   Объявляет — Vector3<Real> segDirection = triangle.v[i1] - triangle.v[i0];
103   Объявляет — Real segExtent = ((Real)0.5)*Normalize(segDirection);
104   Объявляет — Segment3<Real> segment(segCenter, segDirection, segExtent);
106   Объявляет — DCPQuery<Real, Line3<Real>, Segment3<Real>> query;
107   Объявляет — auto lsResult = query(line, segment);
108   Если (lsResult.sqrDistance < result.sqrDistance)
110     Записывает в result.sqrDistance значение lsResult.sqrDistance
111     Записывает в result.distance значение lsResult.distance
112     Записывает в result.lineParameter значение lsResult.parameter[0]
113     Записывает в result.triangleParameter[i0] значение ((Real)0.5)*((Real)1 - lsResult.parameter[0] / segExtent)
115     Записывает в result.triangleParameter[i1] значение (Real)1 - result.triangleParameter[i0]
117     Записывает в result.triangleParameter[3 - i0 - i1] значение (Real)0
118     Записывает в result.closestPoint[0] значение lsResult.closestPoint[0]
119     Записывает в result.closestPoint[1] значение lsResult.closestPoint[1]
123 Возвращает result
```

<a id="sym-642058"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineLine.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Line<N,Real> const & line0,Line<N,Real> const & line1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642059)

<a id="sym-642059"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineLine.h, строка 43 · function

```
DCPQuery<Real,Line<N,Real>,Line<N,Real>>::Result gte::DCPQuery::operator ()(Line<N,Real> const & line0,Line<N,Real> const & line1)
```

AST · строки 43–76

```
46 Объявляет — Result result;
48 Объявляет — Vector<N, Real> diff = line0.origin - line1.origin;
49 Объявляет — Real a01 = -Dot(line0.direction, line1.direction);
50 Объявляет — Real b0 = Dot(diff, line0.direction);
51 Объявляет — Real s0, s1;
53 Если (std::abs(a01) < (Real)1)
56   Объявляет — Real det = (Real)1 - a01 * a01;
57   Объявляет — Real b1 = -Dot(diff, line1.direction);
58   Записывает в s0 значение (a01 * b1 - b0) / det
59   Записывает в s1 значение (a01 * b0 - b1) / det
61 Иначе
64   Записывает в s0 значение -b0
65   Записывает в s1 значение (Real)0
68 Записывает в result.parameter[0] значение s0
69 Записывает в result.parameter[1] значение s1
70 Записывает в result.closestPoint[0] значение line0.origin + s0 * line0.direction
71 Записывает в result.closestPoint[1] значение line1.origin + s1 * line1.direction
72 Записывает в diff значение result.closestPoint[0] - result.closestPoint[1]
73 Записывает в result.sqrDistance значение Dot(diff, diff)
74 Записывает в result.distance значение std::sqrt(result.sqrDistance)
75 Возвращает result
```

<a id="sym-642060"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineRay.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Line<N,Real> const & line,Ray<N,Real> const & ray)
```

[Разбор связанной реализации](symbols-0643.md#sym-642061)

<a id="sym-642061"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineRay.h, строка 44 · function

```
DCPQuery<Real,Line<N,Real>,Ray<N,Real>>::Result gte::DCPQuery::operator ()(Line<N,Real> const & line,Ray<N,Real> const & ray)
```

AST · строки 44–88

```
47 Объявляет — Result result;
49 Объявляет — Vector<N, Real> diff = line.origin - ray.origin;
50 Объявляет — Real a01 = -Dot(line.direction, ray.direction);
51 Объявляет — Real b0 = Dot(diff, line.direction);
52 Объявляет — Real s0, s1;
54 Если (std::abs(a01) < (Real)1)
56   Объявляет — Real b1 = -Dot(diff, ray.direction);
57   Записывает в s1 значение a01 * b0 - b1
59   Если (s1 >= (Real)0)
62     Объявляет — Real det = (Real)1 - a01 * a01;
63     Записывает в s0 значение (a01 * b1 - b0) / det
64     Обновляет s1 операцией /= с det
66   Иначе
69     Записывает в s0 значение -b0
70     Записывает в s1 значение (Real)0
73 Иначе
76   Записывает в s0 значение -b0
77   Записывает в s1 значение (Real)0
80 Записывает в result.parameter[0] значение s0
81 Записывает в result.parameter[1] значение s1
82 Записывает в result.closestPoint[0] значение line.origin + s0 * line.direction
83 Записывает в result.closestPoint[1] значение ray.origin + s1 * ray.direction
84 Записывает в diff значение result.closestPoint[0] - result.closestPoint[1]
85 Записывает в result.sqrDistance значение Dot(diff, diff)
86 Записывает в result.distance значение std::sqrt(result.sqrDistance)
87 Возвращает result
```

<a id="sym-642062"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineSegment.h, строка 30 · prototype

```
Result gte::DCPQuery::operator ()(Line<N,Real> const & line,Segment<N,Real> const & segment)
```

[Разбор связанной реализации](symbols-0643.md#sym-642063)

Комментарий исходника

```
The centered form of the 'segment' is used.  Thus, parameter[1] of
the result is in [-e,e], where e = |segment.p[1] - segment.p[0]|/2.
```

<a id="sym-642063"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistLineSegment.h, строка 47 · function

```
DCPQuery<Real,Line<N,Real>,Segment<N,Real>>::Result gte::DCPQuery::operator ()(Line<N,Real> const & line,Segment<N,Real> const & segment)
```

AST · строки 47–110

```
50 Объявляет — Result result;
52 Объявляет — Vector<N, Real> segCenter, segDirection;
53 Объявляет — Real segExtent;
54 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
56 Объявляет — Vector<N, Real> diff = line.origin - segCenter;
57 Объявляет — Real a01 = -Dot(line.direction, segDirection);
58 Объявляет — Real b0 = Dot(diff, line.direction);
59 Объявляет — Real s0, s1;
61 Если (std::abs(a01) < (Real)1)
64   Объявляет — Real det = (Real)1 - a01 * a01;
65   Объявляет — Real extDet = segExtent * det;
66   Объявляет — Real b1 = -Dot(diff, segDirection);
67   Записывает в s1 значение a01 * b0 - b1
69   Если (s1 >= -extDet)
71     Если (s1 <= extDet)
75       Записывает в s0 значение (a01 * b1 - b0) / det
76       Обновляет s1 операцией /= с det
78     Иначе
82       Записывает в s1 значение segExtent
83       Записывает в s0 значение -(a01 * s1 + b0)
86   Иначе
90     Записывает в s1 значение -segExtent
91     Записывает в s0 значение -(a01 * s1 + b0)
94 Иначе
98   Записывает в s1 значение (Real)0
99   Записывает в s0 значение -b0
102 Записывает в result.parameter[0] значение s0
103 Записывает в result.parameter[1] значение s1
104 Записывает в result.closestPoint[0] значение line.origin + s0 * line.direction
105 Записывает в result.closestPoint[1] значение segCenter + s1 * segDirection
106 Записывает в diff значение result.closestPoint[0] - result.closestPoint[1]
107 Записывает в result.sqrDistance значение Dot(diff, diff)
108 Записывает в result.distance значение std::sqrt(result.sqrDistance)
109 Возвращает result
```

<a id="sym-642064"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistOrientedBox3OrientedBox3.h, строка 40 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 144 (n = 12, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642065"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistOrientedBox3OrientedBox3.h, строка 42 · prototype

```
Result gte::DCPQuery::operator ()(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642067)

<a id="sym-642066"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistOrientedBox3OrientedBox3.h, строка 50 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642067"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistOrientedBox3OrientedBox3.h, строка 57 · function

```
DCPQuery<Real,OrientedBox3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(OrientedBox3<Real> const & box0,OrientedBox3<Real> const & box1)
```

AST · строки 57–160

```
60 Объявляет — Result result;
64 Объявляет — Vector3<Real> delta = box1.center - box0.center;
65 Цикл — for (int i = 0; i < 3; ++i)
67   Обновляет delta операцией += с box0.extent[i] * box0.axis[i]
68   Обновляет delta операцией -= с box1.extent[i] * box1.axis[i]
71 Объявляет — Vector3<Real> R0Delta, R1Delta;
72 Цикл — for (int i = 0; i < 3; ++i)
74   Записывает в R0Delta[i] значение Dot(box0.axis[i], delta)
75   Записывает в R1Delta[i] значение Dot(box1.axis[i], delta)
78 Объявляет — std::array<std::array<Real, 3>, 3> R0TR1;
79 Цикл — for (int r = 0; r < 3; ++r)
81   Цикл — for (int c = 0; c < 3; ++c)
83     Записывает в R0TR1[r][c] значение Dot(box0.axis[r], box1.axis[c])
87 Объявляет — Vector3<Real> twoExtent0 = box0.extent * (Real)2;
88 Объявляет — Vector3<Real> twoExtent1 = box1.extent * (Real)2;
91 Объявляет — std::array<Real, 12> q = { -R0Delta[0], -R0Delta[1], -R0Delta[2], R1Delta[0], R1Delta[1], R1Delta[2], twoExtent0[0], twoExtent0[1], twoExtent0[2], twoExtent1[0], twoExtent1[1], twoExtent1[2] };
97 Объявляет — std::array<std::array<Real, 12>, 12> M;
99 Объявляет — Real const z = (Real)0;
100 Объявляет — Real const p = (Real)1;
101 Объявляет — Real const m = (Real)-1;
102 Записывает в M[ 0] значение { p, z, z, -R0TR1[0][0], -R0TR1[0][1], -R0TR1[0][2], p, z, z, z, z, z }
103 Записывает в M[ 1] значение { z, p, z, -R0TR1[1][0], -R0TR1[1][1], -R0TR1[1][2], z, p, z, z, z, z }
104 Записывает в M[ 2] значение { z, z, p, -R0TR1[2][0], -R0TR1[2][1], -R0TR1[2][2], z, z, p, z, z, z }
105 Записывает в M[ 3] значение { -R0TR1[0][0], -R0TR1[1][0], -R0TR1[2][0], p, z, z, z, z, z, p, z, z }
106 Записывает в M[ 4] значение { -R0TR1[0][1], -R0TR1[1][1], -R0TR1[2][1], z, p, z, z, z, z, z, p, z }
107 Записывает в M[ 5] значение { -R0TR1[0][2], -R0TR1[1][2], -R0TR1[2][2], z, z, p, z, z, z, z, z, p }
108 Записывает в M[ 6] значение { m, z, z, z, z, z, z, z, z, z, z, z }
109 Записывает в M[ 7] значение { z, m, z, z, z, z, z, z, z, z, z, z }
110 Записывает в M[ 8] значение { z, z, m, z, z, z, z, z, z, z, z, z }
111 Записывает в M[ 9] значение { z, z, z, m, z, z, z, z, z, z, z, z }
112 Записывает в M[10] значение { z, z, z, z, m, z, z, z, z, z, z, z }
113 Записывает в M[11] значение { z, z, z, z, z, m, z, z, z, z, z, z }
116 Объявляет — std::array<Real, 12> w, z;
117 Если (mLCP.Solve(q, M, w, z))
119   Записывает в result.queryIsSuccessful значение true
121   Записывает в result.closestPoint[0] значение box0.center
122   Цикл — for (int i = 0; i < 3; ++i)
124     Записывает в result.box0Parameter[i] значение z[i] - box0.extent[i]
125     Обновляет result.closestPoint[0] операцией += с result.box0Parameter[i] * box0.axis[i]
128   Записывает в result.closestPoint[1] значение box1.center
129   Цикл — for (int i = 0, j = 3; i < 3; ++i, ++j)
131     Записывает в result.box1Parameter[i] значение z[j] - box1.extent[i]
132     Обновляет result.closestPoint[1] операцией += с result.box1Parameter[i] * box1.axis[i]
135   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
136   Записывает в result.sqrDistance значение Dot(diff, diff)
137   Записывает в result.distance значение std::sqrt(result.sqrDistance)
139 Иначе
145   Записывает в result.queryIsSuccessful значение false
147   Цикл — for (int i = 0; i < 3; ++i)
149     Записывает в result.box0Parameter[i] значение (Real)0
150     Записывает в result.box1Parameter[i] значение (Real)0
151     Записывает в result.closestPoint[0][i] значение (Real)0
152     Записывает в result.closestPoint[1][i] значение (Real)0
154   Записывает в result.distance значение (Real)0
155   Записывает в result.sqrDistance значение (Real)0
158 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
159 Возвращает result
```

<a id="sym-642068"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Circle3.h, строка 37 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Circle3<Real> const & circle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642069)

<a id="sym-642069"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Circle3.h, строка 44 · function

```
DCPQuery<Real,Vector3<Real>,Circle3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Circle3<Real> const & circle)
```

AST · строки 44–73

```
47 Объявляет — Result result;
50 Объявляет — Vector3<Real> PmC = point - circle.center;
51 Объявляет — Vector3<Real> QmC = PmC - Dot(circle.normal, PmC)*circle.normal;
52 Объявляет — Real lengthQmC = Length(QmC);
53 Если (lengthQmC > (Real)0)
55   Записывает в result.circleClosest значение circle.center + (circle.radius / lengthQmC) * QmC
57   Записывает в result.equidistant значение false
59 Иначе
62   Объявляет — Vector3<Real> basis[3];
63   Записывает в basis[0] значение circle.normal
64   Вызывает ComputeOrthogonalComplement(1, basis)
65   Записывает в result.circleClosest значение circle.center + circle.radius * basis[1]
66   Записывает в result.equidistant значение true
69 Объявляет — Vector3<Real> diff = point - result.circleClosest;
70 Записывает в result.sqrDistance значение Dot(diff, diff)
71 Записывает в result.distance значение std::sqrt(result.sqrDistance)
72 Возвращает result
```

<a id="sym-642070"></a>

## gte::DCPQuery::DCPQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 32 · prototype

```
gte::DCPQuery::DCPQuery(int numTriangles=0)
```

[Разбор связанной реализации](symbols-0643.md#sym-642073)

Комментарий исходника

```
Construction.  If you have no knowledge of the number of faces for the
convex polyhedra you plan on applying the query to, pass 'numTriangles'
of zero.  This is a request to the operator() function to create the
LCP solver for each query, and this requires memory allocation and
deallocation per query.  If you plan on applying the query multiple
times to a single polyhedron, even if the vertices of the polyhedron
are modified for each query, then pass 'numTriangles' to be the number
of triangle faces for that polyhedron.  This lets the operator()
function know to create the LCP solver once at construction time, thus
avoiding the memory management costs during the query.
```

<a id="sym-642071"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 51 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 81 (n = 9, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642072"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 53 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,ConvexPolyhedron3<Real> const & polyhedron)
```

[Разбор связанной реализации](symbols-0643.md#sym-642075)

<a id="sym-642073"></a>

## gte::DCPQuery::DCPQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 62 · function

```
gte::DCPQuery::DCPQuery(int numTriangles)
```

AST · строки 62–74

```
64 Если (numTriangles > 0)
66   Объявляет — int const n = numTriangles + 3;
67   Записывает в mLCP значение std::make_unique<LCPSolver<Real>>(n)
68   Записывает в mMaxLCPIterations значение mLCP->GetMaxIterations()
70 Иначе
72   Записывает в mMaxLCPIterations значение 0
```

<a id="sym-642074"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 77 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

AST · строки 77–84

```
79 Записывает в mMaxLCPIterations значение maxLCPIterations
80 Если (mLCP)
82   Вызывает mLCP->SetMaxIterations(mMaxLCPIterations)
```

<a id="sym-642075"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3ConvexPolyhedron3.h, строка 88 · function

```
DCPQuery<Real,Vector3<Real>,ConvexPolyhedron3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,ConvexPolyhedron3<Real> const & polyhedron)
```

AST · строки 88–186

```
91 Объявляет — Result result;
93 Объявляет — int const numTriangles = static_cast<int>(polyhedron.planes.size());
94 Если (numTriangles == 0)
97   Записывает в result.queryIsSuccessful значение false
98   Цикл — for (int i = 0; i < 3; ++i)
100     Записывает в result.closestPoint[0][i] значение (Real)0
101     Записывает в result.closestPoint[1][i] значение (Real)0
103   Записывает в result.distance значение (Real)0
104   Записывает в result.sqrDistance значение (Real)0
105   Записывает в result.numLCPIterations значение 0
106   Возвращает result
109 Объявляет — int const n = numTriangles + 3;
114 Объявляет — Vector4<Real> hmin = HLift(polyhedron.alignedBox.min, (Real)1);
116 Объявляет — std::vector<Real> q(n);
117 Цикл — for (int r = 0; r < 3; ++r)
119   Записывает в q[r] значение polyhedron.alignedBox.min[r] - point[r]
121 Цикл — for (int r = 3, t = 0; r < n; ++r, ++t)
123   Записывает в q[r] значение -Dot(polyhedron.planes[t], hmin)
126 Объявляет — std::vector<Real> M(n * n);
127 Записывает в M[0] значение (Real)1
127 Записывает в M[1] значение (Real)0
127 Записывает в M[2] значение (Real)0
128 Записывает в M[n] значение (Real)0
128 Записывает в M[n + 1] значение (Real)1
128 Записывает в M[n + 2] значение (Real)0
129 Записывает в M[2 * n] значение (Real)0
129 Записывает в M[2 * n + 1] значение (Real)0
129 Записывает в M[2 * n + 2] значение (Real)1
130 Цикл — for (int t = 0, c = 3; t < numTriangles; ++t, ++c)
132   Объявляет — Vector3<Real> normal = HProject(polyhedron.planes[t]);
133   Цикл — for (int r = 0; r < 3; ++r)
135     Записывает в M[c + n * r] значение normal[r]
136     Записывает в M[r + n * c] значение -normal[r]
139 Цикл — for (int r = 3; r < n; ++r)
141   Цикл — for (int c = 3; c < n; ++c)
143     Записывает в M[c + n * r] значение (Real)0
147 Объявляет — bool needsLCP = (mLCP == nullptr);
148 Если (needsLCP)
150   Записывает в mLCP значение std::make_unique<LCPSolver<Real>>(n)
151   Если (mMaxLCPIterations > 0)
153     Вызывает mLCP->SetMaxIterations(mMaxLCPIterations)
157 Объявляет — std::vector<Real> w(n), z(n);
158 Если (mLCP->Solve(q, M, w, z))
160   Записывает в result.queryIsSuccessful значение true
161   Записывает в result.closestPoint[0] значение point
162   Цикл — for (int i = 0; i < 3; ++i)
164     Записывает в result.closestPoint[1][i] значение z[i] + polyhedron.alignedBox.min[i]
167   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
168   Записывает в result.sqrDistance значение Dot(diff, diff)
169   Записывает в result.distance значение std::sqrt(result.sqrDistance)
171 Иначе
177   Записывает в result.queryIsSuccessful значение false
180 Записывает в result.numLCPIterations значение mLCP->GetNumIterations()
181 Если (needsLCP)
183   Записывает в mLCP значение nullptr
185 Возвращает result
```

<a id="sym-642076"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Cylinder3<Real> const & cylinder)
```

[Разбор связанной реализации](symbols-0643.md#sym-642079)

<a id="sym-642077"></a>

## gte::DCPQuery::DoQueryInfiniteCylinder

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 33 · prototype

```
void gte::DCPQuery::DoQueryInfiniteCylinder(Vector3<Real> const & P,Real radius,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642080)

<a id="sym-642078"></a>

## gte::DCPQuery::DoQueryFiniteCylinder

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 36 · prototype

```
void gte::DCPQuery::DoQueryFiniteCylinder(Vector3<Real> const & P,Real radius,Real height,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642081)

<a id="sym-642079"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 43 · function

```
DCPQuery<Real,Vector3<Real>,Cylinder3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Cylinder3<Real> const & cylinder)
```

AST · строки 43–80

```
46 Объявляет — Result result;
51 Объявляет — Vector3<Real> basis[3];
52 Записывает в basis[0] значение cylinder.axis.direction
53 Вызывает ComputeOrthogonalComplement(1, basis)
55 Объявляет — Vector3<Real> delta = point - cylinder.axis.origin;
56 Объявляет — Vector3<Real> P { Dot(basis[1], delta), Dot(basis[2], delta), Dot(basis[0], delta) };
63 Если (cylinder.height == std::numeric_limits<Real>::max())
65   Вызывает DoQueryInfiniteCylinder(P, cylinder.radius, result)
67 Иначе
69   Вызывает DoQueryFiniteCylinder(P, cylinder.radius, cylinder.height, result)
74 Записывает в result.cylinderClosest значение cylinder.axis.origin + result.cylinderClosest[0] * basis[1] + result.cylinderClosest[1] * basis[2] + result.cylinderClosest[2] * basis[0]
79 Возвращает result
```

<a id="sym-642080"></a>

## gte::DCPQuery::DoQueryInfiniteCylinder

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 83 · function

```
void gte::DCPQuery::DoQueryInfiniteCylinder(Vector3<Real> const & P,Real radius,Result & result)
```

AST · строки 83–104

```
86 Объявляет — Real sqrRadius = radius * radius;
87 Объявляет — Real sqrDistance = P[0] * P[0] + P[1] * P[1];
88 Если (sqrDistance >= sqrRadius)
91   Объявляет — Real distance = std::sqrt(sqrDistance);
92   Записывает в result.distance значение distance - radius
93   Объявляет — Real temp = radius / distance;
94   Записывает в result.cylinderClosest[0] значение P[0] * temp
95   Записывает в result.cylinderClosest[1] значение P[1] * temp
96   Записывает в result.cylinderClosest[2] значение P[2]
98 Иначе
101   Записывает в result.distance значение (Real)0
102   Записывает в result.cylinderClosest значение P
```

<a id="sym-642081"></a>

## gte::DCPQuery::DoQueryFiniteCylinder

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Cylinder3.h, строка 107 · function

```
void gte::DCPQuery::DoQueryFiniteCylinder(Vector3<Real> const & P,Real radius,Real height,Result & result)
```

AST · строки 107–123

```
110 Вызывает DoQueryInfiniteCylinder(P, radius, result)
113 Если (result.cylinderClosest[2] > height)
115   Записывает в result.cylinderClosest[2] значение height
116   Записывает в result.distance значение Length(result.cylinderClosest - P)
118 Иначе
118   Если (result.cylinderClosest[2] < -height)
120     Записывает в result.cylinderClosest[2] значение -height
121     Записывает в result.distance значение Length(result.cylinderClosest - P)
```

<a id="sym-642082"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Frustum3.h, строка 26 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Frustum3<Real> const & frustum)
```

[Разбор связанной реализации](symbols-0643.md#sym-642083)

<a id="sym-642083"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Frustum3.h, строка 33 · function

```
DCPQuery<Real,Vector3<Real>,Frustum3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Frustum3<Real> const & frustum)
```

AST · строки 33–427

```
36 Объявляет — Result result;
39 Объявляет — Vector3<Real> diff = point - frustum.origin;
40 Объявляет — Vector3<Real> test = { Dot(diff, frustum.rVector), Dot(diff, frustum.uVector), Dot(diff, frustum.dVector) };
46 Объявляет — bool rSignChange;
47 Если (test[0] < (Real)0)
49   Записывает в rSignChange значение true
50   Записывает в test[0] значение -test[0]
52 Иначе
54   Записывает в rSignChange значение false
57 Объявляет — bool uSignChange;
58 Если (test[1] < (Real)0)
60   Записывает в uSignChange значение true
61   Записывает в test[1] значение -test[1]
63 Иначе
65   Записывает в uSignChange значение false
69 Объявляет — Real rmin = frustum.rBound;
70 Объявляет — Real rmax = frustum.GetDRatio()*rmin;
71 Объявляет — Real umin = frustum.uBound;
72 Объявляет — Real umax = frustum.GetDRatio()*umin;
73 Объявляет — Real dmin = frustum.dMin;
74 Объявляет — Real dmax = frustum.dMax;
75 Объявляет — Real rminSqr = rmin*rmin;
76 Объявляет — Real uminSqr = umin*umin;
77 Объявляет — Real dminSqr = dmin*dmin;
78 Объявляет — Real minRDDot = rminSqr + dminSqr;
79 Объявляет — Real minUDDot = uminSqr + dminSqr;
80 Объявляет — Real minRUDDot = rminSqr + minUDDot;
81 Объявляет — Real maxRDDot = frustum.GetDRatio()*minRDDot;
82 Объявляет — Real maxUDDot = frustum.GetDRatio()*minUDDot;
83 Объявляет — Real maxRUDDot = frustum.GetDRatio()*minRUDDot;
88 Объявляет — Vector3<Real> closest;
89 Объявляет — Real rDot, uDot, rdDot, udDot, rudDot, rEdgeDot, uEdgeDot, t;
90 Если (test[2] >= dmax)
92   Если (test[0] <= rmax)
94     Если (test[1] <= umax)
97       Записывает в closest[0] значение test[0]
98       Записывает в closest[1] значение test[1]
99       Записывает в closest[2] значение dmax
101     Иначе
104       Записывает в closest[0] значение test[0]
105       Записывает в closest[1] значение umax
106       Записывает в closest[2] значение dmax
109   Иначе
111     Если (test[1] <= umax)
114       Записывает в closest[0] значение rmax
115       Записывает в closest[1] значение test[1]
116       Записывает в closest[2] значение dmax
118     Иначе
121       Записывает в closest[0] значение rmax
122       Записывает в closest[1] значение umax
123       Записывает в closest[2] значение dmax
127 Иначе
127   Если (test[2] <= dmin)
129     Если (test[0] <= rmin)
131       Если (test[1] <= umin)
134         Записывает в closest[0] значение test[0]
135         Записывает в closest[1] значение test[1]
136         Записывает в closest[2] значение dmin
138       Иначе
140         Записывает в udDot значение umin*test[1] + dmin*test[2]
141         Если (udDot >= maxUDDot)
144           Записывает в closest[0] значение test[0]
145           Записывает в closest[1] значение umax
146           Записывает в closest[2] значение dmax
148         Иначе
148           Если (udDot >= minUDDot)
151             Записывает в uDot значение dmin*test[1] - umin*test[2]
152             Записывает в t значение uDot / minUDDot
153             Записывает в closest[0] значение test[0]
154             Записывает в closest[1] значение test[1] - t*dmin
155             Записывает в closest[2] значение test[2] + t*umin
157           Иначе
160             Записывает в closest[0] значение test[0]
161             Записывает в closest[1] значение umin
162             Записывает в closest[2] значение dmin
166     Иначе
168       Если (test[1] <= umin)
170         Записывает в rdDot значение rmin*test[0] + dmin*test[2]
171         Если (rdDot >= maxRDDot)
174           Записывает в closest[0] значение rmax
175           Записывает в closest[1] значение test[1]
176           Записывает в closest[2] значение dmax
178         Иначе
178           Если (rdDot >= minRDDot)
181             Записывает в rDot значение dmin*test[0] - rmin*test[2]
182             Записывает в t значение rDot / minRDDot
183             Записывает в closest[0] значение test[0] - t*dmin
184             Записывает в closest[1] значение test[1]
185             Записывает в closest[2] значение test[2] + t*rmin
187           Иначе
190             Записывает в closest[0] значение rmin
191             Записывает в closest[1] значение test[1]
192             Записывает в closest[2] значение dmin
195       Иначе
197         Записывает в rudDot значение rmin*test[0] + umin*test[1] + dmin*test[2]
198         Записывает в rEdgeDot значение umin*rudDot - minRUDDot*test[1]
199         Если (rEdgeDot >= (Real)0)
201           Записывает в rdDot значение rmin*test[0] + dmin*test[2]
202           Если (rdDot >= maxRDDot)
205             Записывает в closest[0] значение rmax
206             Записывает в closest[1] значение test[1]
207             Записывает в closest[2] значение dmax
209           Иначе
209             Если (rdDot >= minRDDot)
212               Записывает в rDot значение dmin*test[0] - rmin*test[2]
213               Записывает в t значение rDot / minRDDot
214               Записывает в closest[0] значение test[0] - t*dmin
215               Записывает в closest[1] значение test[1]
216               Записывает в closest[2] значение test[2] + t*rmin
218             Иначе
221               Записывает в closest[0] значение rmin
222               Записывает в closest[1] значение test[1]
223               Записывает в closest[2] значение dmin
226         Иначе
228           Записывает в uEdgeDot значение rmin*rudDot - minRUDDot*test[0]
229           Если (uEdgeDot >= (Real)0)
231             Записывает в udDot значение umin*test[1] + dmin*test[2]
232             Если (udDot >= maxUDDot)
235               Записывает в closest[0] значение test[0]
236               Записывает в closest[1] значение umax
237               Записывает в closest[2] значение dmax
239             Иначе
239               Если (udDot >= minUDDot)
242                 Записывает в uDot значение dmin*test[1] - umin*test[2]
243                 Записывает в t значение uDot / minUDDot
244                 Записывает в closest[0] значение test[0]
245                 Записывает в closest[1] значение test[1] - t*dmin
246                 Записывает в closest[2] значение test[2] + t*umin
248               Иначе
251                 Записывает в closest[0] значение test[0]
252                 Записывает в closest[1] значение umin
253                 Записывает в closest[2] значение dmin
256           Иначе
258             Если (rudDot >= maxRUDDot)
261               Записывает в closest[0] значение rmax
262               Записывает в closest[1] значение umax
263               Записывает в closest[2] значение dmax
265             Иначе
265               Если (rudDot >= minRUDDot)
268                 Записывает в t значение rudDot / minRUDDot
269                 Записывает в closest[0] значение t*rmin
270                 Записывает в closest[1] значение t*umin
271                 Записывает в closest[2] значение t*dmin
273               Иначе
276                 Записывает в closest[0] значение rmin
277                 Записывает в closest[1] значение umin
278                 Записывает в closest[2] значение dmin
285   Иначе
287     Записывает в rDot значение dmin*test[0] - rmin*test[2]
288     Записывает в uDot значение dmin*test[1] - umin*test[2]
289     Если (rDot <= (Real)0.0)
291       Если (uDot <= (Real)0)
294         Записывает в closest значение test
296       Иначе
298         Записывает в udDot значение umin*test[1] + dmin*test[2]
299         Если (udDot >= maxUDDot)
302           Записывает в closest[0] значение test[0]
303           Записывает в closest[1] значение umax
304           Записывает в closest[2] значение dmax
306         Иначе
309           Записывает в t значение uDot / minUDDot
310           Записывает в closest[0] значение test[0]
311           Записывает в closest[1] значение test[1] - t*dmin
312           Записывает в closest[2] значение test[2] + t*umin
316     Иначе
318       Если (uDot <= (Real)0)
320         Записывает в rdDot значение rmin*test[0] + dmin*test[2]
321         Если (rdDot >= maxRDDot)
324           Записывает в closest[0] значение rmax
325           Записывает в closest[1] значение test[1]
326           Записывает в closest[2] значение dmax
328         Иначе
331           Записывает в t значение rDot / minRDDot
332           Записывает в closest[0] значение test[0] - t*dmin
333           Записывает в closest[1] значение test[1]
334           Записывает в closest[2] значение test[2] + t*rmin
337       Иначе
339         Записывает в rudDot значение rmin*test[0] + umin*test[1] + dmin*test[2]
340         Записывает в rEdgeDot значение umin*rudDot - minRUDDot*test[1]
341         Если (rEdgeDot >= (Real)0)
343           Записывает в rdDot значение rmin*test[0] + dmin*test[2]
344           Если (rdDot >= maxRDDot)
347             Записывает в closest[0] значение rmax
348             Записывает в closest[1] значение test[1]
349             Записывает в closest[2] значение dmax
351           Иначе
354             Записывает в t значение rDot / minRDDot
355             Записывает в closest[0] значение test[0] - t*dmin
356             Записывает в closest[1] значение test[1]
357             Записывает в closest[2] значение test[2] + t*rmin
360         Иначе
362           Записывает в uEdgeDot значение rmin*rudDot - minRUDDot*test[0]
363           Если (uEdgeDot >= (Real)0)
365             Записывает в udDot значение umin*test[1] + dmin*test[2]
366             Если (udDot >= maxUDDot)
369               Записывает в closest[0] значение test[0]
370               Записывает в closest[1] значение umax
371               Записывает в closest[2] значение dmax
373             Иначе
376               Записывает в t значение uDot / minUDDot
377               Записывает в closest[0] значение test[0]
378               Записывает в closest[1] значение test[1] - t*dmin
379               Записывает в closest[2] значение test[2] + t*umin
382           Иначе
384             Если (rudDot >= maxRUDDot)
387               Записывает в closest[0] значение rmax
388               Записывает в closest[1] значение umax
389               Записывает в closest[2] значение dmax
391             Иначе
394               Записывает в t значение rudDot / minRUDDot
395               Записывает в closest[0] значение t*rmin
396               Записывает в closest[1] значение t*umin
397               Записывает в closest[2] значение t*dmin
405 Записывает в diff значение test - closest
408 Если (rSignChange)
410   Записывает в closest[0] значение -closest[0]
413 Если (uSignChange)
415   Записывает в closest[1] значение -closest[1]
419 Записывает в result.frustumClosestPoint значение frustum.origin + closest[0] * frustum.rVector + closest[1] * frustum.uVector + closest[2] * frustum.dVector
424 Записывает в result.sqrDistance значение Dot(diff, diff)
425 Записывает в result.distance значение std::sqrt(result.sqrDistance)
426 Возвращает result
```

<a id="sym-642084"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Plane3.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Plane3<Real> const & plane)
```

[Разбор связанной реализации](symbols-0643.md#sym-642085)

<a id="sym-642085"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Plane3.h, строка 33 · function

```
DCPQuery<Real,Vector3<Real>,Plane3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Plane3<Real> const & plane)
```

AST · строки 33–41

```
36 Объявляет — Result result;
37 Записывает в result.signedDistance значение Dot(plane.normal, point) - plane.constant
38 Записывает в result.distance значение std::abs(result.signedDistance)
39 Записывает в result.planeClosestPoint значение point - result.signedDistance*plane.normal
40 Возвращает result
```

<a id="sym-642086"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Rectangle3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Rectangle3<Real> const & rectangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642087)

<a id="sym-642087"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Rectangle3.h, строка 35 · function

```
DCPQuery<Real,Vector3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Rectangle3<Real> const & rectangle)
```

AST · строки 35–82

```
38 Объявляет — Result result;
40 Объявляет — Vector3<Real> diff = rectangle.center - point;
41 Объявляет — Real b0 = Dot(diff, rectangle.axis[0]);
42 Объявляет — Real b1 = Dot(diff, rectangle.axis[1]);
43 Объявляет — Real s0 = -b0, s1 = -b1;
44 Записывает в result.sqrDistance значение Dot(diff, diff)
46 Если (s0 < -rectangle.extent[0])
48   Записывает в s0 значение -rectangle.extent[0]
50 Иначе
50   Если (s0 > rectangle.extent[0])
52     Записывает в s0 значение rectangle.extent[0]
54 Обновляет result.sqrDistance операцией += с s0*(s0 + ((Real)2)*b0)
56 Если (s1 < -rectangle.extent[1])
58   Записывает в s1 значение -rectangle.extent[1]
60 Иначе
60   Если (s1 > rectangle.extent[1])
62     Записывает в s1 значение rectangle.extent[1]
64 Обновляет result.sqrDistance операцией += с s1*(s1 + ((Real)2)*b1)
67 Если (result.sqrDistance < (Real)0)
69   Записывает в result.sqrDistance значение (Real)0
72 Записывает в result.distance значение std::sqrt(result.sqrDistance)
73 Записывает в result.rectangleParameter[0] значение s0
74 Записывает в result.rectangleParameter[1] значение s1
75 Записывает в result.rectangleClosestPoint значение rectangle.center
76 Цикл — for (int i = 0; i < 2; ++i)
78   Обновляет result.rectangleClosestPoint операцией += с result.rectangleParameter[i] * rectangle.axis[i]
81 Возвращает result
```

<a id="sym-642088"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Tetrahedron3.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Tetrahedron3<Real> const & tetrahedron)
```

[Разбор связанной реализации](symbols-0643.md#sym-642089)

<a id="sym-642089"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPoint3Tetrahedron3.h, строка 34 · function

```
DCPQuery<Real,Vector3<Real>,Tetrahedron3<Real>>::Result gte::DCPQuery::operator ()(Vector3<Real> const & point,Tetrahedron3<Real> const & tetrahedron)
```

AST · строки 34–80

```
37 Объявляет — Result result;
43 Объявляет — Plane3<Real> planes[4];
44 Вызывает tetrahedron.GetPlanes(planes)
48 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
49 Записывает в result.tetrahedronClosestPoint значение Vector3<Real>::Zero()
50 Цикл — for (int i = 0; i < 4; ++i)
52   Если (Dot(planes[i].normal, point) >= planes[i].constant)
54     Объявляет — int indices[3] = { 0, 0, 0 };
55     Вызывает tetrahedron.GetFaceIndices(i, indices)
56     Объявляет — Triangle3<Real> triangle( tetrahedron.v[indices[0]], tetrahedron.v[indices[1]], tetrahedron.v[indices[2]]);
61     Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> query;
62     Объявляет — auto ptResult = query(point, triangle);
63     Если (ptResult.sqrDistance < result.sqrDistance)
65       Записывает в result.sqrDistance значение ptResult.sqrDistance
66       Записывает в result.tetrahedronClosestPoint значение ptResult.closest
71 Если (result.sqrDistance == std::numeric_limits<Real>::max())
75   Записывает в result.sqrDistance значение (Real)0
76   Записывает в result.tetrahedronClosestPoint значение point
78 Записывает в result.distance значение std::sqrt(result.sqrDistance)
79 Возвращает result
```

<a id="sym-642090"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointAlignedBox.h, строка 26 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,AlignedBox<N,Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642092)

<a id="sym-642091"></a>

## gte::DCPQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointAlignedBox.h, строка 33 · prototype

```
void gte::DCPQuery::DoQuery(Vector<N,Real> & point,Vector<N,Real> const & boxExtent,Result & result)
```

[Разбор связанной реализации](symbols-0643.md#sym-642093)

Комментарий исходника

```
On input, 'point' is the difference of the query point and the box
center.  On output, 'point' is the point on the box closest to the
query point.
```

<a id="sym-642092"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointAlignedBox.h, строка 51 · function

```
DCPQuery<Real,Vector<N,Real>,AlignedBox<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,AlignedBox<N,Real> const & box)
```

AST · строки 51–65

```
55 Объявляет — Vector<N, Real> boxCenter, boxExtent;
56 Вызывает box.GetCenteredForm(boxCenter, boxExtent)
57 Объявляет — Vector<N, Real> closest = point - boxCenter;
59 Объявляет — Result result;
60 Вызывает DoQuery(closest, boxExtent, result)
63 Записывает в result.boxClosest значение boxCenter + closest
64 Возвращает result
```

<a id="sym-642093"></a>

## gte::DCPQuery::DoQuery

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointAlignedBox.h, строка 68 · function

```
void gte::DCPQuery::DoQuery(Vector<N,Real> & point,Vector<N,Real> const & boxExtent,Result & result)
```

AST · строки 68–88

```
71 Записывает в result.sqrDistance значение (Real)0
72 Цикл — for (int i = 0; i < N; ++i)
74   Если (point[i] < -boxExtent[i])
76     Объявляет — Real delta = point[i] + boxExtent[i];
77     Обновляет result.sqrDistance операцией += с delta * delta
78     Записывает в point[i] значение -boxExtent[i]
80   Иначе
80     Если (point[i] > boxExtent[i])
82       Объявляет — Real delta = point[i] - boxExtent[i];
83       Обновляет result.sqrDistance операцией += с delta * delta
84       Записывает в point[i] значение boxExtent[i]
87 Записывает в result.distance значение std::sqrt(result.sqrDistance)
```

<a id="sym-642094"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 52 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Hyperellipsoid<N,Real> const & hyperellipsoid)
```

[Разбор связанной реализации](symbols-0643.md#sym-642099)

Комментарий исходника

```
The query for any hyperellipsoid.
```

<a id="sym-642095"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 57 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Vector<N,Real> const & extent)
```

[Разбор связанной реализации](symbols-0643.md#sym-642100)

Комментарий исходника

```
The 'hyperellipsoid' is assumed to be axis-aligned and centered at the
origin , so only the extent[] values are used.
```

<a id="sym-642096"></a>

## gte::DCPQuery::SqrDistance

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 67 · prototype

```
Real gte::DCPQuery::SqrDistance(Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642101)

Комментарий исходника

```
The hyperellipsoid is sum_{d=0}^{N-1} (x[d]/e[d])^2 = 1 with no
constraints on the orderind of the e[d].  The query point is
(y[0],...,y[N-1]) with no constraints on the signs of the components.
The function returns the squared distance from the query point to the
hyperellipsoid.   It also computes the hyperellipsoid point
(x[0],...,x[N-1]) that is closest to (y[0],...,y[N-1]).
```

<a id="sym-642097"></a>

## gte::DCPQuery::SqrDistanceSpecial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 77 · prototype

```
Real gte::DCPQuery::SqrDistanceSpecial(Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642102)

Комментарий исходника

```
The hyperellipsoid is sum_{d=0}^{N-1} (x[d]/e[d])^2 = 1 with the e[d]
positive and nonincreasing:  e[d] >= e[d + 1] for all d.  The query
point is (y[0],...,y[N-1]) with y[d] >= 0 for all d.  The function
returns the squared distance from the query point to the
hyperellipsoid.  It also computes the hyperellipsoid point
(x[0],...,x[N-1]) that is closest to (y[0],...,y[N-1]), where
x[d] >= 0 for all d.
```

<a id="sym-642098"></a>

## gte::DCPQuery::Bisector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 81 · prototype

```
Real gte::DCPQuery::Bisector(int numComponents,Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642103)

Комментарий исходника

```
The bisection algorithm to find the unique root of F(t).
```

<a id="sym-642099"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 99 · function

```
DCPQuery<Real,Vector<N,Real>,Hyperellipsoid<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Hyperellipsoid<N,Real> const & hyperellipsoid)
```

AST · строки 99–127

```
103 Объявляет — Result result;
106 Объявляет — Vector<N, Real> diff = point - hyperellipsoid.center;
107 Объявляет — Vector<N, Real> y;
108 Цикл — for (int i = 0; i < N; ++i)
110   Записывает в y[i] значение Dot(diff, hyperellipsoid.axis[i])
115 Объявляет — Vector<N, Real> x;
116 Записывает в result.sqrDistance значение SqrDistance(hyperellipsoid.extent, y, x)
117 Записывает в result.distance значение std::sqrt(result.sqrDistance)
120 Записывает в result.closest значение hyperellipsoid.center
121 Цикл — for (int i = 0; i < N; ++i)
123   Обновляет result.closest операцией += с x[i] * hyperellipsoid.axis[i]
126 Возвращает result
```

<a id="sym-642100"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 131 · function

```
DCPQuery<Real,Vector<N,Real>,Hyperellipsoid<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Vector<N,Real> const & extent)
```

AST · строки 131–138

```
134 Объявляет — Result result;
135 Записывает в result.sqrDistance значение SqrDistance(extent, point, result.closest)
136 Записывает в result.distance значение std::sqrt(result.sqrDistance)
137 Возвращает result
```

<a id="sym-642101"></a>

## gte::DCPQuery::SqrDistance

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 141 · function

```
Real gte::DCPQuery::SqrDistance(Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

AST · строки 141–190

```
145 Объявляет — std::array<bool, N> negate;
146 Объявляет — int i, j;
147 Цикл — for (i = 0; i < N; ++i)
149   Записывает в negate[i] значение (y[i] < (Real)0)
153 Объявляет — std::array<std::pair<Real, int>, N> permute;
154 Цикл — for (i = 0; i < N; ++i)
156   Записывает в permute[i].first значение -e[i]
157   Записывает в permute[i].second значение i
159 Вызывает std::sort(permute.begin(), permute.end())
161 Объявляет — std::array<int, N> invPermute;
162 Цикл — for (i = 0; i < N; ++i)
164   Записывает в invPermute[permute[i].second] значение i
167 Объявляет — Vector<N, Real> locE, locY;
168 Цикл — for (i = 0; i < N; ++i)
170   Записывает в j значение permute[i].second
171   Записывает в locE[i] значение e[j]
172   Записывает в locY[i] значение std::abs(y[j])
175 Объявляет — Vector<N, Real> locX;
176 Объявляет — Real sqrDistance = SqrDistanceSpecial(locE, locY, locX);
179 Цикл — for (i = 0; i < N; ++i)
181   Записывает в j значение invPermute[i]
182   Если (negate[i])
184     Записывает в locX[j] значение -locX[j]
186   Записывает в x[i] значение locX[j]
189 Возвращает sqrDistance
```

<a id="sym-642102"></a>

## gte::DCPQuery::SqrDistanceSpecial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 194 · function

```
Real gte::DCPQuery::SqrDistanceSpecial(Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

AST · строки 194–291

```
197 Объявляет — Real sqrDistance = (Real)0;
199 Объявляет — Vector<N, Real> ePos, yPos, xPos;
200 Объявляет — int numPos = 0;
201 Объявляет — int i;
202 Цикл — for (i = 0; i < N; ++i)
204   Если (y[i] >(Real)0)
206     Записывает в ePos[numPos] значение e[i]
207     Записывает в yPos[numPos] значение y[i]
208     Операция — ++numPos
210   Иначе
212     Записывает в x[i] значение (Real)0
216 Если (y[N - 1] > (Real)0)
218   Записывает в sqrDistance значение Bisector(numPos, ePos, yPos, xPos)
220 Иначе
222   Объявляет — Vector<N - 1, Real> numer, denom;
223   Объявляет — Real eNm1Sqr = e[N - 1] * e[N - 1];
224   Цикл — for (i = 0; i < numPos; ++i)
226     Записывает в numer[i] значение ePos[i] * yPos[i]
227     Записывает в denom[i] значение ePos[i] * ePos[i] - eNm1Sqr
230   Объявляет — bool inSubHyperbox = true;
231   Цикл — for (i = 0; i < numPos; ++i)
233     Если (numer[i] >= denom[i])
235       Записывает в inSubHyperbox значение false
236       Выходит из ближайшего цикла или switch — break;
240   Объявляет — bool inSubHyperellipsoid = false;
241   Если (inSubHyperbox)
246     Объявляет — Vector<N - 1, Real> xde;
247     Объявляет — Real discr = (Real)1;
248     Цикл — for (i = 0; i < numPos; ++i)
250       Записывает в xde[i] значение numer[i] / denom[i]
251       Обновляет discr операцией -= с xde[i] * xde[i]
253     Если (discr >(Real)0)
257       Записывает в sqrDistance значение (Real)0
258       Цикл — for (i = 0; i < numPos; ++i)
260         Записывает в xPos[i] значение ePos[i] * xde[i]
261         Объявляет — Real diff = xPos[i] - yPos[i];
262         Обновляет sqrDistance операцией += с diff*diff
264       Записывает в x[N - 1] значение e[N - 1] * std::sqrt(discr)
265       Обновляет sqrDistance операцией += с x[N - 1] * x[N - 1]
266       Записывает в inSubHyperellipsoid значение true
270   Если (!inSubHyperellipsoid)
275     Записывает в x[N - 1] значение (Real)0
276     Записывает в sqrDistance значение Bisector(numPos, ePos, yPos, xPos)
281 Цикл — for (i = 0, numPos = 0; i < N; ++i)
283   Если (y[i] >(Real)0)
285     Записывает в x[i] значение xPos[numPos]
286     Операция — ++numPos
290 Возвращает sqrDistance
```

<a id="sym-642103"></a>

## gte::DCPQuery::Bisector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointHyperellipsoid.h, строка 294 · function

```
Real gte::DCPQuery::Bisector(int numComponents,Vector<N,Real> const & e,Vector<N,Real> const & y,Vector<N,Real> & x)
```

AST · строки 294–379

```
298 Объявляет — Vector<N, Real> z;
299 Объявляет — Real sumZSqr = (Real)0;
300 Объявляет — int i;
301 Цикл — for (i = 0; i < numComponents; ++i)
303   Записывает в z[i] значение y[i] / e[i]
304   Обновляет sumZSqr операцией += с z[i] * z[i]
307 Если (sumZSqr == (Real)1)
310   Цикл — for (i = 0; i < numComponents; ++i)
312     Записывает в x[i] значение y[i]
314   Возвращает (Real)0
317 Объявляет — Real emin = e[numComponents - 1];
318 Объявляет — Vector<N, Real> pSqr, numerator;
319 Цикл — for (i = 0; i < numComponents; ++i)
321   Объявляет — Real p = e[i] / emin;
322   Записывает в pSqr[i] значение p * p
323   Записывает в numerator[i] значение pSqr[i] * z[i]
326 Объявляет — Real s = (Real)0, smin = z[numComponents - 1] - (Real)1, smax;
327 Если (sumZSqr < (Real)1)
330   Записывает в smax значение (Real)0
332 Иначе
335   Записывает в smax значение Length(numerator, true) - (Real)1
341 Объявляет — unsigned int const jmax = GTE_C_MAX_BISECTIONS_GENERIC;
342 Цикл — for (unsigned int j = 0; j < jmax; ++j)
344   Записывает в s значение (smin + smax) * (Real)0.5
345   Если (s == smin || s == smax)
347     Выходит из ближайшего цикла или switch — break;
350   Объявляет — Real g = (Real)-1;
351   Цикл — for (i = 0; i < numComponents; ++i)
353     Объявляет — Real ratio = numerator[i] / (s + pSqr[i]);
354     Обновляет g операцией += с ratio * ratio
357   Если (g >(Real)0)
359     Записывает в smin значение s
361   Иначе
361     Если (g < (Real)0)
363       Записывает в smax значение s
365     Иначе
367       Выходит из ближайшего цикла или switch — break;
371 Объявляет — Real sqrDistance = (Real)0;
372 Цикл — for (i = 0; i < numComponents; ++i)
374   Записывает в x[i] значение pSqr[i] * y[i] / (s + pSqr[i])
375   Объявляет — Real diff = x[i] - y[i];
376   Обновляет sqrDistance операцией += с diff*diff
378 Возвращает sqrDistance
```

<a id="sym-642104"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointLine.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Line<N,Real> const & line)
```

[Разбор связанной реализации](symbols-0643.md#sym-642105)

<a id="sym-642105"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointLine.h, строка 45 · function

```
DCPQuery<Real,Vector<N,Real>,Line<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Line<N,Real> const & line)
```

AST · строки 45–59

```
48 Объявляет — Result result;
50 Объявляет — Vector<N, Real> diff = point - line.origin;
51 Записывает в result.lineParameter значение Dot(line.direction, diff)
52 Записывает в result.lineClosest значение line.origin + result.lineParameter*line.direction
54 Записывает в diff значение point - result.lineClosest
55 Записывает в result.sqrDistance значение Dot(diff, diff)
56 Записывает в result.distance значение std::sqrt(result.sqrDistance)
58 Возвращает result
```

<a id="sym-642106"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointOrientedBox.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,OrientedBox<N,Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642107)

<a id="sym-642107"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointOrientedBox.h, строка 47 · function

```
DCPQuery<Real,Vector<N,Real>,OrientedBox<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,OrientedBox<N,Real> const & box)
```

AST · строки 47–69

```
52 Объявляет — Vector<N, Real> diff = point - box.center;
53 Объявляет — Vector<N, Real> closest;
54 Цикл — for (int i = 0; i < N; ++i)
56   Записывает в closest[i] значение Dot(diff, box.axis[i])
59 Объявляет — Result result;
60 Вызывает this->DoQuery(closest, box.extent, result)
63 Записывает в result.boxClosest значение box.center
64 Цикл — for (int i = 0; i < N; ++i)
66   Обновляет result.boxClosest операцией += с closest[i] * box.axis[i]
68 Возвращает result
```

<a id="sym-642108"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointRay.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Ray<N,Real> const & ray)
```

[Разбор связанной реализации](symbols-0643.md#sym-642109)

<a id="sym-642109"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointRay.h, строка 44 · function

```
DCPQuery<Real,Vector<N,Real>,Ray<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Ray<N,Real> const & ray)
```

AST · строки 44–65

```
47 Объявляет — Result result;
49 Объявляет — Vector<N, Real> diff = point - ray.origin;
50 Записывает в result.rayParameter значение Dot(ray.direction, diff)
51 Если (result.rayParameter > (Real)0)
53   Записывает в result.rayClosest значение ray.origin + result.rayParameter*ray.direction
55 Иначе
57   Записывает в result.rayClosest значение ray.origin
60 Записывает в diff значение point - result.rayClosest
61 Записывает в result.sqrDistance значение Dot(diff, diff)
62 Записывает в result.distance значение std::sqrt(result.sqrDistance)
64 Возвращает result
```

<a id="sym-642110"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointSegment.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Segment<N,Real> const & segment)
```

[Разбор связанной реализации](symbols-0643.md#sym-642111)

<a id="sym-642111"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointSegment.h, строка 45 · function

```
DCPQuery<Real,Vector<N,Real>,Segment<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Segment<N,Real> const & segment)
```

AST · строки 45–91

```
48 Объявляет — Result result;
52 Объявляет — Vector<N, Real> direction = segment.p[1] - segment.p[0];
53 Объявляет — Vector<N, Real> diff = point - segment.p[1];
54 Объявляет — Real t = Dot(direction, diff);
55 Если (t >= (Real)0)
57   Записывает в result.segmentParameter значение (Real)1
58   Записывает в result.segmentClosest значение segment.p[1]
60 Иначе
62   Записывает в diff значение point - segment.p[0]
63   Записывает в t значение Dot(direction, diff)
64   Если (t <= (Real)0)
66     Записывает в result.segmentParameter значение (Real)0
67     Записывает в result.segmentClosest значение segment.p[0]
69   Иначе
71     Объявляет — Real sqrLength = Dot(direction, direction);
72     Если (sqrLength > (Real)0)
74       Обновляет t операцией /= с sqrLength
75       Записывает в result.segmentParameter значение t
76       Записывает в result.segmentClosest значение segment.p[0] + t * direction
78     Иначе
80       Записывает в result.segmentParameter значение (Real)0
81       Записывает в result.segmentClosest значение segment.p[0]
86 Записывает в diff значение point - result.segmentClosest
87 Записывает в result.sqrDistance значение Dot(diff, diff)
88 Записывает в result.distance значение std::sqrt(result.sqrDistance)
90 Возвращает result
```

<a id="sym-642112"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Triangle<N,Real> const & triangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642119)

<a id="sym-642113"></a>

## gte::DCPQuery::GetMinEdge02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 32 · prototype

```
void gte::DCPQuery::GetMinEdge02(Real const & a11,Real const & b1,Vector<2,Real> & p) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642116)

<a id="sym-642114"></a>

## gte::DCPQuery::GetMinEdge12

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 35 · prototype

```
void gte::DCPQuery::GetMinEdge12(Real const & a01,Real const & a11,Real const & b1,Real const & f10,Real const & f01,Vector<2,Real> & p) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642117)

<a id="sym-642115"></a>

## gte::DCPQuery::GetMinInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 38 · prototype

```
void gte::DCPQuery::GetMinInterior(Vector<2,Real> const & p0,Real const & h0,Vector<2,Real> const & p1,Real const & h1,Vector<2,Real> & p) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642118)

<a id="sym-642116"></a>

## gte::DCPQuery::GetMinEdge02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 55 · function

```
void gte::DCPQuery::GetMinEdge02(Real const & a11,Real const & b1,Vector<2,Real> & p) const
```

AST · строки 55–71

```
58 Записывает в p[0] значение (Real)0
59 Если (b1 >= (Real)0)
61   Записывает в p[1] значение (Real)0
63 Иначе
63   Если (a11 + b1 <= (Real)0)
65     Записывает в p[1] значение (Real)1
67   Иначе
69     Записывает в p[1] значение -b1 / a11
```

<a id="sym-642117"></a>

## gte::DCPQuery::GetMinEdge12

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 74 · function

```
void gte::DCPQuery::GetMinEdge12(Real const & a01,Real const & a11,Real const & b1,Real const & f10,Real const & f01,Vector<2,Real> & p) const
```

AST · строки 74–96

```
78 Объявляет — Real h0 = a01 + b1 - f10;
79 Если (h0 >= (Real)0)
81   Записывает в p[1] значение (Real)0
83 Иначе
85   Объявляет — Real h1 = a11 + b1 - f01;
86   Если (h1 <= (Real)0)
88     Записывает в p[1] значение (Real)1
90   Иначе
92     Записывает в p[1] значение h0 / (h0 - h1)
95 Записывает в p[0] значение (Real)1 - p[1]
```

<a id="sym-642118"></a>

## gte::DCPQuery::GetMinInterior

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 99 · function

```
void gte::DCPQuery::GetMinInterior(Vector<2,Real> const & p0,Real const & h0,Vector<2,Real> const & p1,Real const & h1,Vector<2,Real> & p) const
```

AST · строки 99–105

```
103 Объявляет — Real z = h0 / (h0 - h1);
104 Записывает в p значение ((Real)1 - z) * p0 + z * p1
```

<a id="sym-642119"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangle.h, строка 109 · function

```
DCPQuery<Real,Vector<N,Real>,Triangle<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & point,Triangle<N,Real> const & triangle)
```

AST · строки 109–263

```
112 Объявляет — Vector<N, Real> diff = point - triangle.v[0];
113 Объявляет — Vector<N, Real> edge0 = triangle.v[1] - triangle.v[0];
114 Объявляет — Vector<N, Real> edge1 = triangle.v[2] - triangle.v[0];
115 Объявляет — Real a00 = Dot(edge0, edge0);
116 Объявляет — Real a01 = Dot(edge0, edge1);
117 Объявляет — Real a11 = Dot(edge1, edge1);
118 Объявляет — Real b0 = -Dot(diff, edge0);
119 Объявляет — Real b1 = -Dot(diff, edge1);
121 Объявляет — Real f00 = b0;
122 Объявляет — Real f10 = b0 + a00;
123 Объявляет — Real f01 = b0 + a01;
125 Объявляет — Vector<2, Real> p0, p1, p;
126 Объявляет — Real dt1, h0, h1;
135 Если (f00 >= (Real)0)
137   Если (f01 >= (Real)0)
140     Вызывает GetMinEdge02(a11, b1, p)
142   Иначе
145     Записывает в p0[0] значение (Real)0
146     Записывает в p0[1] значение f00 / (f00 - f01)
147     Записывает в p1[0] значение f01 / (f01 - f10)
148     Записывает в p1[1] значение (Real)1 - p1[0]
149     Записывает в dt1 значение p1[1] - p0[1]
150     Записывает в h0 значение dt1 * (a11 * p0[1] + b1)
151     Если (h0 >= (Real)0)
153       Вызывает GetMinEdge02(a11, b1, p)
155     Иначе
157       Записывает в h1 значение dt1 * (a01 * p1[0] + a11 * p1[1] + b1)
158       Если (h1 <= (Real)0)
160         Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
162       Иначе
164         Вызывает GetMinInterior(p0, h0, p1, h1, p)
169 Иначе
169   Если (f01 <= (Real)0)
171     Если (f10 <= (Real)0)
174       Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
176     Иначе
179       Записывает в p0[0] значение f00 / (f00 - f10)
180       Записывает в p0[1] значение (Real)0
181       Записывает в p1[0] значение f01 / (f01 - f10)
182       Записывает в p1[1] значение (Real)1 - p1[0]
183       Записывает в h0 значение p1[1] * (a01 * p0[0] + b1)
184       Если (h0 >= (Real)0)
186         Записывает в p значение p0
188       Иначе
190         Записывает в h1 значение p1[1] * (a01 * p1[0] + a11 * p1[1] + b1)
191         Если (h1 <= (Real)0)
193           Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
195         Иначе
197           Вызывает GetMinInterior(p0, h0, p1, h1, p)
202   Иначе
202     Если (f10 <= (Real)0)
205       Записывает в p0[0] значение (Real)0
206       Записывает в p0[1] значение f00 / (f00 - f01)
207       Записывает в p1[0] значение f01 / (f01 - f10)
208       Записывает в p1[1] значение (Real)1 - p1[0]
209       Записывает в dt1 значение p1[1] - p0[1]
210       Записывает в h0 значение dt1 * (a11 * p0[1] + b1)
211       Если (h0 >= (Real)0)
213         Вызывает GetMinEdge02(a11, b1, p)
215       Иначе
217         Записывает в h1 значение dt1 * (a01 * p1[0] + a11 * p1[1] + b1)
218         Если (h1 <= (Real)0)
220           Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
222         Иначе
224           Вызывает GetMinInterior(p0, h0, p1, h1, p)
228     Иначе
231       Записывает в p0[0] значение f00 / (f00 - f10)
232       Записывает в p0[1] значение (Real)0
233       Записывает в p1[0] значение (Real)0
234       Записывает в p1[1] значение f00 / (f00 - f01)
235       Записывает в h0 значение p1[1] * (a01 * p0[0] + b1)
236       Если (h0 >= (Real)0)
238         Записывает в p значение p0
240       Иначе
242         Записывает в h1 значение p1[1] * (a11 * p1[1] + b1)
243         Если (h1 <= (Real)0)
245           Вызывает GetMinEdge02(a11, b1, p)
247         Иначе
249           Вызывает GetMinInterior(p0, h0, p1, h1, p)
254 Объявляет — Result result;
255 Записывает в result.parameter[0] значение (Real)1 - p[0] - p[1]
256 Записывает в result.parameter[1] значение p[0]
257 Записывает в result.parameter[2] значение p[1]
258 Записывает в result.closest значение triangle.v[0] + p[0] * edge0 + p[1] * edge1
259 Записывает в diff значение point - result.closest
260 Записывает в result.sqrDistance значение Dot(diff, diff)
261 Записывает в result.distance значение std::sqrt(result.sqrDistance)
262 Возвращает result
```

<a id="sym-642120"></a>

## gte::DistancePointTriangleExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangleExact.h, строка 27 · prototype

```
Result gte::DistancePointTriangleExact::operator ()(Vector<N,Rational> const & point,Triangle<N,Rational> const & triangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642121)

<a id="sym-642121"></a>

## gte::DistancePointTriangleExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistPointTriangleExact.h, строка 34 · function

```
DistancePointTriangleExact<N,Rational>::Result gte::DistancePointTriangleExact::operator ()(Vector<N,Rational> const & point,Triangle<N,Rational> const & triangle)
```

AST · строки 34–235

```
37 Объявляет — Vector<N, Rational> diff = point - triangle.v[0];
38 Объявляет — Vector<N, Rational> edge0 = triangle.v[1] - triangle.v[0];
39 Объявляет — Vector<N, Rational> edge1 = triangle.v[2] - triangle.v[0];
40 Объявляет — Rational a00 = Dot(edge0, edge0);
41 Объявляет — Rational a01 = Dot(edge0, edge1);
42 Объявляет — Rational a11 = Dot(edge1, edge1);
43 Объявляет — Rational b0 = -Dot(diff, edge0);
44 Объявляет — Rational b1 = -Dot(diff, edge1);
45 Объявляет — Rational const zero = (Rational)0;
46 Объявляет — Rational const one = (Rational)1;
47 Объявляет — Rational det = a00 * a11 - a01 * a01;
48 Объявляет — Rational t0 = a01 * b1 - a11 * b0;
49 Объявляет — Rational t1 = a01 * b0 - a00 * b1;
51 Если (t0 + t1 <= det)
53   Если (t0 < zero)
55     Если (t1 < zero)
57       Если (b0 < zero)
59         Записывает в t1 значение zero
60         Если (-b0 >= a00)
62           Записывает в t0 значение one
64         Иначе
66           Записывает в t0 значение -b0 / a00
69       Иначе
71         Записывает в t0 значение zero
72         Если (b1 >= zero)
74           Записывает в t1 значение zero
76         Иначе
76           Если (-b1 >= a11)
78             Записывает в t1 значение one
80           Иначе
82             Записывает в t1 значение -b1 / a11
86     Иначе
88       Записывает в t0 значение zero
89       Если (b1 >= zero)
91         Записывает в t1 значение zero
93       Иначе
93         Если (-b1 >= a11)
95           Записывает в t1 значение one
97         Иначе
99           Записывает в t1 значение -b1 / a11
103   Иначе
103     Если (t1 < zero)
105       Записывает в t1 значение zero
106       Если (b0 >= zero)
108         Записывает в t0 значение zero
110       Иначе
110         Если (-b0 >= a00)
112           Записывает в t0 значение one
114         Иначе
116           Записывает в t0 значение -b0 / a00
119     Иначе
121       Объявляет — Rational invDet = one / det;
122       Обновляет t0 операцией *= с invDet
123       Обновляет t1 операцией *= с invDet
126 Иначе
128   Объявляет — Rational tmp0, tmp1, numer, denom;
130   Если (t0 < zero)
132     Записывает в tmp0 значение a01 + b0
133     Записывает в tmp1 значение a11 + b1
134     Если (tmp1 > tmp0)
136       Записывает в numer значение tmp1 - tmp0
137       Записывает в denom значение a00 - ((Rational)2)*a01 + a11
138       Если (numer >= denom)
140         Записывает в t0 значение one
141         Записывает в t1 значение zero
143       Иначе
145         Записывает в t0 значение numer / denom
146         Записывает в t1 значение one - t0
149     Иначе
151       Записывает в t0 значение zero
152       Если (tmp1 <= zero)
154         Записывает в t1 значение one
156       Иначе
156         Если (b1 >= zero)
158           Записывает в t1 значение zero
160         Иначе
162           Записывает в t1 значение -b1 / a11
166   Иначе
166     Если (t1 < zero)
168       Записывает в tmp0 значение a01 + b1
169       Записывает в tmp1 значение a00 + b0
170       Если (tmp1 > tmp0)
172         Записывает в numer значение tmp1 - tmp0
173         Записывает в denom значение a00 - ((Rational)2)*a01 + a11
174         Если (numer >= denom)
176           Записывает в t1 значение one
177           Записывает в t0 значение zero
179         Иначе
181           Записывает в t1 значение numer / denom
182           Записывает в t0 значение one - t1
185       Иначе
187         Записывает в t1 значение zero
188         Если (tmp1 <= zero)
190           Записывает в t0 значение one
192         Иначе
192           Если (b0 >= zero)
194             Записывает в t0 значение zero
196           Иначе
198             Записывает в t0 значение -b0 / a00
202     Иначе
204       Записывает в numer значение a11 + b1 - a01 - b0
205       Если (numer <= zero)
207         Записывает в t0 значение zero
208         Записывает в t1 значение one
210       Иначе
212         Записывает в denom значение a00 - ((Rational)2)*a01 + a11
213         Если (numer >= denom)
215           Записывает в t0 значение one
216           Записывает в t1 значение zero
218         Иначе
220           Записывает в t0 значение numer / denom
221           Записывает в t1 значение one - t0
227 Объявляет — Result result;
228 Записывает в result.parameter[0] значение one - t0 - t1
229 Записывает в result.parameter[1] значение t0
230 Записывает в result.parameter[2] значение t1
231 Записывает в result.closest значение triangle.v[0] + t0 * edge0 + t1 * edge1
232 Записывает в diff значение point - result.closest
233 Записывает в result.sqrDistance значение Dot(diff, diff)
234 Возвращает result
```

<a id="sym-642122"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3AlignedBox3.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,AlignedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642123)

<a id="sym-642123"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3AlignedBox3.h, строка 33 · function

```
DCPQuery<Real,Ray3<Real>,AlignedBox3<Real>>::Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,AlignedBox3<Real> const & box)
```

AST · строки 33–61

```
36 Объявляет — Result result;
38 Объявляет — Line3<Real> line(ray.origin, ray.direction);
39 Объявляет — DCPQuery<Real, Line3<Real>, AlignedBox3<Real>> lbQuery;
40 Объявляет — auto lbResult = lbQuery(line, box);
42 Если (lbResult.lineParameter >= (Real)0)
44   Записывает в result.sqrDistance значение lbResult.sqrDistance
45   Записывает в result.distance значение lbResult.distance
46   Записывает в result.rayParameter значение lbResult.lineParameter
47   Записывает в result.closestPoint[0] значение lbResult.closestPoint[0]
48   Записывает в result.closestPoint[1] значение lbResult.closestPoint[1]
50 Иначе
52   Объявляет — DCPQuery<Real, Vector3<Real>, AlignedBox3<Real>> pbQuery;
53   Объявляет — auto pbResult = pbQuery(ray.origin, box);
54   Записывает в result.sqrDistance значение pbResult.sqrDistance
55   Записывает в result.distance значение pbResult.distance
56   Записывает в result.rayParameter значение (Real)0
57   Записывает в result.closestPoint[0] значение ray.origin
58   Записывает в result.closestPoint[1] значение pbResult.boxClosest
60 Возвращает result
```

<a id="sym-642124"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3OrientedBox3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642125)

<a id="sym-642125"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3OrientedBox3.h, строка 34 · function

```
DCPQuery<Real,Ray3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,OrientedBox3<Real> const & box)
```

AST · строки 34–62

```
37 Объявляет — Result result;
39 Объявляет — Line3<Real> line(ray.origin, ray.direction);
40 Объявляет — DCPQuery<Real, Line3<Real>, OrientedBox3<Real>> lbQuery;
41 Объявляет — auto lbResult = lbQuery(line, box);
43 Если (lbResult.lineParameter >= (Real)0)
45   Записывает в result.sqrDistance значение lbResult.sqrDistance
46   Записывает в result.distance значение lbResult.distance
47   Записывает в result.rayParameter значение lbResult.lineParameter
48   Записывает в result.closestPoint[0] значение lbResult.closestPoint[0]
49   Записывает в result.closestPoint[1] значение lbResult.closestPoint[1]
51 Иначе
53   Объявляет — DCPQuery<Real, Vector3<Real>, OrientedBox3<Real>> pbQuery;
54   Объявляет — auto pbResult = pbQuery(ray.origin, box);
55   Записывает в result.sqrDistance значение pbResult.sqrDistance
56   Записывает в result.distance значение pbResult.distance
57   Записывает в result.rayParameter значение (Real)0
58   Записывает в result.closestPoint[0] значение ray.origin
59   Записывает в result.closestPoint[1] значение pbResult.boxClosest
61 Возвращает result
```

<a id="sym-642126"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3Rectangle3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,Rectangle3<Real> const & rectangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642127)

<a id="sym-642127"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3Rectangle3.h, строка 35 · function

```
DCPQuery<Real,Ray3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,Rectangle3<Real> const & rectangle)
```

AST · строки 35–67

```
38 Объявляет — Result result;
40 Объявляет — Line3<Real> line(ray.origin, ray.direction);
41 Объявляет — DCPQuery<Real, Line3<Real>, Rectangle3<Real>> lrQuery;
42 Объявляет — auto lrResult = lrQuery(line, rectangle);
44 Если (lrResult.lineParameter >= (Real)0)
46   Записывает в result.distance значение lrResult.distance
47   Записывает в result.sqrDistance значение lrResult.sqrDistance
48   Записывает в result.rayParameter значение lrResult.lineParameter
49   Записывает в result.rectangleParameter[0] значение lrResult.rectangleParameter[0]
50   Записывает в result.rectangleParameter[1] значение lrResult.rectangleParameter[1]
51   Записывает в result.closestPoint[0] значение lrResult.closestPoint[0]
52   Записывает в result.closestPoint[1] значение lrResult.closestPoint[1]
54 Иначе
56   Объявляет — DCPQuery<Real, Vector3<Real>, Rectangle3<Real>> prQuery;
57   Объявляет — auto prResult = prQuery(ray.origin, rectangle);
58   Записывает в result.distance значение prResult.distance
59   Записывает в result.sqrDistance значение prResult.sqrDistance
60   Записывает в result.rayParameter значение (Real)0
61   Записывает в result.rectangleParameter[0] значение prResult.rectangleParameter[0]
62   Записывает в result.rectangleParameter[1] значение prResult.rectangleParameter[1]
63   Записывает в result.closestPoint[0] значение ray.origin
64   Записывает в result.closestPoint[1] значение prResult.rectangleClosestPoint
66 Возвращает result
```

<a id="sym-642128"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3Triangle3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642129)

<a id="sym-642129"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRay3Triangle3.h, строка 34 · function

```
DCPQuery<Real,Ray3<Real>,Triangle3<Real>>::Result gte::DCPQuery::operator ()(Ray3<Real> const & ray,Triangle3<Real> const & triangle)
```

AST · строки 34–68

```
37 Объявляет — Result result;
39 Объявляет — Line3<Real> line(ray.origin, ray.direction);
40 Объявляет — DCPQuery<Real, Line3<Real>, Triangle3<Real>> ltQuery;
41 Объявляет — auto ltResult = ltQuery(line, triangle);
43 Если (ltResult.lineParameter >= (Real)0)
45   Записывает в result.distance значение ltResult.distance
46   Записывает в result.sqrDistance значение ltResult.sqrDistance
47   Записывает в result.rayParameter значение ltResult.lineParameter
48   Записывает в result.triangleParameter[0] значение ltResult.triangleParameter[0]
49   Записывает в result.triangleParameter[1] значение ltResult.triangleParameter[1]
50   Записывает в result.triangleParameter[2] значение ltResult.triangleParameter[2]
51   Записывает в result.closestPoint[0] значение ltResult.closestPoint[0]
52   Записывает в result.closestPoint[1] значение ltResult.closestPoint[1]
54 Иначе
56   Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> ptQuery;
57   Объявляет — auto ptResult = ptQuery(ray.origin, triangle);
58   Записывает в result.distance значение ptResult.distance
59   Записывает в result.sqrDistance значение ptResult.sqrDistance
60   Записывает в result.rayParameter значение (Real)0
61   Записывает в result.triangleParameter[0] значение ptResult.parameter[0]
62   Записывает в result.triangleParameter[1] значение ptResult.parameter[1]
63   Записывает в result.triangleParameter[2] значение ptResult.parameter[2]
64   Записывает в result.closestPoint[0] значение ray.origin
65   Записывает в result.closestPoint[1] значение ptResult.closest
67 Возвращает result
```

<a id="sym-642130"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRayRay.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Ray<N,Real> const & ray0,Ray<N,Real> const & ray1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642131)

<a id="sym-642131"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRayRay.h, строка 43 · function

```
DCPQuery<Real,Ray<N,Real>,Ray<N,Real>>::Result gte::DCPQuery::operator ()(Ray<N,Real> const & ray0,Ray<N,Real> const & ray1)
```

AST · строки 43–159

```
46 Объявляет — Result result;
48 Объявляет — Vector<N, Real> diff = ray0.origin - ray1.origin;
49 Объявляет — Real a01 = -Dot(ray0.direction, ray1.direction);
50 Объявляет — Real b0 = Dot(diff, ray0.direction), b1;
51 Объявляет — Real s0, s1;
53 Если (std::abs(a01) < (Real)1)
56   Записывает в b1 значение -Dot(diff, ray1.direction)
57   Записывает в s0 значение a01 * b1 - b0
58   Записывает в s1 значение a01 * b0 - b1
60   Если (s0 >= (Real)0)
62     Если (s1 >= (Real)0)
65       Объявляет — Real det = (Real)1 - a01 * a01;
66       Обновляет s0 операцией /= с det
67       Обновляет s1 операцией /= с det
69     Иначе
71       Записывает в s1 значение (Real)0
72       Если (b0 >= (Real)0)
74         Записывает в s0 значение (Real)0
76       Иначе
78         Записывает в s0 значение -b0
82   Иначе
84     Если (s1 >= (Real)0)
86       Записывает в s0 значение (Real)0
87       Если (b1 >= (Real)0)
89         Записывает в s1 значение (Real)0
91       Иначе
93         Записывает в s1 значение -b1
96     Иначе
98       Если (b0 < (Real)0)
100         Записывает в s0 значение -b0
101         Записывает в s1 значение (Real)0
103       Иначе
105         Записывает в s0 значение (Real)0
106         Если (b1 >= (Real)0)
108           Записывает в s1 значение (Real)0
110         Иначе
112           Записывает в s1 значение -b1
118 Иначе
121   Если (a01 > (Real)0)
124     Записывает в s1 значение (Real)0
125     Если (b0 >= (Real)0)
127       Записывает в s0 значение (Real)0
129     Иначе
131       Записывает в s0 значение -b0
134   Иначе
137     Если (b0 >= (Real)0)
139       Записывает в b1 значение -Dot(diff, ray1.direction)
140       Записывает в s0 значение (Real)0
141       Записывает в s1 значение -b1
143     Иначе
145       Записывает в s0 значение -b0
146       Записывает в s1 значение (Real)0
151 Записывает в result.parameter[0] значение s0
152 Записывает в result.parameter[1] значение s1
153 Записывает в result.closestPoint[0] значение ray0.origin + s0 * ray0.direction
154 Записывает в result.closestPoint[1] значение ray1.origin + s1 * ray1.direction
155 Записывает в diff значение result.closestPoint[0] - result.closestPoint[1]
156 Записывает в result.sqrDistance значение Dot(diff, diff)
157 Записывает в result.distance значение std::sqrt(result.sqrDistance)
158 Возвращает result
```

<a id="sym-642132"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRaySegment.h, строка 30 · prototype

```
Result gte::DCPQuery::operator ()(Ray<N,Real> const & ray,Segment<N,Real> const & segment)
```

[Разбор связанной реализации](symbols-0643.md#sym-642133)

Комментарий исходника

```
The centered form of the 'segment' is used.  Thus, parameter[1] of
the result is in [-e,e], where e = |segment.p[1] - segment.p[0]|/2.
```

<a id="sym-642133"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRaySegment.h, строка 47 · function

```
DCPQuery<Real,Ray<N,Real>,Segment<N,Real>>::Result gte::DCPQuery::operator ()(Ray<N,Real> const & ray,Segment<N,Real> const & segment)
```

AST · строки 47–176

```
50 Объявляет — Result result;
52 Объявляет — Vector<N, Real> segCenter, segDirection;
53 Объявляет — Real segExtent;
54 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
56 Объявляет — Vector<N, Real> diff = ray.origin - segCenter;
57 Объявляет — Real a01 = -Dot(ray.direction, segDirection);
58 Объявляет — Real b0 = Dot(diff, ray.direction);
59 Объявляет — Real s0, s1;
61 Если (std::abs(a01) < (Real)1)
64   Объявляет — Real det = (Real)1 - a01 * a01;
65   Объявляет — Real extDet = segExtent*det;
66   Объявляет — Real b1 = -Dot(diff, segDirection);
67   Записывает в s0 значение a01 * b1 - b0
68   Записывает в s1 значение a01 * b0 - b1
70   Если (s0 >= (Real)0)
72     Если (s1 >= -extDet)
74       Если (s1 <= extDet)
77         Обновляет s0 операцией /= с det
78         Обновляет s1 операцией /= с det
80       Иначе
82         Записывает в s1 значение segExtent
83         Записывает в s0 значение std::max(-(a01*s1 + b0), (Real)0)
86     Иначе
88       Записывает в s1 значение -segExtent
89       Записывает в s0 значение std::max(-(a01*s1 + b0), (Real)0)
92   Иначе
94     Если (s1 <= -extDet)
96       Записывает в s0 значение -(-a01*segExtent + b0)
97       Если (s0 > (Real)0)
99         Записывает в s1 значение -segExtent
101       Иначе
103         Записывает в s0 значение (Real)0
104         Записывает в s1 значение -b1
105         Если (s1 < -segExtent)
107           Записывает в s1 значение -segExtent
109         Иначе
109           Если (s1 > segExtent)
111             Записывает в s1 значение segExtent
115     Иначе
115       Если (s1 <= extDet)
117         Записывает в s0 значение (Real)0
118         Записывает в s1 значение -b1
119         Если (s1 < -segExtent)
121           Записывает в s1 значение -segExtent
123         Иначе
123           Если (s1 > segExtent)
125             Записывает в s1 значение segExtent
128       Иначе
130         Записывает в s0 значение -(a01*segExtent + b0)
131         Если (s0 > (Real)0)
133           Записывает в s1 значение segExtent
135         Иначе
137           Записывает в s0 значение (Real)0
138           Записывает в s1 значение -b1
139           Если (s1 < -segExtent)
141             Записывает в s1 значение -segExtent
143           Иначе
143             Если (s1 > segExtent)
145               Записывает в s1 значение segExtent
151 Иначе
154   Если (a01 > (Real)0)
157     Записывает в s1 значение -segExtent
159   Иначе
162     Записывает в s1 значение segExtent
165   Записывает в s0 значение std::max(-(a01*s1 + b0), (Real)0)
168 Записывает в result.parameter[0] значение s0
169 Записывает в result.parameter[1] значение s1
170 Записывает в result.closestPoint[0] значение ray.origin + s0 * ray.direction
171 Записывает в result.closestPoint[1] значение segCenter + s1 * segDirection
172 Записывает в diff значение result.closestPoint[0] - result.closestPoint[1]
173 Записывает в result.sqrDistance значение Dot(diff, diff)
174 Записывает в result.distance значение std::sqrt(result.sqrDistance)
175 Возвращает result
```

<a id="sym-642134"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3AlignedBox3.h, строка 42 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 81 (n = 9, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642135"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3AlignedBox3.h, строка 44 · prototype

```
Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle,AlignedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642137)

<a id="sym-642136"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3AlignedBox3.h, строка 52 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642137"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3AlignedBox3.h, строка 59 · function

```
DCPQuery<Real,Rectangle3<Real>,AlignedBox3<Real>>::Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle,AlignedBox3<Real> const & box)
```

AST · строки 59–143

```
62 Объявляет — Result result;
66 Объявляет — Vector3<Real> K = box.max - box.min;
67 Объявляет — Vector3<Real> V = rectangle.center - box.min;
70 Объявляет — Vector3<Real> scaledE0 = rectangle.axis[0] * rectangle.extent[0];
71 Объявляет — Vector3<Real> scaledE1 = rectangle.axis[1] * rectangle.extent[1];
72 Объявляет — Vector3<Real> E0 = scaledE0 * (Real)2;
73 Объявляет — Vector3<Real> E1 = scaledE1 * (Real)2;
74 Обновляет V операцией -= с scaledE0 + scaledE1
77 Объявляет — Real dotVE0 = Dot(V, E0);
78 Объявляет — Real dotVE1 = Dot(V, E1);
79 Объявляет — Real dotE0E0 = Dot(E0, E0);
80 Объявляет — Real dotE1E1 = Dot(E1, E1);
83 Объявляет — std::array<Real, 10> q = { -V[0], -V[1], -V[2], dotVE0, dotVE1, K[0], K[1], K[2], (Real)1, (Real)1 };
88 Объявляет — std::array<std::array<Real, 10>, 10> M;
89 Записывает в M[0] значение { (Real)1, (Real)0, (Real)0, -E0[0], -E1[0], (Real)1, (Real)0, (Real)0, (Real)0, (Real)0 }
90 Записывает в M[1] значение { (Real)0, (Real)1, (Real)0, -E0[1], -E1[1], (Real)0, (Real)1, (Real)0, (Real)0, (Real)0 }
91 Записывает в M[2] значение { (Real)0, (Real)0, (Real)1, -E0[2], -E1[2], (Real)0, (Real)0, (Real)1, (Real)0 , (Real)0 }
92 Записывает в M[3] значение { -E0[0], -E0[1], -E0[2], dotE0E0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)1, (Real)0 }
93 Записывает в M[4] значение { -E1[0], -E1[1], -E1[2], (Real)0, dotE1E1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)1 }
94 Записывает в M[5] значение { (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
95 Записывает в M[6] значение { (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
96 Записывает в M[7] значение { (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
97 Записывает в M[8] значение { (Real)0, (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
98 Записывает в M[9] значение { (Real)0, (Real)0, (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
100 Объявляет — std::array<Real, 10> w, z;
101 Если (mLCP.Solve(q, M, w, z))
103   Записывает в result.queryIsSuccessful значение true
104   Объявляет — Real t0 = (z[3] * (Real)2 - (Real)1) * rectangle.extent[0];
105   Объявляет — Real t1 = (z[4] * (Real)2 - (Real)1) * rectangle.extent[1];
106   Записывает в result.rectangleParameter[0] значение t0
107   Записывает в result.rectangleParameter[1] значение t1
108   Записывает в result.closestPoint[0] значение rectangle.center + t0 * rectangle.axis[0] + t1 * rectangle.axis[1]
109   Цикл — for (int i = 0; i < 3; ++i)
111     Записывает в result.boxParameter[i] значение z[i] + box.min[i]
112     Записывает в result.closestPoint[1][i] значение result.boxParameter[i]
115   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
116   Записывает в result.sqrDistance значение Dot(diff, diff)
117   Записывает в result.distance значение std::sqrt(result.sqrDistance)
119 Иначе
125   Записывает в result.queryIsSuccessful значение false
127   Цикл — for (int i = 0; i < 2; ++i)
129     Записывает в result.rectangleParameter[i] значение (Real)0
131   Цикл — for (int i = 0; i < 3; ++i)
133     Записывает в result.boxParameter[i] значение (Real)0
134     Записывает в result.closestPoint[0][i] значение (Real)0
135     Записывает в result.closestPoint[1][i] значение (Real)0
137   Записывает в result.distance значение (Real)0
138   Записывает в result.sqrDistance значение (Real)0
141 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
142 Возвращает result
```

<a id="sym-642138"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3OrientedBox3.h, строка 42 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 81 (n = 9, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642139"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3OrientedBox3.h, строка 44 · prototype

```
Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642141)

<a id="sym-642140"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3OrientedBox3.h, строка 52 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642141"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3OrientedBox3.h, строка 59 · function

```
DCPQuery<Real,Rectangle3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle,OrientedBox3<Real> const & box)
```

AST · строки 59–152

```
62 Объявляет — Result result;
66 Объявляет — Vector3<Real> K = box.extent * (Real)2;
67 Объявляет — Vector3<Real> tempV = rectangle.center - box.center;
68 Объявляет — Vector3<Real> V, E0, E1;
69 Цикл — for (int i = 0; i < 3; ++i)
71   Записывает в V[i] значение Dot(box.axis[i], tempV) + box.extent[i]
72   Записывает в E0[i] значение Dot(box.axis[i], rectangle.axis[0])
73   Записывает в E1[i] значение Dot(box.axis[i], rectangle.axis[1])
77 Объявляет — Vector3<Real> scaledE0 = E0 * rectangle.extent[0];
78 Объявляет — Vector3<Real> scaledE1 = E1 * rectangle.extent[1];
79 Обновляет V операцией -= с scaledE0 + scaledE1
80 Записывает в E0 значение scaledE0 * (Real)2
81 Записывает в E1 значение scaledE1 * (Real)2
84 Объявляет — Real dotVE0 = Dot(V, E0);
85 Объявляет — Real dotVE1 = Dot(V, E1);
86 Объявляет — Real dotE0E0 = Dot(E0, E0);
87 Объявляет — Real dotE1E1 = Dot(E1, E1);
90 Объявляет — std::array<Real, 10> q = { -V[0], -V[1], -V[2], dotVE0, dotVE1, K[0], K[1], K[2], (Real)1, (Real)1 };
95 Объявляет — std::array<std::array<Real, 10>, 10> M;
96 Записывает в M[0] значение { (Real)1, (Real)0, (Real)0, -E0[0], -E1[0], (Real)1, (Real)0, (Real)0, (Real)0, (Real)0 }
97 Записывает в M[1] значение { (Real)0, (Real)1, (Real)0, -E0[1], -E1[1], (Real)0, (Real)1, (Real)0, (Real)0, (Real)0 }
98 Записывает в M[2] значение { (Real)0, (Real)0, (Real)1, -E0[2], -E1[2], (Real)0, (Real)0, (Real)1, (Real)0 , (Real)0 }
99 Записывает в M[3] значение { -E0[0], -E0[1], -E0[2], dotE0E0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)1, (Real)0 }
100 Записывает в M[4] значение { -E1[0], -E1[1], -E1[2], (Real)0, dotE1E1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)1 }
101 Записывает в M[5] значение { (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
102 Записывает в M[6] значение { (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
103 Записывает в M[7] значение { (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
104 Записывает в M[8] значение { (Real)0, (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
105 Записывает в M[9] значение { (Real)0, (Real)0, (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
107 Объявляет — std::array<Real, 10> w, z;
108 Если (mLCP.Solve(q, M, w, z))
110   Записывает в result.queryIsSuccessful значение true
112   Объявляет — Real t0 = (z[3] * (Real)2 - (Real)1) * rectangle.extent[0];
113   Объявляет — Real t1 = (z[4] * (Real)2 - (Real)1) * rectangle.extent[1];
114   Записывает в result.rectangleParameter[0] значение t0
115   Записывает в result.rectangleParameter[1] значение t1
116   Записывает в result.closestPoint[0] значение rectangle.center + t0 * rectangle.axis[0] + t1 * rectangle.axis[1]
117   Записывает в result.closestPoint[1] значение box.center
118   Цикл — for (int i = 0; i < 3; ++i)
120     Записывает в result.boxParameter[i] значение z[i] - box.extent[i]
121     Обновляет result.closestPoint[1] операцией += с result.boxParameter[i] * box.axis[i]
124   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
125   Записывает в result.sqrDistance значение Dot(diff, diff)
126   Записывает в result.distance значение std::sqrt(result.sqrDistance)
128 Иначе
134   Записывает в result.queryIsSuccessful значение false
136   Цикл — for (int i = 0; i < 2; ++i)
138     Записывает в result.rectangleParameter[i] значение (Real)0
140   Цикл — for (int i = 0; i < 3; ++i)
142     Записывает в result.boxParameter[i] значение (Real)0
143     Записывает в result.closestPoint[0][i] значение (Real)0
144     Записывает в result.closestPoint[1][i] значение (Real)0
146   Записывает в result.distance значение (Real)0
147   Записывает в result.sqrDistance значение (Real)0
150 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
151 Возвращает result
```

<a id="sym-642142"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3Rectangle3.h, строка 26 · prototype

```
Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle0,Rectangle3<Real> const & rectangle1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642143)

<a id="sym-642143"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistRectangle3Rectangle3.h, строка 33 · function

```
DCPQuery<Real,Rectangle3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Rectangle3<Real> const & rectangle0,Rectangle3<Real> const & rectangle1)
```

AST · строки 33–101

```
36 Объявляет — Result result;
38 Объявляет — DCPQuery<Real, Segment3<Real>, Rectangle3<Real>> srQuery;
39 Объявляет — typename DCPQuery<Real, Segment3<Real>, Rectangle3<Real>>::Result srResult;
41 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
44 Цикл — for (int i1 = 0; i1 < 2; ++i1)
46   Цикл — for (int i0 = -1; i0 <= 1; i0 += 2)
48     Объявляет — Real s = i0 * rectangle0.extent[1 - i1];
49     Объявляет — Vector3<Real> segCenter = rectangle0.center + s * rectangle0.axis[1 - i1];
51     Объявляет — Segment3<Real> edge(segCenter, rectangle0.axis[i1], rectangle0.extent[i1]);
54     Записывает в srResult значение srQuery(edge, rectangle1)
55     Если (srResult.sqrDistance < result.sqrDistance)
57       Записывает в result.distance значение srResult.distance
58       Записывает в result.sqrDistance значение srResult.sqrDistance
59       Записывает в result.rectangle0Parameter[i1] значение s
60       Записывает в result.rectangle0Parameter[1 - i1] значение srResult.segmentParameter
62       Записывает в result.rectangle1Parameter[0] значение srResult.rectangleParameter[0]
64       Записывает в result.rectangle1Parameter[1] значение srResult.rectangleParameter[1]
66       Записывает в result.closestPoint[0] значение srResult.closestPoint[0]
67       Записывает в result.closestPoint[1] значение srResult.closestPoint[1]
73 Цикл — for (int i1 = 0; i1 < 2; ++i1)
75   Цикл — for (int i0 = -1; i0 <= 1; i0 += 2)
77     Объявляет — Real s = i0 * rectangle1.extent[1 - i1];
78     Объявляет — Vector3<Real> segCenter = rectangle1.center + s * rectangle1.axis[1 - i1];
80     Объявляет — Segment3<Real> edge(segCenter, rectangle0.axis[i1], rectangle0.extent[i1]);
83     Записывает в srResult значение srQuery(edge, rectangle0)
84     Если (srResult.sqrDistance < result.sqrDistance)
86       Записывает в result.distance значение srResult.distance
87       Записывает в result.sqrDistance значение srResult.sqrDistance
88       Записывает в result.rectangle0Parameter[0] значение srResult.rectangleParameter[0]
90       Записывает в result.rectangle0Parameter[1] значение srResult.rectangleParameter[1]
92       Записывает в result.rectangle1Parameter[i1] значение s
93       Записывает в result.rectangle1Parameter[1 - i1] значение srResult.segmentParameter
95       Записывает в result.closestPoint[0] значение srResult.closestPoint[1]
96       Записывает в result.closestPoint[1] значение srResult.closestPoint[0]
100 Возвращает result
```

<a id="sym-642144"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3AlignedBox3.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,AlignedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642145)

<a id="sym-642145"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3AlignedBox3.h, строка 34 · function

```
DCPQuery<Real,Segment3<Real>,AlignedBox3<Real>>::Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,AlignedBox3<Real> const & box)
```

AST · строки 34–81

```
37 Объявляет — Result result;
39 Объявляет — Vector3<Real> segCenter, segDirection;
40 Объявляет — Real segExtent;
41 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
43 Объявляет — Line3<Real> line(segCenter, segDirection);
44 Объявляет — DCPQuery<Real, Line3<Real>, AlignedBox3<Real>> lbQuery;
45 Объявляет — auto lbResult = lbQuery(line, box);
47 Если (lbResult.lineParameter >= -segExtent)
49   Если (lbResult.lineParameter <= segExtent)
51     Записывает в result.sqrDistance значение lbResult.sqrDistance
52     Записывает в result.distance значение lbResult.distance
53     Записывает в result.segmentParameter значение lbResult.lineParameter
54     Записывает в result.closestPoint[0] значение lbResult.closestPoint[0]
55     Записывает в result.closestPoint[1] значение lbResult.closestPoint[1]
57   Иначе
59     Объявляет — DCPQuery<Real, Vector3<Real>, AlignedBox3<Real>> pbQuery;
60     Объявляет — Vector3<Real> point = segCenter + segExtent*segDirection;
61     Объявляет — auto pbResult = pbQuery(point, box);
62     Записывает в result.sqrDistance значение pbResult.sqrDistance
63     Записывает в result.distance значение pbResult.distance
64     Записывает в result.segmentParameter значение segExtent
65     Записывает в result.closestPoint[0] значение point
66     Записывает в result.closestPoint[1] значение pbResult.boxClosest
69 Иначе
71   Объявляет — DCPQuery<Real, Vector3<Real>, AlignedBox3<Real>> pbQuery;
72   Объявляет — Vector3<Real> point = segCenter - segExtent*segDirection;
73   Объявляет — auto pbResult = pbQuery(point, box);
74   Записывает в result.sqrDistance значение pbResult.sqrDistance
75   Записывает в result.distance значение pbResult.distance
76   Записывает в result.segmentParameter значение -segExtent
77   Записывает в result.closestPoint[0] значение point
78   Записывает в result.closestPoint[1] значение pbResult.boxClosest
80 Возвращает result
```

<a id="sym-642146"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3OrientedBox3.h, строка 29 · prototype

```
Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642147)

<a id="sym-642147"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3OrientedBox3.h, строка 36 · function

```
DCPQuery<Real,Segment3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,OrientedBox3<Real> const & box)
```

AST · строки 36–83

```
39 Объявляет — Result result;
41 Объявляет — Vector3<Real> segCenter, segDirection;
42 Объявляет — Real segExtent;
43 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
45 Объявляет — Line3<Real> line(segCenter, segDirection);
46 Объявляет — DCPQuery<Real, Line3<Real>, OrientedBox3<Real>> lbQuery;
47 Объявляет — auto lbResult = lbQuery(line, box);
49 Если (lbResult.lineParameter >= -segExtent)
51   Если (lbResult.lineParameter <= segExtent)
53     Записывает в result.sqrDistance значение lbResult.sqrDistance
54     Записывает в result.distance значение lbResult.distance
55     Записывает в result.segmentParameter значение lbResult.lineParameter
56     Записывает в result.closestPoint[0] значение lbResult.closestPoint[0]
57     Записывает в result.closestPoint[1] значение lbResult.closestPoint[1]
59   Иначе
61     Объявляет — DCPQuery<Real, Vector3<Real>, OrientedBox3<Real>> pbQuery;
62     Объявляет — Vector3<Real> point = segCenter + segExtent*segDirection;
63     Объявляет — auto pbResult = pbQuery(point, box);
64     Записывает в result.sqrDistance значение pbResult.sqrDistance
65     Записывает в result.distance значение pbResult.distance
66     Записывает в result.segmentParameter значение segExtent
67     Записывает в result.closestPoint[0] значение point
68     Записывает в result.closestPoint[1] значение pbResult.boxClosest
71 Иначе
73   Объявляет — DCPQuery<Real, Vector3<Real>, OrientedBox3<Real>> pbQuery;
74   Объявляет — Vector3<Real> point = segCenter - segExtent*segDirection;
75   Объявляет — auto pbResult = pbQuery(point, box);
76   Записывает в result.sqrDistance значение pbResult.sqrDistance
77   Записывает в result.distance значение pbResult.distance
78   Записывает в result.segmentParameter значение segExtent
79   Записывает в result.closestPoint[0] значение point
80   Записывает в result.closestPoint[1] значение pbResult.boxClosest
82 Возвращает result
```

<a id="sym-642148"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3Rectangle3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,Rectangle3<Real> const & rectangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642149)

<a id="sym-642149"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3Rectangle3.h, строка 35 · function

```
DCPQuery<Real,Segment3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,Rectangle3<Real> const & rectangle)
```

AST · строки 35–84

```
38 Объявляет — Result result;
40 Объявляет — Vector3<Real> segCenter, segDirection;
41 Объявляет — Real segExtent;
42 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
44 Объявляет — Line3<Real> line(segCenter, segDirection);
45 Объявляет — DCPQuery<Real, Line3<Real>, Rectangle3<Real>> lrQuery;
46 Объявляет — auto lrResult = lrQuery(line, rectangle);
48 Если (lrResult.lineParameter >= -segExtent)
50   Если (lrResult.lineParameter <= segExtent)
52     Записывает в result.distance значение lrResult.distance
53     Записывает в result.sqrDistance значение lrResult.sqrDistance
54     Записывает в result.segmentParameter значение lrResult.lineParameter
55     Записывает в result.rectangleParameter[0] значение lrResult.rectangleParameter[0]
56     Записывает в result.rectangleParameter[1] значение lrResult.rectangleParameter[1]
57     Записывает в result.closestPoint[0] значение lrResult.closestPoint[0]
58     Записывает в result.closestPoint[1] значение lrResult.closestPoint[1]
60   Иначе
62     Объявляет — DCPQuery<Real, Vector3<Real>, Rectangle3<Real>> prQuery;
63     Объявляет — Vector3<Real> point = segCenter + segExtent*segDirection;
64     Объявляет — auto prResult = prQuery(point, rectangle);
65     Записывает в result.sqrDistance значение prResult.sqrDistance
66     Записывает в result.distance значение prResult.distance
67     Записывает в result.segmentParameter значение segExtent
68     Записывает в result.closestPoint[0] значение point
69     Записывает в result.closestPoint[1] значение prResult.rectangleClosestPoint
72 Иначе
74   Объявляет — DCPQuery<Real, Vector3<Real>, Rectangle3<Real>> prQuery;
75   Объявляет — Vector3<Real> point = segCenter - segExtent*segDirection;
76   Объявляет — auto prResult = prQuery(point, rectangle);
77   Записывает в result.sqrDistance значение prResult.sqrDistance
78   Записывает в result.distance значение prResult.distance
79   Записывает в result.segmentParameter значение segExtent
80   Записывает в result.closestPoint[0] значение point
81   Записывает в result.closestPoint[1] значение prResult.rectangleClosestPoint
83 Возвращает result
```

<a id="sym-642150"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3Triangle3.h, строка 28 · prototype

```
Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642151)

<a id="sym-642151"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegment3Triangle3.h, строка 35 · function

```
DCPQuery<Real,Segment3<Real>,Triangle3<Real>>::Result gte::DCPQuery::operator ()(Segment3<Real> const & segment,Triangle3<Real> const & triangle)
```

AST · строки 35–85

```
38 Объявляет — Result result;
40 Объявляет — Vector3<Real> segCenter, segDirection;
41 Объявляет — Real segExtent;
42 Вызывает segment.GetCenteredForm(segCenter, segDirection, segExtent)
44 Объявляет — Line3<Real> line(segCenter, segDirection);
45 Объявляет — DCPQuery<Real, Line3<Real>, Triangle3<Real>> ltQuery;
46 Объявляет — auto ltResult = ltQuery(line, triangle);
48 Если (ltResult.lineParameter >= -segExtent)
50   Если (ltResult.lineParameter <= segExtent)
52     Записывает в result.distance значение ltResult.distance
53     Записывает в result.sqrDistance значение ltResult.sqrDistance
54     Записывает в result.segmentParameter значение ltResult.lineParameter
55     Записывает в result.triangleParameter[0] значение ltResult.triangleParameter[0]
56     Записывает в result.triangleParameter[1] значение ltResult.triangleParameter[1]
57     Записывает в result.triangleParameter[2] значение ltResult.triangleParameter[2]
58     Записывает в result.closestPoint[0] значение ltResult.closestPoint[0]
59     Записывает в result.closestPoint[1] значение ltResult.closestPoint[1]
61   Иначе
63     Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> ptQuery;
64     Объявляет — Vector3<Real> point = segCenter + segExtent*segDirection;
65     Объявляет — auto ptResult = ptQuery(point, triangle);
66     Записывает в result.sqrDistance значение ptResult.sqrDistance
67     Записывает в result.distance значение ptResult.distance
68     Записывает в result.segmentParameter значение segExtent
69     Записывает в result.closestPoint[0] значение point
70     Записывает в result.closestPoint[1] значение ptResult.closest
73 Иначе
75   Объявляет — DCPQuery<Real, Vector3<Real>, Triangle3<Real>> ptQuery;
76   Объявляет — Vector3<Real> point = segCenter - segExtent*segDirection;
77   Объявляет — auto ptResult = ptQuery(point, triangle);
78   Записывает в result.sqrDistance значение ptResult.sqrDistance
79   Записывает в result.distance значение ptResult.distance
80   Записывает в result.segmentParameter значение segExtent
81   Записывает в result.closestPoint[0] значение point
82   Записывает в result.closestPoint[1] значение ptResult.closest
84 Возвращает result
```

<a id="sym-642152"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 36 · prototype

```
Result gte::DCPQuery::operator ()(Segment<N,Real> const & segment0,Segment<N,Real> const & segment1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642157)

<a id="sym-642153"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 39 · prototype

```
Result gte::DCPQuery::operator ()(Vector<N,Real> const & P0,Vector<N,Real> const & P1,Vector<N,Real> const & Q0,Vector<N,Real> const & Q1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642158)

<a id="sym-642154"></a>

## gte::DCPQuery::GetClampedRoot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 46 · prototype

```
Real gte::DCPQuery::GetClampedRoot(Real slope,Real h0,Real h1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642159)

Комментарий исходника

```
Compute the root of h(z) = h0 + slope*z and clamp it to the interval
[0,1].  It is required that for h1 = h(1), either (h0 < 0 and h1 > 0)
or (h0 > 0 and h1 < 0).
```

<a id="sym-642155"></a>

## gte::DCPQuery::ComputeIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 52 · prototype

```
void gte::DCPQuery::ComputeIntersection(Real const sValue[2],int const classify[2],int edge[2],Real end[2][2])
```

[Разбор связанной реализации](symbols-0643.md#sym-642160)

Комментарий исходника

```
Compute the intersection of the line dR/ds = 0 with the domain [0,1]^2.
The direction of the line dR/ds is conjugate to (1,0), so the algorithm
for minimization is effectively the conjugate gradient algorithm for a
quadratic function.
```

<a id="sym-642156"></a>

## gte::DCPQuery::ComputeMinimumParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 57 · prototype

```
void gte::DCPQuery::ComputeMinimumParameters(int const edge[2],Real const end[2][2],Real parameter[2])
```

[Разбор связанной реализации](symbols-0643.md#sym-642161)

Комментарий исходника

```
Compute the location of the minimum of R on the segment of intersection
for the line dR/ds = 0 and the domain [0,1]^2.
```

<a id="sym-642157"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 83 · function

```
DCPQuery<Real,Segment<N,Real>,Segment<N,Real>>::Result gte::DCPQuery::operator ()(Segment<N,Real> const & segment0,Segment<N,Real> const & segment1)
```

AST · строки 83–88

```
86 Возвращает operator()(segment0.p[0], segment0.p[1], segment1.p[0], segment1.p[1])
```

<a id="sym-642158"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 92 · function

```
DCPQuery<Real,Segment<N,Real>,Segment<N,Real>>::Result gte::DCPQuery::operator ()(Vector<N,Real> const & P0,Vector<N,Real> const & P1,Vector<N,Real> const & Q0,Vector<N,Real> const & Q1)
```

AST · строки 92–221

```
96 Объявляет — Result result;
105 Объявляет — Vector<N, Real> P1mP0 = P1 - P0;
106 Объявляет — Vector<N, Real> Q1mQ0 = Q1 - Q0;
107 Объявляет — Vector<N, Real> P0mQ0 = P0 - Q0;
108 Записывает в mA значение Dot(P1mP0, P1mP0)
109 Записывает в mB значение Dot(P1mP0, Q1mQ0)
110 Записывает в mC значение Dot(Q1mQ0, Q1mQ0)
111 Записывает в mD значение Dot(P1mP0, P0mQ0)
112 Записывает в mE значение Dot(Q1mQ0, P0mQ0)
114 Записывает в mF00 значение mD
115 Записывает в mF10 значение mF00 + mA
116 Записывает в mF01 значение mF00 - mB
117 Записывает в mF11 значение mF10 - mB
119 Записывает в mG00 значение -mE
120 Записывает в mG10 значение mG00 - mB
121 Записывает в mG01 значение mG00 + mC
122 Записывает в mG11 значение mG10 + mC
124 Если (mA > (Real)0 && mC > (Real)0)
133   Объявляет — Real sValue[2];
134   Записывает в sValue[0] значение GetClampedRoot(mA, mF00, mF10)
135   Записывает в sValue[1] значение GetClampedRoot(mA, mF01, mF11)
137   Объявляет — int classify[2];
138   Цикл — for (int i = 0; i < 2; ++i)
140     Если (sValue[i] <= (Real)0)
142       Записывает в classify[i] значение -1
144     Иначе
144       Если (sValue[i] >= (Real)1)
146         Записывает в classify[i] значение +1
148       Иначе
150         Записывает в classify[i] значение 0
154   Если (classify[0] == -1 && classify[1] == -1)
157     Записывает в result.parameter[0] значение (Real)0
158     Записывает в result.parameter[1] значение GetClampedRoot(mC, mG00, mG01)
160   Иначе
160     Если (classify[0] == +1 && classify[1] == +1)
163       Записывает в result.parameter[0] значение (Real)1
164       Записывает в result.parameter[1] значение GetClampedRoot(mC, mG10, mG11)
166     Иначе
172       Объявляет — int edge[2];
173       Объявляет — Real end[2][2];
174       Вызывает ComputeIntersection(sValue, classify, edge, end)
181       Вызывает ComputeMinimumParameters(edge, end, result.parameter)
184 Иначе
186   Если (mA > (Real)0)
192     Записывает в result.parameter[0] значение GetClampedRoot(mA, mF00, mF10)
193     Записывает в result.parameter[1] значение (Real)0
195   Иначе
195     Если (mC > (Real)0)
201       Записывает в result.parameter[0] значение (Real)0
202       Записывает в result.parameter[1] значение GetClampedRoot(mC, mG00, mG01)
204     Иначе
207       Записывает в result.parameter[0] значение (Real)0
208       Записывает в result.parameter[1] значение (Real)0
213 Записывает в result.closest[0] значение ((Real)1 - result.parameter[0]) * P0 + result.parameter[0] * P1
215 Записывает в result.closest[1] значение ((Real)1 - result.parameter[1]) * Q0 + result.parameter[1] * Q1
217 Объявляет — Vector<N, Real> diff = result.closest[0] - result.closest[1];
218 Записывает в result.sqrDistance значение Dot(diff, diff)
219 Записывает в result.distance значение std::sqrt(result.sqrDistance)
220 Возвращает result
```

<a id="sym-642159"></a>

## gte::DCPQuery::GetClampedRoot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 224 · function

```
Real gte::DCPQuery::GetClampedRoot(Real slope,Real h0,Real h1)
```

AST · строки 224–263

```
240 Объявляет — Real r;
241 Если (h0 < (Real)0)
243   Если (h1 > (Real)0)
245     Записывает в r значение -h0 / slope
246     Если (r > (Real)1)
248       Записывает в r значение (Real)0.5
253   Иначе
255     Записывает в r значение (Real)1
258 Иначе
260   Записывает в r значение (Real)0
262 Возвращает r
```

<a id="sym-642160"></a>

## gte::DCPQuery::ComputeIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 266 · function

```
void gte::DCPQuery::ComputeIntersection(Real const sValue[2],int const classify[2],int edge[2],Real end[2][2])
```

AST · строки 266–368

```
281 Если (classify[0] < 0)
283   Записывает в edge[0] значение 0
284   Записывает в end[0][0] значение (Real)0
285   Записывает в end[0][1] значение mF00 / mB
286   Если (end[0][1] < (Real)0 || end[0][1] > (Real)1)
288     Записывает в end[0][1] значение (Real)0.5
291   Если (classify[1] == 0)
293     Записывает в edge[1] значение 3
294     Записывает в end[1][0] значение sValue[1]
295     Записывает в end[1][1] значение (Real)1
297   Иначе
299     Записывает в edge[1] значение 1
300     Записывает в end[1][0] значение (Real)1
301     Записывает в end[1][1] значение mF10 / mB
302     Если (end[1][1] < (Real)0 || end[1][1] > (Real)1)
304       Записывает в end[1][1] значение (Real)0.5
308 Иначе
308   Если (classify[0] == 0)
310     Записывает в edge[0] значение 2
311     Записывает в end[0][0] значение sValue[0]
312     Записывает в end[0][1] значение (Real)0
314     Если (classify[1] < 0)
316       Записывает в edge[1] значение 0
317       Записывает в end[1][0] значение (Real)0
318       Записывает в end[1][1] значение mF00 / mB
319       Если (end[1][1] < (Real)0 || end[1][1] > (Real)1)
321         Записывает в end[1][1] значение (Real)0.5
324     Иначе
324       Если (classify[1] == 0)
326         Записывает в edge[1] значение 3
327         Записывает в end[1][0] значение sValue[1]
328         Записывает в end[1][1] значение (Real)1
330       Иначе
332         Записывает в edge[1] значение 1
333         Записывает в end[1][0] значение (Real)1
334         Записывает в end[1][1] значение mF10 / mB
335         Если (end[1][1] < (Real)0 || end[1][1] > (Real)1)
337           Записывает в end[1][1] значение (Real)0.5
341   Иначе
343     Записывает в edge[0] значение 1
344     Записывает в end[0][0] значение (Real)1
345     Записывает в end[0][1] значение mF10 / mB
346     Если (end[0][1] < (Real)0 || end[0][1] > (Real)1)
348       Записывает в end[0][1] значение (Real)0.5
351     Если (classify[1] == 0)
353       Записывает в edge[1] значение 3
354       Записывает в end[1][0] значение sValue[1]
355       Записывает в end[1][1] значение (Real)1
357     Иначе
359       Записывает в edge[1] значение 0
360       Записывает в end[1][0] значение (Real)0
361       Записывает в end[1][1] значение mF00 / mB
362       Если (end[1][1] < (Real)0 || end[1][1] > (Real)1)
364         Записывает в end[1][1] значение (Real)0.5
```

<a id="sym-642161"></a>

## gte::DCPQuery::ComputeMinimumParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegment.h, строка 372 · function

```
void gte::DCPQuery::ComputeMinimumParameters(int const edge[2],Real const end[2][2],Real parameter[2])
```

AST · строки 372–424

```
375 Объявляет — Real delta = end[1][1] - end[0][1];
376 Объявляет — Real h0 = delta * (-mB * end[0][0] + mC * end[0][1] - mE);
377 Если (h0 >= (Real)0)
379   Если (edge[0] == 0)
381     Записывает в parameter[0] значение (Real)0
382     Записывает в parameter[1] значение GetClampedRoot(mC, mG00, mG01)
384   Иначе
384     Если (edge[0] == 1)
386       Записывает в parameter[0] значение (Real)1
387       Записывает в parameter[1] значение GetClampedRoot(mC, mG10, mG11)
389     Иначе
391       Записывает в parameter[0] значение end[0][0]
392       Записывает в parameter[1] значение end[0][1]
395 Иначе
397   Объявляет — Real h1 = delta * (-mB * end[1][0] + mC * end[1][1] - mE);
398   Если (h1 <= (Real)0)
400     Если (edge[1] == 0)
402       Записывает в parameter[0] значение (Real)0
403       Записывает в parameter[1] значение GetClampedRoot(mC, mG00, mG01)
405     Иначе
405       Если (edge[1] == 1)
407         Записывает в parameter[0] значение (Real)1
408         Записывает в parameter[1] значение GetClampedRoot(mC, mG10, mG11)
410       Иначе
412         Записывает в parameter[0] значение end[1][0]
413         Записывает в parameter[1] значение end[1][1]
416   Иначе
418     Объявляет — Real z = std::min(std::max(h0 / (h0 - h1), (Real)0), (Real)1);
419     Объявляет — Real omz = (Real)1 - z;
420     Записывает в parameter[0] значение omz * end[0][0] + z * end[1][0]
421     Записывает в parameter[1] значение omz * end[0][1] + z * end[1][1]
```

<a id="sym-642162"></a>

## gte::DistanceSegmentSegmentExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegmentExact.h, строка 31 · prototype

```
Result gte::DistanceSegmentSegmentExact::operator ()(Segment<N,Rational> const & segment0,Segment<N,Rational> const & segment1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642164)

<a id="sym-642163"></a>

## gte::DistanceSegmentSegmentExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegmentExact.h, строка 34 · prototype

```
Result gte::DistanceSegmentSegmentExact::operator ()(Vector<N,Rational> const & P0,Vector<N,Rational> const & P1,Vector<N,Rational> const & Q0,Vector<N,Rational> const & Q1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642165)

<a id="sym-642164"></a>

## gte::DistanceSegmentSegmentExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegmentExact.h, строка 42 · function

```
DistanceSegmentSegmentExact<N,Rational>::Result gte::DistanceSegmentSegmentExact::operator ()(Segment<N,Rational> const & segment0,Segment<N,Rational> const & segment1)
```

AST · строки 42–48

```
46 Возвращает operator()(segment0.p[0], segment0.p[1], segment1.p[0], segment1.p[1])
```

<a id="sym-642165"></a>

## gte::DistanceSegmentSegmentExact::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistSegmentSegmentExact.h, строка 52 · function

```
DistanceSegmentSegmentExact<N,Rational>::Result gte::DistanceSegmentSegmentExact::operator ()(Vector<N,Rational> const & P0,Vector<N,Rational> const & P1,Vector<N,Rational> const & Q0,Vector<N,Rational> const & Q1)
```

AST · строки 52–286

```
56 Объявляет — Vector<N, Rational> P1mP0 = P1 - P0;
57 Объявляет — Vector<N, Rational> Q1mQ0 = Q1 - Q0;
58 Объявляет — Vector<N, Rational> P0mQ0 = P0 - Q0;
59 Объявляет — Rational a = Dot(P1mP0, P1mP0);
60 Объявляет — Rational b = Dot(P1mP0, Q1mQ0);
61 Объявляет — Rational c = Dot(Q1mQ0, Q1mQ0);
62 Объявляет — Rational d = Dot(P1mP0, P0mQ0);
63 Объявляет — Rational e = Dot(Q1mQ0, P0mQ0);
64 Объявляет — Rational const zero = (Rational)0;
65 Объявляет — Rational const one = (Rational)1;
66 Объявляет — Rational det = a * c - b * b;
67 Объявляет — Rational s, t, nd, bmd, bte, ctd, bpe, ate, btd;
69 Если (det > zero)
71   Записывает в bte значение b * e
72   Записывает в ctd значение c * d
73   Если (bte <= ctd)
75     Записывает в s значение zero
76     Если (e <= zero)
79       Записывает в t значение zero
80       Записывает в nd значение -d
81       Если (nd >= a)
83         Записывает в s значение one
85       Иначе
85         Если (nd > zero)
87           Записывает в s значение nd / a
91     Иначе
91       Если (e < c)
94         Записывает в t значение e / c
96       Иначе
99         Записывает в t значение one
100         Записывает в bmd значение b - d
101         Если (bmd >= a)
103           Записывает в s значение one
105         Иначе
105           Если (bmd > zero)
107             Записывает в s значение bmd / a
112   Иначе
114     Записывает в s значение bte - ctd
115     Если (s >= det)
118       Записывает в s значение one
119       Записывает в bpe значение b + e
120       Если (bpe <= zero)
123         Записывает в t значение zero
124         Записывает в nd значение -d
125         Если (nd <= zero)
127           Записывает в s значение zero
129         Иначе
129           Если (nd < a)
131             Записывает в s значение nd / a
135       Иначе
135         Если (bpe < c)
138           Записывает в t значение bpe / c
140         Иначе
143           Записывает в t значение one
144           Записывает в bmd значение b - d
145           Если (bmd <= zero)
147             Записывает в s значение zero
149           Иначе
149             Если (bmd < a)
151               Записывает в s значение bmd / a
156     Иначе
158       Записывает в ate значение a * e
159       Записывает в btd значение b * d
160       Если (ate <= btd)
163         Записывает в t значение zero
164         Записывает в nd значение -d
165         Если (nd <= zero)
167           Записывает в s значение zero
169         Иначе
169           Если (nd >= a)
171             Записывает в s значение one
173           Иначе
175             Записывает в s значение nd / a
178       Иначе
180         Записывает в t значение ate - btd
181         Если (t >= det)
184           Записывает в t значение one
185           Записывает в bmd значение b - d
186           Если (bmd <= zero)
188             Записывает в s значение zero
190           Иначе
190             Если (bmd >= a)
192               Записывает в s значение one
194             Иначе
196               Записывает в s значение bmd / a
199         Иначе
202           Обновляет s операцией /= с det
203           Обновляет t операцией /= с det
209 Иначе
227   Если (e <= zero)
230     Записывает в t значение zero
231     Записывает в nd значение -d
232     Если (nd <= zero)
235       Записывает в s значение zero
237     Иначе
237       Если (nd >= a)
240         Записывает в s значение one
242       Иначе
245         Записывает в s значение nd / a
248   Иначе
248     Если (e >= c)
251       Записывает в t значение one
252       Записывает в bmd значение b - d
253       Если (bmd <= zero)
256         Записывает в s значение zero
258       Иначе
258         Если (bmd >= a)
261           Записывает в s значение one
263         Иначе
266           Записывает в s значение bmd / a
269     Иначе
273       Записывает в s значение zero
274       Записывает в t значение e / c
278 Объявляет — Result result;
279 Записывает в result.parameter[0] значение s
280 Записывает в result.parameter[1] значение t
281 Записывает в result.closest[0] значение P0 + s * P1mP0
282 Записывает в result.closest[1] значение Q0 + t * Q1mQ0
283 Объявляет — Vector<N, Rational> diff = result.closest[1] - result.closest[0];
284 Записывает в result.sqrDistance значение Dot(diff, diff)
285 Возвращает result
```

<a id="sym-642166"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3AlignedBox3.h, строка 41 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 81 (n = 9, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642167"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3AlignedBox3.h, строка 43 · prototype

```
Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,AlignedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642169)

<a id="sym-642168"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3AlignedBox3.h, строка 51 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642169"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3AlignedBox3.h, строка 58 · function

```
DCPQuery<Real,Triangle3<Real>,AlignedBox3<Real>>::Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,AlignedBox3<Real> const & box)
```

AST · строки 58–134

```
61 Объявляет — Result result;
65 Объявляет — Vector3<Real> K = box.max - box.min;
66 Объявляет — Vector3<Real> V = triangle.v[0] - box.min;
67 Объявляет — Vector3<Real> E0 = triangle.v[1] - triangle.v[0];
68 Объявляет — Vector3<Real> E1 = triangle.v[2] - triangle.v[0];
71 Объявляет — Real dotVE0 = Dot(V, E0);
72 Объявляет — Real dotVE1 = Dot(V, E1);
73 Объявляет — Real dotE0E0 = Dot(E0, E0);
74 Объявляет — Real dotE0E1 = Dot(E0, E1);
75 Объявляет — Real dotE1E1 = Dot(E1, E1);
78 Объявляет — std::array<Real, 9> q = { -V[0], -V[1], -V[2], dotVE0, dotVE1, K[0], K[1], K[2], (Real)1 };
83 Объявляет — std::array<std::array<Real, 9>, 9> M;
84 Записывает в M[0] значение { (Real)1, (Real)0, (Real)0, -E0[0], -E1[0], (Real)1, (Real)0, (Real)0, (Real)0 }
85 Записывает в M[1] значение { (Real)0, (Real)1, (Real)0, -E0[1], -E1[1], (Real)0, (Real)1, (Real)0, (Real)0 }
86 Записывает в M[2] значение { (Real)0, (Real)0, (Real)1, -E0[2], -E1[2], (Real)0, (Real)0, (Real)1, (Real)0 }
87 Записывает в M[3] значение { -E0[0], -E0[1], -E0[2], dotE0E0, dotE0E1, (Real)0, (Real)0, (Real)0, (Real)1 }
88 Записывает в M[4] значение { -E1[0], -E1[1], -E1[2], dotE0E1, dotE1E1, (Real)0, (Real)0, (Real)0, (Real)1 }
89 Записывает в M[5] значение { (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
90 Записывает в M[6] значение { (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
91 Записывает в M[7] значение { (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
92 Записывает в M[8] значение { (Real)0, (Real)0, (Real)0, (Real)-1, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0 }
94 Объявляет — std::array<Real, 9> w, z;
95 Если (mLCP.Solve(q, M, w, z))
97   Записывает в result.queryIsSuccessful значение true
99   Записывает в result.triangleParameter[0] значение (Real)1 - z[3] - z[4]
100   Записывает в result.triangleParameter[1] значение z[3]
101   Записывает в result.triangleParameter[2] значение z[4]
102   Записывает в result.closestPoint[0] значение triangle.v[0] + z[3] * E0 + z[4] * E1
103   Цикл — for (int i = 0; i < 3; ++i)
105     Записывает в result.boxParameter[i] значение z[i] + box.min[i]
106     Записывает в result.closestPoint[1][i] значение result.boxParameter[i]
109   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
110   Записывает в result.sqrDistance значение Dot(diff, diff)
111   Записывает в result.distance значение std::sqrt(result.sqrDistance)
113 Иначе
119   Записывает в result.queryIsSuccessful значение false
121   Цикл — for (int i = 0; i < 3; ++i)
123     Записывает в result.triangleParameter[i] значение (Real)0
124     Записывает в result.boxParameter[i] значение (Real)0
125     Записывает в result.closestPoint[0][i] значение (Real)0
126     Записывает в result.closestPoint[1][i] значение (Real)0
128   Записывает в result.distance значение (Real)0
129   Записывает в result.sqrDistance значение (Real)0
132 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
133 Возвращает result
```

<a id="sym-642170"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3OrientedBox3.h, строка 41 · prototype

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642013) · [вариант 2](symbols-0643.md#sym-642066) · [вариант 3](symbols-0643.md#sym-642074) · [вариант 4](symbols-0643.md#sym-642136) · [вариант 5](symbols-0643.md#sym-642140) · [вариант 6](symbols-0643.md#sym-642168) · [вариант 7](symbols-0643.md#sym-642172)

Комментарий исходника

```
The default maximum iterations is 81 (n = 9, maxIterations = n*n).  If
the solver fails to converge, try increasing the maximum number of
iterations.
```

<a id="sym-642171"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3OrientedBox3.h, строка 43 · prototype

```
Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,OrientedBox3<Real> const & box)
```

[Разбор связанной реализации](symbols-0643.md#sym-642173)

<a id="sym-642172"></a>

## gte::DCPQuery::SetMaxLCPIterations

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3OrientedBox3.h, строка 51 · function

```
void gte::DCPQuery::SetMaxLCPIterations(int maxLCPIterations)
```

Передаёт управление mLCP.SetMaxIterations с аргументами maxLCPIterations. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает mLCP.SetMaxIterations(maxLCPIterations)
```

<a id="sym-642173"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3OrientedBox3.h, строка 58 · function

```
DCPQuery<Real,Triangle3<Real>,OrientedBox3<Real>>::Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,OrientedBox3<Real> const & box)
```

AST · строки 58–142

```
61 Объявляет — Result result;
65 Объявляет — Vector3<Real> K = box.extent * (Real)2;
66 Объявляет — Vector3<Real> tempV = triangle.v[0] - box.center;
67 Объявляет — Vector3<Real> tempE0 = triangle.v[1] - triangle.v[0];
68 Объявляет — Vector3<Real> tempE1 = triangle.v[2] - triangle.v[0];
69 Объявляет — Vector3<Real> V, E0, E1;
70 Цикл — for (int i = 0; i < 3; ++i)
72   Записывает в V[i] значение Dot(box.axis[i], tempV) + box.extent[i]
73   Записывает в E0[i] значение Dot(box.axis[i], tempE0)
74   Записывает в E1[i] значение Dot(box.axis[i], tempE1)
78 Объявляет — Real dotVE0 = Dot(V, E0);
79 Объявляет — Real dotVE1 = Dot(V, E1);
80 Объявляет — Real dotE0E0 = Dot(E0, E0);
81 Объявляет — Real dotE0E1 = Dot(E0, E1);
82 Объявляет — Real dotE1E1 = Dot(E1, E1);
85 Объявляет — std::array<Real, 9> q = { -V[0], -V[1], -V[2], dotVE0, dotVE1, K[0], K[1], K[2], (Real)1 };
90 Объявляет — std::array<std::array<Real, 9>, 9> M;
91 Записывает в M[0] значение { (Real)1, (Real)0, (Real)0, -E0[0], -E1[0], (Real)1, (Real)0, (Real)0, (Real)0 }
92 Записывает в M[1] значение { (Real)0, (Real)1, (Real)0, -E0[1], -E1[1], (Real)0, (Real)1, (Real)0, (Real)0 }
93 Записывает в M[2] значение { (Real)0, (Real)0, (Real)1, -E0[2], -E1[2], (Real)0, (Real)0, (Real)1, (Real)0 }
94 Записывает в M[3] значение { -E0[0], -E0[1], -E0[2], dotE0E0, dotE0E1, (Real)0, (Real)0, (Real)0, (Real)1 }
95 Записывает в M[4] значение { -E1[0], -E1[1], -E1[2], dotE0E1, dotE1E1, (Real)0, (Real)0, (Real)0, (Real)1 }
96 Записывает в M[5] значение { (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
97 Записывает в M[6] значение { (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
98 Записывает в M[7] значение { (Real)0, (Real)0, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0, (Real)0 }
99 Записывает в M[8] значение { (Real)0, (Real)0, (Real)0, (Real)-1, (Real)-1, (Real)0, (Real)0, (Real)0, (Real)0 }
101 Объявляет — std::array<Real, 9> w, z;
102 Если (mLCP.Solve(q, M, w, z))
104   Записывает в result.queryIsSuccessful значение true
106   Записывает в result.triangleParameter[0] значение (Real)1 - z[3] - z[4]
107   Записывает в result.triangleParameter[1] значение z[3]
108   Записывает в result.triangleParameter[2] значение z[4]
109   Записывает в result.closestPoint[0] значение triangle.v[0] + z[3] * tempE0 + z[4] * tempE1
110   Записывает в result.closestPoint[1] значение box.center
111   Цикл — for (int i = 0; i < 3; ++i)
113     Записывает в result.boxParameter[i] значение z[i] - box.extent[i]
114     Обновляет result.closestPoint[1] операцией += с result.boxParameter[i] * box.axis[i]
117   Объявляет — Vector3<Real> diff = result.closestPoint[1] - result.closestPoint[0];
118   Записывает в result.sqrDistance значение Dot(diff, diff)
119   Записывает в result.distance значение std::sqrt(result.sqrDistance)
121 Иначе
127   Записывает в result.queryIsSuccessful значение false
129   Цикл — for (int i = 0; i < 3; ++i)
131     Записывает в result.triangleParameter[i] значение (Real)0
132     Записывает в result.boxParameter[i] значение (Real)0
133     Записывает в result.closestPoint[0][i] значение (Real)0
134     Записывает в result.closestPoint[1][i] значение (Real)0
136   Записывает в result.distance значение (Real)0
137   Записывает в result.sqrDistance значение (Real)0
140 Записывает в result.numLCPIterations значение mLCP.GetNumIterations()
141 Возвращает result
```

<a id="sym-642174"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3Rectangle3.h, строка 27 · prototype

```
Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,Rectangle3<Real> const & rectangle)
```

[Разбор связанной реализации](symbols-0643.md#sym-642175)

<a id="sym-642175"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3Rectangle3.h, строка 34 · function

```
DCPQuery<Real,Triangle3<Real>,Rectangle3<Real>>::Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle,Rectangle3<Real> const & rectangle)
```

AST · строки 34–96

```
37 Объявляет — Result result;
39 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
42 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
44   Объявляет — Vector3<Real> segCenter = ((Real)0.5)*(triangle.v[i0] + triangle.v[i1]);
46   Объявляет — Vector3<Real> segDirection = triangle.v[i1] - triangle.v[i0];
47   Объявляет — Real segExtent = ((Real)0.5)*Normalize(segDirection);
48   Объявляет — Segment3<Real> edge(segCenter, segDirection, segExtent);
50   Объявляет — DCPQuery<Real, Segment3<Real>, Rectangle3<Real>> srQuery;
51   Объявляет — auto srResult = srQuery(edge, rectangle);
52   Если (srResult.sqrDistance < result.sqrDistance)
54     Записывает в result.distance значение srResult.distance
55     Записывает в result.sqrDistance значение srResult.sqrDistance
56     Объявляет — Real ratio = srResult.segmentParameter / segExtent;
57     Записывает в result.triangleParameter[i0] значение ((Real)0.5)*((Real)1 - ratio)
58     Записывает в result.triangleParameter[i1] значение (Real)1 - result.triangleParameter[i0]
60     Записывает в result.triangleParameter[3 - i0 - i1] значение (Real)0
61     Записывает в result.rectangleParameter[0] значение srResult.rectangleParameter[0]
62     Записывает в result.rectangleParameter[1] значение srResult.rectangleParameter[1]
63     Записывает в result.closestPoint[0] значение srResult.closestPoint[0]
64     Записывает в result.closestPoint[1] значение srResult.closestPoint[1]
69 Цикл — for (int i1 = 0; i1 < 2; ++i1)
71   Цикл — for (int i0 = -1; i0 <= 1; i0 += 2)
73     Объявляет — Real s = i0 * rectangle.extent[1 - i1];
74     Объявляет — Vector3<Real> segCenter = rectangle.center + s * rectangle.axis[1 - i1];
76     Объявляет — Segment3<Real> edge(segCenter, rectangle.axis[i1], rectangle.extent[i1]);
79     Объявляет — DCPQuery<Real, Segment3<Real>, Triangle3<Real>> stQuery;
80     Объявляет — auto stResult = stQuery(edge, triangle);
81     Если (stResult.sqrDistance < result.sqrDistance)
83       Записывает в result.distance значение stResult.distance
84       Записывает в result.sqrDistance значение stResult.sqrDistance
85       Записывает в result.triangleParameter[0] значение stResult.triangleParameter[0]
86       Записывает в result.triangleParameter[1] значение stResult.triangleParameter[1]
87       Записывает в result.triangleParameter[2] значение stResult.triangleParameter[2]
88       Записывает в result.rectangleParameter[i1] значение s
89       Записывает в result.rectangleParameter[1 - i1] значение stResult.segmentParameter
90       Записывает в result.closestPoint[0] значение stResult.closestPoint[1]
91       Записывает в result.closestPoint[1] значение stResult.closestPoint[0]
95 Возвращает result
```

<a id="sym-642176"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3Triangle3.h, строка 26 · prototype

```
Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle0,Triangle3<Real> const & triangle1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642177)

<a id="sym-642177"></a>

## gte::DCPQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteDistTriangle3Triangle3.h, строка 33 · function

```
DCPQuery<Real,Triangle3<Real>,Triangle3<Real>>::Result gte::DCPQuery::operator ()(Triangle3<Real> const & triangle0,Triangle3<Real> const & triangle1)
```

AST · строки 33–97

```
36 Объявляет — Result result;
38 Объявляет — DCPQuery<Real, Segment3<Real>, Triangle3<Real>> stQuery;
39 Объявляет — typename DCPQuery<Real, Segment3<Real>, Triangle3<Real>>::Result stResult;
41 Записывает в result.sqrDistance значение std::numeric_limits<Real>::max()
44 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
46   Объявляет — Vector3<Real> segCenter = ((Real)0.5)*(triangle0.v[i0] + triangle0.v[i1]);
48   Объявляет — Vector3<Real> segDirection = triangle0.v[i1] - triangle0.v[i0];
49   Объявляет — Real segExtent = ((Real)0.5)*Normalize(segDirection);
50   Объявляет — Segment3<Real> edge(segCenter, segDirection, segExtent);
52   Записывает в stResult значение stQuery(edge, triangle1)
53   Если (stResult.sqrDistance < result.sqrDistance)
55     Записывает в result.distance значение stResult.distance
56     Записывает в result.sqrDistance значение stResult.sqrDistance
57     Объявляет — Real ratio = stResult.segmentParameter / segExtent;
58     Записывает в result.triangle0Parameter[i0] значение ((Real)0.5)*((Real)1 - ratio)
59     Записывает в result.triangle0Parameter[i1] значение (Real)1 - result.triangle0Parameter[i0]
61     Записывает в result.triangle0Parameter[3 - i0 - i1] значение (Real)0
62     Записывает в result.triangle1Parameter[0] значение stResult.triangleParameter[0]
63     Записывает в result.triangle1Parameter[1] значение stResult.triangleParameter[1]
64     Записывает в result.triangle1Parameter[2] значение stResult.triangleParameter[2]
65     Записывает в result.closestPoint[0] значение stResult.closestPoint[0]
66     Записывает в result.closestPoint[1] значение stResult.closestPoint[1]
71 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
73   Объявляет — Vector3<Real> segCenter = ((Real)0.5)*(triangle1.v[i0] + triangle1.v[i1]);
75   Объявляет — Vector3<Real> segDirection = triangle1.v[i1] - triangle1.v[i0];
76   Объявляет — Real segExtent = ((Real)0.5)*Normalize(segDirection);
77   Объявляет — Segment3<Real> edge(segCenter, segDirection, segExtent);
79   Записывает в stResult значение stQuery(edge, triangle0)
80   Если (stResult.sqrDistance < result.sqrDistance)
82     Записывает в result.distance значение stResult.distance
83     Записывает в result.sqrDistance значение stResult.sqrDistance
84     Объявляет — Real ratio = stResult.segmentParameter / segExtent;
85     Записывает в result.triangle0Parameter[0] значение stResult.triangleParameter[0]
86     Записывает в result.triangle0Parameter[1] значение stResult.triangleParameter[1]
87     Записывает в result.triangle0Parameter[2] значение stResult.triangleParameter[2]
88     Записывает в result.triangle1Parameter[i0] значение ((Real)0.5)*((Real)1 - ratio)
89     Записывает в result.triangle1Parameter[i1] значение (Real)1 - result.triangle0Parameter[i0]
91     Записывает в result.triangle1Parameter[3 - i0 - i1] значение (Real)0
92     Записывает в result.closestPoint[0] значение stResult.closestPoint[0]
93     Записывает в result.closestPoint[1] значение stResult.closestPoint[1]
96 Возвращает result
```

<a id="sym-642178"></a>

## ETManifoldMesh::~ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 14 · function

```
ETManifoldMesh::~ETManifoldMesh()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-642179"></a>

## ETManifoldMesh::ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 18 · function

```
ETManifoldMesh::ETManifoldMesh(ECreator eCreator,TCreator tCreator)
```

AST · строки 18–24

```
19 Инициализирует — : mECreator(eCreator ? eCreator : CreateEdge), mTCreator(tCreator ? tCreator : CreateTriangle), mAssertOnNonmanifoldInsertion(true)
23 Пустое тело функции.
```

<a id="sym-642180"></a>

## ETManifoldMesh::ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 26 · function

```
ETManifoldMesh::ETManifoldMesh(ETManifoldMesh const & mesh)
```

AST · строки 26–29

```
28 Записывает в *this значение mesh
```

<a id="sym-642181"></a>

## ETManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 31 · function

```
ETManifoldMesh & ETManifoldMesh::operator =(ETManifoldMesh const & mesh)
```

Границы Ctags · строки 31–44

```
33 Вызывает Clear()
35 Записывает в mECreator значение mesh.mECreator
36 Записывает в mTCreator значение mesh.mTCreator
37 Записывает в mAssertOnNonmanifoldInsertion значение mesh.mAssertOnNonmanifoldInsertion
38 Перебор — for (auto const& element : mesh.mTMap)
40   Вызывает Insert(element.first.V[0], element.first.V[1], element.first.V[2])
43 Возвращает *this
```

<a id="sym-642182"></a>

## ETManifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 46 · function

```
ETManifoldMesh::EMap const & ETManifoldMesh::GetEdges() const
```

Границы Ctags · строки 46–49

```
48 Возвращает mEMap
```

<a id="sym-642183"></a>

## ETManifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 51 · function

```
ETManifoldMesh::TMap const & ETManifoldMesh::GetTriangles() const
```

Границы Ctags · строки 51–54

```
53 Возвращает mTMap
```

<a id="sym-642184"></a>

## ETManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 56 · function

```
bool ETManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

AST · строки 56–60

```
58 Вызывает std::swap(doAssert, mAssertOnNonmanifoldInsertion)
59 Возвращает doAssert
```

<a id="sym-642185"></a>

## ETManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 62 · function

```
std::shared_ptr<ETManifoldMesh::Triangle> ETManifoldMesh::Insert(int v0,int v1,int v2)
```

AST · строки 62–138

```
64 Объявляет — TriangleKey<true> tkey(v0, v1, v2);
65 Если (mTMap.find(tkey) != mTMap.end())
69   Возвращает nullptr
75 Объявляет — std::shared_ptr<Triangle> tri = mTCreator(v0, v1, v2);
78 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
80   Объявляет — EdgeKey<false> ekey(tri->V[i0], tri->V[i1]);
81   Объявляет — std::shared_ptr<Edge> edge;
82   Объявляет — auto eiter = mEMap.find(ekey);
83   Если (eiter == mEMap.end())
86     Записывает в edge значение mECreator(tri->V[i0], tri->V[i1])
87     Записывает в mEMap[ekey] значение edge
90     Записывает в edge->T[0] значение tri
91     Записывает в tri->E[i0] значение edge
93   Иначе
96     Записывает в edge значение eiter->second
97     Если (!edge)
99       Вызывает LogError("Unexpected condition.")
100       Возвращает nullptr
104     Если (edge->T[1].lock())
106       Если (mAssertOnNonmanifoldInsertion)
108         Вызывает LogInformation("The mesh must be manifold.")
110       Возвращает nullptr
112     Записывает в edge->T[1] значение tri
115     Объявляет — auto adjacent = edge->T[0].lock();
116     Если (!adjacent)
118       Вызывает LogError("Unexpected condition.")
119       Возвращает nullptr
121     Цикл — for (int j = 0; j < 3; ++j)
123       Если (adjacent->E[j].lock() == edge)
125         Записывает в adjacent->T[j] значение tri
126         Выходит из ближайшего цикла или switch — break;
131     Записывает в tri->E[i0] значение edge
132     Записывает в tri->T[i0] значение adjacent
136 Записывает в mTMap[tkey] значение tri
137 Возвращает tri
```

<a id="sym-642186"></a>

## ETManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 140 · function

```
bool ETManifoldMesh::Remove(int v0,int v1,int v2)
```

AST · строки 140–205

```
142 Объявляет — TriangleKey<true> tkey(v0, v1, v2);
143 Объявляет — auto titer = mTMap.find(tkey);
144 Если (titer == mTMap.end())
147   Возвращает false
151 Объявляет — std::shared_ptr<Triangle> tri = titer->second;
154 Цикл — for (int i = 0; i < 3; ++i)
157   Объявляет — auto edge = tri->E[i].lock();
158   Если (!edge)
161     Вызывает LogError("Unexpected condition.")
162     Возвращает false
165   Если (edge->T[0].lock() == tri)
168     Записывает в edge->T[0] значение edge->T[1]
169     Вызывает edge->T[1].reset()
171   Иначе
171     Если (edge->T[1].lock() == tri)
173       Вызывает edge->T[1].reset()
175     Иначе
177       Вызывает LogError("Unexpected condition.")
178       Возвращает false
182   Если (!edge->T[0].lock() && !edge->T[1].lock())
184     Объявляет — EdgeKey<false> ekey(edge->V[0], edge->V[1]);
185     Вызывает mEMap.erase(ekey)
189   Объявляет — auto adjacent = tri->T[i].lock();
190   Если (adjacent)
192     Цикл — for (int j = 0; j < 3; ++j)
194       Если (adjacent->T[j].lock() == tri)
196         Вызывает adjacent->T[j].reset()
197         Выходит из ближайшего цикла или switch — break;
203 Вызывает mTMap.erase(tkey)
204 Возвращает true
```

<a id="sym-642187"></a>

## ETManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 207 · function

```
void ETManifoldMesh::Clear()
```

AST · строки 207–211

```
209 Вызывает mEMap.clear()
210 Вызывает mTMap.clear()
```

<a id="sym-642188"></a>

## ETManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 213 · function

```
bool ETManifoldMesh::IsClosed() const
```

AST · строки 213–224

```
215 Перебор — for (auto const& element : mEMap)
217   Объявляет — auto edge = element.second;
218   Если (!edge->T[0].lock() || !edge->T[1].lock())
220     Возвращает false
223 Возвращает true
```

<a id="sym-642189"></a>

## ETManifoldMesh::IsOriented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 226 · function

```
bool ETManifoldMesh::IsOriented() const
```

AST · строки 226–270

```
228 Перебор — for (auto const& element : mEMap)
230   Объявляет — auto edge = element.second;
231   Если (edge->T[0].lock() && edge->T[1].lock())
236     Объявляет — bool edgePositive[2] = { false, false };
237     Объявляет — int vOpposite[2] = { -1, -1 };
238     Цикл — for (int j = 0; j < 2; ++j)
240       Объявляет — auto tri = edge->T[j].lock();
241       Цикл — for (int i = 0; i < 3; ++i)
243         Если (tri->V[i] == element.first.V[0])
245           Объявляет — int vNext = tri->V[(i + 1) % 3];
246           Если (vNext == element.first.V[1])
248             Записывает в edgePositive[j] значение true
249             Записывает в vOpposite[j] значение tri->V[(i + 2) % 3]
251           Иначе
253             Записывает в edgePositive[j] значение false
254             Записывает в vOpposite[j] значение vNext
256           Выходит из ближайшего цикла или switch — break;
263     Если (edgePositive[0] == edgePositive[1] || vOpposite[0] == vOpposite[1])
265       Возвращает false
269 Возвращает true
```

<a id="sym-642190"></a>

## ETManifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 272 · function

```
void ETManifoldMesh::GetComponents(std::vector<std::vector<std::shared_ptr<Triangle>>> & components) const
```

AST · строки 272–292

```
276 Объявляет — std::map<std::shared_ptr<Triangle>, int> visited;
277 Перебор — for (auto const& element : mTMap)
279   Вызывает visited.insert(std::make_pair(element.second, 0))
282 Перебор — for (auto& element : mTMap)
284   Объявляет — auto tri = element.second;
285   Если (visited[tri] == 0)
287     Объявляет — std::vector<std::shared_ptr<Triangle>> component;
288     Вызывает DepthFirstSearch(tri, visited, component)
289     Вызывает components.push_back(component)
```

<a id="sym-642191"></a>

## ETManifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 294 · function

```
void ETManifoldMesh::GetComponents(std::vector<std::vector<TriangleKey<true>>> & components) const
```

AST · строки 294–321

```
298 Объявляет — std::map<std::shared_ptr<Triangle>, int> visited;
299 Перебор — for (auto const& element : mTMap)
301   Вызывает visited.insert(std::make_pair(element.second, 0))
304 Перебор — for (auto& element : mTMap)
306   Объявляет — std::shared_ptr<Triangle> tri = element.second;
307   Если (visited[tri] == 0)
309     Объявляет — std::vector<std::shared_ptr<Triangle>> component;
310     Вызывает DepthFirstSearch(tri, visited, component)
312     Объявляет — std::vector<TriangleKey<true>> keyComponent;
313     Вызывает keyComponent.reserve(component.size())
314     Перебор — for (auto const& t : component)
316       Вызывает keyComponent.push_back(TriangleKey<true>(t->V[0], t->V[1], t->V[2]))
318     Вызывает components.push_back(keyComponent)
```

<a id="sym-642192"></a>

## ETManifoldMesh::DepthFirstSearch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 323 · function

```
void ETManifoldMesh::DepthFirstSearch(std::shared_ptr<Triangle> const & tInitial,std::map<std::shared_ptr<Triangle>,int> & visited,std::vector<std::shared_ptr<Triangle>> & component) const
```

AST · строки 323–353

```
329 Объявляет — std::vector<std::shared_ptr<Triangle>> tStack(mTMap.size());
330 Объявляет — int top = -1;
331 Записывает в tStack[++top] значение tInitial
332 Цикл с условием — while (top >= 0)
334   Объявляет — std::shared_ptr<Triangle> tri = tStack[top];
335   Записывает в visited[tri] значение 1
336   Объявляет — int i;
337   Цикл — for (i = 0; i < 3; ++i)
339     Объявляет — std::shared_ptr<Triangle> adj = tri->T[i].lock();
340     Если (adj && visited[adj] == 0)
342       Записывает в tStack[++top] значение adj
343       Выходит из ближайшего цикла или switch — break;
346   Если (i == 3)
348     Записывает в visited[tri] значение 2
349     Вызывает component.push_back(tri)
350     Операция — --top
```

<a id="sym-642193"></a>

## ETManifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 355 · function

```
std::shared_ptr<ETManifoldMesh::Edge> ETManifoldMesh::CreateEdge(int v0,int v1)
```

AST · строки 355–358

```
357 Возвращает std::make_shared<Edge>(v0, v1)
```

<a id="sym-642194"></a>

## ETManifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 360 · function

```
std::shared_ptr<ETManifoldMesh::Triangle> ETManifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

AST · строки 360–363

```
362 Возвращает std::make_shared<Triangle>(v0, v1, v2)
```

<a id="sym-642195"></a>

## ETManifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 365 · function

```
ETManifoldMesh::Edge::~Edge()
```

Границы Ctags · строки 365–367

```
366 Пустое тело функции.
```

<a id="sym-642196"></a>

## ETManifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 369 · function

```
ETManifoldMesh::Edge::Edge(int v0,int v1)
```

Границы Ctags · строки 369–373

```
371 Записывает в V[0] значение v0
372 Записывает в V[1] значение v1
```

<a id="sym-642197"></a>

## ETManifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 375 · function

```
ETManifoldMesh::Triangle::~Triangle()
```

Границы Ctags · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-642198"></a>

## ETManifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.cpp, строка 379 · function

```
ETManifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Границы Ctags · строки 379–384

```
381 Записывает в V[0] значение v0
382 Записывает в V[1] значение v1
383 Записывает в V[2] значение v2
```

<a id="sym-642199"></a>

## gte::ETManifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 36 · prototype

```
gte::ETManifoldMesh::Edge::~Edge()
```

Реализация для этой записи пока не установлена.

<a id="sym-642200"></a>

## gte::ETManifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 37 · prototype

```
gte::ETManifoldMesh::Edge::Edge(int v0,int v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-642201"></a>

## gte::ETManifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 50 · prototype

```
gte::ETManifoldMesh::Triangle::~Triangle()
```

Реализация для этой записи пока не установлена.

<a id="sym-642202"></a>

## gte::ETManifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 51 · prototype

```
gte::ETManifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-642203"></a>

## gte::ETManifoldMesh::~ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 66 · prototype

```
gte::ETManifoldMesh::~ETManifoldMesh()
```

[Разбор связанной реализации](symbols-0643.md#sym-642178)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-642204"></a>

## gte::ETManifoldMesh::ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 67 · prototype

```
gte::ETManifoldMesh::ETManifoldMesh(ECreator eCreator=nullptr,TCreator tCreator=nullptr)
```

[Разбор связанной реализации](symbols-0643.md#sym-642179)

<a id="sym-642205"></a>

## gte::ETManifoldMesh::ETManifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 74 · prototype

```
gte::ETManifoldMesh::ETManifoldMesh(ETManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0643.md#sym-642180)

Комментарий исходника

```
Support for a deep copy of the mesh.  The mEMap and mTMap objects have
dynamically allocated memory for edges and triangles.  A shallow copy
of the pointers to this memory is problematic.  Allowing sharing, say,
via std::shared_ptr, is an option but not really the intent of copying
the mesh graph.
```

<a id="sym-642206"></a>

## gte::ETManifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 75 · prototype

```
ETManifoldMesh & gte::ETManifoldMesh::operator =(ETManifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0643.md#sym-642181)

<a id="sym-642207"></a>

## gte::ETManifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 78 · prototype

```
EMap const & gte::ETManifoldMesh::GetEdges() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642182)

Комментарий исходника

```
Member access.
```

<a id="sym-642208"></a>

## gte::ETManifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 79 · prototype

```
TMap const & gte::ETManifoldMesh::GetTriangles() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642183)

<a id="sym-642209"></a>

## gte::ETManifoldMesh::AssertOnNonmanifoldInsertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 87 · prototype

```
bool gte::ETManifoldMesh::AssertOnNonmanifoldInsertion(bool doAssert)
```

[Разбор связанной реализации](symbols-0643.md#sym-642184)

Комментарий исходника

```
If the insertion of a triangle fails because the mesh would become
nonmanifold, the default behavior is to trigger a LogError message.
You can disable this behavior in situations where you want the Logger
system on but you want to continue gracefully without an assertion.
The return value is the previous value of the internal state
mAssertOnNonmanifoldInsertion.
```

<a id="sym-642210"></a>

## gte::ETManifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 93 · prototype

```
std::shared_ptr<Triangle> gte::ETManifoldMesh::Insert(int v0,int v1,int v2)
```

Комментарий исходника

```
If <v0,v1,v2> is not in the mesh, a Triangle object is created and
returned; otherwise, <v0,v1,v2> is in the mesh and nullptr is returned.
If the insertion leads to a nonmanifold mesh, the call fails with a
nullptr returned.
```

<a id="sym-642211"></a>

## gte::ETManifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 97 · prototype

```
bool gte::ETManifoldMesh::Remove(int v0,int v1,int v2)
```

[Разбор связанной реализации](symbols-0643.md#sym-642186)

Комментарий исходника

```
If <v0,v1,v2> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1,v2> is not in the mesh and 'false' is returned.
```

<a id="sym-642212"></a>

## gte::ETManifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 100 · prototype

```
void gte::ETManifoldMesh::Clear()
```

[Разбор связанной реализации](symbols-0643.md#sym-642187)

Комментарий исходника

```
Destroy the edges and triangles to obtain an empty mesh.
```

<a id="sym-642213"></a>

## gte::ETManifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 108 · prototype

```
bool gte::ETManifoldMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642188)

Комментарий исходника

```
A manifold mesh is closed if each edge is shared twice.  A closed
mesh is not necessarily oriented.  For example, you could have a
mesh with spherical topology.  The upper hemisphere has outer-facing
normals and the lower hemisphere has inner-facing normals.  The
discontinuity in orientation occurs on the circle shared by the
hemispheres.
```

<a id="sym-642214"></a>

## gte::ETManifoldMesh::IsOriented

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 114 · prototype

```
bool gte::ETManifoldMesh::IsOriented() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642189)

Комментарий исходника

```
Test whether all triangles in the mesh are oriented consistently and
that no two triangles are coincident.  The latter means that you
cannot have both triangles <v0,v1,v2> and <v0,v2,v1> in the mesh to
be considered oriented.
```

<a id="sym-642215"></a>

## gte::ETManifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 122 · prototype

```
void gte::ETManifoldMesh::GetComponents(std::vector<std::vector<std::shared_ptr<Triangle>>> & components) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642190)

Комментарий исходника

```
Compute the connected components of the edge-triangle graph that the
mesh represents.  The first function returns pointers into 'this'
object's containers, so you must consume the components before
clearing or destroying 'this'.  The second function returns triangle
keys, which requires three times as much storage as the pointers but
allows you to clear or destroy 'this' before consuming the components.
```

<a id="sym-642216"></a>

## gte::ETManifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 123 · prototype

```
void gte::ETManifoldMesh::GetComponents(std::vector<std::vector<TriangleKey<true>>> & components) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642191)

<a id="sym-642217"></a>

## gte::ETManifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 127 · prototype

```
std::shared_ptr<Edge> gte::ETManifoldMesh::CreateEdge(int v0,int v1)
```

Комментарий исходника

```
The edge data and default edge creation.
```

<a id="sym-642218"></a>

## gte::ETManifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 132 · prototype

```
std::shared_ptr<Triangle> gte::ETManifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

Комментарий исходника

```
The triangle data and default triangle creation.
```

<a id="sym-642219"></a>

## gte::ETManifoldMesh::DepthFirstSearch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETManifoldMesh.h, строка 140 · prototype

```
void gte::ETManifoldMesh::DepthFirstSearch(std::shared_ptr<Triangle> const & tInitial,std::map<std::shared_ptr<Triangle>,int> & visited,std::vector<std::shared_ptr<Triangle>> & component) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642192)

Комментарий исходника

```
Support for computing connected components.  This is a straightforward
depth-first search of the graph but uses a preallocated stack rather
than a recursive function that could possibly overflow the call stack.
```

<a id="sym-642220"></a>

## ETNonmanifoldMesh::~ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 14 · function

```
ETNonmanifoldMesh::~ETNonmanifoldMesh()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-642221"></a>

## ETNonmanifoldMesh::ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 18 · function

```
ETNonmanifoldMesh::ETNonmanifoldMesh(ECreator eCreator,TCreator tCreator)
```

AST · строки 18–23

```
19 Инициализирует — : mECreator(eCreator ? eCreator : CreateEdge), mTCreator(tCreator ? tCreator : CreateTriangle)
22 Пустое тело функции.
```

<a id="sym-642222"></a>

## ETNonmanifoldMesh::ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 25 · function

```
ETNonmanifoldMesh::ETNonmanifoldMesh(ETNonmanifoldMesh const & mesh)
```

AST · строки 25–28

```
27 Записывает в *this значение mesh
```

<a id="sym-642223"></a>

## ETNonmanifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 30 · function

```
ETNonmanifoldMesh & ETNonmanifoldMesh::operator =(ETNonmanifoldMesh const & mesh)
```

Границы Ctags · строки 30–42

```
32 Вызывает Clear()
34 Записывает в mECreator значение mesh.mECreator
35 Записывает в mTCreator значение mesh.mTCreator
36 Перебор — for (auto const& element : mesh.mTMap)
38   Вызывает Insert(element.first.V[0], element.first.V[1], element.first.V[2])
41 Возвращает *this
```

<a id="sym-642224"></a>

## ETNonmanifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 44 · function

```
ETNonmanifoldMesh::EMap const & ETNonmanifoldMesh::GetEdges() const
```

Границы Ctags · строки 44–47

```
46 Возвращает mEMap
```

<a id="sym-642225"></a>

## ETNonmanifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 49 · function

```
ETNonmanifoldMesh::TMap const & ETNonmanifoldMesh::GetTriangles() const
```

Границы Ctags · строки 49–52

```
51 Возвращает mTMap
```

<a id="sym-642226"></a>

## ETNonmanifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 54 · function

```
std::shared_ptr<ETNonmanifoldMesh::Triangle> ETNonmanifoldMesh::Insert(int v0,int v1,int v2)
```

AST · строки 54–101

```
56 Объявляет — TriangleKey<true> tkey(v0, v1, v2);
57 Если (mTMap.find(tkey) != mTMap.end())
61   Возвращает nullptr
67 Объявляет — std::shared_ptr<Triangle> tri = mTCreator(v0, v1, v2);
70 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
72   Объявляет — EdgeKey<false> ekey(tri->V[i0], tri->V[i1]);
73   Объявляет — std::shared_ptr<Edge> edge;
74   Объявляет — auto eiter = mEMap.find(ekey);
75   Если (eiter == mEMap.end())
78     Записывает в edge значение mECreator(tri->V[i0], tri->V[i1])
79     Записывает в mEMap[ekey] значение edge
81   Иначе
84     Записывает в edge значение eiter->second
85     Если (!edge)
87       Вызывает LogError("Unexpected condition.")
88       Возвращает nullptr
93   Записывает в tri->E[i0] значение edge
96   Вызывает edge->T.insert(tri)
99 Записывает в mTMap[tkey] значение tri
100 Возвращает tri
```

<a id="sym-642227"></a>

## ETNonmanifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 103 · function

```
bool ETNonmanifoldMesh::Remove(int v0,int v1,int v2)
```

AST · строки 103–146

```
105 Объявляет — TriangleKey<true> tkey(v0, v1, v2);
106 Объявляет — auto titer = mTMap.find(tkey);
107 Если (titer == mTMap.end())
110   Возвращает false
114 Объявляет — std::shared_ptr<Triangle> tri = titer->second;
117 Цикл — for (int i = 0; i < 3; ++i)
120   Объявляет — auto edge = tri->E[i].lock();
121   Если (!edge)
123     Вызывает LogError("Unexpected condition.")
124     Возвращает false
128   Объявляет — size_t numRemoved = edge->T.erase(tri);
129   Если (numRemoved == 0)
131     Вызывает LogError("Unexpected condition.")
132     Возвращает false
136   Если (edge->T.size() == 0)
138     Объявляет — EdgeKey<false> ekey(edge->V[0], edge->V[1]);
139     Вызывает mEMap.erase(ekey)
144 Вызывает mTMap.erase(tkey)
145 Возвращает true
```

<a id="sym-642228"></a>

## ETNonmanifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 148 · function

```
void ETNonmanifoldMesh::Clear()
```

AST · строки 148–152

```
150 Вызывает mEMap.clear()
151 Вызывает mTMap.clear()
```

<a id="sym-642229"></a>

## ETNonmanifoldMesh::IsManifold

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 154 · function

```
bool ETNonmanifoldMesh::IsManifold() const
```

AST · строки 154–164

```
156 Перебор — for (auto const& element : mEMap)
158   Если (element.second->T.size() > 2)
160     Возвращает false
163 Возвращает true
```

<a id="sym-642230"></a>

## ETNonmanifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 166 · function

```
bool ETNonmanifoldMesh::IsClosed() const
```

AST · строки 166–176

```
168 Перебор — for (auto const& element : mEMap)
170   Если (element.second->T.size() != 2)
172     Возвращает false
175 Возвращает true
```

<a id="sym-642231"></a>

## ETNonmanifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 178 · function

```
void ETNonmanifoldMesh::GetComponents(std::vector<std::vector<std::shared_ptr<Triangle>>> & components) const
```

AST · строки 178–197

```
181 Объявляет — std::map<std::shared_ptr<Triangle>, int> visited;
182 Перебор — for (auto const& element : mTMap)
184   Вызывает visited.insert(std::make_pair(element.second, 0))
187 Перебор — for (auto& element : mTMap)
189   Объявляет — auto tri = element.second;
190   Если (visited[tri] == 0)
192     Объявляет — std::vector<std::shared_ptr<Triangle>> component;
193     Вызывает DepthFirstSearch(tri, visited, component)
194     Вызывает components.push_back(component)
```

<a id="sym-642232"></a>

## ETNonmanifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 199 · function

```
void ETNonmanifoldMesh::GetComponents(std::vector<std::vector<TriangleKey<true>>> & components) const
```

AST · строки 199–225

```
202 Объявляет — std::map<std::shared_ptr<Triangle>, int> visited;
203 Перебор — for (auto const& element : mTMap)
205   Вызывает visited.insert(std::make_pair(element.second, 0))
208 Перебор — for (auto& element : mTMap)
210   Объявляет — std::shared_ptr<Triangle> tri = element.second;
211   Если (visited[tri] == 0)
213     Объявляет — std::vector<std::shared_ptr<Triangle>> component;
214     Вызывает DepthFirstSearch(tri, visited, component)
216     Объявляет — std::vector<TriangleKey<true>> keyComponent;
217     Вызывает keyComponent.reserve(component.size())
218     Перебор — for (auto const& t : component)
220       Вызывает keyComponent.push_back(TriangleKey<true>(t->V[0], t->V[1], t->V[2]))
222     Вызывает components.push_back(keyComponent)
```

<a id="sym-642233"></a>

## ETNonmanifoldMesh::DepthFirstSearch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 227 · function

```
void ETNonmanifoldMesh::DepthFirstSearch(std::shared_ptr<Triangle> const & tInitial,std::map<std::shared_ptr<Triangle>,int> & visited,std::vector<std::shared_ptr<Triangle>> & component) const
```

AST · строки 227–279

```
232 Объявляет — std::vector<std::shared_ptr<Triangle>> tStack(mTMap.size());
233 Объявляет — int top = -1;
234 Записывает в tStack[++top] значение tInitial
235 Цикл с условием — while (top >= 0)
237   Объявляет — std::shared_ptr<Triangle> tri = tStack[top];
238   Записывает в visited[tri] значение 1
239   Объявляет — int i;
240   Цикл — for (i = 0; i < 3; ++i)
242     Объявляет — auto edge = tri->E[i].lock();
243     Если (!edge)
245       Вызывает LogError("Unexpected condition.")
246       Завершает вызов без значения
249     Объявляет — bool foundUnvisited = false;
250     Перебор — for (auto const& adjw : edge->T)
252       Объявляет — auto adj = adjw.lock();
253       Если (!adj)
255         Вызывает LogError("Unexpected condition.")
256         Завершает вызов без значения
259       Если (visited[adj] == 0)
261         Записывает в tStack[++top] значение adj
262         Записывает в foundUnvisited значение true
263         Выходит из ближайшего цикла или switch — break;
267     Если (foundUnvisited)
269       Выходит из ближайшего цикла или switch — break;
272   Если (i == 3)
274     Записывает в visited[tri] значение 2
275     Вызывает component.push_back(tri)
276     Операция — --top
```

<a id="sym-642234"></a>

## ETNonmanifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 281 · function

```
std::shared_ptr<ETNonmanifoldMesh::Edge> ETNonmanifoldMesh::CreateEdge(int v0,int v1)
```

AST · строки 281–284

```
283 Возвращает std::make_shared<Edge>(v0, v1)
```

<a id="sym-642235"></a>

## ETNonmanifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 286 · function

```
std::shared_ptr<ETNonmanifoldMesh::Triangle> ETNonmanifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

AST · строки 286–289

```
288 Возвращает std::make_shared<Triangle>(v0, v1, v2)
```

<a id="sym-642236"></a>

## ETNonmanifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 291 · function

```
ETNonmanifoldMesh::Edge::~Edge()
```

Границы Ctags · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-642237"></a>

## ETNonmanifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 295 · function

```
ETNonmanifoldMesh::Edge::Edge(int v0,int v1)
```

Границы Ctags · строки 295–299

```
297 Записывает в V[0] значение v0
298 Записывает в V[1] значение v1
```

<a id="sym-642238"></a>

## ETNonmanifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 301 · function

```
ETNonmanifoldMesh::Triangle::~Triangle()
```

Границы Ctags · строки 301–303

```
302 Пустое тело функции.
```

<a id="sym-642239"></a>

## ETNonmanifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.cpp, строка 305 · function

```
ETNonmanifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Границы Ctags · строки 305–310

```
307 Записывает в V[0] значение v0
308 Записывает в V[1] значение v1
309 Записывает в V[2] значение v2
```

<a id="sym-642240"></a>

## gte::ETNonmanifoldMesh::Edge::~Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 37 · prototype

```
gte::ETNonmanifoldMesh::Edge::~Edge()
```

Реализация для этой записи пока не установлена.

<a id="sym-642241"></a>

## gte::ETNonmanifoldMesh::Edge::Edge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 38 · prototype

```
gte::ETNonmanifoldMesh::Edge::Edge(int v0,int v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-642242"></a>

## gte::ETNonmanifoldMesh::Edge::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 40 · function

```
bool gte::ETNonmanifoldMesh::Edge::operator <(Edge const & other) const
```

AST · строки 40–43

```
42 Возвращает EdgeKey<false>(V[0], V[1]) < EdgeKey<false>(other.V[0], other.V[1])
```

<a id="sym-642243"></a>

## gte::ETNonmanifoldMesh::Triangle::~Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 56 · prototype

```
gte::ETNonmanifoldMesh::Triangle::~Triangle()
```

Реализация для этой записи пока не установлена.

<a id="sym-642244"></a>

## gte::ETNonmanifoldMesh::Triangle::Triangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 57 · prototype

```
gte::ETNonmanifoldMesh::Triangle::Triangle(int v0,int v1,int v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-642245"></a>

## gte::ETNonmanifoldMesh::Triangle::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 59 · function

```
bool gte::ETNonmanifoldMesh::Triangle::operator <(Triangle const & other) const
```

AST · строки 59–62

```
61 Возвращает TriangleKey<true>(V[0], V[1], V[2]) < TriangleKey<true>(other.V[0], other.V[1], other.V[2])
```

<a id="sym-642246"></a>

## gte::ETNonmanifoldMesh::~ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 73 · prototype

```
gte::ETNonmanifoldMesh::~ETNonmanifoldMesh()
```

[Разбор связанной реализации](symbols-0643.md#sym-642220)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-642247"></a>

## gte::ETNonmanifoldMesh::ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 74 · prototype

```
gte::ETNonmanifoldMesh::ETNonmanifoldMesh(ECreator eCreator=nullptr,TCreator tCreator=nullptr)
```

[Разбор связанной реализации](symbols-0643.md#sym-642221)

<a id="sym-642248"></a>

## gte::ETNonmanifoldMesh::ETNonmanifoldMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 81 · prototype

```
gte::ETNonmanifoldMesh::ETNonmanifoldMesh(ETNonmanifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0643.md#sym-642222)

Комментарий исходника

```
Support for a deep copy of the mesh.  The mEMap and mTMap objects
have dynamically allocated memory for edges and triangles.  A
shallow copy of the pointers to this memory is problematic.
Allowing sharing, say, via std::shared_ptr, is an option but not
really the intent of copying the mesh graph.
```

<a id="sym-642249"></a>

## gte::ETNonmanifoldMesh::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 82 · prototype

```
ETNonmanifoldMesh & gte::ETNonmanifoldMesh::operator =(ETNonmanifoldMesh const & mesh)
```

[Разбор связанной реализации](symbols-0643.md#sym-642223)

<a id="sym-642250"></a>

## gte::ETNonmanifoldMesh::GetEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 85 · prototype

```
EMap const & gte::ETNonmanifoldMesh::GetEdges() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642224)

Комментарий исходника

```
Member access.
```

<a id="sym-642251"></a>

## gte::ETNonmanifoldMesh::GetTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 86 · prototype

```
TMap const & gte::ETNonmanifoldMesh::GetTriangles() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642225)

<a id="sym-642252"></a>

## gte::ETNonmanifoldMesh::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 91 · prototype

```
std::shared_ptr<Triangle> gte::ETNonmanifoldMesh::Insert(int v0,int v1,int v2)
```

Комментарий исходника

```
If <v0,v1,v2> is not in the mesh, a Triangle object is created and
returned; otherwise, <v0,v1,v2> is in the mesh and nullptr is
returned.
```

<a id="sym-642253"></a>

## gte::ETNonmanifoldMesh::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 95 · prototype

```
bool gte::ETNonmanifoldMesh::Remove(int v0,int v1,int v2)
```

[Разбор связанной реализации](symbols-0643.md#sym-642227)

Комментарий исходника

```
If <v0,v1,v2> is in the mesh, it is removed and 'true' is returned;
otherwise, <v0,v1,v2> is not in the mesh and 'false' is returned.
```

<a id="sym-642254"></a>

## gte::ETNonmanifoldMesh::Clear

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 98 · prototype

```
void gte::ETNonmanifoldMesh::Clear()
```

[Разбор связанной реализации](symbols-0643.md#sym-642228)

Комментарий исходника

```
Destroy the edges and triangles to obtain an empty mesh.
```

<a id="sym-642255"></a>

## gte::ETNonmanifoldMesh::IsManifold

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 102 · prototype

```
bool gte::ETNonmanifoldMesh::IsManifold() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642229)

Комментарий исходника

```
A manifold mesh has the property that an edge is shared by at most
two triangles sharing.
```

<a id="sym-642256"></a>

## gte::ETNonmanifoldMesh::IsClosed

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 110 · prototype

```
bool gte::ETNonmanifoldMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642230)

Комментарий исходника

```
A manifold mesh is closed if each edge is shared twice.  A closed
mesh is not necessarily oriented.  For example, you could have a
mesh with spherical topology. The upper hemisphere has outer-facing
normals and the lower hemisphere has inner-facing normals.  The
discontinuity in orientation occurs on the circle shared by the
hemispheres.
```

<a id="sym-642257"></a>

## gte::ETNonmanifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 119 · prototype

```
void gte::ETNonmanifoldMesh::GetComponents(std::vector<std::vector<std::shared_ptr<Triangle>>> & components) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642231)

Комментарий исходника

```
Compute the connected components of the edge-triangle graph that
the mesh represents.  The first function returns pointers into
'this' object's containers, so you must consume the components
before clearing or destroying 'this'.  The second function returns
triangle keys, which requires three times as much storage as the
pointers but allows you to clear or destroy 'this' before consuming
the components.
```

<a id="sym-642258"></a>

## gte::ETNonmanifoldMesh::GetComponents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 120 · prototype

```
void gte::ETNonmanifoldMesh::GetComponents(std::vector<std::vector<TriangleKey<true>>> & components) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642232)

<a id="sym-642259"></a>

## gte::ETNonmanifoldMesh::CreateEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 124 · prototype

```
std::shared_ptr<Edge> gte::ETNonmanifoldMesh::CreateEdge(int v0,int v1)
```

Комментарий исходника

```
The edge data and default edge creation.
```

<a id="sym-642260"></a>

## gte::ETNonmanifoldMesh::CreateTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 129 · prototype

```
std::shared_ptr<Triangle> gte::ETNonmanifoldMesh::CreateTriangle(int v0,int v1,int v2)
```

Комментарий исходника

```
The triangle data and default triangle creation.
```

<a id="sym-642261"></a>

## gte::ETNonmanifoldMesh::DepthFirstSearch

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteETNonmanifoldMesh.h, строка 137 · prototype

```
void gte::ETNonmanifoldMesh::DepthFirstSearch(std::shared_ptr<Triangle> const & tInitial,std::map<std::shared_ptr<Triangle>,int> & visited,std::vector<std::shared_ptr<Triangle>> & component) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642233)

Комментарий исходника

```
Support for computing connected components.  This is a
straightforward depth-first search of the graph but uses a
preallocated stack rather than a recursive function that could
possibly overflow the call stack.
```

<a id="sym-642262"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 20 · prototype

```
gte::EdgeKey::EdgeKey()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642264) · [вариант 2](symbols-0643.md#sym-642266)

Комментарий исходника

```
An ordered edge has (V[0],V[1]) = (v0,v1).  An unordered edge has
(V[0],V[1]) = (min(V[0],V[1]),max(V[0],V[1])).
```

<a id="sym-642263"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 21 · prototype

```
gte::EdgeKey::EdgeKey(int v0,int v1)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0643.md#sym-642265) · [вариант 2](symbols-0643.md#sym-642267)

<a id="sym-642264"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 26 · function

```
gte::EdgeKey::EdgeKey()
```

AST · строки 26–30

```
28 Записывает в V[0] значение -1
29 Записывает в V[1] значение -1
```

<a id="sym-642265"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 34 · function

```
gte::EdgeKey::EdgeKey(int v0,int v1)
```

AST · строки 34–38

```
36 Записывает в V[0] значение v0
37 Записывает в V[1] значение v1
```

<a id="sym-642266"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 42 · function

```
gte::EdgeKey::EdgeKey()
```

AST · строки 42–46

```
44 Записывает в V[0] значение -1
45 Записывает в V[1] значение -1
```

<a id="sym-642267"></a>

## gte::EdgeKey::EdgeKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEdgeKey.h, строка 50 · function

```
gte::EdgeKey::EdgeKey(int v0,int v1)
```

AST · строки 50–64

```
52 Если (v0 < v1)
55   Записывает в V[0] значение v0
56   Записывает в V[1] значение v1
58 Иначе
61   Записывает в V[0] значение v1
62   Записывает в V[1] значение v0
```

<a id="sym-642268"></a>

## gte::Ellipse3::Ellipse3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 30 · prototype

```
gte::Ellipse3::Ellipse3()
```

[Разбор связанной реализации](symbols-0643.md#sym-642276)

Комментарий исходника

```
Construction and destruction.  The default constructor sets center to
(0,0,0), A0 to (1,0,0), A1 to (0,1,0), normal to (0,0,1), e0 to 1, and
e1 to 1.
```

<a id="sym-642269"></a>

## gte::Ellipse3::Ellipse3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 31 · prototype

```
gte::Ellipse3::Ellipse3(Vector3<Real> const & inCenter,Vector3<Real> const & inNormal,Vector3<Real> const inAxis[2],Vector2<Real> const & inExtent)
```

[Разбор связанной реализации](symbols-0643.md#sym-642277)

<a id="sym-642270"></a>

## gte::Ellipse3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 41 · prototype

```
bool gte::Ellipse3::operator ==(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642278)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642271"></a>

## gte::Ellipse3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 42 · prototype

```
bool gte::Ellipse3::operator !=(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642279)

<a id="sym-642272"></a>

## gte::Ellipse3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 43 · prototype

```
bool gte::Ellipse3::operator <(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642280)

<a id="sym-642273"></a>

## gte::Ellipse3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 44 · prototype

```
bool gte::Ellipse3::operator <=(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642281)

<a id="sym-642274"></a>

## gte::Ellipse3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 45 · prototype

```
bool gte::Ellipse3::operator >(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642282)

<a id="sym-642275"></a>

## gte::Ellipse3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 46 · prototype

```
bool gte::Ellipse3::operator >=(Ellipse3 const & ellipse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642283)

<a id="sym-642276"></a>

## gte::Ellipse3::Ellipse3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 51 · function

```
gte::Ellipse3::Ellipse3()
```

AST · строки 51–59

```
52 Инициализирует — : center(Vector3<Real>::Zero()), normal(Vector3<Real>::Unit(2)), extent({ (Real)1, (Real)1 })
57 Записывает в axis[0] значение Vector3<Real>::Unit(0)
58 Записывает в axis[1] значение Vector3<Real>::Unit(1)
```

<a id="sym-642277"></a>

## gte::Ellipse3::Ellipse3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 62 · function

```
gte::Ellipse3::Ellipse3(Vector3<Real> const & inCenter,Vector3<Real> const & inNormal,Vector3<Real> const inAxis[2],Vector2<Real> const & inExtent)
```

AST · строки 62–74

```
65 Инициализирует — : center(inCenter), normal(inNormal), extent(inExtent)
70 Цикл — for (int i = 0; i < 2; ++i)
72   Записывает в axis[i] значение inAxis[i]
```

<a id="sym-642278"></a>

## gte::Ellipse3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 77 · function

```
bool gte::Ellipse3::operator ==(Ellipse3 const & ellipse) const
```

AST · строки 77–84

```
79 Возвращает center == ellipse.center && normal == ellipse.normal && axis[0] == ellipse.axis[0] && axis[1] == ellipse.axis[1] && extent == ellipse.extent
```

<a id="sym-642279"></a>

## gte::Ellipse3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 87 · function

```
bool gte::Ellipse3::operator !=(Ellipse3 const & ellipse) const
```

AST · строки 87–90

```
89 Возвращает !operator==(ellipse)
```

<a id="sym-642280"></a>

## gte::Ellipse3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 93 · function

```
bool gte::Ellipse3::operator <(Ellipse3 const & ellipse) const
```

AST · строки 93–136

```
95 Если (center < ellipse.center)
97   Возвращает true
100 Если (center > ellipse.center)
102   Возвращает false
105 Если (normal < ellipse.normal)
107   Возвращает true
110 Если (normal > ellipse.normal)
112   Возвращает false
115 Если (axis[0] < ellipse.axis[0])
117   Возвращает true
120 Если (axis[0] > ellipse.axis[0])
122   Возвращает false
125 Если (axis[1] < ellipse.axis[1])
127   Возвращает true
130 Если (axis[1] > ellipse.axis[1])
132   Возвращает false
135 Возвращает extent < ellipse.extent
```

<a id="sym-642281"></a>

## gte::Ellipse3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 139 · function

```
bool gte::Ellipse3::operator <=(Ellipse3 const & ellipse) const
```

AST · строки 139–142

```
141 Возвращает operator<(ellipse) || operator==(ellipse)
```

<a id="sym-642282"></a>

## gte::Ellipse3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 145 · function

```
bool gte::Ellipse3::operator >(Ellipse3 const & ellipse) const
```

AST · строки 145–148

```
147 Возвращает !operator<=(ellipse)
```

<a id="sym-642283"></a>

## gte::Ellipse3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEllipse3.h, строка 151 · function

```
bool gte::Ellipse3::operator >=(Ellipse3 const & ellipse) const
```

AST · строки 151–154

```
153 Возвращает !operator<(ellipse)
```

<a id="sym-642284"></a>

## gte::EulerAngles::EulerAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEulerAngles.h, строка 43 · prototype

```
gte::EulerAngles::EulerAngles()
```

[Разбор связанной реализации](symbols-0643.md#sym-642286)

<a id="sym-642285"></a>

## gte::EulerAngles::EulerAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEulerAngles.h, строка 44 · prototype

```
gte::EulerAngles::EulerAngles(int i0,int i1,int i2,Real a0,Real a1,Real a2)
```

[Разбор связанной реализации](symbols-0643.md#sym-642287)

<a id="sym-642286"></a>

## gte::EulerAngles::EulerAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEulerAngles.h, строка 56 · function

```
gte::EulerAngles::EulerAngles()
```

AST · строки 56–65

```
57 Инициализирует — : result(ER_INVALID)
60 Цикл — for (int i = 0; i < 3; ++i)
62   Записывает в axis[i] значение 0
63   Записывает в angle[i] значение (Real)0
```

<a id="sym-642287"></a>

## gte::EulerAngles::EulerAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteEulerAngles.h, строка 68 · function

```
gte::EulerAngles::EulerAngles(int i0,int i1,int i2,Real a0,Real a1,Real a2)
```

AST · строки 68–79

```
70 Инициализирует — : result(ER_UNIQUE)
73 Записывает в axis[0] значение i0
74 Записывает в axis[1] значение i1
75 Записывает в axis[2] значение i2
76 Записывает в angle[0] значение a0
77 Записывает в angle[1] значение a1
78 Записывает в angle[2] значение a2
```

<a id="sym-642288"></a>

## gte::Exp2Estimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 27 · prototype

```
Real gte::Exp2Estimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642297)

Комментарий исходника

```
The input constraint is x in [0,1].  For example,
float x; // in [0,1]
float result = Exp2Estimate<float>::Degree<3>(x);
```

<a id="sym-642289"></a>

## gte::Exp2Estimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 35 · prototype

```
Real gte::Exp2Estimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642298)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used to
generate a value y in [0,1], call Degree(y), and combine the output
with the proper exponent to obtain the approximation.  For example,
float x;  // x >= 0
float result = Exp2Estimate<float>::DegreeRR<3>(x);
```

<a id="sym-642290"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 41 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<1>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642299)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-642291"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 42 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<2>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642300)

<a id="sym-642292"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 43 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<3>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642301)

<a id="sym-642293"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 44 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<4>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642302)

<a id="sym-642294"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 45 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<5>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642303)

<a id="sym-642295"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 46 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<6>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642304)

<a id="sym-642296"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 47 · prototype

```
Real gte::Exp2Estimate::Evaluate(degree<7>,Real t)
```

[Разбор связанной реализации](symbols-0643.md#sym-642305)

<a id="sym-642297"></a>

## gte::Exp2Estimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 53 · function

```
Real gte::Exp2Estimate::Degree(Real x)
```

AST · строки 53–56

```
55 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-642298"></a>

## gte::Exp2Estimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 60 · function

```
Real gte::Exp2Estimate::DegreeRR(Real x)
```

AST · строки 60–67

```
62 Объявляет — Real p = std::floor(x);
63 Объявляет — Real y = x - p;
64 Объявляет — Real poly = Degree<D>(y);
65 Объявляет — Real result = std::ldexp(poly, (int)p);
66 Возвращает result
```

<a id="sym-642299"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 70 · function

```
Real gte::Exp2Estimate::Evaluate(degree<1>,Real t)
```

AST · строки 70–76

```
72 Объявляет — Real poly;
73 Записывает в poly значение (Real)GTE_C_EXP2_DEG1_C1
74 Записывает в poly значение (Real)GTE_C_EXP2_DEG1_C0 + poly * t
75 Возвращает poly
```

<a id="sym-642300"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 79 · function

```
Real gte::Exp2Estimate::Evaluate(degree<2>,Real t)
```

AST · строки 79–86

```
81 Объявляет — Real poly;
82 Записывает в poly значение (Real)GTE_C_EXP2_DEG2_C2
83 Записывает в poly значение (Real)GTE_C_EXP2_DEG2_C1 + poly * t
84 Записывает в poly значение (Real)GTE_C_EXP2_DEG2_C0 + poly * t
85 Возвращает poly
```

<a id="sym-642301"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 89 · function

```
Real gte::Exp2Estimate::Evaluate(degree<3>,Real t)
```

AST · строки 89–97

```
91 Объявляет — Real poly;
92 Записывает в poly значение (Real)GTE_C_EXP2_DEG3_C3
93 Записывает в poly значение (Real)GTE_C_EXP2_DEG3_C2 + poly * t
94 Записывает в poly значение (Real)GTE_C_EXP2_DEG3_C1 + poly * t
95 Записывает в poly значение (Real)GTE_C_EXP2_DEG3_C0 + poly * t
96 Возвращает poly
```

<a id="sym-642302"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 100 · function

```
Real gte::Exp2Estimate::Evaluate(degree<4>,Real t)
```

AST · строки 100–109

```
102 Объявляет — Real poly;
103 Записывает в poly значение (Real)GTE_C_EXP2_DEG4_C4
104 Записывает в poly значение (Real)GTE_C_EXP2_DEG4_C3 + poly * t
105 Записывает в poly значение (Real)GTE_C_EXP2_DEG4_C2 + poly * t
106 Записывает в poly значение (Real)GTE_C_EXP2_DEG4_C1 + poly * t
107 Записывает в poly значение (Real)GTE_C_EXP2_DEG4_C0 + poly * t
108 Возвращает poly
```

<a id="sym-642303"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 112 · function

```
Real gte::Exp2Estimate::Evaluate(degree<5>,Real t)
```

AST · строки 112–122

```
114 Объявляет — Real poly;
115 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C5
116 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C4 + poly * t
117 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C3 + poly * t
118 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C2 + poly * t
119 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C1 + poly * t
120 Записывает в poly значение (Real)GTE_C_EXP2_DEG5_C0 + poly * t
121 Возвращает poly
```

<a id="sym-642304"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 125 · function

```
Real gte::Exp2Estimate::Evaluate(degree<6>,Real t)
```

AST · строки 125–136

```
127 Объявляет — Real poly;
128 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C6
129 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C5 + poly * t
130 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C4 + poly * t
131 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C3 + poly * t
132 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C2 + poly * t
133 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C1 + poly * t
134 Записывает в poly значение (Real)GTE_C_EXP2_DEG6_C0 + poly * t
135 Возвращает poly
```

<a id="sym-642305"></a>

## gte::Exp2Estimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExp2Estimate.h, строка 139 · function

```
Real gte::Exp2Estimate::Evaluate(degree<7>,Real t)
```

AST · строки 139–151

```
141 Объявляет — Real poly;
142 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C7
143 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C6 + poly * t
144 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C5 + poly * t
145 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C4 + poly * t
146 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C3 + poly * t
147 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C2 + poly * t
148 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C1 + poly * t
149 Записывает в poly значение (Real)GTE_C_EXP2_DEG7_C0 + poly * t
150 Возвращает poly
```

<a id="sym-642306"></a>

## gte::ExpEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExpEstimate.h, строка 29 · prototype

```
Real gte::ExpEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642308)

Комментарий исходника

```
The input constraint is x in [0,1].  For example,
float x; // in [0,1]
float result = ExpEstimate<float>::Degree<3>(x);
```

<a id="sym-642307"></a>

## gte::ExpEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExpEstimate.h, строка 37 · prototype

```
Real gte::ExpEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642309)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used to
generate a value y in [0,1], call Degree(y), and combine the output
with the proper exponent to obtain the approximation.  For example,
float x;  // x >= 0
float result = ExpEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-642308"></a>

## gte::ExpEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExpEstimate.h, строка 43 · function

```
Real gte::ExpEstimate::Degree(Real x)
```

AST · строки 43–46

```
45 Возвращает Exp2Estimate<Real>::Degree<D>((Real)GTE_C_LN_2 * x)
```

<a id="sym-642309"></a>

## gte::ExpEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteExpEstimate.h, строка 50 · function

```
Real gte::ExpEstimate::DegreeRR(Real x)
```

AST · строки 50–53

```
52 Возвращает Exp2Estimate<Real>::DegreeRR<D>((Real)GTE_C_LN_2 * x)
```

<a id="sym-642310"></a>

## gte::FIQuery::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFIQuery.h, строка 30 · prototype

```
Result gte::FIQuery::operator ()(Type0 const & primitive0,Type1 const & primitive1)
```

Реализация для этой записи пока не установлена.

<a id="sym-642311"></a>

## gte::FeatureKey::FeatureKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 29 · prototype

```
gte::FeatureKey::FeatureKey()
```

[Разбор связанной реализации](symbols-0643.md#sym-642314)

Комментарий исходника

```
Abstract base class with V[] uninitialized.  The derived classes must
set the V[] values accordingly.

An ordered feature key has V[0] = min(V[]) with (V[0],V[1],...,V[N-1]) a
permutation of N inputs with an even number of transpositions.

An unordered feature key has V[0] < V[1] < ... < V[N-1].

Note that the word 'order' is about the geometry of the feature, not
the comparison order for any sorting.
```

<a id="sym-642312"></a>

## gte::FeatureKey::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 32 · prototype

```
bool gte::FeatureKey::operator <(FeatureKey const & key) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642315)

<a id="sym-642313"></a>

## gte::FeatureKey::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 33 · prototype

```
bool gte::FeatureKey::operator ==(FeatureKey const & key) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642316)

<a id="sym-642314"></a>

## gte::FeatureKey::FeatureKey

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 40 · function

```
gte::FeatureKey::FeatureKey()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-642315"></a>

## gte::FeatureKey::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 45 · function

```
bool gte::FeatureKey::operator <(FeatureKey const & key) const
```

AST · строки 45–60

```
47 Цикл — for (int i = N - 1; i >= 0; --i)
49   Если (V[i] < key.V[i])
51     Возвращает true
54   Если (V[i] > key.V[i])
56     Возвращает false
59 Возвращает false
```

<a id="sym-642316"></a>

## gte::FeatureKey::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFeatureKey.h, строка 63 · function

```
bool gte::FeatureKey::operator ==(FeatureKey const & key) const
```

AST · строки 63–73

```
65 Цикл — for (int i = 0; i < N; ++i)
67   Если (V[i] != key.V[i])
69     Возвращает false
72 Возвращает true
```

<a id="sym-642317"></a>

## gte::FrenetFrame2::FrenetFrame2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 24 · prototype

```
gte::FrenetFrame2::FrenetFrame2(std::shared_ptr<ParametricCurve<2,Real>> const & curve)
```

[Разбор связанной реализации](symbols-0643.md#sym-642324)

Комментарий исходника

```
Construction.  The curve must persist as long as the FrenetFrame2
object does.
```

<a id="sym-642318"></a>

## gte::FrenetFrame2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 28 · prototype

```
void gte::FrenetFrame2::operator ()(Real t,Vector2<Real> & position,Vector2<Real> & tangent,Vector2<Real> & normal) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642325)

Комментарий исходника

```
The normal is perpendicular to the tangent, rotated clockwise by
pi/2 radians.
```

<a id="sym-642319"></a>

## gte::FrenetFrame2::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 31 · prototype

```
Real gte::FrenetFrame2::GetCurvature(Real t) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642326)

<a id="sym-642320"></a>

## gte::FrenetFrame3::FrenetFrame3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 44 · prototype

```
gte::FrenetFrame3::FrenetFrame3(std::shared_ptr<ParametricCurve<3,Real>> const & curve)
```

[Разбор связанной реализации](symbols-0643.md#sym-642327)

Комментарий исходника

```
Construction.  The curve must persist as long as the FrenetFrame3
object does.
```

<a id="sym-642321"></a>

## gte::FrenetFrame3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 47 · prototype

```
void gte::FrenetFrame3::operator ()(Real t,Vector3<Real> & position,Vector3<Real> & tangent,Vector3<Real> & normal,Vector3<Real> & binormal) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642328)

Комментарий исходника

```
The binormal is Cross(tangent, normal).
```

<a id="sym-642322"></a>

## gte::FrenetFrame3::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 50 · prototype

```
Real gte::FrenetFrame3::GetCurvature(Real t) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642329)

<a id="sym-642323"></a>

## gte::FrenetFrame3::GetTorsion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 51 · prototype

```
Real gte::FrenetFrame3::GetTorsion(Real t) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642330)

<a id="sym-642324"></a>

## gte::FrenetFrame2::FrenetFrame2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 59 · function

```
gte::FrenetFrame2::FrenetFrame2(std::shared_ptr<ParametricCurve<2,Real>> const & curve)
```

AST · строки 59–63

```
60 Инициализирует — : mCurve(curve)
62 Пустое тело функции.
```

<a id="sym-642325"></a>

## gte::FrenetFrame2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 66 · function

```
void gte::FrenetFrame2::operator ()(Real t,Vector2<Real> & position,Vector2<Real> & tangent,Vector2<Real> & normal) const
```

AST · строки 66–75

```
69 Объявляет — Vector2<Real> values[4];
70 Вызывает mCurve->Evaluate(t, 1, values)
71 Записывает в position значение values[0]
72 Записывает в tangent значение values[1]
73 Вызывает Normalize(tangent)
74 Записывает в normal значение Perp(tangent)
```

<a id="sym-642326"></a>

## gte::FrenetFrame2::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 78 · function

```
Real gte::FrenetFrame2::GetCurvature(Real t) const
```

AST · строки 78–94

```
80 Объявляет — Vector2<Real> values[4];
81 Вызывает mCurve->Evaluate(t, 2, values)
82 Объявляет — Real speedSqr = Dot(values[1], values[1]);
83 Если (speedSqr > (Real)0)
85   Объявляет — Real numer = DotPerp(values[1], values[2]);
86   Объявляет — Real denom = std::pow(speedSqr, (Real)1.5);
87   Возвращает numer / denom
89 Иначе
92   Возвращает (Real)0
```

<a id="sym-642327"></a>

## gte::FrenetFrame3::FrenetFrame3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 99 · function

```
gte::FrenetFrame3::FrenetFrame3(std::shared_ptr<ParametricCurve<3,Real>> const & curve)
```

AST · строки 99–103

```
100 Инициализирует — : mCurve(curve)
102 Пустое тело функции.
```

<a id="sym-642328"></a>

## gte::FrenetFrame3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 106 · function

```
void gte::FrenetFrame3::operator ()(Real t,Vector3<Real> & position,Vector3<Real> & tangent,Vector3<Real> & normal,Vector3<Real> & binormal) const
```

AST · строки 106–119

```
109 Объявляет — Vector3<Real> values[4];
110 Вызывает mCurve->Evaluate(t, 2, values)
111 Записывает в position значение values[0]
112 Объявляет — Real VDotV = Dot(values[1], values[1]);
113 Объявляет — Real VDotA = Dot(values[1], values[2]);
114 Записывает в normal значение VDotV * values[2] - VDotA * values[1]
115 Вызывает Normalize(normal)
116 Записывает в tangent значение values[1]
117 Вызывает Normalize(tangent)
118 Записывает в binormal значение Cross(tangent, normal)
```

<a id="sym-642329"></a>

## gte::FrenetFrame3::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 122 · function

```
Real gte::FrenetFrame3::GetCurvature(Real t) const
```

AST · строки 122–138

```
124 Объявляет — Vector3<Real> values[4];
125 Вызывает mCurve->Evaluate(t, 2, values)
126 Объявляет — Real speedSqr = Dot(values[1], values[1]);
127 Если (speedSqr > (Real)0)
129   Объявляет — Real numer = Length(Cross(values[1], values[2]));
130   Объявляет — Real denom = std::pow(speedSqr, (Real)1.5);
131   Возвращает numer / denom
133 Иначе
136   Возвращает (Real)0
```

<a id="sym-642330"></a>

## gte::FrenetFrame3::GetTorsion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrenetFrame.h, строка 141 · function

```
Real gte::FrenetFrame3::GetTorsion(Real t) const
```

AST · строки 141–157

```
143 Объявляет — Vector3<Real> values[4];
144 Вызывает mCurve->Evaluate(t, 3, values)
145 Объявляет — Vector3<Real> cross = Cross(values[1], values[2]);
146 Объявляет — Real denom = Dot(cross, cross);
147 Если (denom > (Real)0)
149   Объявляет — Real numer = Dot(cross, values[3]);
150   Возвращает numer / denom
152 Иначе
155   Возвращает (Real)0
```

<a id="sym-642331"></a>

## gte::Frustum3::Frustum3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 31 · prototype

```
gte::Frustum3::Frustum3()
```

[Разбор связанной реализации](symbols-0643.md#sym-642344)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the
following values:  origin (E) to (0,0,0), dVector (D) to (0,0,1),
uVector (U) to (0,1,0), rVector (R) to (1,0,0), dMin (n) to 1,
dMax (f) to 2, uBound (u) to 1, and rBound (r) to 1.
```

<a id="sym-642332"></a>

## gte::Frustum3::Frustum3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 32 · prototype

```
gte::Frustum3::Frustum3(Vector3<Real> const & inOrigin,Vector3<Real> const & inDVector,Vector3<Real> const & inUVector,Vector3<Real> const & inRVector,Real inDMin,Real inDMax,Real inUBound,Real inRBound)
```

[Разбор связанной реализации](symbols-0643.md#sym-642345)

<a id="sym-642333"></a>

## gte::Frustum3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 40 · prototype

```
void gte::Frustum3::Update()
```

[Разбор связанной реализации](symbols-0643.md#sym-642346)

Комментарий исходника

```
The Update() function must be called whenever changes are made to DMIN,
DMax, UBound, or RBound.  The values mDRatio, mMTwoUF, and mMTwoRF are
dependent on the changes, so call the Get*() accessors only after the
Update() call.
```

<a id="sym-642334"></a>

## gte::Frustum3::GetDRatio

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 41 · prototype

```
Real gte::Frustum3::GetDRatio() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642347)

<a id="sym-642335"></a>

## gte::Frustum3::GetMTwoUF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 42 · prototype

```
Real gte::Frustum3::GetMTwoUF() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642348)

<a id="sym-642336"></a>

## gte::Frustum3::GetMTwoRF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 43 · prototype

```
Real gte::Frustum3::GetMTwoRF() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642349)

<a id="sym-642337"></a>

## gte::Frustum3::ComputeVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 45 · prototype

```
void gte::Frustum3::ComputeVertices(Vector3<Real> vertex[8]) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642350)

<a id="sym-642338"></a>

## gte::Frustum3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 52 · prototype

```
bool gte::Frustum3::operator ==(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642351)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642339"></a>

## gte::Frustum3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 53 · prototype

```
bool gte::Frustum3::operator !=(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642352)

<a id="sym-642340"></a>

## gte::Frustum3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 54 · prototype

```
bool gte::Frustum3::operator <(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642353)

<a id="sym-642341"></a>

## gte::Frustum3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 55 · prototype

```
bool gte::Frustum3::operator <=(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642354)

<a id="sym-642342"></a>

## gte::Frustum3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 56 · prototype

```
bool gte::Frustum3::operator >(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642355)

<a id="sym-642343"></a>

## gte::Frustum3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 57 · prototype

```
bool gte::Frustum3::operator >=(Frustum3 const & frustum) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642356)

<a id="sym-642344"></a>

## gte::Frustum3::Frustum3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 66 · function

```
gte::Frustum3::Frustum3()
```

AST · строки 66–78

```
67 Инициализирует — : origin(Vector3<Real>::Zero()), dVector(Vector3<Real>::Unit(2)), uVector(Vector3<Real>::Unit(1)), rVector(Vector3<Real>::Unit(0)), dMin((Real)1), dMax((Real)2), uBound((Real)1), rBound((Real)1)
77 Вызывает Update()
```

<a id="sym-642345"></a>

## gte::Frustum3::Frustum3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 81 · function

```
gte::Frustum3::Frustum3(Vector3<Real> const & inOrigin,Vector3<Real> const & inDVector,Vector3<Real> const & inUVector,Vector3<Real> const & inRVector,Real inDMin,Real inDMax,Real inUBound,Real inRBound)
```

AST · строки 81–96

```
85 Инициализирует — : origin(inOrigin), dVector(inDVector), uVector(inUVector), rVector(inRVector), dMin(inDMin), dMax(inDMax), uBound(inUBound), rBound(inRBound)
95 Вызывает Update()
```

<a id="sym-642346"></a>

## gte::Frustum3::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 99 · function

```
void gte::Frustum3::Update()
```

AST · строки 99–104

```
101 Записывает в mDRatio значение dMax / dMin
102 Записывает в mMTwoUF значение ((Real)-2) * uBound * dMax
103 Записывает в mMTwoRF значение ((Real)-2) * rBound * dMax
```

<a id="sym-642347"></a>

## gte::Frustum3::GetDRatio

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 107 · function

```
Real gte::Frustum3::GetDRatio() const
```

AST · строки 107–110

```
109 Возвращает mDRatio
```

<a id="sym-642348"></a>

## gte::Frustum3::GetMTwoUF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 113 · function

```
Real gte::Frustum3::GetMTwoUF() const
```

AST · строки 113–116

```
115 Возвращает mMTwoUF
```

<a id="sym-642349"></a>

## gte::Frustum3::GetMTwoRF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 119 · function

```
Real gte::Frustum3::GetMTwoRF() const
```

AST · строки 119–122

```
121 Возвращает mMTwoRF
```

<a id="sym-642350"></a>

## gte::Frustum3::ComputeVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 125 · function

```
void gte::Frustum3::ComputeVertices(Vector3<Real> vertex[8]) const
```

AST · строки 125–141

```
127 Объявляет — Vector3<Real> dScaled = dMin * dVector;
128 Объявляет — Vector3<Real> uScaled = uBound * uVector;
129 Объявляет — Vector3<Real> rScaled = rBound * rVector;
131 Записывает в vertex[0] значение dScaled - uScaled - rScaled
132 Записывает в vertex[1] значение dScaled - uScaled + rScaled
133 Записывает в vertex[2] значение dScaled + uScaled + rScaled
134 Записывает в vertex[3] значение dScaled + uScaled - rScaled
136 Цикл — for (int i = 0, ip = 4; i < 4; ++i, ++ip)
138   Записывает в vertex[ip] значение origin + mDRatio * vertex[i]
139   Обновляет vertex[i] операцией += с origin
```

<a id="sym-642351"></a>

## gte::Frustum3::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 144 · function

```
bool gte::Frustum3::operator ==(Frustum3 const & frustum) const
```

AST · строки 144–154

```
146 Возвращает origin == frustum.origin && dVector == frustum.dVector && uVector == frustum.uVector && rVector == frustum.rVector && dMin == frustum.dMin && dMax == frustum.dMax && uBound == frustum.uBound && rBound == frustum.rBound
```

<a id="sym-642352"></a>

## gte::Frustum3::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 157 · function

```
bool gte::Frustum3::operator !=(Frustum3 const & frustum) const
```

AST · строки 157–160

```
159 Возвращает !operator==(frustum)
```

<a id="sym-642353"></a>

## gte::Frustum3::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 163 · function

```
bool gte::Frustum3::operator <(Frustum3 const & frustum) const
```

AST · строки 163–236

```
165 Если (origin < frustum.origin)
167   Возвращает true
170 Если (origin > frustum.origin)
172   Возвращает false
175 Если (dVector < frustum.dVector)
177   Возвращает true
180 Если (dVector > frustum.dVector)
182   Возвращает false
185 Если (uVector < frustum.uVector)
187   Возвращает true
190 Если (uVector > frustum.uVector)
192   Возвращает false
195 Если (rVector < frustum.rVector)
197   Возвращает true
200 Если (rVector > frustum.rVector)
202   Возвращает false
205 Если (dMin < frustum.dMin)
207   Возвращает true
210 Если (dMin > frustum.dMin)
212   Возвращает false
215 Если (dMax < frustum.dMax)
217   Возвращает true
220 Если (dMax > frustum.dMax)
222   Возвращает false
225 Если (uBound < frustum.uBound)
227   Возвращает true
230 Если (uBound > frustum.uBound)
232   Возвращает false
235 Возвращает rBound < frustum.rBound
```

<a id="sym-642354"></a>

## gte::Frustum3::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 239 · function

```
bool gte::Frustum3::operator <=(Frustum3 const & frustum) const
```

AST · строки 239–242

```
241 Возвращает operator<(frustum) || operator==(frustum)
```

<a id="sym-642355"></a>

## gte::Frustum3::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 245 · function

```
bool gte::Frustum3::operator >(Frustum3 const & frustum) const
```

AST · строки 245–248

```
247 Возвращает !operator<=(frustum)
```

<a id="sym-642356"></a>

## gte::Frustum3::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteFrustum3.h, строка 251 · function

```
bool gte::Frustum3::operator >=(Frustum3 const & frustum) const
```

AST · строки 251–254

```
253 Возвращает !operator<(frustum)
```

<a id="sym-642357"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 26 · prototype

```
gte::GMatrix::GMatrix()
```

[Разбор связанной реализации](symbols-0643.md#sym-642413)

Комментарий исходника

```
The table is length zero and mNumRows and mNumCols are set to zero.
```

<a id="sym-642358"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 30 · prototype

```
gte::GMatrix::GMatrix(int numRow,int numCols)
```

[Разбор связанной реализации](symbols-0643.md#sym-642414)

Комментарий исходника

```
The table is length numRows*numCols and the elements are initialized
to zero.
```

<a id="sym-642359"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 36 · prototype

```
gte::GMatrix::GMatrix(int numRows,int numCols,int r,int c)
```

[Разбор связанной реализации](symbols-0643.md#sym-642415)

Комментарий исходника

```
For 0 <= r < numRows and 0 <= c < numCols, element (r,c) is 1 and all
others are 0.  If either of r or c is invalid, the zero matrix is
created.  This is a convenience for creating the standard Euclidean
basis matrices; see also MakeUnit(int,int) and Unit(int,int).
```

<a id="sym-642360"></a>

## gte::GMatrix::SetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 46 · prototype

```
void gte::GMatrix::SetSize(int numRows,int numCols)
```

[Разбор связанной реализации](symbols-0643.md#sym-642416)

Комментарий исходника

```
Member access for which the storage representation is transparent.  The
matrix entry in row r and column c is A(r,c).  The first operator()
returns a const reference rather than a Real value.  This supports
writing via standard file operations that require a const pointer to
data.
```

<a id="sym-642361"></a>

## gte::GMatrix::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 47 · prototype

```
void gte::GMatrix::GetSize(int & numRows,int & numCols) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642417)

<a id="sym-642362"></a>

## gte::GMatrix::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 48 · prototype

```
int gte::GMatrix::GetNumRows() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642418)

<a id="sym-642363"></a>

## gte::GMatrix::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 49 · prototype

```
int gte::GMatrix::GetNumCols() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642419)

<a id="sym-642364"></a>

## gte::GMatrix::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 50 · prototype

```
int gte::GMatrix::GetNumElements() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642420)

<a id="sym-642365"></a>

## gte::GMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 51 · prototype

```
Real const & gte::GMatrix::operator ()(int r,int c) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642421)

<a id="sym-642366"></a>

## gte::GMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 52 · prototype

```
Real & gte::GMatrix::operator ()(int r,int c)
```

[Разбор связанной реализации](symbols-0643.md#sym-642422)

<a id="sym-642367"></a>

## gte::GMatrix::SetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 56 · prototype

```
void gte::GMatrix::SetRow(int r,GVector<Real> const & vec)
```

[Разбор связанной реализации](symbols-0643.md#sym-642423)

Комментарий исходника

```
Member access by rows or by columns.  The input vectors must have the
correct number of elements for the matrix size.
```

<a id="sym-642368"></a>

## gte::GMatrix::SetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 57 · prototype

```
void gte::GMatrix::SetCol(int c,GVector<Real> const & vec)
```

[Разбор связанной реализации](symbols-0643.md#sym-642424)

<a id="sym-642369"></a>

## gte::GMatrix::GetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 58 · prototype

```
GVector<Real> gte::GMatrix::GetRow(int r) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642425)

<a id="sym-642370"></a>

## gte::GMatrix::GetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 59 · prototype

```
GVector<Real> gte::GMatrix::GetCol(int c) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642426)

<a id="sym-642371"></a>

## gte::GMatrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 66 · prototype

```
Real const & gte::GMatrix::operator [](int i) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642427)

Комментарий исходника

```
Member access by 1-dimensional index.  NOTE: These accessors are
useful for the manipulation of matrix entries when it does not
matter whether storage is row-major or column-major.  Do not use
constructs such as M[c+NumCols*r] or M[r+NumRows*c] that expose the
storage convention.
```

<a id="sym-642372"></a>

## gte::GMatrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 67 · prototype

```
Real & gte::GMatrix::operator [](int i)
```

[Разбор связанной реализации](symbols-0643.md#sym-642428)

<a id="sym-642373"></a>

## gte::GMatrix::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 70 · prototype

```
bool gte::GMatrix::operator ==(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642429)

Комментарий исходника

```
Comparisons for sorted containers and geometric ordering.
```

<a id="sym-642374"></a>

## gte::GMatrix::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 71 · prototype

```
bool gte::GMatrix::operator !=(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642430)

<a id="sym-642375"></a>

## gte::GMatrix::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 72 · prototype

```
bool gte::GMatrix::operator <(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642431)

<a id="sym-642376"></a>

## gte::GMatrix::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 73 · prototype

```
bool gte::GMatrix::operator <=(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642432)

<a id="sym-642377"></a>

## gte::GMatrix::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 74 · prototype

```
bool gte::GMatrix::operator >(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642433)

<a id="sym-642378"></a>

## gte::GMatrix::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 75 · prototype

```
bool gte::GMatrix::operator >=(GMatrix const & mat) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642434)

<a id="sym-642379"></a>

## gte::GMatrix::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 78 · prototype

```
void gte::GMatrix::MakeZero()
```

[Разбор связанной реализации](symbols-0643.md#sym-642435)

Комментарий исходника

```
Special matrices.
```

<a id="sym-642380"></a>

## gte::GMatrix::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 79 · prototype

```
void gte::GMatrix::MakeUnit(int r,int c)
```

[Разбор связанной реализации](symbols-0643.md#sym-642436)

<a id="sym-642381"></a>

## gte::GMatrix::MakeIdentity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 80 · prototype

```
void gte::GMatrix::MakeIdentity()
```

[Разбор связанной реализации](symbols-0643.md#sym-642437)

<a id="sym-642382"></a>

## gte::GMatrix::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 81 · prototype

```
GMatrix gte::GMatrix::Zero(int numRows,int numCols)
```

Реализация для этой записи пока не установлена.

<a id="sym-642383"></a>

## gte::GMatrix::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 82 · prototype

```
GMatrix gte::GMatrix::Unit(int numRows,int numCols,int r,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-642384"></a>

## gte::GMatrix::Identity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 83 · prototype

```
GMatrix gte::GMatrix::Identity(int numRows,int numCols)
```

Реализация для этой записи пока не установлена.

<a id="sym-642385"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 94 · prototype

```
GMatrix<Real> gte::operator +(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642441)

Комментарий исходника

```
Unary operations.
```

<a id="sym-642386"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 97 · prototype

```
GMatrix<Real> gte::operator -(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642442)

<a id="sym-642387"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 101 · prototype

```
GMatrix<Real> gte::operator +(GMatrix<Real> const & M0,GMatrix<Real> const & M1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642443)

Комментарий исходника

```
Linear-algebraic operations.
```

<a id="sym-642388"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 104 · prototype

```
GMatrix<Real> gte::operator -(GMatrix<Real> const & M0,GMatrix<Real> const & M1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642444)

<a id="sym-642389"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 107 · prototype

```
GMatrix<Real> gte::operator *(GMatrix<Real> const & M,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642445)

<a id="sym-642390"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 110 · prototype

```
GMatrix<Real> gte::operator *(Real scalar,GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642446)

<a id="sym-642391"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 113 · prototype

```
GMatrix<Real> gte::operator /(GMatrix<Real> const & M,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642447)

<a id="sym-642392"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 116 · prototype

```
GMatrix<Real> & gte::operator +=(GMatrix<Real> & M0,GMatrix<Real> const & M1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642448)

<a id="sym-642393"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 119 · prototype

```
GMatrix<Real> & gte::operator -=(GMatrix<Real> & M0,GMatrix<Real> const & M1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642449)

<a id="sym-642394"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 122 · prototype

```
GMatrix<Real> & gte::operator *=(GMatrix<Real> & M,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642450)

<a id="sym-642395"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 125 · prototype

```
GMatrix<Real> & gte::operator /=(GMatrix<Real> & M,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642451)

<a id="sym-642396"></a>

## gte::L1Norm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 129 · prototype

```
Real gte::L1Norm(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642452)

Комментарий исходника

```
Geometric operations.
```

<a id="sym-642397"></a>

## gte::L2Norm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 132 · prototype

```
Real gte::L2Norm(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642453)

<a id="sym-642398"></a>

## gte::LInfinityNorm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 135 · prototype

```
Real gte::LInfinityNorm(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642454)

<a id="sym-642399"></a>

## gte::Inverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 138 · prototype

```
GMatrix<Real> gte::Inverse(GMatrix<Real> const & M,bool * reportInvertibility=nullptr)
```

[Разбор связанной реализации](symbols-0643.md#sym-642455)

<a id="sym-642400"></a>

## gte::Determinant

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 142 · prototype

```
Real gte::Determinant(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642456)

<a id="sym-642401"></a>

## gte::Transpose

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 146 · prototype

```
GMatrix<Real> gte::Transpose(GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642457)

Комментарий исходника

```
M^T
```

<a id="sym-642402"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 150 · prototype

```
GVector<Real> gte::operator *(GMatrix<Real> const & M,GVector<Real> const & V)
```

[Разбор связанной реализации](symbols-0643.md#sym-642458)

Комментарий исходника

```
M*V
```

<a id="sym-642403"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 154 · prototype

```
GVector<Real> gte::operator *(GVector<Real> const & V,GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642459)

Комментарий исходника

```
V^T*M
```

<a id="sym-642404"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 158 · prototype

```
GMatrix<Real> gte::operator *(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

[Разбор связанной реализации](symbols-0643.md#sym-642460)

Комментарий исходника

```
A*B
```

<a id="sym-642405"></a>

## gte::MultiplyAB

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 161 · prototype

```
GMatrix<Real> gte::MultiplyAB(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

[Разбор связанной реализации](symbols-0643.md#sym-642461)

<a id="sym-642406"></a>

## gte::MultiplyABT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 165 · prototype

```
GMatrix<Real> gte::MultiplyABT(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

[Разбор связанной реализации](symbols-0643.md#sym-642462)

Комментарий исходника

```
A*B^T
```

<a id="sym-642407"></a>

## gte::MultiplyATB

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 169 · prototype

```
GMatrix<Real> gte::MultiplyATB(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

[Разбор связанной реализации](symbols-0643.md#sym-642463)

Комментарий исходника

```
A^T*B
```

<a id="sym-642408"></a>

## gte::MultiplyATBT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 173 · prototype

```
GMatrix<Real> gte::MultiplyATBT(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

[Разбор связанной реализации](symbols-0643.md#sym-642464)

Комментарий исходника

```
A^T*B^T
```

<a id="sym-642409"></a>

## gte::MultiplyMD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 177 · prototype

```
GMatrix<Real> gte::MultiplyMD(GMatrix<Real> const & M,GVector<Real> const & D)
```

[Разбор связанной реализации](symbols-0643.md#sym-642465)

Комментарий исходника

```
M*D, D is square diagonal (stored as vector)
```

<a id="sym-642410"></a>

## gte::MultiplyDM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 181 · prototype

```
GMatrix<Real> gte::MultiplyDM(GVector<Real> const & D,GMatrix<Real> const & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642466)

Комментарий исходника

```
D*M, D is square diagonal (stored as vector)
```

<a id="sym-642411"></a>

## gte::OuterProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 185 · prototype

```
GMatrix<Real> gte::OuterProduct(GVector<Real> const & U,GVector<Real> const & V)
```

[Разбор связанной реализации](symbols-0643.md#sym-642467)

Комментарий исходника

```
U*V^T, U is N-by-1, V is M-by-1, result is N-by-M.
```

<a id="sym-642412"></a>

## gte::MakeDiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 190 · prototype

```
void gte::MakeDiagonal(GVector<Real> const & D,GMatrix<Real> & M)
```

[Разбор связанной реализации](symbols-0643.md#sym-642468)

Комментарий исходника

```
Initialization to a diagonal matrix whose diagonal entries are the
components of D.
```

<a id="sym-642413"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 194 · function

```
gte::GMatrix::GMatrix()
```

AST · строки 194–199

```
195 Инициализирует — : mNumRows(0), mNumCols(0)
198 Пустое тело функции.
```

<a id="sym-642414"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 202 · function

```
gte::GMatrix::GMatrix(int numRows,int numCols)
```

AST · строки 202–206

```
204 Вызывает SetSize(numRows, numCols)
205 Вызывает std::fill(mElements.begin(), mElements.end(), (Real)0)
```

<a id="sym-642415"></a>

## gte::GMatrix::GMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 209 · function

```
gte::GMatrix::GMatrix(int numRows,int numCols,int r,int c)
```

AST · строки 209–213

```
211 Вызывает SetSize(numRows, numCols)
212 Вызывает MakeUnit(r, c)
```

<a id="sym-642416"></a>

## gte::GMatrix::SetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 216 · function

```
void gte::GMatrix::SetSize(int numRows,int numCols)
```

AST · строки 216–230

```
218 Если (numRows > 0 && numCols > 0)
220   Записывает в mNumRows значение numRows
221   Записывает в mNumCols значение numCols
222   Вызывает mElements.resize(mNumRows * mNumCols)
224 Иначе
226   Записывает в mNumRows значение 0
227   Записывает в mNumCols значение 0
228   Вызывает mElements.clear()
```

<a id="sym-642417"></a>

## gte::GMatrix::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 233 · function

```
void gte::GMatrix::GetSize(int & numRows,int & numCols) const
```

AST · строки 233–237

```
235 Записывает в numRows значение mNumRows
236 Записывает в numCols значение mNumCols
```

<a id="sym-642418"></a>

## gte::GMatrix::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 240 · function

```
int gte::GMatrix::GetNumRows() const
```

AST · строки 240–243

```
242 Возвращает mNumRows
```

<a id="sym-642419"></a>

## gte::GMatrix::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 246 · function

```
int gte::GMatrix::GetNumCols() const
```

AST · строки 246–249

```
248 Возвращает mNumCols
```

<a id="sym-642420"></a>

## gte::GMatrix::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 252 · function

```
int gte::GMatrix::GetNumElements() const
```

AST · строки 252–255

```
254 Возвращает static_cast<int>(mElements.size())
```

<a id="sym-642421"></a>

## gte::GMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 258 · function

```
Real const & gte::GMatrix::operator ()(int r,int c) const
```

Границы Ctags · строки 258–270

```
260 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_INDEX_OUT_OF_RANGE)
261   Вызывает LogAssert(0 <= r && r < GetNumRows() && 0 <= c && c < GetNumCols(), "Invalid index.")
265 Ветка препроцессора — #if defined(GTE_USE_ROW_MAJOR)
266   Возвращает mElements[c + mNumCols*r]
267   Ветка препроцессора — #else
268     Возвращает mElements[r + mNumRows*c]
```

<a id="sym-642422"></a>

## gte::GMatrix::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 273 · function

```
Real & gte::GMatrix::operator ()(int r,int c)
```

Границы Ctags · строки 273–285

```
275 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_INDEX_OUT_OF_RANGE)
276   Вызывает LogAssert(0 <= r && r < GetNumRows() && 0 <= c && c < GetNumCols(), "Invalid index.")
280 Ветка препроцессора — #if defined(GTE_USE_ROW_MAJOR)
281   Возвращает mElements[c + mNumCols*r]
282   Ветка препроцессора — #else
283     Возвращает mElements[r + mNumRows*c]
```

<a id="sym-642423"></a>

## gte::GMatrix::SetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 288 · function

```
void gte::GMatrix::SetRow(int r,GVector<Real> const & vec)
```

AST с фрагментами · строки 288–297

```
290 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
291   Вызывает LogAssert(vec.GetSize() == GetNumCols(), "Mismatched size.")
293 Цикл — for (int c = 0; c < mNumCols; ++c)
295   Фрагмент с неоднозначным синтаксисом — operator()(r, c) =
295   Операция — vec[c]
```

<a id="sym-642424"></a>

## gte::GMatrix::SetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 300 · function

```
void gte::GMatrix::SetCol(int c,GVector<Real> const & vec)
```

AST с фрагментами · строки 300–309

```
302 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
303   Вызывает LogAssert(vec.GetSize() == GetNumRows(), "Mismatched size.")
305 Цикл — for (int r = 0; r < mNumRows; ++r)
307   Фрагмент с неоднозначным синтаксисом — operator()(r, c) =
307   Операция — vec[r]
```

<a id="sym-642425"></a>

## gte::GMatrix::GetRow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 312 · function

```
GVector<Real> gte::GMatrix::GetRow(int r) const
```

AST · строки 312–320

```
314 Объявляет — GVector<Real> vec(mNumCols);
315 Цикл — for (int c = 0; c < mNumCols; ++c)
317   Записывает в vec[c] значение operator()(r, c)
319 Возвращает vec
```

<a id="sym-642426"></a>

## gte::GMatrix::GetCol

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 323 · function

```
GVector<Real> gte::GMatrix::GetCol(int c) const
```

AST · строки 323–331

```
325 Объявляет — GVector<Real> vec(mNumRows);
326 Цикл — for (int r = 0; r < mNumRows; ++r)
328   Записывает в vec[r] значение operator()(r, c)
330 Возвращает vec
```

<a id="sym-642427"></a>

## gte::GMatrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 334 · function

```
Real const & gte::GMatrix::operator [](int i) const
```

Возвращает результат индексирования mElements значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mElements.

Границы Ctags · строки 334–337

```
336 Возвращает mElements[i]
```

<a id="sym-642428"></a>

## gte::GMatrix::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 340 · function

```
Real & gte::GMatrix::operator [](int i)
```

Возвращает результат индексирования mElements значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mElements.

Границы Ctags · строки 340–343

```
342 Возвращает mElements[i]
```

<a id="sym-642429"></a>

## gte::GMatrix::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 346 · function

```
bool gte::GMatrix::operator ==(GMatrix const & mat) const
```

AST · строки 346–350

```
348 Возвращает mNumRows == mat.mNumRows && mNumCols == mat.mNumCols && mElements == mat.mElements
```

<a id="sym-642430"></a>

## gte::GMatrix::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 353 · function

```
bool gte::GMatrix::operator !=(GMatrix const & mat) const
```

AST · строки 353–356

```
355 Возвращает !operator==(mat)
```

<a id="sym-642431"></a>

## gte::GMatrix::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 359 · function

```
bool gte::GMatrix::operator <(GMatrix const & mat) const
```

AST · строки 359–363

```
361 Возвращает mNumRows == mat.mNumRows && mNumCols == mat.mNumCols && mElements < mat.mElements
```

<a id="sym-642432"></a>

## gte::GMatrix::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 366 · function

```
bool gte::GMatrix::operator <=(GMatrix const & mat) const
```

AST · строки 366–370

```
368 Возвращает mNumRows == mat.mNumRows && mNumCols == mat.mNumCols && mElements <= mat.mElements
```

<a id="sym-642433"></a>

## gte::GMatrix::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 373 · function

```
bool gte::GMatrix::operator >(GMatrix const & mat) const
```

AST · строки 373–377

```
375 Возвращает mNumRows == mat.mNumRows && mNumCols == mat.mNumCols && mElements > mat.mElements
```

<a id="sym-642434"></a>

## gte::GMatrix::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 380 · function

```
bool gte::GMatrix::operator >=(GMatrix const & mat) const
```

AST · строки 380–384

```
382 Возвращает mNumRows == mat.mNumRows && mNumCols == mat.mNumCols && mElements >= mat.mElements
```

<a id="sym-642435"></a>

## gte::GMatrix::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 387 · function

```
void gte::GMatrix::MakeZero()
```

AST · строки 387–390

```
389 Вызывает std::fill(mElements.begin(), mElements.end(), (Real)0)
```

<a id="sym-642436"></a>

## gte::GMatrix::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 393 · function

```
void gte::GMatrix::MakeUnit(int r,int c)
```

AST с фрагментами · строки 393–400

```
395 Вызывает MakeZero()
396 Если (0 <= r && r < mNumRows && 0 <= c && c < mNumCols)
398   Фрагмент с неоднозначным синтаксисом — operator()(r, c) = (Real)
398   Операция — 1
```

<a id="sym-642437"></a>

## gte::GMatrix::MakeIdentity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 403 · function

```
void gte::GMatrix::MakeIdentity()
```

AST с фрагментами · строки 403–411

```
405 Вызывает MakeZero()
406 Объявляет — int const numDiagonal = (mNumRows <= mNumCols ? mNumRows : mNumCols);
407 Цикл — for (int i = 0; i < numDiagonal; ++i)
409   Фрагмент с неоднозначным синтаксисом — operator()(i, i) = (Real)
409   Операция — 1
```

<a id="sym-642438"></a>

## gte::GMatrix::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 414 · function

```
GMatrix<Real> gte::GMatrix::Zero(int numRows,int numCols)
```

AST · строки 414–419

```
416 Объявляет — GMatrix<Real> M(numRows, numCols);
417 Вызывает M.MakeZero()
418 Возвращает M
```

<a id="sym-642439"></a>

## gte::GMatrix::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 422 · function

```
GMatrix<Real> gte::GMatrix::Unit(int numRows,int numCols,int r,int c)
```

AST · строки 422–427

```
424 Объявляет — GMatrix<Real> M(numRows, numCols);
425 Вызывает M.MakeUnit(r, c)
426 Возвращает M
```

<a id="sym-642440"></a>

## gte::GMatrix::Identity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 430 · function

```
GMatrix<Real> gte::GMatrix::Identity(int numRows,int numCols)
```

AST · строки 430–435

```
432 Объявляет — GMatrix<Real> M(numRows, numCols);
433 Вызывает M.MakeIdentity()
434 Возвращает M
```

<a id="sym-642441"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 440 · function

```
GMatrix<Real> gte::operator +(GMatrix<Real> const & M)
```

AST · строки 440–443

```
442 Возвращает M
```

<a id="sym-642442"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 446 · function

```
GMatrix<Real> gte::operator -(GMatrix<Real> const & M)
```

AST · строки 446–454

```
448 Объявляет — GMatrix<Real> result(M.GetNumRows(), M.GetNumCols());
449 Цикл — for (int i = 0; i < M.GetNumElements(); ++i)
451   Записывает в result[i] значение -M[i]
453 Возвращает result
```

<a id="sym-642443"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 457 · function

```
GMatrix<Real> gte::operator +(GMatrix<Real> const & M0,GMatrix<Real> const & M1)
```

AST · строки 457–461

```
459 Объявляет — GMatrix<Real> result = M0;
460 Возвращает result += M1
```

<a id="sym-642444"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 464 · function

```
GMatrix<Real> gte::operator -(GMatrix<Real> const & M0,GMatrix<Real> const & M1)
```

AST · строки 464–468

```
466 Объявляет — GMatrix<Real> result = M0;
467 Возвращает result -= M1
```

<a id="sym-642445"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 471 · function

```
GMatrix<Real> gte::operator *(GMatrix<Real> const & M,Real scalar)
```

AST · строки 471–475

```
473 Объявляет — GMatrix<Real> result = M;
474 Возвращает result *= scalar
```

<a id="sym-642446"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 478 · function

```
GMatrix<Real> gte::operator *(Real scalar,GMatrix<Real> const & M)
```

AST · строки 478–482

```
480 Объявляет — GMatrix<Real> result = M;
481 Возвращает result *= scalar
```

<a id="sym-642447"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 485 · function

```
GMatrix<Real> gte::operator /(GMatrix<Real> const & M,Real scalar)
```

AST · строки 485–489

```
487 Объявляет — GMatrix<Real> result = M;
488 Возвращает result /= scalar
```

<a id="sym-642448"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 492 · function

```
GMatrix<Real> & gte::operator +=(GMatrix<Real> & M0,GMatrix<Real> const & M1)
```

Границы Ctags · строки 492–504

```
494 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
495   Вызывает LogAssert(M0.GetNumRows() == M1.GetNumRows() && M0.GetNumCols() == M1.GetNumCols(), "Mismatched size.")
499 Цикл — for (int i = 0; i < M0.GetNumElements(); ++i)
501   Обновляет M0[i] операцией += с M1[i]
503 Возвращает M0
```

<a id="sym-642449"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 507 · function

```
GMatrix<Real> & gte::operator -=(GMatrix<Real> & M0,GMatrix<Real> const & M1)
```

Границы Ctags · строки 507–519

```
509 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
510   Вызывает LogAssert(M0.GetNumRows() == M1.GetNumRows() && M0.GetNumCols() == M1.GetNumCols(), "Mismatched size.")
514 Цикл — for (int i = 0; i < M0.GetNumElements(); ++i)
516   Обновляет M0[i] операцией -= с M1[i]
518 Возвращает M0
```

<a id="sym-642450"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 522 · function

```
GMatrix<Real> & gte::operator *=(GMatrix<Real> & M,Real scalar)
```

Границы Ctags · строки 522–529

```
524 Цикл — for (int i = 0; i < M.GetNumElements(); ++i)
526   Обновляет M[i] операцией *= с scalar
528 Возвращает M
```

<a id="sym-642451"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 532 · function

```
GMatrix<Real> & gte::operator /=(GMatrix<Real> & M,Real scalar)
```

Границы Ctags · строки 532–550

```
534 Если (scalar != (Real)0)
536   Объявляет — Real invScalar = ((Real)1) / scalar;
537   Цикл — for (int i = 0; i < M.GetNumElements(); ++i)
539     Обновляет M[i] операцией *= с invScalar
542 Иначе
544   Цикл — for (int i = 0; i < M.GetNumElements(); ++i)
546     Записывает в M[i] значение (Real)0
549 Возвращает M
```

<a id="sym-642452"></a>

## gte::L1Norm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 553 · function

```
Real gte::L1Norm(GMatrix<Real> const & M)
```

AST · строки 553–561

```
555 Объявляет — Real sum = std::abs(M[0]);
556 Цикл — for (int i = 1; i < M.GetNumElements(); ++i)
558   Обновляет sum операцией += с std::abs(M[i])
560 Возвращает sum
```

<a id="sym-642453"></a>

## gte::L2Norm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 564 · function

```
Real gte::L2Norm(GMatrix<Real> const & M)
```

AST · строки 564–572

```
566 Объявляет — Real sum = M[0] * M[0];
567 Цикл — for (int i = 1; i < M.GetNumElements(); ++i)
569   Обновляет sum операцией += с M[i] * M[i]
571 Возвращает std::sqrt(sum)
```

<a id="sym-642454"></a>

## gte::LInfinityNorm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 575 · function

```
Real gte::LInfinityNorm(GMatrix<Real> const & M)
```

AST · строки 575–587

```
577 Объявляет — Real maxAbsElement = M[0];
578 Цикл — for (int i = 1; i < M.GetNumElements(); ++i)
580   Объявляет — Real absElement = std::abs(M[i]);
581   Если (absElement > maxAbsElement)
583     Записывает в maxAbsElement значение absElement
586 Возвращает maxAbsElement
```

<a id="sym-642455"></a>

## gte::Inverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 590 · function

```
GMatrix<Real> gte::Inverse(GMatrix<Real> const & M,bool * reportInvertibility)
```

AST · строки 590–615

```
592 Объявляет — GMatrix<Real> invM(M.GetNumRows(), M.GetNumCols());
593 Если (M.GetNumRows() == M.GetNumCols())
595   Объявляет — Real determinant;
596   Объявляет — bool invertible = GaussianElimination<Real>()(M.GetNumRows(), &M[0], &invM[0], determinant, nullptr, nullptr, nullptr, 0, nullptr);
598   Если (reportInvertibility)
600     Записывает в *reportInvertibility значение invertible
603 Иначе
605   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
606     Вызывает LogError("Matrix must be square.")
608   Вызывает invM.MakeZero()
609   Если (reportInvertibility)
611     Записывает в *reportInvertibility значение false
614 Возвращает invM
```

<a id="sym-642456"></a>

## gte::Determinant

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 618 · function

```
Real gte::Determinant(GMatrix<Real> const & M)
```

AST · строки 618–634

```
620 Объявляет — Real determinant;
621 Если (M.GetNumRows() == M.GetNumCols())
623   Вызывает GaussianElimination<Real>()(M.GetNumRows(), &M[0], nullptr, determinant, nullptr, nullptr, nullptr, 0, nullptr)
626 Иначе
628   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
629     Вызывает LogError("Matrix must be square.")
631   Записывает в determinant значение (Real)0
633 Возвращает determinant
```

<a id="sym-642457"></a>

## gte::Transpose

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 637 · function

```
GMatrix<Real> gte::Transpose(GMatrix<Real> const & M)
```

AST · строки 637–648

```
639 Объявляет — GMatrix<Real> result(M.GetNumCols(), M.GetNumRows());
640 Цикл — for (int r = 0; r < M.GetNumRows(); ++r)
642   Цикл — for (int c = 0; c < M.GetNumCols(); ++c)
644     Записывает в result(c, r) значение M(r, c)
647 Возвращает result
```

<a id="sym-642458"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 651 · function

```
GVector<Real> gte::operator *(GMatrix<Real> const & M,GVector<Real> const & V)
```

AST · строки 651–666

```
653 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
654   Вызывает LogAssert(V.GetSize() == M.GetNumRows(), "Mismatched size.")
656 Объявляет — GVector<Real> result(M.GetNumRows());
657 Цикл — for (int r = 0; r < M.GetNumRows(); ++r)
659   Записывает в result[r] значение (Real)0
660   Цикл — for (int c = 0; c < M.GetNumCols(); ++c)
662     Обновляет result[r] операцией += с M(r, c) * V[c]
665 Возвращает result
```

<a id="sym-642459"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 669 · function

```
GVector<Real> gte::operator *(GVector<Real> const & V,GMatrix<Real> const & M)
```

AST · строки 669–684

```
671 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
672   Вызывает LogAssert(V.GetSize() == M.GetNumCols(), "Mismatched size.")
674 Объявляет — GVector<Real> result(M.GetNumCols());
675 Цикл — for (int c = 0; c < M.GetNumCols(); ++c)
677   Записывает в result[c] значение (Real)0
678   Цикл — for (int r = 0; r < M.GetNumRows(); ++r)
680     Обновляет result[c] операцией += с V[r] * M(r, c)
683 Возвращает result
```

<a id="sym-642460"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 687 · function

```
GMatrix<Real> gte::operator *(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

Возвращает результат MultiplyAB с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает MultiplyAB(A, B)
```

<a id="sym-642461"></a>

## gte::MultiplyAB

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 693 · function

```
GMatrix<Real> gte::MultiplyAB(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

AST · строки 693–712

```
695 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
696   Вызывает LogAssert(A.GetNumCols() == B.GetNumRows(), "Mismatched size.")
698 Объявляет — int const numCommon = A.GetNumCols();
699 Объявляет — GMatrix<Real> result(A.GetNumRows(), B.GetNumCols());
700 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
702   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
704     Записывает в result(r, c) значение (Real)0
705     Цикл — for (int i = 0; i < numCommon; ++i)
707       Обновляет result(r, c) операцией += с A(r, i) * B(i, c)
711 Возвращает result
```

<a id="sym-642462"></a>

## gte::MultiplyABT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 715 · function

```
GMatrix<Real> gte::MultiplyABT(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

AST · строки 715–734

```
717 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
718   Вызывает LogAssert(A.GetNumCols() == B.GetNumCols(), "Mismatched size.")
720 Объявляет — int const numCommon = A.GetNumCols();
721 Объявляет — GMatrix<Real> result(A.GetNumRows(), B.GetNumRows());
722 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
724   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
726     Записывает в result(r, c) значение (Real)0
727     Цикл — for (int i = 0; i < numCommon; ++i)
729       Обновляет result(r, c) операцией += с A(r, i) * B(c, i)
733 Возвращает result
```

<a id="sym-642463"></a>

## gte::MultiplyATB

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 737 · function

```
GMatrix<Real> gte::MultiplyATB(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

AST · строки 737–756

```
739 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
740   Вызывает LogAssert(A.GetNumRows() == B.GetNumRows(), "Mismatched size.")
742 Объявляет — int const numCommon = A.GetNumRows();
743 Объявляет — GMatrix<Real> result(A.GetNumCols(), B.GetNumCols());
744 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
746   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
748     Записывает в result(r, c) значение (Real)0
749     Цикл — for (int i = 0; i < numCommon; ++i)
751       Обновляет result(r, c) операцией += с A(i, r) * B(i, c)
755 Возвращает result
```

<a id="sym-642464"></a>

## gte::MultiplyATBT

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 759 · function

```
GMatrix<Real> gte::MultiplyATBT(GMatrix<Real> const & A,GMatrix<Real> const & B)
```

AST · строки 759–778

```
761 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
762   Вызывает LogAssert(A.GetNumRows() == B.GetNumCols(), "Mismatched size.")
764 Объявляет — int const numCommon = A.GetNumRows();
765 Объявляет — GMatrix<Real> result(A.GetNumCols(), B.GetNumRows());
766 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
768   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
770     Записывает в result(r, c) значение (Real)0
771     Цикл — for (int i = 0; i < numCommon; ++i)
773       Обновляет result(r, c) операцией += с A(i, r) * B(c, i)
777 Возвращает result
```

<a id="sym-642465"></a>

## gte::MultiplyMD

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 781 · function

```
GMatrix<Real> gte::MultiplyMD(GMatrix<Real> const & M,GVector<Real> const & D)
```

AST · строки 781–795

```
783 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
784   Вызывает LogAssert(D.GetSize() == M.GetNumCols(), "Mismatched size.")
786 Объявляет — GMatrix<Real> result(M.GetNumRows(), M.GetNumCols());
787 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
789   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
791     Записывает в result(r, c) значение M(r, c) * D[c]
794 Возвращает result
```

<a id="sym-642466"></a>

## gte::MultiplyDM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 798 · function

```
GMatrix<Real> gte::MultiplyDM(GVector<Real> const & D,GMatrix<Real> const & M)
```

AST · строки 798–812

```
800 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
801   Вызывает LogAssert(D.GetSize() == M.GetNumRows(), "Mismatched size.")
803 Объявляет — GMatrix<Real> result(M.GetNumRows(), M.GetNumCols());
804 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
806   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
808     Записывает в result(r, c) значение D[r] * M(r, c)
811 Возвращает result
```

<a id="sym-642467"></a>

## gte::OuterProduct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 815 · function

```
GMatrix<Real> gte::OuterProduct(GVector<Real> const & U,GVector<Real> const & V)
```

AST · строки 815–826

```
817 Объявляет — GMatrix<Real> result(U.GetSize(), V.GetSize());
818 Цикл — for (int r = 0; r < result.GetNumRows(); ++r)
820   Цикл — for (int c = 0; c < result.GetNumCols(); ++c)
822     Записывает в result(r, c) значение U[r] * V[c]
825 Возвращает result
```

<a id="sym-642468"></a>

## gte::MakeDiagonal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGMatrix.h, строка 829 · function

```
void gte::MakeDiagonal(GVector<Real> const & D,GMatrix<Real> & M)
```

AST · строки 829–844

```
831 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GMATRIX_SIZE_MISMATCH)
832   Вызывает LogAssert(M.GetNumRows() == M.GetNumCols(), "Mismatched size.")
834 Объявляет — int const N = M.GetNumRows();
835 Цикл — for (int i = 0; i < N*N; ++i)
837   Записывает в M[i] значение (Real)0
840 Цикл — for (int i = 0; i < N; ++i)
842   Записывает в M(i, i) значение D[i]
```

<a id="sym-642469"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 27 · prototype

```
gte::GVector::GVector()
```

[Разбор связанной реализации](symbols-0643.md#sym-642506)

Комментарий исходника

```
The tuple is length zero (uninitialized).
```

<a id="sym-642470"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 30 · prototype

```
gte::GVector::GVector(int size)
```

[Разбор связанной реализации](symbols-0643.md#sym-642507)

Комментарий исходника

```
The tuple is length 'size' and the elements are uninitialized.
```

<a id="sym-642471"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 36 · prototype

```
gte::GVector::GVector(int size,int d)
```

[Разбор связанной реализации](symbols-0643.md#sym-642508)

Комментарий исходника

```
For 0 <= d <= size, element d is 1 and all others are zero.  If d is
invalid, the zero vector is created.  This is a convenience for
creating the standard Euclidean basis vectors; see also
MakeUnit(int,int) and Unit(int,int).
```

<a id="sym-642472"></a>

## gte::GVector::SetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 45 · prototype

```
void gte::GVector::SetSize(int size)
```

[Разбор связанной реализации](symbols-0643.md#sym-642509)

Комментарий исходника

```
Member access.  SetSize(int) does not initialize the tuple.  The first
operator[] returns a const reference rather than a Real value.  This
supports writing via standard file operations that require a const
pointer to data.
```

<a id="sym-642473"></a>

## gte::GVector::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 46 · prototype

```
int gte::GVector::GetSize() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642510)

<a id="sym-642474"></a>

## gte::GVector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 47 · prototype

```
Real const & gte::GVector::operator [](int i) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642511)

<a id="sym-642475"></a>

## gte::GVector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 48 · prototype

```
Real & gte::GVector::operator [](int i)
```

[Разбор связанной реализации](symbols-0643.md#sym-642512)

<a id="sym-642476"></a>

## gte::GVector::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 51 · prototype

```
bool gte::GVector::operator ==(GVector const & vec) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642513)

Комментарий исходника

```
Comparison (for use by STL containers).
```

<a id="sym-642477"></a>

## gte::GVector::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 52 · prototype

```
bool gte::GVector::operator !=(GVector const & vec) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642514)

<a id="sym-642478"></a>

## gte::GVector::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 53 · prototype

```
bool gte::GVector::operator <(GVector const & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-642479"></a>

## gte::GVector::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 54 · prototype

```
bool gte::GVector::operator <=(GVector const & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-642480"></a>

## gte::GVector::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 55 · prototype

```
bool gte::GVector::operator >(GVector const & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-642481"></a>

## gte::GVector::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 56 · prototype

```
bool gte::GVector::operator >=(GVector const & vec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-642482"></a>

## gte::GVector::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 59 · prototype

```
void gte::GVector::MakeZero()
```

[Разбор связанной реализации](symbols-0643.md#sym-642519)

Комментарий исходника

```
Special vectors.
```

<a id="sym-642483"></a>

## gte::GVector::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 60 · prototype

```
void gte::GVector::MakeUnit(int d)
```

[Разбор связанной реализации](symbols-0643.md#sym-642520)

<a id="sym-642484"></a>

## gte::GVector::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 61 · prototype

```
GVector gte::GVector::Zero(int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-642485"></a>

## gte::GVector::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 62 · prototype

```
GVector gte::GVector::Unit(int size,int d)
```

Реализация для этой записи пока не установлена.

<a id="sym-642486"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 72 · prototype

```
GVector<Real> gte::operator +(GVector<Real> const & v)
```

[Разбор связанной реализации](symbols-0643.md#sym-642523)

Комментарий исходника

```
Unary operations.
```

<a id="sym-642487"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 75 · prototype

```
GVector<Real> gte::operator -(GVector<Real> const & v)
```

[Разбор связанной реализации](symbols-0643.md#sym-642524)

<a id="sym-642488"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 79 · prototype

```
GVector<Real> gte::operator +(GVector<Real> const & v0,GVector<Real> const & v1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642525)

Комментарий исходника

```
Linear-algebraic operations.
```

<a id="sym-642489"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 82 · prototype

```
GVector<Real> gte::operator -(GVector<Real> const & v0,GVector<Real> const & v1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642526)

<a id="sym-642490"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 85 · prototype

```
GVector<Real> gte::operator *(GVector<Real> const & v,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642527)

<a id="sym-642491"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 88 · prototype

```
GVector<Real> gte::operator *(Real scalar,GVector<Real> const & v)
```

[Разбор связанной реализации](symbols-0643.md#sym-642528)

<a id="sym-642492"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 91 · prototype

```
GVector<Real> gte::operator /(GVector<Real> const & v,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642529)

<a id="sym-642493"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 94 · prototype

```
GVector<Real> & gte::operator +=(GVector<Real> & v0,GVector<Real> const & v1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642530)

<a id="sym-642494"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 97 · prototype

```
GVector<Real> & gte::operator -=(GVector<Real> & v0,GVector<Real> const & v1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642531)

<a id="sym-642495"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 100 · prototype

```
GVector<Real> & gte::operator *=(GVector<Real> & v,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642532)

<a id="sym-642496"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 103 · prototype

```
GVector<Real> & gte::operator /=(GVector<Real> & v,Real scalar)
```

[Разбор связанной реализации](symbols-0643.md#sym-642533)

<a id="sym-642497"></a>

## gte::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 112 · prototype

```
Real gte::Dot(GVector<Real> const & v0,GVector<Real> const & v1)
```

[Разбор связанной реализации](symbols-0643.md#sym-642534)

Комментарий исходника

```
Geometric operations.  The functions with 'robust' set to 'false' use the
standard algorithm for normalizing a vector by computing the length as a
square root of the squared length and dividing by it.  The results can be
infinite (or NaN) if the length is zero.  When 'robust' is set to 'true',
the algorithm is designed to avoid floating-point overflow and sets the
normalized vector to zero when the length is zero.
```

<a id="sym-642498"></a>

## gte::Length

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 115 · prototype

```
Real gte::Length(GVector<Real> const & v,bool robust=false)
```

[Разбор связанной реализации](symbols-0643.md#sym-642535)

<a id="sym-642499"></a>

## gte::Normalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 118 · prototype

```
Real gte::Normalize(GVector<Real> & v,bool robust=false)
```

[Разбор связанной реализации](symbols-0643.md#sym-642536)

<a id="sym-642500"></a>

## gte::Orthonormalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 128 · prototype

```
Real gte::Orthonormalize(int numElements,GVector<Real> * v,bool robust=false)
```

[Разбор связанной реализации](symbols-0643.md#sym-642537)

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

<a id="sym-642501"></a>

## gte::ComputeExtremes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 134 · prototype

```
bool gte::ComputeExtremes(int numVectors,GVector<Real> const * v,GVector<Real> & vmin,GVector<Real> & vmax)
```

[Разбор связанной реализации](symbols-0643.md#sym-642538)

Комментарий исходника

```
Compute the axis-aligned bounding box of the vectors.  The return value is
'true' iff the inputs are valid, in which case vmin and vmax have valid
values.
```

<a id="sym-642502"></a>

## gte::HLift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 139 · prototype

```
GVector<Real> gte::HLift(GVector<Real> const & v,Real last)
```

[Разбор связанной реализации](symbols-0643.md#sym-642539)

Комментарий исходника

```
Lift n-tuple v to homogeneous (n+1)-tuple (v,last).
```

<a id="sym-642503"></a>

## gte::HProject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 143 · prototype

```
GVector<Real> gte::HProject(GVector<Real> const & v)
```

[Разбор связанной реализации](symbols-0643.md#sym-642540)

Комментарий исходника

```
Project homogeneous n-tuple v = (u,v[n-1]) to (n-1)-tuple u.
```

<a id="sym-642504"></a>

## gte::Lift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 149 · prototype

```
GVector<Real> gte::Lift(GVector<Real> const & v,int inject,Real value)
```

[Разбор связанной реализации](symbols-0643.md#sym-642541)

Комментарий исходника

```
Lift n-tuple v = (w0,w1) to (n+1)-tuple u = (w0,u[inject],w1).  By
inference, w0 is a (inject)-tuple [nonexistent when inject=0] and w1 is a
(n-inject)-tuple [nonexistent when inject=n].
```

<a id="sym-642505"></a>

## gte::Project

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 155 · prototype

```
GVector<Real> gte::Project(GVector<Real> const & v,int reject)
```

[Разбор связанной реализации](symbols-0643.md#sym-642542)

Комментарий исходника

```
Project n-tuple v = (w0,v[reject],w1) to (n-1)-tuple u = (w0,w1).  By
inference, w0 is a (reject)-tuple [nonexistent when reject=0] and w1 is a
(n-1-reject)-tuple [nonexistent when reject=n-1].
```

<a id="sym-642506"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 159 · function

```
gte::GVector::GVector()
```

AST · строки 159–162

```
160 Пустое тело функции.
```

<a id="sym-642507"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 165 · function

```
gte::GVector::GVector(int size)
```

Передаёт управление SetSize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает SetSize(size)
```

<a id="sym-642508"></a>

## gte::GVector::GVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 171 · function

```
gte::GVector::GVector(int size,int d)
```

AST · строки 171–175

```
173 Вызывает SetSize(size)
174 Вызывает MakeUnit(d)
```

<a id="sym-642509"></a>

## gte::GVector::SetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 178 · function

```
void gte::GVector::SetSize(int size)
```

AST · строки 178–187

```
180 Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
181   Вызывает LogAssert(size >= 0, "Mismatched size.")
183 Если (size > 0)
185   Вызывает mTuple.resize(size)
```

<a id="sym-642510"></a>

## gte::GVector::GetSize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 190 · function

```
int gte::GVector::GetSize() const
```

AST · строки 190–193

```
192 Возвращает static_cast<int>(mTuple.size())
```

<a id="sym-642511"></a>

## gte::GVector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 196 · function

```
Real const & gte::GVector::operator [](int i) const
```

Возвращает результат индексирования mTuple значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mTuple.

Границы Ctags · строки 196–199

```
198 Возвращает mTuple[i]
```

<a id="sym-642512"></a>

## gte::GVector::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 202 · function

```
Real & gte::GVector::operator [](int i)
```

Возвращает результат индексирования mTuple значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mTuple.

Границы Ctags · строки 202–205

```
204 Возвращает mTuple[i]
```

<a id="sym-642513"></a>

## gte::GVector::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 208 · function

```
bool gte::GVector::operator ==(GVector const & vec) const
```

Результат определяет оператор == для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 208–211

```
210 Возвращает mTuple == vec.mTuple
```

<a id="sym-642514"></a>

## gte::GVector::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 214 · function

```
bool gte::GVector::operator !=(GVector const & vec) const
```

Результат определяет оператор != для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 214–217

```
216 Возвращает mTuple != vec.mTuple
```

<a id="sym-642515"></a>

## gte::GVector::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 220 · function

```
bool gte::GVector::operator <(const GVector & vec) const
```

Результат определяет оператор < для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 220–223

```
222 Возвращает mTuple < vec.mTuple
```

<a id="sym-642516"></a>

## gte::GVector::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 226 · function

```
bool gte::GVector::operator <=(const GVector & vec) const
```

Результат определяет оператор <= для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 226–229

```
228 Возвращает mTuple <= vec.mTuple
```

<a id="sym-642517"></a>

## gte::GVector::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 232 · function

```
bool gte::GVector::operator >(const GVector & vec) const
```

Результат определяет оператор > для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 232–235

```
234 Возвращает mTuple > vec.mTuple
```

<a id="sym-642518"></a>

## gte::GVector::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 238 · function

```
bool gte::GVector::operator >=(const GVector & vec) const
```

Результат определяет оператор >= для левого операнда mTuple и правого операнда vec.mTuple.

AST · строки 238–241

```
240 Возвращает mTuple >= vec.mTuple
```

<a id="sym-642519"></a>

## gte::GVector::MakeZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 244 · function

```
void gte::GVector::MakeZero()
```

AST · строки 244–247

```
246 Вызывает std::fill(mTuple.begin(), mTuple.end(), (Real)0)
```

<a id="sym-642520"></a>

## gte::GVector::MakeUnit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 250 · function

```
void gte::GVector::MakeUnit(int d)
```

AST · строки 250–257

```
252 Вызывает std::fill(mTuple.begin(), mTuple.end(), (Real)0)
253 Если (0 <= d && d < (int)mTuple.size())
255   Записывает в mTuple[d] значение (Real)1
```

<a id="sym-642521"></a>

## gte::GVector::Zero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 260 · function

```
GVector<Real> gte::GVector::Zero(int size)
```

AST · строки 260–265

```
262 Объявляет — GVector<Real> v(size);
263 Вызывает v.MakeZero()
264 Возвращает v
```

<a id="sym-642522"></a>

## gte::GVector::Unit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 268 · function

```
GVector<Real> gte::GVector::Unit(int size,int d)
```

AST · строки 268–273

```
270 Объявляет — GVector<Real> v(size);
271 Вызывает v.MakeUnit(d)
272 Возвращает v
```

<a id="sym-642523"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 278 · function

```
GVector<Real> gte::operator +(GVector<Real> const & v)
```

AST · строки 278–281

```
280 Возвращает v
```

<a id="sym-642524"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 284 · function

```
GVector<Real> gte::operator -(GVector<Real> const & v)
```

AST · строки 284–292

```
286 Объявляет — GVector<Real> result(v.GetSize());
287 Цикл — for (int i = 0; i < v.GetSize(); ++i)
289   Записывает в result[i] значение -v[i]
291 Возвращает result
```

<a id="sym-642525"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 295 · function

```
GVector<Real> gte::operator +(GVector<Real> const & v0,GVector<Real> const & v1)
```

AST · строки 295–299

```
297 Объявляет — GVector<Real> result = v0;
298 Возвращает result += v1
```

<a id="sym-642526"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 302 · function

```
GVector<Real> gte::operator -(GVector<Real> const & v0,GVector<Real> const & v1)
```

AST · строки 302–306

```
304 Объявляет — GVector<Real> result = v0;
305 Возвращает result -= v1
```

<a id="sym-642527"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 309 · function

```
GVector<Real> gte::operator *(GVector<Real> const & v,Real scalar)
```

AST · строки 309–313

```
311 Объявляет — GVector<Real> result = v;
312 Возвращает result *= scalar
```

<a id="sym-642528"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 316 · function

```
GVector<Real> gte::operator *(Real scalar,GVector<Real> const & v)
```

AST · строки 316–320

```
318 Объявляет — GVector<Real> result = v;
319 Возвращает result *= scalar
```

<a id="sym-642529"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 323 · function

```
GVector<Real> gte::operator /(GVector<Real> const & v,Real scalar)
```

AST · строки 323–327

```
325 Объявляет — GVector<Real> result = v;
326 Возвращает result /= scalar
```

<a id="sym-642530"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 330 · function

```
GVector<Real> & gte::operator +=(GVector<Real> & v0,GVector<Real> const & v1)
```

Границы Ctags · строки 330–346

```
332 Если (v0.GetSize() == v1.GetSize())
334   Цикл — for (int i = 0; i < v0.GetSize(); ++i)
336     Обновляет v0[i] операцией += с v1[i]
339 Иначе
341   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
342     Вызывает LogError("Mismatched size.")
345 Возвращает v0
```

<a id="sym-642531"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 349 · function

```
GVector<Real> & gte::operator -=(GVector<Real> & v0,GVector<Real> const & v1)
```

Границы Ctags · строки 349–365

```
351 Если (v0.GetSize() == v1.GetSize())
353   Цикл — for (int i = 0; i < v0.GetSize(); ++i)
355     Обновляет v0[i] операцией -= с v1[i]
358 Иначе
360   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
361     Вызывает LogError("Mismatched size.")
364 Возвращает v0
```

<a id="sym-642532"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 368 · function

```
GVector<Real> & gte::operator *=(GVector<Real> & v,Real scalar)
```

Границы Ctags · строки 368–375

```
370 Цикл — for (int i = 0; i < v.GetSize(); ++i)
372   Обновляет v[i] операцией *= с scalar
374 Возвращает v
```

<a id="sym-642533"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 378 · function

```
GVector<Real> & gte::operator /=(GVector<Real> & v,Real scalar)
```

Границы Ctags · строки 378–396

```
380 Если (scalar != (Real)0)
382   Объявляет — Real invScalar = ((Real)1) / scalar;
383   Цикл — for (int i = 0; i < v.GetSize(); ++i)
385     Обновляет v[i] операцией *= с invScalar
388 Иначе
390   Цикл — for (int i = 0; i < v.GetSize(); ++i)
392     Записывает в v[i] значение (Real)0
395 Возвращает v
```

<a id="sym-642534"></a>

## gte::Dot

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 399 · function

```
Real gte::Dot(GVector<Real> const & v0,GVector<Real> const & v1)
```

AST · строки 399–417

```
401 Если (v0.GetSize() == v1.GetSize())
403   Объявляет — Real dot = v0[0] * v1[0];
404   Цикл — for (int i = 1; i < v0.GetSize(); ++i)
406     Обновляет dot операцией += с v0[i] * v1[i]
408   Возвращает dot
410 Иначе
412   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
413     Вызывает LogError("Mismatched size.")
415   Возвращает (Real)0
```

<a id="sym-642535"></a>

## gte::Length

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 420 · function

```
Real gte::Length(GVector<Real> const & v,bool robust)
```

AST · строки 420–450

```
422 Если (robust)
424   Объявляет — Real maxAbsComp = std::abs(v[0]);
425   Цикл — for (int i = 1; i < v.GetSize(); ++i)
427     Объявляет — Real absComp = std::abs(v[i]);
428     Если (absComp > maxAbsComp)
430       Записывает в maxAbsComp значение absComp
434   Объявляет — Real length;
435   Если (maxAbsComp > (Real)0)
437     Объявляет — GVector<Real> scaled = v / maxAbsComp;
438     Записывает в length значение maxAbsComp * std::sqrt(Dot(scaled, scaled))
440   Иначе
442     Записывает в length значение (Real)0
444   Возвращает length
446 Иначе
448   Возвращает std::sqrt(Dot(v, v))
```

<a id="sym-642536"></a>

## gte::Normalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 453 · function

```
Real gte::Normalize(GVector<Real> & v,bool robust)
```

AST · строки 453–501

```
455 Если (robust)
457   Объявляет — Real maxAbsComp = std::abs(v[0]);
458   Цикл — for (int i = 1; i < v.GetSize(); ++i)
460     Объявляет — Real absComp = std::abs(v[i]);
461     Если (absComp > maxAbsComp)
463       Записывает в maxAbsComp значение absComp
467   Объявляет — Real length;
468   Если (maxAbsComp > (Real)0)
470     Обновляет v операцией /= с maxAbsComp
471     Записывает в length значение std::sqrt(Dot(v, v))
472     Обновляет v операцией /= с length
473     Обновляет length операцией *= с maxAbsComp
475   Иначе
477     Записывает в length значение (Real)0
478     Цикл — for (int i = 0; i < v.GetSize(); ++i)
480       Записывает в v[i] значение (Real)0
483   Возвращает length
485 Иначе
487   Объявляет — Real length = std::sqrt(Dot(v, v));
488   Если (length > (Real)0)
490     Обновляет v операцией /= с length
492   Иначе
494     Цикл — for (int i = 0; i < v.GetSize(); ++i)
496       Записывает в v[i] значение (Real)0
499   Возвращает length
```

<a id="sym-642537"></a>

## gte::Orthonormalize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 504 · function

```
Real gte::Orthonormalize(int numInputs,GVector<Real> * v,bool robust)
```

AST · строки 504–533

```
506 Если (v && 1 <= numInputs && numInputs <= v[0].GetSize())
508   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
509     Цикл — for (int i = 1; i < numInputs; ++i)
511       Вызывает LogAssert(v[0].GetSize() == v[i].GetSize(), "Mismatched size.")
514   Объявляет — Real minLength = Normalize(v[0], robust);
515   Цикл — for (int i = 1; i < numInputs; ++i)
517     Цикл — for (int j = 0; j < i; ++j)
519       Объявляет — Real dot = Dot(v[i], v[j]);
520       Обновляет v[i] операцией -= с v[j] * dot
522     Объявляет — Real length = Normalize(v[i], robust);
523     Если (length < minLength)
525       Записывает в minLength значение length
528   Возвращает minLength
531 Вызывает LogError("Invalid input.")
532 Возвращает (Real)0
```

<a id="sym-642538"></a>

## gte::ComputeExtremes

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 536 · function

```
bool gte::ComputeExtremes(int numVectors,GVector<Real> const * v,GVector<Real> & vmin,GVector<Real> & vmax)
```

AST · строки 536–570

```
539 Если (v && numVectors > 0)
541   Ветка препроцессора — #if defined(GTE_ASSERT_ON_GVECTOR_SIZE_MISMATCH)
542     Цикл — for (int i = 1; i < numVectors; ++i)
544       Вызывает LogAssert(v[0].GetSize() == v[i].GetSize(), "Mismatched size.")
547   Объявляет — int const size = v[0].GetSize();
548   Записывает в vmin значение v[0]
549   Записывает в vmax значение vmin
550   Цикл — for (int j = 1; j < numVectors; ++j)
552     Объявляет — GVector<Real> const& vec = v[j];
553     Цикл — for (int i = 0; i < size; ++i)
555       Если (vec[i] < vmin[i])
557         Записывает в vmin[i] значение vec[i]
559       Иначе
559         Если (vec[i] > vmax[i])
561           Записывает в vmax[i] значение vec[i]
565   Возвращает true
568 Вызывает LogError("Invalid input.")
569 Возвращает false
```

<a id="sym-642539"></a>

## gte::HLift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 573 · function

```
GVector<Real> gte::HLift(GVector<Real> const & v,Real last)
```

AST · строки 573–583

```
575 Объявляет — int const size = v.GetSize();
576 Объявляет — GVector<Real> result(size + 1);
577 Цикл — for (int i = 0; i < size; ++i)
579   Записывает в result[i] значение v[i]
581 Записывает в result[size] значение last
582 Возвращает result
```

<a id="sym-642540"></a>

## gte::HProject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 586 · function

```
GVector<Real> gte::HProject(GVector<Real> const & v)
```

AST · строки 586–602

```
588 Объявляет — int const size = v.GetSize();
589 Если (size > 1)
591   Объявляет — GVector<Real> result(size - 1);
592   Цикл — for (int i = 0; i < size - 1; ++i)
594     Записывает в result[i] значение v[i]
596   Возвращает result
598 Иначе
600   Возвращает GVector<Real>()
```

<a id="sym-642541"></a>

## gte::Lift

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 605 · function

```
GVector<Real> gte::Lift(GVector<Real> const & v,int inject,Real value)
```

AST · строки 605–621

```
607 Объявляет — int const size = v.GetSize();
608 Объявляет — GVector<Real> result(size + 1);
609 Объявляет — int i;
610 Цикл — for (i = 0; i < inject; ++i)
612   Записывает в result[i] значение v[i]
614 Записывает в result[i] значение value
615 Объявляет — int j = i;
616 Цикл — for (++j; i < size; ++i, ++j)
618   Записывает в result[j] значение v[i]
620 Возвращает result
```

<a id="sym-642542"></a>

## gte::Project

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGVector.h, строка 624 · function

```
GVector<Real> gte::Project(GVector<Real> const & v,int reject)
```

AST · строки 624–644

```
626 Объявляет — int const size = v.GetSize();
627 Если (size > 1)
629   Объявляет — GVector<Real> result(size - 1);
630   Цикл — for (int i = 0, j = 0; i < size - 1; ++i, ++j)
632     Если (j == reject)
634       Операция — ++j
636     Записывает в result[i] значение v[j]
638   Возвращает result
640 Иначе
642   Возвращает GVector<Real>()
```

<a id="sym-642543"></a>

## gte::GaussNewtonMinimizer::GaussNewtonMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 86 · function

```
gte::GaussNewtonMinimizer::GaussNewtonMinimizer(int numPDimensions,int numFDimensions,FFunction const & inFFunction,JFunction const & inJFunction)
```

AST · строки 86–101

```
88 Инициализирует — : mNumPDimensions(numPDimensions), mNumFDimensions(numFDimensions), mFFunction(inFFunction), mJFunction(inJFunction), mF(mNumFDimensions), mJ(mNumFDimensions, mNumPDimensions), mJTJ(mNumPDimensions, mNumPDimensions), mNegJTF(mNumPDimensions), mDecomposer(mNumPDimensions), mUseJFunction(true)
100 Вызывает LogAssert(mNumPDimensions > 0 && mNumFDimensions > 0, "Invalid dimensions.")
```

<a id="sym-642544"></a>

## gte::GaussNewtonMinimizer::GaussNewtonMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 104 · function

```
gte::GaussNewtonMinimizer::GaussNewtonMinimizer(int numPDimensions,int numFDimensions,FFunction const & inFFunction,JPlusFunction const & inJPlusFunction)
```

AST · строки 104–119

```
106 Инициализирует — : mNumPDimensions(numPDimensions), mNumFDimensions(numFDimensions), mFFunction(inFFunction), mJPlusFunction(inJPlusFunction), mF(mNumFDimensions), mJ(mNumFDimensions, mNumPDimensions), mJTJ(mNumPDimensions, mNumPDimensions), mNegJTF(mNumPDimensions), mDecomposer(mNumPDimensions), mUseJFunction(false)
118 Вызывает LogAssert(mNumPDimensions > 0 && mNumFDimensions > 0, "Invalid dimensions.")
```

<a id="sym-642545"></a>

## gte::GaussNewtonMinimizer::GaussNewtonMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 122 · prototype

```
gte::GaussNewtonMinimizer::GaussNewtonMinimizer(GaussNewtonMinimizer const &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-642546"></a>

## gte::GaussNewtonMinimizer::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 123 · prototype

```
GaussNewtonMinimizer & gte::GaussNewtonMinimizer::operator =(GaussNewtonMinimizer const &)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-642547"></a>

## gte::GaussNewtonMinimizer::GaussNewtonMinimizer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 124 · prototype

```
gte::GaussNewtonMinimizer::GaussNewtonMinimizer(GaussNewtonMinimizer &&)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-642548"></a>

## gte::GaussNewtonMinimizer::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 125 · prototype

```
GaussNewtonMinimizer & gte::GaussNewtonMinimizer::operator =(GaussNewtonMinimizer &&)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-642549"></a>

## gte::GaussNewtonMinimizer::GetNumPDimensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 127 · function

```
int gte::GaussNewtonMinimizer::GetNumPDimensions() const
```

AST · строки 127–127

```
127 Возвращает mNumPDimensions
```

<a id="sym-642550"></a>

## gte::GaussNewtonMinimizer::GetNumFDimensions

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 128 · function

```
int gte::GaussNewtonMinimizer::GetNumFDimensions() const
```

AST · строки 128–128

```
128 Возвращает mNumFDimensions
```

<a id="sym-642551"></a>

## gte::GaussNewtonMinimizer::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 140 · function

```
Result gte::GaussNewtonMinimizer::operator ()(DVector const & p0,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance)
```

AST · строки 140–196

```
143 Объявляет — Result result;
144 Записывает в result.minLocation значение p0
145 Записывает в result.minError значение std::numeric_limits<Real>::max()
146 Записывает в result.minErrorDifference значение std::numeric_limits<Real>::max()
147 Записывает в result.minUpdateLength значение (Real)0
148 Записывает в result.numIterations значение 0
149 Записывает в result.converged значение false
152 Записывает в updateLengthTolerance значение std::max(updateLengthTolerance, (Real)0)
153 Записывает в errorDifferenceTolerance значение std::max(errorDifferenceTolerance, (Real)0)
156 Вызывает mFFunction(p0, mF)
157 Записывает в result.minError значение Dot(mF, mF)
160 Объявляет — auto pCurrent = p0;
161 Цикл — for (result.numIterations = 1; result.numIterations <= maxIterations; ++result.numIterations)
163   Вызывает ComputeLinearSystemInputs(pCurrent)
164   Если (!mDecomposer.Factor(mJTJ))
170     Возвращает result
172   Вызывает mDecomposer.SolveLower(mJTJ, mNegJTF)
173   Вызывает mDecomposer.SolveUpper(mJTJ, mNegJTF)
175   Объявляет — auto pNext = pCurrent + mNegJTF;
176   Вызывает mFFunction(pNext, mF)
177   Объявляет — Real error = Dot(mF, mF);
178   Если (error < result.minError)
180     Записывает в result.minErrorDifference значение result.minError - error
181     Записывает в result.minUpdateLength значение Length(mNegJTF)
182     Записывает в result.minLocation значение pNext
183     Записывает в result.minError значение error
184     Если (result.minErrorDifference <= errorDifferenceTolerance || result.minUpdateLength <= updateLengthTolerance)
187       Записывает в result.converged значение true
188       Возвращает result
192   Записывает в pCurrent значение pNext
195 Возвращает result
```

<a id="sym-642552"></a>

## gte::GaussNewtonMinimizer::ComputeLinearSystemInputs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussNewtonMinimizer.h, строка 199 · function

```
void gte::GaussNewtonMinimizer::ComputeLinearSystemInputs(DVector const & pCurrent)
```

AST · строки 199–211

```
201 Если (mUseJFunction)
203   Вызывает mJFunction(pCurrent, mJ)
204   Записывает в mJTJ значение MultiplyATB(mJ, mJ)
205   Записывает в mNegJTF значение -(mF * mJ)
207 Иначе
209   Вызывает mJPlusFunction(pCurrent, mJTJ, mNegJTF)
```

<a id="sym-642553"></a>

## gte::GaussianElimination::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussianElimination.h, строка 34 · prototype

```
bool gte::GaussianElimination::operator ()(int numRows,Real const * M,Real * inverseM,Real & determinant,Real const * B,Real * X,Real const * C,int numCols,Real * Y) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642555)

<a id="sym-642554"></a>

## gte::GaussianElimination::Set

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussianElimination.h, строка 45 · prototype

```
void gte::GaussianElimination::Set(int numElements,Real const * source,Real * target) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642556)

Комментарий исходника

```
Support for copying source to target or to set target to zero.  If
source is nullptr, then target is set to zero; otherwise source is
copied to target.  This function hides the type traits used to
determine whether Real is native floating-point or otherwise (such
as BSNumber or BSRational).
```

<a id="sym-642555"></a>

## gte::GaussianElimination::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussianElimination.h, строка 50 · function

```
bool gte::GaussianElimination::operator ()(int numRows,Real const * M,Real * inverseM,Real & determinant,Real const * B,Real * X,Real const * C,int numCols,Real * Y) const
```

AST · строки 50–248

```
54 Если (numRows <= 0 || !M || ((B != nullptr) != (X != nullptr)) || ((C != nullptr) != (Y != nullptr)) || (C != nullptr && numCols < 1))
59   Вызывает LogError("Invalid input.")
60   Возвращает false
63 Объявляет — int numElements = numRows * numRows;
64 Объявляет — bool wantInverse = (inverseM != nullptr);
65 Объявляет — std::vector<Real> localInverseM;
66 Если (!wantInverse)
68   Вызывает localInverseM.resize(numElements)
69   Записывает в inverseM значение localInverseM.data()
71 Вызывает Set(numElements, M, inverseM)
73 Если (B)
75   Вызывает Set(numRows, B, X)
78 Если (C)
80   Вызывает Set(numRows * numCols, C, Y)
83 Ветка препроцессора — #if defined(GTE_USE_ROW_MAJOR)
84   Объявляет — LexicoArray2<true, Real> matInvM(numRows, numRows, inverseM);
85   Объявляет — LexicoArray2<true, Real> matY(numRows, numCols, Y);
86   Ветка препроцессора — #else
87     Объявляет — LexicoArray2<false, Real> matInvM(numRows, numRows, inverseM);
88     Объявляет — LexicoArray2<false, Real> matY(numRows, numCols, Y);
91 Объявляет — std::vector<int> colIndex(numRows), rowIndex(numRows), pivoted(numRows);
92 Вызывает std::fill(pivoted.begin(), pivoted.end(), 0)
94 Объявляет — Real const zero = (Real)0;
95 Объявляет — Real const one = (Real)1;
96 Объявляет — bool odd = false;
97 Записывает в determinant значение one
100 Объявляет — int i1, i2, row = 0, col = 0;
101 Цикл — for (int i0 = 0; i0 < numRows; ++i0)
104   Объявляет — Real maxValue = zero;
105   Цикл — for (i1 = 0; i1 < numRows; ++i1)
107     Если (!pivoted[i1])
109       Цикл — for (i2 = 0; i2 < numRows; ++i2)
111         Если (!pivoted[i2])
113           Объявляет — Real absValue = std::abs(matInvM(i1, i2));
114           Если (absValue > maxValue)
116             Записывает в maxValue значение absValue
117             Записывает в row значение i1
118             Записывает в col значение i2
125   Если (maxValue == zero)
128     Если (wantInverse)
130       Вызывает Set(numElements, nullptr, inverseM)
132     Записывает в determinant значение zero
134     Если (B)
136       Вызывает Set(numRows, nullptr, X)
139     Если (C)
141       Вызывает Set(numRows * numCols, nullptr, Y)
143     Возвращает false
146   Записывает в pivoted[col] значение true
149   Если (row != col)
151     Записывает в odd значение !odd
152     Цикл — for (int i = 0; i < numRows; ++i)
154       Вызывает std::swap(matInvM(row, i), matInvM(col, i))
157     Если (B)
159       Вызывает std::swap(X[row], X[col])
162     Если (C)
164       Цикл — for (int i = 0; i < numCols; ++i)
166         Вызывает std::swap(matY(row, i), matY(col, i))
172   Записывает в rowIndex[i0] значение row
173   Записывает в colIndex[i0] значение col
176   Объявляет — Real diagonal = matInvM(col, col);
177   Обновляет determinant операцией *= с diagonal
178   Объявляет — Real inv = one / diagonal;
179   Записывает в matInvM(col, col) значение one
180   Цикл — for (i2 = 0; i2 < numRows; ++i2)
182     Обновляет matInvM(col, i2) операцией *= с inv
185   Если (B)
187     Обновляет X[col] операцией *= с inv
190   Если (C)
192     Цикл — for (i2 = 0; i2 < numCols; ++i2)
194       Обновляет matY(col, i2) операцией *= с inv
199   Цикл — for (i1 = 0; i1 < numRows; ++i1)
201     Если (i1 != col)
203       Объявляет — Real save = matInvM(i1, col);
204       Записывает в matInvM(i1, col) значение zero
205       Цикл — for (i2 = 0; i2 < numRows; ++i2)
207         Обновляет matInvM(i1, i2) операцией -= с matInvM(col, i2) * save
210       Если (B)
212         Обновляет X[i1] операцией -= с X[col] * save
215       Если (C)
217         Цикл — for (i2 = 0; i2 < numCols; ++i2)
219           Обновляет matY(i1, i2) операцией -= с matY(col, i2) * save
226 Если (wantInverse)
229   Цикл — for (i1 = numRows - 1; i1 >= 0; --i1)
231     Если (rowIndex[i1] != colIndex[i1])
233       Цикл — for (i2 = 0; i2 < numRows; ++i2)
235         Вызывает std::swap(matInvM(i2, rowIndex[i1]), matInvM(i2, colIndex[i1]))
242 Если (odd)
244   Записывает в determinant значение -determinant
247 Возвращает true
```

<a id="sym-642556"></a>

## gte::GaussianElimination::Set

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteGaussianElimination.h, строка 251 · function

```
void gte::GaussianElimination::Set(int numElements,Real const * source,Real * target) const
```

AST · строки 251–287

```
254 Если (std::is_floating_point<Real>() == std::true_type())
257   Объявляет — size_t numBytes = numElements * sizeof(Real);
258   Если (source)
260     Вызывает Memcpy(target, source, numBytes)
262   Иначе
264     Вызывает memset(target, 0, numBytes)
267 Иначе
271   Если (source)
273     Цикл — for (int i = 0; i < numElements; ++i)
275       Записывает в target[i] значение source[i]
278   Иначе
280     Объявляет — Real const zero = (Real)0;
281     Цикл — for (int i = 0; i < numElements; ++i)
283       Записывает в target[i] значение zero
```

<a id="sym-642557"></a>

## gte::Halfspace::Halfspace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 25 · prototype

```
gte::Halfspace::Halfspace()
```

[Разбор связанной реализации](symbols-0643.md#sym-642565)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the normal
to (0,...,0,1) and the constant to zero (halfspace x[N-1] >= 0).
```

<a id="sym-642558"></a>

## gte::Halfspace::Halfspace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 28 · prototype

```
gte::Halfspace::Halfspace(Vector<N,Real> const & inNormal,Real inConstant)
```

[Разбор связанной реализации](symbols-0643.md#sym-642566)

Комментарий исходника

```
Specify N and c directly.
```

<a id="sym-642559"></a>

## gte::Halfspace::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 36 · prototype

```
bool gte::Halfspace::operator ==(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642567)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642560"></a>

## gte::Halfspace::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 37 · prototype

```
bool gte::Halfspace::operator !=(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642568)

<a id="sym-642561"></a>

## gte::Halfspace::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 38 · prototype

```
bool gte::Halfspace::operator <(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642569)

<a id="sym-642562"></a>

## gte::Halfspace::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 39 · prototype

```
bool gte::Halfspace::operator <=(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642570)

<a id="sym-642563"></a>

## gte::Halfspace::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 40 · prototype

```
bool gte::Halfspace::operator >(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642571)

<a id="sym-642564"></a>

## gte::Halfspace::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 41 · prototype

```
bool gte::Halfspace::operator >=(Halfspace const & halfspace) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642572)

<a id="sym-642565"></a>

## gte::Halfspace::Halfspace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 50 · function

```
gte::Halfspace::Halfspace()
```

AST · строки 50–55

```
51 Инициализирует — : constant((Real)0)
54 Вызывает normal.MakeUnit(N - 1)
```

<a id="sym-642566"></a>

## gte::Halfspace::Halfspace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 58 · function

```
gte::Halfspace::Halfspace(Vector<N,Real> const & inNormal,Real inConstant)
```

AST · строки 58–64

```
60 Инициализирует — : normal(inNormal), constant(inConstant)
63 Пустое тело функции.
```

<a id="sym-642567"></a>

## gte::Halfspace::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 67 · function

```
bool gte::Halfspace::operator ==(Halfspace const & halfspace) const
```

AST · строки 67–70

```
69 Возвращает normal == halfspace.normal && constant == halfspace.constant
```

<a id="sym-642568"></a>

## gte::Halfspace::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 73 · function

```
bool gte::Halfspace::operator !=(Halfspace const & halfspace) const
```

AST · строки 73–76

```
75 Возвращает !operator==(halfspace)
```

<a id="sym-642569"></a>

## gte::Halfspace::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 79 · function

```
bool gte::Halfspace::operator <(Halfspace const & halfspace) const
```

AST · строки 79–92

```
81 Если (normal < halfspace.normal)
83   Возвращает true
86 Если (normal > halfspace.normal)
88   Возвращает false
91 Возвращает constant < halfspace.constant
```

<a id="sym-642570"></a>

## gte::Halfspace::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 95 · function

```
bool gte::Halfspace::operator <=(Halfspace const & halfspace) const
```

AST · строки 95–98

```
97 Возвращает operator<(halfspace) || operator==(halfspace)
```

<a id="sym-642571"></a>

## gte::Halfspace::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 101 · function

```
bool gte::Halfspace::operator >(Halfspace const & halfspace) const
```

AST · строки 101–104

```
103 Возвращает !operator<=(halfspace)
```

<a id="sym-642572"></a>

## gte::Halfspace::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHalfspace.h, строка 107 · function

```
bool gte::Halfspace::operator >=(Halfspace const & halfspace) const
```

AST · строки 107–110

```
109 Возвращает !operator<(halfspace)
```

<a id="sym-642573"></a>

## gte::Hyperellipsoid::Hyperellipsoid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 53 · prototype

```
gte::Hyperellipsoid::Hyperellipsoid()
```

[Разбор связанной реализации](symbols-0643.md#sym-642589)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the center
to Vector<N,Real>::Zero(), the axes to Vector<N,Real>::Unit(d), and all
extents to 1.
```

<a id="sym-642574"></a>

## gte::Hyperellipsoid::Hyperellipsoid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 54 · prototype

```
gte::Hyperellipsoid::Hyperellipsoid(Vector<N,Real> const & inCenter,std::array<Vector<N,Real>,N> const inAxis,Vector<N,Real> const & inExtent)
```

[Разбор связанной реализации](symbols-0643.md#sym-642590)

<a id="sym-642575"></a>

## gte::Hyperellipsoid::GetM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 59 · prototype

```
void gte::Hyperellipsoid::GetM(Matrix<N,N,Real> & M) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642591)

Комментарий исходника

```
Compute M = sum_{d=0}^{N-1} U[d]*U[d]^T/e[d]^2.
```

<a id="sym-642576"></a>

## gte::Hyperellipsoid::GetMInverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 62 · prototype

```
void gte::Hyperellipsoid::GetMInverse(Matrix<N,N,Real> & MInverse) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642592)

Комментарий исходника

```
Compute M^{-1} = sum_{d=0}^{N-1} U[d]*U[d]^T*e[d]^2.
```

<a id="sym-642577"></a>

## gte::Hyperellipsoid::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 66 · prototype

```
void gte::Hyperellipsoid::ToCoefficients(std::array<Real,(N+1)* (N+2)/2> & coeff) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642593)

Комментарий исходника

```
Construct the coefficients in the quadratic equation that represents
the hyperellipsoid.
```

<a id="sym-642578"></a>

## gte::Hyperellipsoid::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 67 · prototype

```
void gte::Hyperellipsoid::ToCoefficients(Matrix<N,N,Real> & A,Vector<N,Real> & B,Real & C) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642594)

<a id="sym-642579"></a>

## gte::Hyperellipsoid::FromCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 74 · prototype

```
bool gte::Hyperellipsoid::FromCoefficients(std::array<Real,(N+1)* (N+2)/2> const & coeff)
```

[Разбор связанной реализации](symbols-0643.md#sym-642595)

Комментарий исходника

```
Construct C, U[i], and e[i] from the equation.  The return value is
'true' if and only if the input coefficients represent a
hyperellipsoid.  If the function returns 'false', the hyperellipsoid
data members are undefined.
```

<a id="sym-642580"></a>

## gte::Hyperellipsoid::FromCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 75 · prototype

```
bool gte::Hyperellipsoid::FromCoefficients(Matrix<N,N,Real> const & A,Vector<N,Real> const & B,Real C)
```

[Разбор связанной реализации](symbols-0643.md#sym-642596)

<a id="sym-642581"></a>

## gte::Hyperellipsoid::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 84 · prototype

```
void gte::Hyperellipsoid::Convert(std::array<Real,(N+1)* (N+2)/2> const & coeff,Matrix<N,N,Real> & A,Vector<N,Real> & B,Real & C)
```

[Разбор связанной реализации](symbols-0643.md#sym-642597)

<a id="sym-642582"></a>

## gte::Hyperellipsoid::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 87 · prototype

```
void gte::Hyperellipsoid::Convert(Matrix<N,N,Real> const & A,Vector<N,Real> const & B,Real C,std::array<Real,(N+1)* (N+2)/2> & coeff)
```

[Разбор связанной реализации](symbols-0643.md#sym-642598)

<a id="sym-642583"></a>

## gte::Hyperellipsoid::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 92 · prototype

```
bool gte::Hyperellipsoid::operator ==(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642599)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642584"></a>

## gte::Hyperellipsoid::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 93 · prototype

```
bool gte::Hyperellipsoid::operator !=(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642600)

<a id="sym-642585"></a>

## gte::Hyperellipsoid::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 94 · prototype

```
bool gte::Hyperellipsoid::operator <(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642601)

<a id="sym-642586"></a>

## gte::Hyperellipsoid::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 95 · prototype

```
bool gte::Hyperellipsoid::operator <=(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642602)

<a id="sym-642587"></a>

## gte::Hyperellipsoid::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 96 · prototype

```
bool gte::Hyperellipsoid::operator >(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642603)

<a id="sym-642588"></a>

## gte::Hyperellipsoid::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 97 · prototype

```
bool gte::Hyperellipsoid::operator >=(Hyperellipsoid const & hyperellipsoid) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642604)

<a id="sym-642589"></a>

## gte::Hyperellipsoid::Hyperellipsoid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 109 · function

```
gte::Hyperellipsoid::Hyperellipsoid()
```

AST · строки 109–117

```
111 Вызывает center.MakeZero()
112 Цикл — for (int d = 0; d < N; ++d)
114   Вызывает axis[d].MakeUnit(d)
115   Записывает в extent[d] значение (Real)1
```

<a id="sym-642590"></a>

## gte::Hyperellipsoid::Hyperellipsoid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 120 · function

```
gte::Hyperellipsoid::Hyperellipsoid(Vector<N,Real> const & inCenter,std::array<Vector<N,Real>,N> const inAxis,Vector<N,Real> const & inExtent)
```

AST · строки 120–128

```
123 Инициализирует — : center(inCenter), axis(inAxis), extent(inExtent)
127 Пустое тело функции.
```

<a id="sym-642591"></a>

## gte::Hyperellipsoid::GetM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 131 · function

```
void gte::Hyperellipsoid::GetM(Matrix<N,N,Real> & M) const
```

AST · строки 131–139

```
133 Вызывает M.MakeZero()
134 Цикл — for (int d = 0; d < N; ++d)
136   Объявляет — Vector<N, Real> ratio = axis[d] / extent[d];
137   Обновляет M операцией += с OuterProduct<N, N, Real>(ratio, ratio)
```

<a id="sym-642592"></a>

## gte::Hyperellipsoid::GetMInverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 142 · function

```
void gte::Hyperellipsoid::GetMInverse(Matrix<N,N,Real> & MInverse) const
```

AST · строки 142–150

```
144 Вызывает MInverse.MakeZero()
145 Цикл — for (int d = 0; d < N; ++d)
147   Объявляет — Vector<N, Real> product = axis[d] * extent[d];
148   Обновляет MInverse операцией += с OuterProduct<N, N, Real>(product, product)
```

<a id="sym-642593"></a>

## gte::Hyperellipsoid::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 153 · function

```
void gte::Hyperellipsoid::ToCoefficients(std::array<Real,(N+1)* (N+2)/2> & coeff) const
```

AST · строки 153–190

```
156 Объявляет — int const numCoefficients = (N + 1)*(N + 2) / 2;
157 Объявляет — Matrix<N, N, Real> A;
158 Объявляет — Vector<N, Real> B;
159 Объявляет — Real C;
160 Вызывает ToCoefficients(A, B, C)
161 Вызывает Convert(A, B, C, coeff)
164 Объявляет — int quadIndex = numCoefficients - 1;
165 Объявляет — int maxIndex = quadIndex;
166 Объявляет — Real maxValue = std::abs(coeff[quadIndex]);
167 Цикл — for (int d = 2; d < N; ++d)
169   Обновляет quadIndex операцией -= с d
170   Объявляет — Real absValue = std::abs(coeff[quadIndex]);
171   Если (absValue > maxValue)
173     Записывает в maxIndex значение quadIndex
174     Записывает в maxValue значение absValue
178 Объявляет — Real invMaxValue = ((Real)1) / maxValue;
179 Цикл — for (int i = 0; i < numCoefficients; ++i)
181   Если (i != maxIndex)
183     Обновляет coeff[i] операцией *= с invMaxValue
185   Иначе
187     Записывает в coeff[i] значение (Real)1
```

<a id="sym-642594"></a>

## gte::Hyperellipsoid::ToCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 193 · function

```
void gte::Hyperellipsoid::ToCoefficients(Matrix<N,N,Real> & A,Vector<N,Real> & B,Real & C) const
```

AST · строки 193–200

```
196 Вызывает GetM(A)
197 Объявляет — Vector<N, Real> product = A * center;
198 Записывает в B значение ((Real)-2) * product
199 Записывает в C значение Dot(center, product) - (Real)1
```

<a id="sym-642595"></a>

## gte::Hyperellipsoid::FromCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 203 · function

```
bool gte::Hyperellipsoid::FromCoefficients(std::array<Real,(N+1)* (N+2)/2> const & coeff)
```

AST · строки 203–211

```
206 Объявляет — Matrix<N, N, Real> A;
207 Объявляет — Vector<N, Real> B;
208 Объявляет — Real C;
209 Вызывает Convert(coeff, A, B, C)
210 Возвращает FromCoefficients(A, B, C)
```

<a id="sym-642596"></a>

## gte::Hyperellipsoid::FromCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 214 · function

```
bool gte::Hyperellipsoid::FromCoefficients(Matrix<N,N,Real> const & A,Vector<N,Real> const & B,Real C)
```

AST · строки 214–265

```
218 Объявляет — bool invertible;
219 Объявляет — Matrix<N, N, Real> invA = Inverse(A, &invertible);
220 Если (!invertible)
222   Возвращает false
225 Записывает в center значение ((Real)-0.5) * (invA * B)
228 Объявляет — Real rightSide = -((Real)0.5) * Dot(center, B) - C;
229 Если (rightSide == (Real)0)
231   Возвращает false
235 Объявляет — Real invRightSide = ((Real)1) / rightSide;
236 Объявляет — Matrix<N, N, Real> M = invRightSide * A;
241 Объявляет — SymmetricEigensolver<Real> es(N, 32);
242 Объявляет — Matrix<N, N, Real> rotation;
243 Объявляет — std::array<Real, N> diagonal;
244 Вызывает es.Solve(&M[0], +1)
245 Вызывает es.GetEigenvalues(&diagonal[0])
246 Вызывает es.GetEigenvectors(&rotation[0])
247 Если (es.GetEigenvectorMatrixType() == 0)
249   Объявляет — auto negLast = -rotation.GetCol(N - 1);
250   Вызывает rotation.SetCol(N - 1, negLast)
253 Цикл — for (int d = 0; d < N; ++d)
255   Если (diagonal[d] <= (Real)0)
257     Возвращает false
260   Записывает в extent[d] значение ((Real)1) / std::sqrt(diagonal[d])
261   Записывает в axis[d] значение rotation.GetCol(d)
264 Возвращает true
```

<a id="sym-642597"></a>

## gte::Hyperellipsoid::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 268 · function

```
void gte::Hyperellipsoid::Convert(std::array<Real,(N+1)* (N+2)/2> const & coeff,Matrix<N,N,Real> & A,Vector<N,Real> & B,Real & C)
```

AST · строки 268–294

```
272 Объявляет — int i = 0;
273 Записывает в C значение coeff[i++]
275 Цикл — for (int j = 0; j < N; ++j)
277   Записывает в B[j] значение coeff[i++]
280 Цикл — for (int r = 0; r < N; ++r)
282   Цикл — for (int c = 0; c < r; ++c)
284     Записывает в A(r, c) значение A(c, r)
287   Записывает в A(r, r) значение coeff[i++]
289   Цикл — for (int c = r + 1; c < N; ++c)
291     Записывает в A(r, c) значение coeff[i++] * (Real)0.5
```

<a id="sym-642598"></a>

## gte::Hyperellipsoid::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 297 · function

```
void gte::Hyperellipsoid::Convert(Matrix<N,N,Real> const & A,Vector<N,Real> const & B,Real C,std::array<Real,(N+1)* (N+2)/2> & coeff)
```

AST · строки 297–317

```
301 Объявляет — int i = 0;
302 Записывает в coeff[i++] значение C
304 Цикл — for (int j = 0; j < N; ++j)
306   Записывает в coeff[i++] значение B[j]
309 Цикл — for (int r = 0; r < N; ++r)
311   Записывает в coeff[i++] значение A(r, r)
312   Цикл — for (int c = r + 1; c < N; ++c)
314     Записывает в coeff[i++] значение A(r, c) * (Real)2
```

<a id="sym-642599"></a>

## gte::Hyperellipsoid::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 320 · function

```
bool gte::Hyperellipsoid::operator ==(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 320–325

```
323 Возвращает center == hyperellipsoid.center && axis == hyperellipsoid.axis && extent == hyperellipsoid.extent
```

<a id="sym-642600"></a>

## gte::Hyperellipsoid::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 328 · function

```
bool gte::Hyperellipsoid::operator !=(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 328–332

```
331 Возвращает !operator==(hyperellipsoid)
```

<a id="sym-642601"></a>

## gte::Hyperellipsoid::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 335 · function

```
bool gte::Hyperellipsoid::operator <(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 335–359

```
338 Если (center < hyperellipsoid.center)
340   Возвращает true
343 Если (center > hyperellipsoid.center)
345   Возвращает false
348 Если (axis < hyperellipsoid.axis)
350   Возвращает true
353 Если (axis > hyperellipsoid.axis)
355   Возвращает false
358 Возвращает extent < hyperellipsoid.extent
```

<a id="sym-642602"></a>

## gte::Hyperellipsoid::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 362 · function

```
bool gte::Hyperellipsoid::operator <=(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 362–366

```
365 Возвращает operator<(hyperellipsoid) || operator==(hyperellipsoid)
```

<a id="sym-642603"></a>

## gte::Hyperellipsoid::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 369 · function

```
bool gte::Hyperellipsoid::operator >(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 369–373

```
372 Возвращает !operator<=(hyperellipsoid)
```

<a id="sym-642604"></a>

## gte::Hyperellipsoid::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperellipsoid.h, строка 376 · function

```
bool gte::Hyperellipsoid::operator >=(Hyperellipsoid const & hyperellipsoid) const
```

AST · строки 376–380

```
379 Возвращает !operator<(hyperellipsoid)
```

<a id="sym-642605"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 26 · prototype

```
gte::Hyperplane::Hyperplane()
```

[Разбор связанной реализации](symbols-0643.md#sym-642615)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the normal
to (0,...,0,1) and the constant to zero (plane z = 0).
```

<a id="sym-642606"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 29 · prototype

```
gte::Hyperplane::Hyperplane(Vector<N,Real> const & inNormal,Real inConstant)
```

[Разбор связанной реализации](symbols-0643.md#sym-642616)

Комментарий исходника

```
Specify U and c directly.
```

<a id="sym-642607"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 32 · prototype

```
gte::Hyperplane::Hyperplane(Vector<N,Real> const & inNormal,Vector<N,Real> const & p)
```

[Разбор связанной реализации](symbols-0643.md#sym-642617)

Комментарий исходника

```
U is specified, c = Dot(U,p) where p is a point on the hyperplane.
```

<a id="sym-642608"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 37 · prototype

```
gte::Hyperplane::Hyperplane(std::array<Vector<N,Real>,N> const & p)
```

[Разбор связанной реализации](symbols-0643.md#sym-642618)

Комментарий исходника

```
U is a unit-length vector in the orthogonal complement of the set
{p[1]-p[0],...,p[n-1]-p[0]} and c = Dot(U,p[0]), where the p[i] are
pointson the hyperplane.
```

<a id="sym-642609"></a>

## gte::Hyperplane::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 45 · prototype

```
bool gte::Hyperplane::operator ==(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642619)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642610"></a>

## gte::Hyperplane::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 46 · prototype

```
bool gte::Hyperplane::operator !=(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642620)

<a id="sym-642611"></a>

## gte::Hyperplane::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 47 · prototype

```
bool gte::Hyperplane::operator <(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642621)

<a id="sym-642612"></a>

## gte::Hyperplane::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 48 · prototype

```
bool gte::Hyperplane::operator <=(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642622)

<a id="sym-642613"></a>

## gte::Hyperplane::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 49 · prototype

```
bool gte::Hyperplane::operator >(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642623)

<a id="sym-642614"></a>

## gte::Hyperplane::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 50 · prototype

```
bool gte::Hyperplane::operator >=(Hyperplane const & hyperplane) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642624)

<a id="sym-642615"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 59 · function

```
gte::Hyperplane::Hyperplane()
```

AST · строки 59–64

```
60 Инициализирует — : constant((Real)0)
63 Вызывает normal.MakeUnit(N - 1)
```

<a id="sym-642616"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 67 · function

```
gte::Hyperplane::Hyperplane(Vector<N,Real> const & inNormal,Real inConstant)
```

AST · строки 67–73

```
69 Инициализирует — : normal(inNormal), constant(inConstant)
72 Пустое тело функции.
```

<a id="sym-642617"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 76 · function

```
gte::Hyperplane::Hyperplane(Vector<N,Real> const & inNormal,Vector<N,Real> const & p)
```

AST · строки 76–82

```
78 Инициализирует — : normal(inNormal), constant(Dot(inNormal, p))
81 Пустое тело функции.
```

<a id="sym-642618"></a>

## gte::Hyperplane::Hyperplane

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 85 · function

```
gte::Hyperplane::Hyperplane(std::array<Vector<N,Real>,N> const & p)
```

AST · строки 85–100

```
87 Объявляет — Matrix<N, N - 1, Real> edge;
88 Цикл — for (int i = 0; i < N - 1; ++i)
90   Вызывает edge.SetCol(i, p[i + 1] - p[0])
95 Объявляет — SingularValueDecomposition<Real> svd(N, N - 1, 32);
96 Вызывает svd.Solve(&edge[0], -1)
97 Вызывает svd.GetUColumn(N - 1, &normal[0])
99 Записывает в constant значение Dot(normal, p[0])
```

<a id="sym-642619"></a>

## gte::Hyperplane::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 103 · function

```
bool gte::Hyperplane::operator ==(Hyperplane const & hyperplane) const
```

AST · строки 103–106

```
105 Возвращает normal == hyperplane.normal && constant == hyperplane.constant
```

<a id="sym-642620"></a>

## gte::Hyperplane::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 109 · function

```
bool gte::Hyperplane::operator !=(Hyperplane const & hyperplane) const
```

AST · строки 109–112

```
111 Возвращает !operator==(hyperplane)
```

<a id="sym-642621"></a>

## gte::Hyperplane::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 115 · function

```
bool gte::Hyperplane::operator <(Hyperplane const & hyperplane) const
```

AST · строки 115–128

```
117 Если (normal < hyperplane.normal)
119   Возвращает true
122 Если (normal > hyperplane.normal)
124   Возвращает false
127 Возвращает constant < hyperplane.constant
```

<a id="sym-642622"></a>

## gte::Hyperplane::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 131 · function

```
bool gte::Hyperplane::operator <=(Hyperplane const & hyperplane) const
```

AST · строки 131–134

```
133 Возвращает operator<(hyperplane) || operator==(hyperplane)
```

<a id="sym-642623"></a>

## gte::Hyperplane::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 137 · function

```
bool gte::Hyperplane::operator >(Hyperplane const & hyperplane) const
```

AST · строки 137–140

```
139 Возвращает !operator<=(hyperplane)
```

<a id="sym-642624"></a>

## gte::Hyperplane::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHyperplane.h, строка 143 · function

```
bool gte::Hyperplane::operator >=(Hyperplane const & hyperplane) const
```

AST · строки 143–146

```
145 Возвращает !operator<(hyperplane)
```

<a id="sym-642625"></a>

## gte::Hypersphere::Hypersphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 25 · prototype

```
gte::Hypersphere::Hypersphere()
```

[Разбор связанной реализации](symbols-0643.md#sym-642633)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the center
to (0,...,0) and the radius to 1.
```

<a id="sym-642626"></a>

## gte::Hypersphere::Hypersphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 26 · prototype

```
gte::Hypersphere::Hypersphere(Vector<N,Real> const & inCenter,Real inRadius)
```

[Разбор связанной реализации](symbols-0643.md#sym-642634)

<a id="sym-642627"></a>

## gte::Hypersphere::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 34 · prototype

```
bool gte::Hypersphere::operator ==(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642635)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-642628"></a>

## gte::Hypersphere::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 35 · prototype

```
bool gte::Hypersphere::operator !=(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642636)

<a id="sym-642629"></a>

## gte::Hypersphere::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 36 · prototype

```
bool gte::Hypersphere::operator <(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642637)

<a id="sym-642630"></a>

## gte::Hypersphere::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 37 · prototype

```
bool gte::Hypersphere::operator <=(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642638)

<a id="sym-642631"></a>

## gte::Hypersphere::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 38 · prototype

```
bool gte::Hypersphere::operator >(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642639)

<a id="sym-642632"></a>

## gte::Hypersphere::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 39 · prototype

```
bool gte::Hypersphere::operator >=(Hypersphere const & hypersphere) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642640)

<a id="sym-642633"></a>

## gte::Hypersphere::Hypersphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 51 · function

```
gte::Hypersphere::Hypersphere()
```

AST · строки 51–56

```
52 Инициализирует — : radius((Real)1)
55 Вызывает center.MakeZero()
```

<a id="sym-642634"></a>

## gte::Hypersphere::Hypersphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 59 · function

```
gte::Hypersphere::Hypersphere(Vector<N,Real> const & inCenter,Real inRadius)
```

AST · строки 59–65

```
61 Инициализирует — : center(inCenter), radius(inRadius)
64 Пустое тело функции.
```

<a id="sym-642635"></a>

## gte::Hypersphere::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 68 · function

```
bool gte::Hypersphere::operator ==(Hypersphere const & hypersphere) const
```

AST · строки 68–71

```
70 Возвращает center == hypersphere.center && radius == hypersphere.radius
```

<a id="sym-642636"></a>

## gte::Hypersphere::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 74 · function

```
bool gte::Hypersphere::operator !=(Hypersphere const & hypersphere) const
```

AST · строки 74–77

```
76 Возвращает !operator==(hypersphere)
```

<a id="sym-642637"></a>

## gte::Hypersphere::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 80 · function

```
bool gte::Hypersphere::operator <(Hypersphere const & hypersphere) const
```

AST · строки 80–93

```
82 Если (center < hypersphere.center)
84   Возвращает true
87 Если (center > hypersphere.center)
89   Возвращает false
92 Возвращает radius < hypersphere.radius
```

<a id="sym-642638"></a>

## gte::Hypersphere::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 96 · function

```
bool gte::Hypersphere::operator <=(Hypersphere const & hypersphere) const
```

AST · строки 96–99

```
98 Возвращает operator<(hypersphere) || operator==(hypersphere)
```

<a id="sym-642639"></a>

## gte::Hypersphere::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 102 · function

```
bool gte::Hypersphere::operator >(Hypersphere const & hypersphere) const
```

AST · строки 102–105

```
104 Возвращает !operator<=(hypersphere)
```

<a id="sym-642640"></a>

## gte::Hypersphere::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteHypersphere.h, строка 108 · function

```
bool gte::Hypersphere::operator >=(Hypersphere const & hypersphere) const
```

AST · строки 108–111

```
110 Возвращает !operator<(hypersphere)
```

<a id="sym-642641"></a>

## gte::IEEEBinary::~IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 27 · prototype

```
gte::IEEEBinary::~IEEEBinary()
```

[Разбор связанной реализации](symbols-0643.md#sym-642666)

Комментарий исходника

```
Construction from an encoding.  Copy constructor, destructor, and
assignment operator are implicitly generated.  For the 3-parameter
constructor, see the comments for SetEncoding(...).
```

<a id="sym-642642"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 28 · prototype

```
gte::IEEEBinary::IEEEBinary()
```

[Разбор связанной реализации](symbols-0643.md#sym-642667)

<a id="sym-642643"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 29 · prototype

```
gte::IEEEBinary::IEEEBinary(IEEEBinary const & object)
```

[Разбор связанной реализации](symbols-0643.md#sym-642668)

<a id="sym-642644"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 30 · prototype

```
gte::IEEEBinary::IEEEBinary(UInt inEncoding)
```

[Разбор связанной реализации](symbols-0643.md#sym-642669)

<a id="sym-642645"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 31 · prototype

```
gte::IEEEBinary::IEEEBinary(UInt inSign,UInt inBiased,UInt inTrailing)
```

[Разбор связанной реализации](symbols-0643.md#sym-642670)

<a id="sym-642646"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 32 · prototype

```
gte::IEEEBinary::IEEEBinary(Float inNumber)
```

[Разбор связанной реализации](symbols-0643.md#sym-642671)

<a id="sym-642647"></a>

## gte::IEEEBinary::operator UInt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 35 · prototype

```
gte::IEEEBinary::operator UInt() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642672)

Комментарий исходника

```
Implicit conversion to floating-point type.
```

<a id="sym-642648"></a>

## gte::IEEEBinary::operator Float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 36 · prototype

```
gte::IEEEBinary::operator Float() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642673)

<a id="sym-642649"></a>

## gte::IEEEBinary::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 39 · prototype

```
IEEEBinary & gte::IEEEBinary::operator =(IEEEBinary const & object)
```

Комментарий исходника

```
Assignment.
```

<a id="sym-642650"></a>

## gte::IEEEBinary::GetClassification

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 84 · prototype

```
Classification gte::IEEEBinary::GetClassification() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642675)

<a id="sym-642651"></a>

## gte::IEEEBinary::IsZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 85 · prototype

```
bool gte::IEEEBinary::IsZero() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642676)

<a id="sym-642652"></a>

## gte::IEEEBinary::IsSignMinus

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 86 · prototype

```
bool gte::IEEEBinary::IsSignMinus() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642677)

<a id="sym-642653"></a>

## gte::IEEEBinary::IsSubnormal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 87 · prototype

```
bool gte::IEEEBinary::IsSubnormal() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642678)

<a id="sym-642654"></a>

## gte::IEEEBinary::IsNormal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 88 · prototype

```
bool gte::IEEEBinary::IsNormal() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642679)

<a id="sym-642655"></a>

## gte::IEEEBinary::IsFinite

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 89 · prototype

```
bool gte::IEEEBinary::IsFinite() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642680)

<a id="sym-642656"></a>

## gte::IEEEBinary::IsInfinite

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 90 · prototype

```
bool gte::IEEEBinary::IsInfinite() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642681)

<a id="sym-642657"></a>

## gte::IEEEBinary::IsNaN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 91 · prototype

```
bool gte::IEEEBinary::IsNaN() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642682)

<a id="sym-642658"></a>

## gte::IEEEBinary::IsSignalingNaN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 92 · prototype

```
bool gte::IEEEBinary::IsSignalingNaN() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642683)

<a id="sym-642659"></a>

## gte::IEEEBinary::GetNextUp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 95 · prototype

```
UInt gte::IEEEBinary::GetNextUp() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642684)

Комментарий исходника

```
Get neighboring numbers.
```

<a id="sym-642660"></a>

## gte::IEEEBinary::GetNextDown

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 96 · prototype

```
UInt gte::IEEEBinary::GetNextDown() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642685)

<a id="sym-642661"></a>

## gte::IEEEBinary::GetSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 102 · prototype

```
UInt gte::IEEEBinary::GetSign() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642686)

Комментарий исходника

```
Encode and decode the binary representation.  The sign is 0 (number
is nonnegative) or 1 (number is negative).  The biased exponent is in
the range [0,MAX_BIASED_EXPONENT].  The trailing significand is in the
range [0,MAX_TRAILING].
```

<a id="sym-642662"></a>

## gte::IEEEBinary::GetBiased

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 103 · prototype

```
UInt gte::IEEEBinary::GetBiased() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642687)

<a id="sym-642663"></a>

## gte::IEEEBinary::GetTrailing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 104 · prototype

```
UInt gte::IEEEBinary::GetTrailing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642688)

<a id="sym-642664"></a>

## gte::IEEEBinary::SetEncoding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 105 · prototype

```
void gte::IEEEBinary::SetEncoding(UInt sign,UInt biased,UInt trailing)
```

[Разбор связанной реализации](symbols-0643.md#sym-642689)

<a id="sym-642665"></a>

## gte::IEEEBinary::GetEncoding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 106 · prototype

```
void gte::IEEEBinary::GetEncoding(UInt & sign,UInt & biased,UInt & trailing) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642690)

<a id="sym-642666"></a>

## gte::IEEEBinary::~IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 121 · function

```
gte::IEEEBinary::~IEEEBinary()
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-642667"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 126 · function

```
gte::IEEEBinary::IEEEBinary()
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-642668"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 132 · function

```
gte::IEEEBinary::IEEEBinary(IEEEBinary const & object)
```

AST · строки 132–137

```
134 Инициализирует — : encoding(object.encoding)
136 Пустое тело функции.
```

<a id="sym-642669"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 140 · function

```
gte::IEEEBinary::IEEEBinary(UInt inEncoding)
```

AST · строки 140–144

```
141 Инициализирует — : encoding(inEncoding)
143 Пустое тело функции.
```

<a id="sym-642670"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 147 · function

```
gte::IEEEBinary::IEEEBinary(UInt inSign,UInt inBiased,UInt inTrailing)
```

Передаёт управление SetEncoding с аргументами inSign, inBiased, inTrailing. Сам вызов записан как отдельная инструкция.

AST · строки 147–151

```
150 Вызывает SetEncoding(inSign, inBiased, inTrailing)
```

<a id="sym-642671"></a>

## gte::IEEEBinary::IEEEBinary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 154 · function

```
gte::IEEEBinary::IEEEBinary(Float inNumber)
```

AST · строки 154–158

```
155 Инициализирует — : number(inNumber)
157 Пустое тело функции.
```

<a id="sym-642672"></a>

## gte::IEEEBinary::operator UInt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 161 · function

```
gte::IEEEBinary::operator UInt() const
```

Границы Ctags · строки 161–164

```
163 Возвращает encoding
```

<a id="sym-642673"></a>

## gte::IEEEBinary::operator Float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 167 · function

```
gte::IEEEBinary::operator Float() const
```

Границы Ctags · строки 167–170

```
169 Возвращает number
```

<a id="sym-642674"></a>

## gte::IEEEBinary::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 174 · function

```
IEEEBinary<Float,UInt,NumBits,Precision> & gte::IEEEBinary::operator =(IEEEBinary const & object)
```

AST · строки 174–178

```
176 Записывает в encoding значение object.encoding
177 Возвращает *this
```

<a id="sym-642675"></a>

## gte::IEEEBinary::GetClassification

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 182 · function

```
IEEEBinary<Float,UInt,NumBits,Precision>::Classification gte::IEEEBinary::GetClassification() const
```

AST · строки 182–214

```
184 Объявляет — UInt sign, biased, trailing;
185 Вызывает GetEncoding(sign, biased, trailing)
187 Если (biased == 0)
189   Если (trailing == 0)
191     Возвращает (sign != 0 ? CLASS_NEG_ZERO : CLASS_POS_ZERO)
193   Иначе
195     Возвращает (sign != 0 ? CLASS_NEG_SUBNORMAL : CLASS_POS_SUBNORMAL)
198 Иначе
198   Если (biased < MAX_BIASED_EXPONENT)
200     Возвращает (sign != 0 ? CLASS_NEG_NORMAL : CLASS_POS_NORMAL)
202   Иначе
202     Если (trailing == 0)
204       Возвращает (sign != 0 ? CLASS_NEG_INFINITY : CLASS_POS_INFINITY)
206     Иначе
206       Если (trailing & NAN_QUIET_MASK)
208         Возвращает CLASS_QUIET_NAN
210       Иначе
212         Возвращает CLASS_SIGNALING_NAN
```

<a id="sym-642676"></a>

## gte::IEEEBinary::IsZero

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 217 · function

```
bool gte::IEEEBinary::IsZero() const
```

AST · строки 217–220

```
219 Возвращает encoding == POS_ZERO || encoding == NEG_ZERO
```

<a id="sym-642677"></a>

## gte::IEEEBinary::IsSignMinus

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 223 · function

```
bool gte::IEEEBinary::IsSignMinus() const
```

AST · строки 223–226

```
225 Возвращает (encoding & SIGN_MASK) != 0
```

<a id="sym-642678"></a>

## gte::IEEEBinary::IsSubnormal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 229 · function

```
bool gte::IEEEBinary::IsSubnormal() const
```

AST · строки 229–232

```
231 Возвращает GetBiased() == 0 && GetTrailing() > 0
```

<a id="sym-642679"></a>

## gte::IEEEBinary::IsNormal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 235 · function

```
bool gte::IEEEBinary::IsNormal() const
```

AST · строки 235–239

```
237 Объявляет — UInt biased = GetBiased();
238 Возвращает 0 < biased && biased < MAX_BIASED_EXPONENT
```

<a id="sym-642680"></a>

## gte::IEEEBinary::IsFinite

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 242 · function

```
bool gte::IEEEBinary::IsFinite() const
```

AST · строки 242–245

```
244 Возвращает GetBiased() < MAX_BIASED_EXPONENT
```

<a id="sym-642681"></a>

## gte::IEEEBinary::IsInfinite

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 248 · function

```
bool gte::IEEEBinary::IsInfinite() const
```

AST · строки 248–251

```
250 Возвращает GetBiased() == MAX_BIASED_EXPONENT && GetTrailing() == 0
```

<a id="sym-642682"></a>

## gte::IEEEBinary::IsNaN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 254 · function

```
bool gte::IEEEBinary::IsNaN() const
```

AST · строки 254–257

```
256 Возвращает GetBiased() == MAX_BIASED_EXPONENT && GetTrailing() != 0
```

<a id="sym-642683"></a>

## gte::IEEEBinary::IsSignalingNaN

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 260 · function

```
bool gte::IEEEBinary::IsSignalingNaN() const
```

AST · строки 260–266

```
262 Объявляет — UInt trailing = GetTrailing();
263 Возвращает GetBiased() == MAX_BIASED_EXPONENT && (trailing & NAN_QUIET_MASK) == 0 && (trailing & NAN_PAYLOAD_MASK) != 0
```

<a id="sym-642684"></a>

## gte::IEEEBinary::GetNextUp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 269 · function

```
UInt gte::IEEEBinary::GetNextUp() const
```

AST · строки 269–338

```
271 Объявляет — UInt sign, biased, trailing;
272 Вызывает GetEncoding(sign, biased, trailing)
274 Если (biased == 0)
276   Если (trailing == 0)
279     Возвращает MIN_SUBNORMAL
281   Иначе
283     Если (sign != 0)
287       Операция — --trailing
288       Возвращает SIGN_MASK | trailing
290     Иначе
294       Операция — ++trailing
295       Возвращает trailing
299 Иначе
299   Если (biased < MAX_BIASED_EXPONENT)
301     Объявляет — UInt nonnegative = (encoding & NOT_SIGN_MASK);
302     Если (sign != 0)
304       Операция — --nonnegative
305       Возвращает SIGN_MASK | nonnegative
307     Иначе
309       Операция — ++nonnegative
310       Возвращает nonnegative
313   Иначе
313     Если (trailing == 0)
315       Если (sign != 0)
318         Возвращает SIGN_MASK | MAX_NORMAL
320       Иначе
323         Возвращает POS_INFINITY
326     Иначе
326       Если (trailing & NAN_QUIET_MASK)
330         Возвращает 0
332       Иначе
336         Возвращает 0
```

<a id="sym-642685"></a>

## gte::IEEEBinary::GetNextDown

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 341 · function

```
UInt gte::IEEEBinary::GetNextDown() const
```

AST · строки 341–410

```
343 Объявляет — UInt sign, biased, trailing;
344 Вызывает GetEncoding(sign, biased, trailing)
346 Если (biased == 0)
348   Если (trailing == 0)
351     Возвращает SIGN_MASK | MIN_SUBNORMAL
353   Иначе
355     Если (sign == 0)
359       Операция — --trailing
360       Возвращает trailing
362     Иначе
366       Операция — ++trailing
367       Возвращает SIGN_MASK | trailing
371 Иначе
371   Если (biased < MAX_BIASED_EXPONENT)
373     Объявляет — UInt nonnegative = (encoding & NOT_SIGN_MASK);
374     Если (sign == 0)
376       Операция — --nonnegative
377       Возвращает nonnegative
379     Иначе
381       Операция — ++nonnegative
382       Возвращает SIGN_MASK | nonnegative
385   Иначе
385     Если (trailing == 0)
387       Если (sign == 0)
390         Возвращает MAX_NORMAL
392       Иначе
395         Возвращает NEG_INFINITY
398     Иначе
398       Если (trailing & NAN_QUIET_MASK)
402         Возвращает 0
404       Иначе
408         Возвращает 0
```

<a id="sym-642686"></a>

## gte::IEEEBinary::GetSign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 413 · function

```
UInt gte::IEEEBinary::GetSign() const
```

AST · строки 413–416

```
415 Возвращает (encoding & SIGN_MASK) >> SIGN_SHIFT
```

<a id="sym-642687"></a>

## gte::IEEEBinary::GetBiased

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 419 · function

```
UInt gte::IEEEBinary::GetBiased() const
```

AST · строки 419–422

```
421 Возвращает (encoding & EXPONENT_MASK) >> NUM_TRAILING_BITS
```

<a id="sym-642688"></a>

## gte::IEEEBinary::GetTrailing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 425 · function

```
UInt gte::IEEEBinary::GetTrailing() const
```

AST · строки 425–428

```
427 Возвращает encoding & TRAILING_MASK
```

<a id="sym-642689"></a>

## gte::IEEEBinary::SetEncoding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 431 · function

```
void gte::IEEEBinary::SetEncoding(UInt sign,UInt biased,UInt trailing)
```

AST · строки 431–436

```
434 Записывает в encoding значение (sign << SIGN_SHIFT) | (biased << NUM_TRAILING_BITS) | trailing
```

<a id="sym-642690"></a>

## gte::IEEEBinary::GetEncoding

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary.h, строка 439 · function

```
void gte::IEEEBinary::GetEncoding(UInt & sign,UInt & biased,UInt & trailing) const
```

AST · строки 439–445

```
442 Записывает в sign значение GetSign()
443 Записывает в biased значение GetBiased()
444 Записывает в trailing значение GetTrailing()
```

<a id="sym-642691"></a>

## gte::IEEEBinary16::~IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 15 · function

```
gte::IEEEBinary16::~IEEEBinary16()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-642692"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 19 · function

```
gte::IEEEBinary16::IEEEBinary16()
```

AST · строки 19–24

```
20 Инициализирует — : IEEEBinary<int16_t, uint16_t, 16, 11>()
22 Пустое тело функции.
```

<a id="sym-642693"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 26 · function

```
gte::IEEEBinary16::IEEEBinary16(IEEEBinary16 const & object)
```

AST · строки 26–30

```
27 Инициализирует — : IEEEBinary<int16_t, uint16_t, 16, 11>(object)
29 Пустое тело функции.
```

<a id="sym-642694"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 32 · function

```
gte::IEEEBinary16::IEEEBinary16(float number)
```

AST · строки 32–38

```
33 Инициализирует — : IEEEBinary<int16_t, uint16_t, 16, 11>()
36 Объявляет — union { float n; uint32_t e; } temp = { number };
37 Записывает в encoding значение Convert32To16(temp.e)
```

<a id="sym-642695"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 40 · function

```
gte::IEEEBinary16::IEEEBinary16(double number)
```

AST · строки 40–47

```
41 Инициализирует — : IEEEBinary<int16_t, uint16_t, 16, 11>()
44 Объявляет — union { float n; uint32_t e; } temp;
45 Записывает в temp.n значение (float)number
46 Записывает в encoding значение Convert32To16(temp.e)
```

<a id="sym-642696"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 49 · function

```
gte::IEEEBinary16::IEEEBinary16(uint16_t encoding)
```

AST · строки 49–53

```
50 Инициализирует — : IEEEBinary<int16_t, uint16_t, 16, 11>(encoding)
52 Пустое тело функции.
```

<a id="sym-642697"></a>

## gte::IEEEBinary16::operator float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 55 · function

```
gte::IEEEBinary16::operator float() const
```

Границы Ctags · строки 55–59

```
57 Объявляет — union { uint32_t e; float n; } temp = { Convert16To32(encoding) };
58 Возвращает temp.n
```

<a id="sym-642698"></a>

## gte::IEEEBinary16::operator double

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 61 · function

```
gte::IEEEBinary16::operator double() const
```

Границы Ctags · строки 61–65

```
63 Объявляет — union { uint32_t e; float n; } temp = { Convert16To32(encoding) };
64 Возвращает (double)temp.n
```

<a id="sym-642699"></a>

## gte::IEEEBinary16::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 67 · function

```
IEEEBinary16 & gte::IEEEBinary16::operator =(IEEEBinary16 const & object)
```

Границы Ctags · строки 67–71

```
69 Вызывает IEEEBinary<int16_t, uint16_t, 16, 11>::operator=(object)
70 Возвращает *this
```

<a id="sym-642700"></a>

## gte::IEEEBinary16::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 73 · function

```
bool gte::IEEEBinary16::operator ==(IEEEBinary16 const & object) const
```

AST · строки 73–76

```
75 Возвращает (float)*this == (float)object
```

<a id="sym-642701"></a>

## gte::IEEEBinary16::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 78 · function

```
bool gte::IEEEBinary16::operator !=(IEEEBinary16 const & object) const
```

AST · строки 78–81

```
80 Возвращает (float)*this != (float)object
```

<a id="sym-642702"></a>

## gte::IEEEBinary16::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 83 · function

```
bool gte::IEEEBinary16::operator <(IEEEBinary16 const & object) const
```

AST · строки 83–86

```
85 Возвращает (float)*this < (float)object
```

<a id="sym-642703"></a>

## gte::IEEEBinary16::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 88 · function

```
bool gte::IEEEBinary16::operator <=(IEEEBinary16 const & object) const
```

AST · строки 88–91

```
90 Возвращает (float)*this <= (float)object
```

<a id="sym-642704"></a>

## gte::IEEEBinary16::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 93 · function

```
bool gte::IEEEBinary16::operator >(IEEEBinary16 const & object) const
```

AST · строки 93–96

```
95 Возвращает (float)*this > (float)object
```

<a id="sym-642705"></a>

## gte::IEEEBinary16::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 98 · function

```
bool gte::IEEEBinary16::operator >=(IEEEBinary16 const & object) const
```

AST · строки 98–101

```
100 Возвращает (float)*this >= (float)object
```

<a id="sym-642706"></a>

## gte::IEEEBinary16::Convert32To16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 103 · function

```
uint16_t gte::IEEEBinary16::Convert32To16(uint32_t encoding)
```

AST · строки 103–197

```
106 Объявляет — uint32_t sign32 = (encoding & F32_SIGN_MASK);
107 Объявляет — uint32_t biased32 = ((encoding & F32_BIASED_EXPONENT_MASK) >> F32_NUM_TRAILING_BITS);
109 Объявляет — uint32_t trailing32 = (encoding & F32_TRAILING_MASK);
110 Объявляет — uint32_t nonneg32 = (encoding & F32_NOT_SIGN_MASK);
113 Объявляет — uint16_t sign16 = static_cast<uint16_t>(sign32 >> DIFF_NUM_ENCODING_BITS);
114 Объявляет — uint16_t biased16, trailing16;
115 Объявляет — uint32_t frcpart;
117 Если (biased32 == 0)
120   Возвращает sign16
123 Если (biased32 < F32_MAX_BIASED_EXPONENT)
126   Если (nonneg32 <= F16_AVR_MIN_SUBNORMAL_ZERO)
129     Возвращает sign16
132   Если (nonneg32 <= F16_MIN_SUBNORMAL)
135     Возвращает sign16 | IEEEBinary16::MIN_SUBNORMAL
138   Если (nonneg32 < F16_MIN_NORMAL)
142     Записывает в trailing16 значение static_cast<uint16_t>(((trailing32 & INT_PART_MASK) >> DIFF_NUM_TRAILING_BITS))
143     Записывает в frcpart значение (trailing32 & FRC_PART_MASK)
144     Если (frcpart > FRC_HALF || (frcpart == FRC_HALF && (trailing16 & 1)))
150       Операция — ++trailing16
152     Возвращает sign16 | trailing16
155   Если (nonneg32 <= F16_MAX_NORMAL)
159     Записывает в biased16 значение static_cast<uint16_t>((biased32 - F32_EXPONENT_BIAS + IEEEBinary16::EXPONENT_BIAS) << IEEEBinary16::NUM_TRAILING_BITS)
162     Записывает в trailing16 значение static_cast<uint16_t>(((trailing32 & INT_PART_MASK) >> DIFF_NUM_TRAILING_BITS))
163     Записывает в frcpart значение (trailing32 & FRC_PART_MASK)
164     Если (frcpart > FRC_HALF || (frcpart == FRC_HALF && (trailing16 & 1)))
169       Операция — ++trailing16
171     Возвращает sign16 | (biased16 + trailing16)
174   Если (nonneg32 < F16_AVR_MAX_NORMAL_INFINITY)
178     Возвращает sign16 | IEEEBinary16::MAX_NORMAL
182   Возвращает sign16 | IEEEBinary16::POS_INFINITY
185 Если (trailing32 == 0)
188   Возвращает sign16 | IEEEBinary16::POS_INFINITY
194 Объявляет — uint16_t maskPayload = static_cast<uint16_t>( (trailing32 & 0x007FE000u) >> 13);
196 Возвращает sign16 | IEEEBinary16::EXPONENT_MASK | maskPayload
```

<a id="sym-642707"></a>

## gte::IEEEBinary16::Convert16To32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 199 · function

```
uint32_t gte::IEEEBinary16::Convert16To32(uint16_t encoding)
```

AST · строки 199–252

```
202 Объявляет — uint16_t sign16 = (encoding & IEEEBinary16::SIGN_MASK);
203 Объявляет — uint16_t biased16 = ((encoding & IEEEBinary16::EXPONENT_MASK) >> IEEEBinary16::NUM_TRAILING_BITS);
205 Объявляет — uint16_t trailing16 = (encoding & IEEEBinary16::TRAILING_MASK);
208 Объявляет — uint32_t sign32 = static_cast<uint32_t>(sign16 << DIFF_NUM_ENCODING_BITS);
209 Объявляет — uint32_t biased32, trailing32;
211 Если (biased16 == 0)
213   Если (trailing16 == 0)
216     Возвращает sign32
218   Иначе
221     Записывает в trailing32 значение static_cast<uint32_t>(trailing16)
222     Объявляет — int32_t leading = GetLeadingBit(trailing32);
223     Объявляет — int32_t shift = 23 - leading;
224     Записывает в biased32 значение static_cast<uint32_t>(F32_EXPONENT_BIAS - 1 - shift)
225     Записывает в trailing32 значение (trailing32 << shift) & F32_TRAILING_MASK
226     Возвращает sign32 | (biased32 << F32_NUM_TRAILING_BITS) | trailing32
230 Если (biased16 < IEEEBinary16::MAX_BIASED_EXPONENT)
233   Записывает в biased32 значение static_cast<uint32_t>(biased16 - IEEEBinary16::EXPONENT_BIAS + F32_EXPONENT_BIAS)
235   Записывает в trailing32 значение (static_cast<uint32_t>( trailing16) << DIFF_NUM_TRAILING_BITS)
237   Возвращает sign32 | (biased32 << F32_NUM_TRAILING_BITS) | trailing32
240 Если (trailing16 == 0)
243   Возвращает sign32 | F32_BIASED_EXPONENT_MASK
249 Объявляет — uint32_t maskPayload = ((trailing16 & IEEEBinary16::TRAILING_MASK) << DIFF_PAYLOAD_SHIFT);
251 Возвращает sign32 | F32_BIASED_EXPONENT_MASK | maskPayload
```

<a id="sym-642708"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 254 · function

```
IEEEBinary16 gte::operator -(IEEEBinary16 x)
```

AST · строки 254–258

```
256 Объявляет — uint16_t result = static_cast<uint16_t>(x) ^ IEEEBinary16::SIGN_MASK;
257 Возвращает result
```

<a id="sym-642709"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 260 · function

```
float gte::operator +(IEEEBinary16 x,IEEEBinary16 y)
```

AST · строки 260–263

```
262 Возвращает static_cast<float>(x)+static_cast<float>(y)
```

<a id="sym-642710"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 265 · function

```
float gte::operator -(IEEEBinary16 x,IEEEBinary16 y)
```

AST · строки 265–268

```
267 Возвращает static_cast<float>(x)-static_cast<float>(y)
```

<a id="sym-642711"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 270 · function

```
float gte::operator *(IEEEBinary16 x,IEEEBinary16 y)
```

AST · строки 270–273

```
272 Возвращает static_cast<float>(x)* static_cast<float>(y)
```

<a id="sym-642712"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 275 · function

```
float gte::operator /(IEEEBinary16 x,IEEEBinary16 y)
```

AST · строки 275–278

```
277 Возвращает static_cast<float>(x) / static_cast<float>(y)
```

<a id="sym-642713"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 280 · function

```
float gte::operator +(IEEEBinary16 x,float y)
```

AST · строки 280–283

```
282 Возвращает static_cast<float>(x)+y
```

<a id="sym-642714"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 285 · function

```
float gte::operator -(IEEEBinary16 x,float y)
```

AST · строки 285–288

```
287 Возвращает static_cast<float>(x)-y
```

<a id="sym-642715"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 290 · function

```
float gte::operator *(IEEEBinary16 x,float y)
```

AST · строки 290–293

```
292 Возвращает static_cast<float>(x)* y
```

<a id="sym-642716"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 295 · function

```
float gte::operator /(IEEEBinary16 x,float y)
```

AST · строки 295–298

```
297 Возвращает static_cast<float>(x) / y
```

<a id="sym-642717"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 300 · function

```
float gte::operator +(float x,IEEEBinary16 y)
```

AST · строки 300–303

```
302 Возвращает x + static_cast<float>(y)
```

<a id="sym-642718"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 305 · function

```
float gte::operator -(float x,IEEEBinary16 y)
```

AST · строки 305–308

```
307 Возвращает x - static_cast<float>(y)
```

<a id="sym-642719"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 310 · function

```
float gte::operator *(float x,IEEEBinary16 y)
```

AST · строки 310–313

```
312 Возвращает x * static_cast<float>(y)
```

<a id="sym-642720"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 315 · function

```
float gte::operator /(float x,IEEEBinary16 y)
```

AST · строки 315–318

```
317 Возвращает x / static_cast<float>(y)
```

<a id="sym-642721"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 320 · function

```
IEEEBinary16 & gte::operator +=(IEEEBinary16 & x,IEEEBinary16 y)
```

Границы Ctags · строки 320–324

```
322 Записывает в x значение static_cast<float>(x)+static_cast<float>(y)
323 Возвращает x
```

<a id="sym-642722"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 326 · function

```
IEEEBinary16 & gte::operator -=(IEEEBinary16 & x,IEEEBinary16 y)
```

Границы Ctags · строки 326–330

```
328 Записывает в x значение static_cast<float>(x)-static_cast<float>(y)
329 Возвращает x
```

<a id="sym-642723"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 332 · function

```
IEEEBinary16 & gte::operator *=(IEEEBinary16 & x,IEEEBinary16 y)
```

Границы Ctags · строки 332–336

```
334 Записывает в x значение static_cast<float>(x)* static_cast<float>(y)
335 Возвращает x
```

<a id="sym-642724"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 338 · function

```
IEEEBinary16 & gte::operator /=(IEEEBinary16 & x,IEEEBinary16 y)
```

Границы Ctags · строки 338–342

```
340 Записывает в x значение static_cast<float>(x) / static_cast<float>(y)
341 Возвращает x
```

<a id="sym-642725"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 344 · function

```
IEEEBinary16 & gte::operator +=(IEEEBinary16 & x,float y)
```

Границы Ctags · строки 344–348

```
346 Записывает в x значение static_cast<float>(x)+y
347 Возвращает x
```

<a id="sym-642726"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 350 · function

```
IEEEBinary16 & gte::operator -=(IEEEBinary16 & x,float y)
```

Границы Ctags · строки 350–354

```
352 Записывает в x значение static_cast<float>(x)-y
353 Возвращает x
```

<a id="sym-642727"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 356 · function

```
IEEEBinary16 & gte::operator *=(IEEEBinary16 & x,float y)
```

Границы Ctags · строки 356–360

```
358 Записывает в x значение static_cast<float>(x)* y
359 Возвращает x
```

<a id="sym-642728"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.cpp, строка 362 · function

```
IEEEBinary16 & gte::operator /=(IEEEBinary16 & x,float y)
```

Границы Ctags · строки 362–366

```
364 Записывает в x значение static_cast<float>(x) / y
365 Возвращает x
```

<a id="sym-642729"></a>

## gte::IEEEBinary16::~IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 22 · prototype

```
gte::IEEEBinary16::~IEEEBinary16()
```

[Разбор связанной реализации](symbols-0643.md#sym-642691)

Комментарий исходника

```
Construction and destruction.  The base class destructor is hidden,
but this is safe because there are no side effects of the
destruction.
```

<a id="sym-642730"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 23 · prototype

```
gte::IEEEBinary16::IEEEBinary16()
```

[Разбор связанной реализации](symbols-0643.md#sym-642692)

<a id="sym-642731"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 24 · prototype

```
gte::IEEEBinary16::IEEEBinary16(IEEEBinary16 const & object)
```

[Разбор связанной реализации](symbols-0643.md#sym-642693)

<a id="sym-642732"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 25 · prototype

```
gte::IEEEBinary16::IEEEBinary16(float number)
```

[Разбор связанной реализации](symbols-0643.md#sym-642694)

<a id="sym-642733"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 26 · prototype

```
gte::IEEEBinary16::IEEEBinary16(double number)
```

[Разбор связанной реализации](symbols-0643.md#sym-642695)

<a id="sym-642734"></a>

## gte::IEEEBinary16::IEEEBinary16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 27 · prototype

```
gte::IEEEBinary16::IEEEBinary16(uint16_t encoding)
```

[Разбор связанной реализации](symbols-0643.md#sym-642696)

<a id="sym-642735"></a>

## gte::IEEEBinary16::operator float

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 30 · prototype

```
gte::IEEEBinary16::operator float() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642697)

Комментарий исходника

```
Implicit conversions.
```

<a id="sym-642736"></a>

## gte::IEEEBinary16::operator double

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 31 · prototype

```
gte::IEEEBinary16::operator double() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642698)

<a id="sym-642737"></a>

## gte::IEEEBinary16::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 34 · prototype

```
IEEEBinary16 & gte::IEEEBinary16::operator =(IEEEBinary16 const & object)
```

[Разбор связанной реализации](symbols-0643.md#sym-642699)

Комментарий исходника

```
Assignment.
```

<a id="sym-642738"></a>

## gte::IEEEBinary16::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 37 · prototype

```
bool gte::IEEEBinary16::operator ==(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642700)

Комментарий исходника

```
Comparison.
```

<a id="sym-642739"></a>

## gte::IEEEBinary16::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 38 · prototype

```
bool gte::IEEEBinary16::operator !=(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642701)

<a id="sym-642740"></a>

## gte::IEEEBinary16::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 39 · prototype

```
bool gte::IEEEBinary16::operator <(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642702)

<a id="sym-642741"></a>

## gte::IEEEBinary16::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 40 · prototype

```
bool gte::IEEEBinary16::operator <=(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642703)

<a id="sym-642742"></a>

## gte::IEEEBinary16::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 41 · prototype

```
bool gte::IEEEBinary16::operator >(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642704)

<a id="sym-642743"></a>

## gte::IEEEBinary16::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 42 · prototype

```
bool gte::IEEEBinary16::operator >=(IEEEBinary16 const & object) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642705)

<a id="sym-642744"></a>

## gte::IEEEBinary16::Convert32To16

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 69 · prototype

```
uint16_t gte::IEEEBinary16::Convert32To16(uint32_t encoding)
```

[Разбор связанной реализации](symbols-0643.md#sym-642706)

<a id="sym-642745"></a>

## gte::IEEEBinary16::Convert16To32

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 70 · prototype

```
uint32_t gte::IEEEBinary16::Convert16To32(uint16_t encoding)
```

[Разбор связанной реализации](symbols-0643.md#sym-642707)

<a id="sym-642746"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 74 · prototype

```
IEEEBinary16 gte::operator -(IEEEBinary16 x)
```

[Разбор связанной реализации](symbols-0643.md#sym-642708)

Комментарий исходника

```
Arithmetic operations (high-precision).
```

<a id="sym-642747"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 75 · prototype

```
float gte::operator +(IEEEBinary16 x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642709)

<a id="sym-642748"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 76 · prototype

```
float gte::operator -(IEEEBinary16 x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642710)

<a id="sym-642749"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 77 · prototype

```
float gte::operator *(IEEEBinary16 x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642711)

<a id="sym-642750"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 78 · prototype

```
float gte::operator /(IEEEBinary16 x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642712)

<a id="sym-642751"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 79 · prototype

```
float gte::operator +(IEEEBinary16 x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642713)

<a id="sym-642752"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 80 · prototype

```
float gte::operator -(IEEEBinary16 x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642714)

<a id="sym-642753"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 81 · prototype

```
float gte::operator *(IEEEBinary16 x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642715)

<a id="sym-642754"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 82 · prototype

```
float gte::operator /(IEEEBinary16 x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642716)

<a id="sym-642755"></a>

## gte::operator +

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 83 · prototype

```
float gte::operator +(float x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642717)

<a id="sym-642756"></a>

## gte::operator -

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 84 · prototype

```
float gte::operator -(float x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642718)

<a id="sym-642757"></a>

## gte::operator *

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 85 · prototype

```
float gte::operator *(float x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642719)

<a id="sym-642758"></a>

## gte::operator /

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 86 · prototype

```
float gte::operator /(float x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642720)

<a id="sym-642759"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 89 · prototype

```
IEEEBinary16 & gte::operator +=(IEEEBinary16 & x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642721)

Комментарий исходника

```
Arithmetic updates.
```

<a id="sym-642760"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 90 · prototype

```
IEEEBinary16 & gte::operator -=(IEEEBinary16 & x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642722)

<a id="sym-642761"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 91 · prototype

```
IEEEBinary16 & gte::operator *=(IEEEBinary16 & x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642723)

<a id="sym-642762"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 92 · prototype

```
IEEEBinary16 & gte::operator /=(IEEEBinary16 & x,IEEEBinary16 y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642724)

<a id="sym-642763"></a>

## gte::operator +=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 93 · prototype

```
IEEEBinary16 & gte::operator +=(IEEEBinary16 & x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642725)

<a id="sym-642764"></a>

## gte::operator -=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 94 · prototype

```
IEEEBinary16 & gte::operator -=(IEEEBinary16 & x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642726)

<a id="sym-642765"></a>

## gte::operator *=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 95 · prototype

```
IEEEBinary16 & gte::operator *=(IEEEBinary16 & x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642727)

<a id="sym-642766"></a>

## gte::operator /=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 96 · prototype

```
IEEEBinary16 & gte::operator /=(IEEEBinary16 & x,float y)
```

[Разбор связанной реализации](symbols-0643.md#sym-642728)

<a id="sym-642767"></a>

## std::abs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 102 · function

```
gte::IEEEBinary16 std::abs(gte::IEEEBinary16 x)
```

AST · строки 102–105

```
104 Возвращает (gte::IEEEBinary16)std::abs((float)x)
```

<a id="sym-642768"></a>

## std::acos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 107 · function

```
gte::IEEEBinary16 std::acos(gte::IEEEBinary16 x)
```

AST · строки 107–110

```
109 Возвращает (gte::IEEEBinary16)std::acos((float)x)
```

<a id="sym-642769"></a>

## std::acosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 112 · function

```
gte::IEEEBinary16 std::acosh(gte::IEEEBinary16 x)
```

AST · строки 112–121

```
114 Вызывает check(true)
115 Ветка препроцессора — #if defined(__ANDROID__)
116   Вызывает check(false)
117   Возвращает (gte::IEEEBinary16)0.0f
118   Ветка препроцессора — #else
119     Возвращает (gte::IEEEBinary16)std::acosh((float)x)
```

<a id="sym-642770"></a>

## std::asin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 123 · function

```
gte::IEEEBinary16 std::asin(gte::IEEEBinary16 x)
```

AST · строки 123–126

```
125 Возвращает (gte::IEEEBinary16)std::asin((float)x)
```

<a id="sym-642771"></a>

## std::asinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 128 · function

```
gte::IEEEBinary16 std::asinh(gte::IEEEBinary16 x)
```

AST · строки 128–136

```
130 Ветка препроцессора — #if defined(__ANDROID__)
131   Вызывает check(false)
132   Возвращает (gte::IEEEBinary16)0.0f
133   Ветка препроцессора — #else
134     Возвращает (gte::IEEEBinary16)std::asinh((float)x)
```

<a id="sym-642772"></a>

## std::atan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 138 · function

```
gte::IEEEBinary16 std::atan(gte::IEEEBinary16 x)
```

AST · строки 138–141

```
140 Возвращает (gte::IEEEBinary16)std::atan((float)x)
```

<a id="sym-642773"></a>

## std::atanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 143 · function

```
gte::IEEEBinary16 std::atanh(gte::IEEEBinary16 x)
```

AST · строки 143–151

```
145 Ветка препроцессора — #if defined(__ANDROID__)
146   Вызывает check(false)
147   Возвращает (gte::IEEEBinary16)0.0f
148   Ветка препроцессора — #else
149     Возвращает (gte::IEEEBinary16)std::atanh((float)x)
```

<a id="sym-642774"></a>

## std::atan2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 153 · function

```
gte::IEEEBinary16 std::atan2(gte::IEEEBinary16 y,gte::IEEEBinary16 x)
```

AST · строки 153–156

```
155 Возвращает (gte::IEEEBinary16)std::atan2((float)y, (float)x)
```

<a id="sym-642775"></a>

## std::ceil

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 158 · function

```
gte::IEEEBinary16 std::ceil(gte::IEEEBinary16 x)
```

AST · строки 158–161

```
160 Возвращает (gte::IEEEBinary16)std::ceil((float)x)
```

<a id="sym-642776"></a>

## std::cos

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 163 · function

```
gte::IEEEBinary16 std::cos(gte::IEEEBinary16 x)
```

AST · строки 163–166

```
165 Возвращает (gte::IEEEBinary16)std::cos((float)x)
```

<a id="sym-642777"></a>

## std::cosh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 168 · function

```
gte::IEEEBinary16 std::cosh(gte::IEEEBinary16 x)
```

AST · строки 168–171

```
170 Возвращает (gte::IEEEBinary16)std::cosh((float)x)
```

<a id="sym-642778"></a>

## std::exp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 173 · function

```
gte::IEEEBinary16 std::exp(gte::IEEEBinary16 x)
```

AST · строки 173–176

```
175 Возвращает (gte::IEEEBinary16)std::exp((float)x)
```

<a id="sym-642779"></a>

## std::exp2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 178 · function

```
gte::IEEEBinary16 std::exp2(gte::IEEEBinary16 x)
```

AST · строки 178–186

```
180 Ветка препроцессора — #if defined(__ANDROID__)
181   Вызывает check(false)
182   Возвращает (gte::IEEEBinary16)0.0f
183   Ветка препроцессора — #else
184     Возвращает (gte::IEEEBinary16)std::exp2((float)x)
```

<a id="sym-642780"></a>

## std::floor

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 188 · function

```
gte::IEEEBinary16 std::floor(gte::IEEEBinary16 x)
```

AST · строки 188–191

```
190 Возвращает (gte::IEEEBinary16)std::floor((float)x)
```

<a id="sym-642781"></a>

## std::fmod

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 193 · function

```
gte::IEEEBinary16 std::fmod(gte::IEEEBinary16 x,gte::IEEEBinary16 y)
```

AST · строки 193–196

```
195 Возвращает (gte::IEEEBinary16)std::fmod((float)x, (float)y)
```

<a id="sym-642782"></a>

## std::frexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 198 · function

```
gte::IEEEBinary16 std::frexp(gte::IEEEBinary16 x,int * exponent)
```

AST · строки 198–201

```
200 Возвращает (gte::IEEEBinary16)std::frexp((float)x, exponent)
```

<a id="sym-642783"></a>

## std::ldexp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 203 · function

```
gte::IEEEBinary16 std::ldexp(gte::IEEEBinary16 x,int exponent)
```

AST · строки 203–206

```
205 Возвращает (gte::IEEEBinary16)std::ldexp((float)x, exponent)
```

<a id="sym-642784"></a>

## std::log

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 208 · function

```
gte::IEEEBinary16 std::log(gte::IEEEBinary16 x)
```

AST · строки 208–211

```
210 Возвращает (gte::IEEEBinary16)std::log((float)x)
```

<a id="sym-642785"></a>

## std::log2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 213 · function

```
gte::IEEEBinary16 std::log2(gte::IEEEBinary16 x)
```

AST · строки 213–221

```
215 Ветка препроцессора — #if defined(__ANDROID__)
216   Вызывает check(false)
217   Возвращает (gte::IEEEBinary16)0.0f
218   Ветка препроцессора — #else
219     Возвращает (gte::IEEEBinary16)std::log2((float)x)
```

<a id="sym-642786"></a>

## std::log10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 223 · function

```
gte::IEEEBinary16 std::log10(gte::IEEEBinary16 x)
```

AST · строки 223–226

```
225 Возвращает (gte::IEEEBinary16)std::log10((float)x)
```

<a id="sym-642787"></a>

## std::pow

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 228 · function

```
gte::IEEEBinary16 std::pow(gte::IEEEBinary16 x,gte::IEEEBinary16 y)
```

AST · строки 228–231

```
230 Возвращает (gte::IEEEBinary16)std::pow((float)x, (float)y)
```

<a id="sym-642788"></a>

## std::sin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 233 · function

```
gte::IEEEBinary16 std::sin(gte::IEEEBinary16 x)
```

AST · строки 233–236

```
235 Возвращает (gte::IEEEBinary16)std::sin((float)x)
```

<a id="sym-642789"></a>

## std::sinh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 238 · function

```
gte::IEEEBinary16 std::sinh(gte::IEEEBinary16 x)
```

AST · строки 238–241

```
240 Возвращает (gte::IEEEBinary16)std::sinh((float)x)
```

<a id="sym-642790"></a>

## std::sqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 243 · function

```
gte::IEEEBinary16 std::sqrt(gte::IEEEBinary16 x)
```

AST · строки 243–246

```
245 Возвращает (gte::IEEEBinary16)std::sqrt((float)x)
```

<a id="sym-642791"></a>

## std::tan

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 248 · function

```
gte::IEEEBinary16 std::tan(gte::IEEEBinary16 x)
```

AST · строки 248–251

```
250 Возвращает (gte::IEEEBinary16)std::tan((float)x)
```

<a id="sym-642792"></a>

## std::tanh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 253 · function

```
gte::IEEEBinary16 std::tanh(gte::IEEEBinary16 x)
```

AST · строки 253–256

```
255 Возвращает (gte::IEEEBinary16)std::tanh((float)x)
```

<a id="sym-642793"></a>

## gte::atandivpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 261 · function

```
IEEEBinary16 gte::atandivpi(IEEEBinary16 x)
```

AST · строки 261–264

```
263 Возвращает (IEEEBinary16)atandivpi((float)x)
```

<a id="sym-642794"></a>

## gte::atan2divpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 266 · function

```
IEEEBinary16 gte::atan2divpi(IEEEBinary16 y,IEEEBinary16 x)
```

AST · строки 266–269

```
268 Возвращает (IEEEBinary16)atan2divpi((float)y, (float)x)
```

<a id="sym-642795"></a>

## gte::clamp

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 271 · function

```
IEEEBinary16 gte::clamp(IEEEBinary16 x,IEEEBinary16 xmin,IEEEBinary16 xmax)
```

AST · строки 271–274

```
273 Возвращает (IEEEBinary16)clamp((float)x, (float)xmin, (float)xmax)
```

<a id="sym-642796"></a>

## gte::cospi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 276 · function

```
IEEEBinary16 gte::cospi(IEEEBinary16 x)
```

AST · строки 276–279

```
278 Возвращает (IEEEBinary16)cospi((float)x)
```

<a id="sym-642797"></a>

## gte::exp10

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 281 · function

```
IEEEBinary16 gte::exp10(IEEEBinary16 x)
```

AST · строки 281–284

```
283 Возвращает (IEEEBinary16)exp10((float)x)
```

<a id="sym-642798"></a>

## gte::invsqrt

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 286 · function

```
IEEEBinary16 gte::invsqrt(IEEEBinary16 x)
```

AST · строки 286–289

```
288 Возвращает (IEEEBinary16)invsqrt((float)x)
```

<a id="sym-642799"></a>

## gte::isign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 291 · function

```
int gte::isign(IEEEBinary16 x)
```

AST · строки 291–294

```
293 Возвращает isign((float)x)
```

<a id="sym-642800"></a>

## gte::saturate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 296 · function

```
IEEEBinary16 gte::saturate(IEEEBinary16 x)
```

AST · строки 296–299

```
298 Возвращает (IEEEBinary16)saturate((float)x)
```

<a id="sym-642801"></a>

## gte::sign

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 301 · function

```
IEEEBinary16 gte::sign(IEEEBinary16 x)
```

AST · строки 301–304

```
303 Возвращает (IEEEBinary16)sign((float)x)
```

<a id="sym-642802"></a>

## gte::sinpi

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 306 · function

```
IEEEBinary16 gte::sinpi(IEEEBinary16 x)
```

AST · строки 306–309

```
308 Возвращает (IEEEBinary16)sinpi((float)x)
```

<a id="sym-642803"></a>

## gte::sqr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIEEEBinary16.h, строка 311 · function

```
IEEEBinary16 gte::sqr(IEEEBinary16 x)
```

AST · строки 311–314

```
313 Возвращает (IEEEBinary16)sqr((float)x)
```

<a id="sym-642804"></a>

## gte::IndexAttribute::IndexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 24 · prototype

```
gte::IndexAttribute::IndexAttribute()
```

[Разбор связанной реализации](symbols-0643.md#sym-642808)

Комментарий исходника

```
Construction.
```

<a id="sym-642805"></a>

## gte::IndexAttribute::IndexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 25 · prototype

```
gte::IndexAttribute::IndexAttribute(void * inSource,size_t inSize)
```

[Разбор связанной реализации](symbols-0643.md#sym-642809)

<a id="sym-642806"></a>

## gte::IndexAttribute::SetTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 28 · prototype

```
void gte::IndexAttribute::SetTriangle(uint32_t t,uint32_t v0,uint32_t v1,uint32_t v2)
```

[Разбор связанной реализации](symbols-0643.md#sym-642810)

Комментарий исходника

```
Triangle access.
```

<a id="sym-642807"></a>

## gte::IndexAttribute::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 29 · prototype

```
void gte::IndexAttribute::GetTriangle(uint32_t t,uint32_t & v0,uint32_t & v1,uint32_t & v2) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642811)

<a id="sym-642808"></a>

## gte::IndexAttribute::IndexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 39 · function

```
gte::IndexAttribute::IndexAttribute()
```

AST · строки 39–44

```
40 Инициализирует — : source(nullptr), size(0)
43 Пустое тело функции.
```

<a id="sym-642809"></a>

## gte::IndexAttribute::IndexAttribute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 46 · function

```
gte::IndexAttribute::IndexAttribute(void * inSource,size_t inSize)
```

AST · строки 46–51

```
47 Инициализирует — : source(inSource), size(inSize)
50 Пустое тело функции.
```

<a id="sym-642810"></a>

## gte::IndexAttribute::SetTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 53 · function

```
void gte::IndexAttribute::SetTriangle(uint32_t t,uint32_t v0,uint32_t v1,uint32_t v2)
```

AST · строки 53–74

```
55 Если (size == sizeof(uint32_t))
57   Объявляет — uint32_t* index = reinterpret_cast<uint32_t*>(source) + 3 * t;
58   Записывает в index[0] значение v0
59   Записывает в index[1] значение v1
60   Записывает в index[2] значение v2
61   Завершает вызов без значения
64 Если (size == sizeof(uint16_t))
66   Объявляет — uint16_t* index = reinterpret_cast<uint16_t*>(source) + 3 * t;
67   Записывает в index[0] значение static_cast<uint16_t>(v0)
68   Записывает в index[1] значение static_cast<uint16_t>(v1)
69   Записывает в index[2] значение static_cast<uint16_t>(v2)
70   Завершает вызов без значения
```

<a id="sym-642811"></a>

## gte::IndexAttribute::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIndexAttribute.h, строка 76 · function

```
void gte::IndexAttribute::GetTriangle(uint32_t t,uint32_t & v0,uint32_t & v1,uint32_t & v2) const
```

AST · строки 76–100

```
78 Если (size == sizeof(uint32_t))
80   Объявляет — uint32_t* index = reinterpret_cast<uint32_t*>(source) + 3 * t;
81   Записывает в v0 значение index[0]
82   Записывает в v1 значение index[1]
83   Записывает в v2 значение index[2]
84   Завершает вызов без значения
87 Если (size == sizeof(uint16_t))
89   Объявляет — uint16_t* index = reinterpret_cast<uint16_t*>(source) + 3 * t;
90   Записывает в v0 значение static_cast<uint32_t>(index[0])
91   Записывает в v1 значение static_cast<uint32_t>(index[1])
92   Записывает в v2 значение static_cast<uint32_t>(index[2])
93   Завершает вызов без значения
97 Записывает в v0 значение 0
98 Записывает в v1 значение 0
99 Записывает в v2 значение 0
```

<a id="sym-642812"></a>

## gte::Integration::TrapezoidRule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 24 · prototype

```
Real gte::Integration::TrapezoidRule(int numSamples,Real a,Real b,std::function<Real (Real)> const & integrand)
```

[Разбор связанной реализации](symbols-0643.md#sym-642816)

Комментарий исходника

```
A simple algorithm, but slow to converge as the number of samples is
increased.  The 'numSamples' needs to be two or larger.
```

<a id="sym-642813"></a>

## gte::Integration::Romberg

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 30 · prototype

```
Real gte::Integration::Romberg(int order,Real a,Real b,std::function<Real (Real)> const & integrand)
```

[Разбор связанной реализации](symbols-0643.md#sym-642817)

Комментарий исходника

```
The trapezoid rule is used to generate initial estimates, but then
Richardson extrapolation is used to improve the estimates.  This is
preferred over TrapezoidRule.  The 'order' must be positive.
```

<a id="sym-642814"></a>

## gte::Integration::ComputeQuadratureInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 49 · prototype

```
void gte::Integration::ComputeQuadratureInfo(int degree,std::vector<Real> & roots,std::vector<Real> & coefficients)
```

[Разбор связанной реализации](symbols-0643.md#sym-642818)

<a id="sym-642815"></a>

## gte::Integration::GaussianQuadrature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 52 · prototype

```
Real gte::Integration::GaussianQuadrature(std::vector<Real> const & roots,std::vector<Real> const & coefficients,Real a,Real b,std::function<Real (Real)> const & integrand)
```

[Разбор связанной реализации](symbols-0643.md#sym-642819)

<a id="sym-642816"></a>

## gte::Integration::TrapezoidRule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 59 · function

```
Real gte::Integration::TrapezoidRule(int numSamples,Real a,Real b,std::function<Real (Real)> const & integrand)
```

AST · строки 59–70

```
62 Объявляет — Real h = (b - a) / (Real)(numSamples - 1);
63 Объявляет — Real result = ((Real)0.5) * (integrand(a) + integrand(b));
64 Цикл — for (int i = 1; i <= numSamples - 2; ++i)
66   Обновляет result операцией += с integrand(a + i*h)
68 Обновляет result операцией *= с h
69 Возвращает result
```

<a id="sym-642817"></a>

## gte::Integration::Romberg

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 73 · function

```
Real gte::Integration::Romberg(int order,Real a,Real b,std::function<Real (Real)> const & integrand)
```

AST · строки 73–105

```
76 Объявляет — Real const half = (Real)0.5;
77 Объявляет — std::vector<std::array<Real, 2>> rom(order);
78 Объявляет — Real h = b - a;
79 Записывает в rom[0][0] значение half * h * (integrand(a) + integrand(b))
80 Цикл — for (int i0 = 2, p0 = 1; i0 <= order; ++i0, p0 *= 2, h *= half)
83   Объявляет — Real sum = (Real)0;
84   Объявляет — int i1;
85   Цикл — for (i1 = 1; i1 <= p0; ++i1)
87     Обновляет sum операцией += с integrand(a + h * (i1 - half))
91   Записывает в rom[0][1] значение half * (rom[0][0] + h * sum)
92   Цикл — for (int i2 = 1, p2 = 4; i2 < i0; ++i2, p2 *= 4)
94     Записывает в rom[i2][1] значение (p2*rom[i2 - 1][1] - rom[i2 - 1][0]) / (p2 - 1)
97   Цикл — for (i1 = 0; i1 < i0; ++i1)
99     Записывает в rom[i1][0] значение rom[i1][1]
103 Объявляет — Real result = rom[order - 1][0];
104 Возвращает result
```

<a id="sym-642818"></a>

## gte::Integration::ComputeQuadratureInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 108 · function

```
void gte::Integration::ComputeQuadratureInfo(int degree,std::vector<Real> & roots,std::vector<Real> & coefficients)
```

AST · строки 108–218

```
111 Объявляет — Real const zero = (Real)0;
112 Объявляет — Real const one = (Real)1;
113 Объявляет — Real const half = (Real)0.5;
115 Объявляет — std::vector<std::vector<Real>> poly(degree + 1);
117 Вызывает poly[0].resize(1)
118 Записывает в poly[0][0] значение one
120 Вызывает poly[1].resize(2)
121 Записывает в poly[1][0] значение zero
122 Записывает в poly[1][1] значение one
124 Цикл — for (int n = 2; n <= degree; ++n)
126   Объявляет — Real mult0 = (Real)(n - 1) / (Real)n;
127   Объявляет — Real mult1 = (Real)(2 * n - 1) / (Real)n;
129   Вызывает poly[n].resize(n + 1)
130   Записывает в poly[n][0] значение -mult0 * poly[n - 2][0]
131   Цикл — for (int i = 1; i <= n - 2; ++i)
133     Записывает в poly[n][i] значение mult1 * poly[n - 1][i - 1] - mult0 * poly[n - 2][i]
135   Записывает в poly[n][n - 1] значение mult1 * poly[n - 1][n - 2]
136   Записывает в poly[n][n] значение mult1 * poly[n - 1][n - 1]
139 Вызывает roots.resize(degree)
140 Вызывает RootsPolynomial<Real>::Find(degree, &poly[degree][0], 2048, &roots[0])
142 Вызывает coefficients.resize(roots.size())
143 Объявляет — size_t n = roots.size() - 1;
144 Объявляет — std::vector<Real> subroots(n);
145 Цикл — for (size_t i = 0; i < roots.size(); ++i)
147   Объявляет — Real denominator = (Real)1;
148   Цикл — for (size_t j = 0, k = 0; j < roots.size(); ++j)
150     Если (j != i)
152       Записывает в subroots[k++] значение roots[j]
153       Обновляет denominator операцией *= с roots[i] - roots[j]
157   Объявляет — std::array<Real, 2> delta = { -one - subroots.back(), +one - subroots.back() };
163   Объявляет — std::vector<std::array<Real, 2>> weights(n);
164   Записывает в weights[0][0] значение half * delta[0] * delta[0]
165   Записывает в weights[0][1] значение half * delta[1] * delta[1]
166   Цикл — for (size_t k = 1; k < n; ++k)
168     Объявляет — Real dk = (Real)k;
169     Объявляет — Real mult = -dk / (dk + (Real)2);
170     Записывает в weights[k][0] значение mult * delta[0] * weights[k - 1][0]
171     Записывает в weights[k][1] значение mult * delta[1] * weights[k - 1][1]
174   Операция — struct Info { int numBits; std::array<Real, 2> product; }
180   Объявляет — int numElements = (1 << static_cast<unsigned int>(n - 1));
181   Объявляет — std::vector<Info> info(numElements);
182   Записывает в info[0].numBits значение 0
183   Записывает в info[0].product[0] значение one
184   Записывает в info[0].product[1] значение one
185   Цикл — for (int ipow = 1, r = 0; ipow < numElements; ipow <<= 1, ++r)
187     Записывает в info[ipow].numBits значение 1
188     Записывает в info[ipow].product[0] значение -one - subroots[r]
189     Записывает в info[ipow].product[1] значение +one - subroots[r]
190     Цикл — for (int m = 1, j = ipow + 1; m < ipow; ++m, ++j)
192       Записывает в info[j].numBits значение info[m].numBits + 1
193       Записывает в info[j].product[0] значение info[ipow].product[0] * info[m].product[0]
195       Записывает в info[j].product[1] значение info[ipow].product[1] * info[m].product[1]
200   Объявляет — std::vector<std::array<Real, 2>> sum(n);
201   Объявляет — std::array<Real, 2> zero2 = { zero, zero };
202   Вызывает std::fill(sum.begin(), sum.end(), zero2)
203   Цикл — for (size_t k = 0; k < info.size(); ++k)
205     Обновляет sum[info[k].numBits][0] операцией += с info[k].product[0]
206     Обновляет sum[info[k].numBits][1] операцией += с info[k].product[1]
209   Объявляет — std::array<Real, 2> total = zero2;
210   Цикл — for (size_t k = 0; k < n; ++k)
212     Обновляет total[0] операцией += с weights[n - 1 - k][0] * sum[k][0]
213     Обновляет total[1] операцией += с weights[n - 1 - k][1] * sum[k][1]
216   Записывает в coefficients[i] значение (total[1] - total[0]) / denominator
```

<a id="sym-642819"></a>

## gte::Integration::GaussianQuadrature

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntegration.h, строка 221 · function

```
Real gte::Integration::GaussianQuadrature(std::vector<Real> const & roots,std::vector<Real> const & coefficients,Real a,Real b,std::function<Real (Real)> const & integrand)
```

AST · строки 221–235

```
225 Объявляет — Real const half = (Real)0.5;
226 Объявляет — Real radius = half * (b - a);
227 Объявляет — Real center = half * (b + a);
228 Объявляет — Real result = (Real)0;
229 Цикл — for (size_t i = 0; i < roots.size(); ++i)
231   Обновляет result операцией += с coefficients[i] * integrand(radius*roots[i] + center)
233 Обновляет result операцией *= с radius
234 Возвращает result
```

<a id="sym-642820"></a>

## gte::IntpAkima1::IntpAkima1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 23 · prototype

```
gte::IntpAkima1::IntpAkima1(int quantity,Real const * F)
```

[Разбор связанной реализации](symbols-0643.md#sym-642833)

Комментарий исходника

```
Construction (abstract base class).
```

<a id="sym-642821"></a>

## gte::IntpAkima1::~IntpAkima1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 26 · prototype

```
gte::IntpAkima1::~IntpAkima1()
```

[Разбор связанной реализации](symbols-0643.md#sym-642834)

Комментарий исходника

```
Abstract base class.
```

<a id="sym-642822"></a>

## gte::IntpAkima1::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 29 · prototype

```
int gte::IntpAkima1::GetQuantity() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642835)

Комментарий исходника

```
Member access.
```

<a id="sym-642823"></a>

## gte::IntpAkima1::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 30 · prototype

```
Real const * gte::IntpAkima1::GetF() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642836)

<a id="sym-642824"></a>

## gte::IntpAkima1::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 31 · prototype

```
Real gte::IntpAkima1::GetXMin() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-642825"></a>

## gte::IntpAkima1::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 32 · prototype

```
Real gte::IntpAkima1::GetXMax() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-642826"></a>

## gte::IntpAkima1::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 39 · prototype

```
Real gte::IntpAkima1::operator ()(Real x) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642837)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax.  The first operator is for function
evaluation.  The second operator is for function or derivative
evaluations.  The 'order' argument is the order of the derivative or
zero for the function itself.
```

<a id="sym-642827"></a>

## gte::IntpAkima1::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 40 · prototype

```
Real gte::IntpAkima1::operator ()(int order,Real x) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642838)

<a id="sym-642828"></a>

## gte::IntpAkima1::Polynomial::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 47 · prototype

```
Real & gte::IntpAkima1::Polynomial::operator [](int i)
```

[Разбор связанной реализации](symbols-0643.md#sym-642840)

Комментарий исходника

```
P(x) = c[0] + c[1]*x + c[2]*x^2 + c[3]*x^3
```

<a id="sym-642829"></a>

## gte::IntpAkima1::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 48 · prototype

```
Real gte::IntpAkima1::Polynomial::operator ()(Real x) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642841)

<a id="sym-642830"></a>

## gte::IntpAkima1::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 49 · prototype

```
Real gte::IntpAkima1::Polynomial::operator ()(int order,Real x) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642842)

<a id="sym-642831"></a>

## gte::IntpAkima1::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 55 · prototype

```
Real gte::IntpAkima1::ComputeDerivative(Real * slope) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642839)

<a id="sym-642832"></a>

## gte::IntpAkima1::Lookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 56 · prototype

```
void gte::IntpAkima1::Lookup(Real x,int & index,Real & dx) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-642833"></a>

## gte::IntpAkima1::IntpAkima1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 65 · function

```
gte::IntpAkima1::IntpAkima1(int quantity,Real const * F)
```

AST · строки 65–75

```
66 Инициализирует — : mQuantity(quantity), mF(F)
72 Вызывает LogAssert(mQuantity >= 3 && F, "Invalid input.")
74 Вызывает mPoly.resize(mQuantity - 1)
```

<a id="sym-642834"></a>

## gte::IntpAkima1::~IntpAkima1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 78 · function

```
gte::IntpAkima1::~IntpAkima1()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-642835"></a>

## gte::IntpAkima1::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 83 · function

```
int gte::IntpAkima1::GetQuantity() const
```

AST · строки 83–86

```
85 Возвращает mQuantity
```

<a id="sym-642836"></a>

## gte::IntpAkima1::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 89 · function

```
Real const * gte::IntpAkima1::GetF() const
```

AST · строки 89–92

```
91 Возвращает mF
```

<a id="sym-642837"></a>

## gte::IntpAkima1::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 95 · function

```
Real gte::IntpAkima1::operator ()(Real x) const
```

AST · строки 95–102

```
97 Записывает в x значение std::min(std::max(x, GetXMin()), GetXMax())
98 Объявляет — int index;
99 Объявляет — Real dx;
100 Вызывает Lookup(x, index, dx)
101 Возвращает mPoly[index](dx)
```

<a id="sym-642838"></a>

## gte::IntpAkima1::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 105 · function

```
Real gte::IntpAkima1::operator ()(int order,Real x) const
```

AST · строки 105–112

```
107 Записывает в x значение std::min(std::max(x, GetXMin()), GetXMax())
108 Объявляет — int index;
109 Объявляет — Real dx;
110 Вызывает Lookup(x, index, dx)
111 Возвращает mPoly[index](order, dx)
```

<a id="sym-642839"></a>

## gte::IntpAkima1::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 115 · function

```
Real gte::IntpAkima1::ComputeDerivative(Real * slope) const
```

AST · строки 115–148

```
117 Если (slope[1] != slope[2])
119   Если (slope[0] != slope[1])
121     Если (slope[2] != slope[3])
123       Объявляет — Real ad0 = std::abs(slope[3] - slope[2]);
124       Объявляет — Real ad1 = std::abs(slope[0] - slope[1]);
125       Возвращает (ad0 * slope[1] + ad1 * slope[2]) / (ad0 + ad1)
127     Иначе
129       Возвращает slope[2]
132   Иначе
134     Если (slope[2] != slope[3])
136       Возвращает slope[1]
138     Иначе
140       Возвращает ((Real)0.5) * (slope[1] + slope[2])
144 Иначе
146   Возвращает slope[1]
```

<a id="sym-642840"></a>

## gte::IntpAkima1::Polynomial::operator []

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 151 · function

```
Real & gte::IntpAkima1::Polynomial::operator [](int i)
```

Возвращает результат индексирования mCoeff значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mCoeff.

Границы Ctags · строки 151–154

```
153 Возвращает mCoeff[i]
```

<a id="sym-642841"></a>

## gte::IntpAkima1::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 157 · function

```
Real gte::IntpAkima1::Polynomial::operator ()(Real x) const
```

Границы Ctags · строки 157–160

```
159 Возвращает mCoeff[0] + x * (mCoeff[1] + x * (mCoeff[2] + x * mCoeff[3]))
```

<a id="sym-642842"></a>

## gte::IntpAkima1::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkima1.h, строка 163 · function

```
Real gte::IntpAkima1::Polynomial::operator ()(int order,Real x) const
```

Границы Ctags · строки 163–178

```
165 Выбор ветви — switch (order)
167   Ветка 0
168     Возвращает mCoeff[0] + x * (mCoeff[1] + x * (mCoeff[2] + x * mCoeff[3]))
169   Ветка 1
170     Возвращает mCoeff[1] + x * (((Real)2)*mCoeff[2] + x * ((Real)3) * mCoeff[3])
171   Ветка 2
172     Возвращает ((Real)2) * mCoeff[2] + x * ((Real)6) * mCoeff[3]
173   Ветка 3
174     Возвращает ((Real)6) * mCoeff[3]
177 Возвращает (Real)0
```

<a id="sym-642843"></a>

## gte::IntpAkimaNonuniform1::IntpAkimaNonuniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 22 · prototype

```
gte::IntpAkimaNonuniform1::IntpAkimaNonuniform1(int quantity,Real const * X,Real const * F)
```

[Разбор связанной реализации](symbols-0643.md#sym-642848)

Комментарий исходника

```
Construction.  The interpolator is for arbitrarily spaced x-values.
The input arrays must have 'quantity' elements and the X[] array
must store increasing values:  X[i + 1] > X[i] for all i.
```

<a id="sym-642844"></a>

## gte::IntpAkimaNonuniform1::GetX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 25 · prototype

```
Real const * gte::IntpAkimaNonuniform1::GetX() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642849)

Комментарий исходника

```
Member access.
```

<a id="sym-642845"></a>

## gte::IntpAkimaNonuniform1::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 26 · prototype

```
Real gte::IntpAkimaNonuniform1::GetXMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642850)

<a id="sym-642846"></a>

## gte::IntpAkimaNonuniform1::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 27 · prototype

```
Real gte::IntpAkimaNonuniform1::GetXMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642851)

<a id="sym-642847"></a>

## gte::IntpAkimaNonuniform1::Lookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 30 · prototype

```
void gte::IntpAkimaNonuniform1::Lookup(Real x,int & index,Real & dx) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642852)

<a id="sym-642848"></a>

## gte::IntpAkimaNonuniform1::IntpAkimaNonuniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 36 · function

```
gte::IntpAkimaNonuniform1::IntpAkimaNonuniform1(int quantity,Real const * X,Real const * F)
```

AST · строки 36–91

```
38 Инициализирует — : IntpAkima1<Real>(quantity, F), mX(X)
42 Ветка препроцессора — #if !defined(GTE_NO_LOGGER)
43   Вызывает LogAssert(X != nullptr, "Invalid input.")
44   Цикл — for (int j0 = 0, j1 = 1; j1 < quantity; ++j0, ++j1)
46     Вызывает LogAssert(X[j1] > X[j0], "Invalid input.")
51 Объявляет — std::vector<Real> slope(quantity + 3);
52 Объявляет — int i, ip1, ip2;
53 Цикл — for (i = 0, ip1 = 1, ip2 = 2; i < quantity - 1; ++i, ++ip1, ++ip2)
55   Объявляет — Real dx = X[ip1] - X[i];
56   Объявляет — Real df = F[ip1] - F[i];
57   Записывает в slope[ip2] значение df / dx
60 Записывает в slope[1] значение ((Real)2) * slope[2] - slope[3]
61 Записывает в slope[0] значение ((Real)2) * slope[1] - slope[2]
62 Записывает в slope[quantity + 1] значение ((Real)2) * slope[quantity] - slope[quantity - 1]
63 Записывает в slope[quantity + 2] значение ((Real)2) * slope[quantity + 1] - slope[quantity]
66 Объявляет — std::vector<Real> FDer(quantity);
67 Цикл — for (i = 0; i < quantity; ++i)
69   Записывает в FDer[i] значение this->ComputeDerivative(&slope[i])
73 Цикл — for (i = 0, ip1 = 1; i < quantity - 1; ++i, ++ip1)
75   Объявляет — auto& poly = this->mPoly[i];
77   Объявляет — Real F0 = F[i];
78   Объявляет — Real F1 = F[ip1];
79   Объявляет — Real FDer0 = FDer[i];
80   Объявляет — Real FDer1 = FDer[ip1];
81   Объявляет — Real df = F1 - F0;
82   Объявляет — Real dx = X[ip1] - X[i];
83   Объявляет — Real dx2 = dx * dx;
84   Объявляет — Real dx3 = dx2 * dx;
86   Записывает в poly[0] значение F0
87   Записывает в poly[1] значение FDer0
88   Записывает в poly[2] значение (((Real)3) * df - dx * (FDer1 + ((Real)2) * FDer0)) / dx2
89   Записывает в poly[3] значение (dx * (FDer0 + FDer1) - ((Real)2) * df) / dx3
```

<a id="sym-642849"></a>

## gte::IntpAkimaNonuniform1::GetX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 94 · function

```
Real const * gte::IntpAkimaNonuniform1::GetX() const
```

AST · строки 94–97

```
96 Возвращает mX
```

<a id="sym-642850"></a>

## gte::IntpAkimaNonuniform1::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 100 · function

```
Real gte::IntpAkimaNonuniform1::GetXMin() const
```

Возвращает результат индексирования mX значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mX.

AST · строки 100–103

```
102 Возвращает mX[0]
```

<a id="sym-642851"></a>

## gte::IntpAkimaNonuniform1::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 106 · function

```
Real gte::IntpAkimaNonuniform1::GetXMax() const
```

AST · строки 106–109

```
108 Возвращает mX[this->mQuantity - 1]
```

<a id="sym-642852"></a>

## gte::IntpAkimaNonuniform1::Lookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaNonuniform1.h, строка 112 · function

```
void gte::IntpAkimaNonuniform1::Lookup(Real x,int & index,Real & dx) const
```

AST · строки 112–126

```
115 Цикл — for (index = 0; index + 1 < this->mQuantity; ++index)
117   Если (x < mX[index + 1])
119     Записывает в dx значение x - mX[index]
120     Завершает вызов без значения
124 Операция — --index
125 Записывает в dx значение x - mX[index]
```

<a id="sym-642853"></a>

## gte::IntpAkimaUniform1::~IntpAkimaUniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 21 · prototype

```
gte::IntpAkimaUniform1::~IntpAkimaUniform1()
```

[Разбор связанной реализации](symbols-0643.md#sym-642859)

Комментарий исходника

```
Construction and destruction.  The interpolator is for uniformly
spaced x-values.
```

<a id="sym-642854"></a>

## gte::IntpAkimaUniform1::IntpAkimaUniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 22 · prototype

```
gte::IntpAkimaUniform1::IntpAkimaUniform1(int quantity,Real xMin,Real xSpacing,Real const * F)
```

[Разбор связанной реализации](symbols-0643.md#sym-642860)

<a id="sym-642855"></a>

## gte::IntpAkimaUniform1::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 25 · prototype

```
Real gte::IntpAkimaUniform1::GetXMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642861)

Комментарий исходника

```
Member access.
```

<a id="sym-642856"></a>

## gte::IntpAkimaUniform1::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 26 · prototype

```
Real gte::IntpAkimaUniform1::GetXMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642862)

<a id="sym-642857"></a>

## gte::IntpAkimaUniform1::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 27 · prototype

```
Real gte::IntpAkimaUniform1::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642863)

<a id="sym-642858"></a>

## gte::IntpAkimaUniform1::Lookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 30 · prototype

```
void gte::IntpAkimaUniform1::Lookup(Real x,int & index,Real & dx) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642864)

<a id="sym-642859"></a>

## gte::IntpAkimaUniform1::~IntpAkimaUniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 37 · function

```
gte::IntpAkimaUniform1::~IntpAkimaUniform1()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-642860"></a>

## gte::IntpAkimaUniform1::IntpAkimaUniform1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 42 · function

```
gte::IntpAkimaUniform1::IntpAkimaUniform1(int quantity,Real xMin,Real xSpacing,Real const * F)
```

AST · строки 42–92

```
44 Инициализирует — : IntpAkima1<Real>(quantity, F), mXMin(xMin), mXSpacing(xSpacing)
49 Вызывает LogAssert(mXSpacing > (Real)0, "Spacing must be positive.")
51 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(quantity - 1)
54 Объявляет — Real invDX = ((Real)1) / mXSpacing;
55 Объявляет — std::vector<Real> slope(quantity + 3);
56 Объявляет — int i, ip1, ip2;
57 Цикл — for (i = 0, ip1 = 1, ip2 = 2; i < quantity - 1; ++i, ++ip1, ++ip2)
59   Записывает в slope[ip2] значение (this->mF[ip1] - this->mF[i]) * invDX
62 Записывает в slope[1] значение ((Real)2) * slope[2] - slope[3]
63 Записывает в slope[0] значение ((Real)2) * slope[1] - slope[2]
64 Записывает в slope[quantity + 1] значение ((Real)2) * slope[quantity] - slope[quantity - 1]
65 Записывает в slope[quantity + 2] значение ((Real)2) * slope[quantity + 1] - slope[quantity]
68 Объявляет — std::vector<Real> FDer(quantity);
69 Цикл — for (i = 0; i < quantity; ++i)
71   Записывает в FDer[i] значение this->ComputeDerivative(&slope[i])
75 Объявляет — Real invDX2 = ((Real)1) / (mXSpacing * mXSpacing);
76 Объявляет — Real invDX3 = invDX2 / mXSpacing;
77 Цикл — for (i = 0, ip1 = 1; i < quantity - 1; ++i, ++ip1)
79   Объявляет — auto& poly = this->mPoly[i];
81   Объявляет — Real F0 = F[i];
82   Объявляет — Real F1 = F[ip1];
83   Объявляет — Real df = F1 - F0;
84   Объявляет — Real FDer0 = FDer[i];
85   Объявляет — Real FDer1 = FDer[ip1];
87   Записывает в poly[0] значение F0
88   Записывает в poly[1] значение FDer0
89   Записывает в poly[2] значение (((Real)3) * df - mXSpacing * (FDer1 + ((Real)2) * FDer0)) * invDX2
90   Записывает в poly[3] значение (mXSpacing * (FDer0 + FDer1) - ((Real)2) * df) * invDX3
```

<a id="sym-642861"></a>

## gte::IntpAkimaUniform1::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 95 · function

```
Real gte::IntpAkimaUniform1::GetXMin() const
```

AST · строки 95–98

```
97 Возвращает mXMin
```

<a id="sym-642862"></a>

## gte::IntpAkimaUniform1::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 101 · function

```
Real gte::IntpAkimaUniform1::GetXMax() const
```

AST · строки 101–104

```
103 Возвращает mXMax
```

<a id="sym-642863"></a>

## gte::IntpAkimaUniform1::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 107 · function

```
Real gte::IntpAkimaUniform1::GetXSpacing() const
```

AST · строки 107–110

```
109 Возвращает mXSpacing
```

<a id="sym-642864"></a>

## gte::IntpAkimaUniform1::Lookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform1.h, строка 113 · function

```
void gte::IntpAkimaUniform1::Lookup(Real x,int & index,Real & dx) const
```

AST · строки 113–127

```
116 Цикл — for (index = 0; index + 1 < this->mQuantity; ++index)
118   Если (x < mXMin + mXSpacing * (index + 1))
120     Записывает в dx значение x - (mXMin + mXSpacing * index)
121     Завершает вызов без значения
125 Операция — --index
126 Записывает в dx значение x - (mXMin + mXSpacing * index)
```

<a id="sym-642865"></a>

## gte::IntpAkimaUniform2::~IntpAkimaUniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 29 · prototype

```
gte::IntpAkimaUniform2::~IntpAkimaUniform2()
```

[Разбор связанной реализации](symbols-0643.md#sym-642891)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-642866"></a>

## gte::IntpAkimaUniform2::IntpAkimaUniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 30 · prototype

```
gte::IntpAkimaUniform2::IntpAkimaUniform2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F)
```

[Разбор связанной реализации](symbols-0643.md#sym-642892)

<a id="sym-642867"></a>

## gte::IntpAkimaUniform2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 34 · prototype

```
int gte::IntpAkimaUniform2::GetXBound() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642893)

Комментарий исходника

```
Member access.
```

<a id="sym-642868"></a>

## gte::IntpAkimaUniform2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 35 · prototype

```
int gte::IntpAkimaUniform2::GetYBound() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642894)

<a id="sym-642869"></a>

## gte::IntpAkimaUniform2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 36 · prototype

```
int gte::IntpAkimaUniform2::GetQuantity() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642895)

<a id="sym-642870"></a>

## gte::IntpAkimaUniform2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 37 · prototype

```
Real const * gte::IntpAkimaUniform2::GetF() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642896)

<a id="sym-642871"></a>

## gte::IntpAkimaUniform2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 38 · prototype

```
Real gte::IntpAkimaUniform2::GetXMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642897)

<a id="sym-642872"></a>

## gte::IntpAkimaUniform2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 39 · prototype

```
Real gte::IntpAkimaUniform2::GetXMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642898)

<a id="sym-642873"></a>

## gte::IntpAkimaUniform2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 40 · prototype

```
Real gte::IntpAkimaUniform2::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642899)

<a id="sym-642874"></a>

## gte::IntpAkimaUniform2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 41 · prototype

```
Real gte::IntpAkimaUniform2::GetYMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642900)

<a id="sym-642875"></a>

## gte::IntpAkimaUniform2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 42 · prototype

```
Real gte::IntpAkimaUniform2::GetYMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642901)

<a id="sym-642876"></a>

## gte::IntpAkimaUniform2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 43 · prototype

```
Real gte::IntpAkimaUniform2::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642902)

<a id="sym-642877"></a>

## gte::IntpAkimaUniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 51 · prototype

```
Real gte::IntpAkimaUniform2::operator ()(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642903)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax and ymin <= y <= ymax.  The first operator
is for function evaluation.  The second operator is for function or
derivative evaluations.  The xOrder argument is the order of the
x-derivative and the yOrder argument is the order of the y-derivative.
Both orders are zero to get the function value itself.
```

<a id="sym-642878"></a>

## gte::IntpAkimaUniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 52 · prototype

```
Real gte::IntpAkimaUniform2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642904)

<a id="sym-642879"></a>

## gte::IntpAkimaUniform2::Polynomial::Polynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 58 · prototype

```
gte::IntpAkimaUniform2::Polynomial::Polynomial()
```

[Разбор связанной реализации](symbols-0643.md#sym-642913)

<a id="sym-642880"></a>

## gte::IntpAkimaUniform2::Polynomial::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 62 · prototype

```
Real & gte::IntpAkimaUniform2::Polynomial::A(int ix,int iy)
```

[Разбор связанной реализации](symbols-0643.md#sym-642914)

Комментарий исходника

```
P(x,y) = (1,x,x^2,x^3)*A*(1,y,y^2,y^3).  The matrix term A[ix][iy]
corresponds to the polynomial term x^{ix} y^{iy}.
```

<a id="sym-642881"></a>

## gte::IntpAkimaUniform2::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 63 · prototype

```
Real gte::IntpAkimaUniform2::Polynomial::operator ()(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642915)

<a id="sym-642882"></a>

## gte::IntpAkimaUniform2::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 64 · prototype

```
Real gte::IntpAkimaUniform2::Polynomial::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642916)

<a id="sym-642883"></a>

## gte::IntpAkimaUniform2::GetFX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 71 · prototype

```
void gte::IntpAkimaUniform2::GetFX(Array2<Real> const & F,Array2<Real> & FX)
```

[Разбор связанной реализации](symbols-0643.md#sym-642905)

Комментарий исходника

```
Support for construction.
```

<a id="sym-642884"></a>

## gte::IntpAkimaUniform2::GetFY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 72 · prototype

```
void gte::IntpAkimaUniform2::GetFY(Array2<Real> const & F,Array2<Real> & FY)
```

[Разбор связанной реализации](symbols-0643.md#sym-642906)

<a id="sym-642885"></a>

## gte::IntpAkimaUniform2::GetFXY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 73 · prototype

```
void gte::IntpAkimaUniform2::GetFXY(Array2<Real> const & F,Array2<Real> & FXY)
```

[Разбор связанной реализации](symbols-0643.md#sym-642907)

<a id="sym-642886"></a>

## gte::IntpAkimaUniform2::GetPolynomials

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 74 · prototype

```
void gte::IntpAkimaUniform2::GetPolynomials(Array2<Real> const & F,Array2<Real> const & FX,Array2<Real> const & FY,Array2<Real> const & FXY)
```

[Разбор связанной реализации](symbols-0643.md#sym-642908)

<a id="sym-642887"></a>

## gte::IntpAkimaUniform2::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 76 · prototype

```
Real gte::IntpAkimaUniform2::ComputeDerivative(Real const * slope) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642909)

<a id="sym-642888"></a>

## gte::IntpAkimaUniform2::Construct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 77 · prototype

```
void gte::IntpAkimaUniform2::Construct(Polynomial & poly,Real const F[2][2],Real const FX[2][2],Real const FY[2][2],Real const FXY[2][2])
```

[Разбор связанной реализации](symbols-0643.md#sym-642910)

<a id="sym-642889"></a>

## gte::IntpAkimaUniform2::XLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 81 · prototype

```
void gte::IntpAkimaUniform2::XLookup(Real x,int & xIndex,Real & dx) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642911)

Комментарий исходника

```
Support for evaluation.
```

<a id="sym-642890"></a>

## gte::IntpAkimaUniform2::YLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 82 · prototype

```
void gte::IntpAkimaUniform2::YLookup(Real y,int & yIndex,Real & dy) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642912)

<a id="sym-642891"></a>

## gte::IntpAkimaUniform2::~IntpAkimaUniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 93 · function

```
gte::IntpAkimaUniform2::~IntpAkimaUniform2()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-642892"></a>

## gte::IntpAkimaUniform2::IntpAkimaUniform2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 98 · function

```
gte::IntpAkimaUniform2::IntpAkimaUniform2(int xBound,int yBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real const * F)
```

AST · строки 98–133

```
100 Инициализирует — : mXBound(xBound), mYBound(yBound), mQuantity(xBound * yBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mF(F), mPoly(xBound - 1, mYBound - 1)
113 Вызывает LogAssert(mXBound >= 3 && mYBound >= 3 && mF, "Invalid input.")
114 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0, "Invalid input.")
116 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
117 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
120 Объявляет — Array2<Real> Fmap(mXBound, mYBound, const_cast<Real*>(mF));
123 Объявляет — Array2<Real> FX(mXBound, mYBound), FY(mXBound, mYBound);
124 Вызывает GetFX(Fmap, FX)
125 Вызывает GetFY(Fmap, FY)
128 Объявляет — Array2<Real> FXY(mXBound, mYBound);
129 Вызывает GetFXY(Fmap, FXY)
132 Вызывает GetPolynomials(Fmap, FX, FY, FXY)
```

<a id="sym-642893"></a>

## gte::IntpAkimaUniform2::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 136 · function

```
int gte::IntpAkimaUniform2::GetXBound() const
```

AST · строки 136–139

```
138 Возвращает mXBound
```

<a id="sym-642894"></a>

## gte::IntpAkimaUniform2::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 142 · function

```
int gte::IntpAkimaUniform2::GetYBound() const
```

AST · строки 142–145

```
144 Возвращает mYBound
```

<a id="sym-642895"></a>

## gte::IntpAkimaUniform2::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 148 · function

```
int gte::IntpAkimaUniform2::GetQuantity() const
```

AST · строки 148–151

```
150 Возвращает mQuantity
```

<a id="sym-642896"></a>

## gte::IntpAkimaUniform2::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 154 · function

```
Real const * gte::IntpAkimaUniform2::GetF() const
```

AST · строки 154–157

```
156 Возвращает mF
```

<a id="sym-642897"></a>

## gte::IntpAkimaUniform2::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 160 · function

```
Real gte::IntpAkimaUniform2::GetXMin() const
```

AST · строки 160–163

```
162 Возвращает mXMin
```

<a id="sym-642898"></a>

## gte::IntpAkimaUniform2::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 166 · function

```
Real gte::IntpAkimaUniform2::GetXMax() const
```

AST · строки 166–169

```
168 Возвращает mXMax
```

<a id="sym-642899"></a>

## gte::IntpAkimaUniform2::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 172 · function

```
Real gte::IntpAkimaUniform2::GetXSpacing() const
```

AST · строки 172–175

```
174 Возвращает mXSpacing
```

<a id="sym-642900"></a>

## gte::IntpAkimaUniform2::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 178 · function

```
Real gte::IntpAkimaUniform2::GetYMin() const
```

AST · строки 178–181

```
180 Возвращает mYMin
```

<a id="sym-642901"></a>

## gte::IntpAkimaUniform2::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 184 · function

```
Real gte::IntpAkimaUniform2::GetYMax() const
```

AST · строки 184–187

```
186 Возвращает mYMax
```

<a id="sym-642902"></a>

## gte::IntpAkimaUniform2::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 190 · function

```
Real gte::IntpAkimaUniform2::GetYSpacing() const
```

AST · строки 190–193

```
192 Возвращает mYSpacing
```

<a id="sym-642903"></a>

## gte::IntpAkimaUniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 196 · function

```
Real gte::IntpAkimaUniform2::operator ()(Real x,Real y) const
```

AST · строки 196–205

```
198 Записывает в x значение std::min(std::max(x, mXMin), mXMax)
199 Записывает в y значение std::min(std::max(y, mYMin), mYMax)
200 Объявляет — int ix, iy;
201 Объявляет — Real dx, dy;
202 Вызывает XLookup(x, ix, dx)
203 Вызывает YLookup(y, iy, dy)
204 Возвращает mPoly[iy][ix](dx, dy)
```

<a id="sym-642904"></a>

## gte::IntpAkimaUniform2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 208 · function

```
Real gte::IntpAkimaUniform2::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

AST · строки 208–218

```
211 Записывает в x значение std::min(std::max(x, mXMin), mXMax)
212 Записывает в y значение std::min(std::max(y, mYMin), mYMax)
213 Объявляет — int ix, iy;
214 Объявляет — Real dx, dy;
215 Вызывает XLookup(x, ix, dx)
216 Вызывает YLookup(y, iy, dy)
217 Возвращает mPoly[iy][ix](xOrder, yOrder, dx, dy)
```

<a id="sym-642905"></a>

## gte::IntpAkimaUniform2::GetFX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 221 · function

```
void gte::IntpAkimaUniform2::GetFX(Array2<Real> const & F,Array2<Real> & FX)
```

AST · строки 221–246

```
223 Объявляет — Array2<Real> slope(mXBound + 3, mYBound);
224 Объявляет — Real invDX = ((Real)1) / mXSpacing;
225 Объявляет — int ix, iy;
226 Цикл — for (iy = 0; iy < mYBound; ++iy)
228   Цикл — for (ix = 0; ix < mXBound - 1; ++ix)
230     Записывает в slope[iy][ix + 2] значение (F[iy][ix + 1] - F[iy][ix]) * invDX
233   Записывает в slope[iy][1] значение ((Real)2) * slope[iy][2] - slope[iy][3]
234   Записывает в slope[iy][0] значение ((Real)2) * slope[iy][1] - slope[iy][2]
235   Записывает в slope[iy][mXBound + 1] значение ((Real)2) * slope[iy][mXBound] - slope[iy][mXBound - 1]
236   Записывает в slope[iy][mXBound + 2] значение ((Real)2) * slope[iy][mXBound + 1] - slope[iy][mXBound]
239 Цикл — for (iy = 0; iy < mYBound; ++iy)
241   Цикл — for (ix = 0; ix < mXBound; ++ix)
243     Записывает в FX[iy][ix] значение ComputeDerivative(slope[iy] + ix)
```

<a id="sym-642906"></a>

## gte::IntpAkimaUniform2::GetFY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 249 · function

```
void gte::IntpAkimaUniform2::GetFY(Array2<Real> const & F,Array2<Real> & FY)
```

AST · строки 249–274

```
251 Объявляет — Array2<Real> slope(mYBound + 3, mXBound);
252 Объявляет — Real invDY = ((Real)1) / mYSpacing;
253 Объявляет — int ix, iy;
254 Цикл — for (ix = 0; ix < mXBound; ++ix)
256   Цикл — for (iy = 0; iy < mYBound - 1; ++iy)
258     Записывает в slope[ix][iy + 2] значение (F[iy + 1][ix] - F[iy][ix]) * invDY
261   Записывает в slope[ix][1] значение ((Real)2) * slope[ix][2] - slope[ix][3]
262   Записывает в slope[ix][0] значение ((Real)2) * slope[ix][1] - slope[ix][2]
263   Записывает в slope[ix][mYBound + 1] значение ((Real)2) * slope[ix][mYBound] - slope[ix][mYBound - 1]
264   Записывает в slope[ix][mYBound + 2] значение ((Real)2) * slope[ix][mYBound + 1] - slope[ix][mYBound]
267 Цикл — for (ix = 0; ix < mXBound; ++ix)
269   Цикл — for (iy = 0; iy < mYBound; ++iy)
271     Записывает в FY[iy][ix] значение ComputeDerivative(slope[ix] + iy)
```

<a id="sym-642907"></a>

## gte::IntpAkimaUniform2::GetFXY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 277 · function

```
void gte::IntpAkimaUniform2::GetFXY(Array2<Real> const & F,Array2<Real> & FXY)
```

AST · строки 277–369

```
279 Объявляет — int xBoundM1 = mXBound - 1;
280 Объявляет — int yBoundM1 = mYBound - 1;
281 Объявляет — int ix0 = xBoundM1, ix1 = ix0 - 1, ix2 = ix1 - 1;
282 Объявляет — int iy0 = yBoundM1, iy1 = iy0 - 1, iy2 = iy1 - 1;
283 Объявляет — int ix, iy;
285 Объявляет — Real invDXDY = ((Real)1) / (mXSpacing * mYSpacing);
288 Записывает в FXY[0][0] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[0][0] - ((Real)12)*F[0][1] + ((Real)3)*F[0][2] - ((Real)12)*F[1][0] + ((Real)16)*F[1][1] - ((Real)4)*F[1][2] + ((Real)3)*F[2][0] - ((Real)4)*F[2][1] + F[2][2])
299 Записывает в FXY[0][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[0][ix0] - ((Real)12)*F[0][ix1] + ((Real)3)*F[0][ix2] - ((Real)12)*F[1][ix0] + ((Real)16)*F[1][ix1] - ((Real)4)*F[1][ix2] + ((Real)3)*F[2][ix0] - ((Real)4)*F[2][ix1] + F[2][ix2])
310 Записывает в FXY[yBoundM1][0] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iy0][0] - ((Real)12)*F[iy0][1] + ((Real)3)*F[iy0][2] - ((Real)12)*F[iy1][0] + ((Real)16)*F[iy1][1] - ((Real)4)*F[iy1][2] + ((Real)3)*F[iy2][0] - ((Real)4)*F[iy2][1] + F[iy2][2])
321 Записывает в FXY[yBoundM1][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iy0][ix0] - ((Real)12)*F[iy0][ix1] + ((Real)3)*F[iy0][ix2] - ((Real)12)*F[iy1][ix0] + ((Real)16)*F[iy1][ix1] - ((Real)4)*F[iy1][ix2] + ((Real)3)*F[iy2][ix0] - ((Real)4)*F[iy2][ix1] + F[iy2][ix2])
333 Цикл — for (ix = 1; ix < xBoundM1; ++ix)
335   Записывает в FXY[0][ix] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[0][ix - 1] - F[0][ix + 1]) - ((Real)4)*(F[1][ix - 1] - F[1][ix + 1]) + (F[2][ix - 1] - F[2][ix + 1]))
340   Записывает в FXY[yBoundM1][ix] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iy0][ix - 1] - F[iy0][ix + 1]) - ((Real)4)*(F[iy1][ix - 1] - F[iy1][ix + 1]) + (F[iy2][ix - 1] - F[iy2][ix + 1]))
347 Цикл — for (iy = 1; iy < yBoundM1; ++iy)
349   Записывает в FXY[iy][0] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iy - 1][0] - F[iy + 1][0]) - ((Real)4)*(F[iy - 1][1] - F[iy + 1][1]) + (F[iy - 1][2] - F[iy + 1][2]))
354   Записывает в FXY[iy][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iy - 1][ix0] - F[iy + 1][ix0]) - ((Real)4)*(F[iy - 1][ix1] - F[iy + 1][ix1]) + (F[iy - 1][ix2] - F[iy + 1][ix2]))
361 Цикл — for (iy = 1; iy < yBoundM1; ++iy)
363   Цикл — for (ix = 1; ix < xBoundM1; ++ix)
365     Записывает в FXY[iy][ix] значение ((Real)0.25)*invDXDY*(F[iy - 1][ix - 1] - F[iy - 1][ix + 1] - F[iy + 1][ix - 1] + F[iy + 1][ix + 1])
```

<a id="sym-642908"></a>

## gte::IntpAkimaUniform2::GetPolynomials

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 372 · function

```
void gte::IntpAkimaUniform2::GetPolynomials(Array2<Real> const & F,Array2<Real> const & FX,Array2<Real> const & FY,Array2<Real> const & FXY)
```

AST · строки 372–410

```
375 Объявляет — int xBoundM1 = mXBound - 1;
376 Объявляет — int yBoundM1 = mYBound - 1;
377 Цикл — for (int iy = 0; iy < yBoundM1; ++iy)
379   Цикл — for (int ix = 0; ix < xBoundM1; ++ix)
383     Объявляет — Real G[2][2] = { { F[iy][ix], F[iy + 1][ix] }, { F[iy][ix + 1], F[iy + 1][ix + 1] } };
389     Объявляет — Real GX[2][2] = { { FX[iy][ix], FX[iy + 1][ix] }, { FX[iy][ix + 1], FX[iy + 1][ix + 1] } };
395     Объявляет — Real GY[2][2] = { { FY[iy][ix], FY[iy + 1][ix] }, { FY[iy][ix + 1], FY[iy + 1][ix + 1] } };
401     Объявляет — Real GXY[2][2] = { { FXY[iy][ix], FXY[iy + 1][ix] }, { FXY[iy][ix + 1], FXY[iy + 1][ix + 1] } };
407     Вызывает Construct(mPoly[iy][ix], G, GX, GY, GXY)
```

<a id="sym-642909"></a>

## gte::IntpAkimaUniform2::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 413 · function

```
Real gte::IntpAkimaUniform2::ComputeDerivative(Real const * slope) const
```

AST · строки 413–446

```
415 Если (slope[1] != slope[2])
417   Если (slope[0] != slope[1])
419     Если (slope[2] != slope[3])
421       Объявляет — Real ad0 = std::abs(slope[3] - slope[2]);
422       Объявляет — Real ad1 = std::abs(slope[0] - slope[1]);
423       Возвращает (ad0 * slope[1] + ad1 * slope[2]) / (ad0 + ad1)
425     Иначе
427       Возвращает slope[2]
430   Иначе
432     Если (slope[2] != slope[3])
434       Возвращает slope[1]
436     Иначе
438       Возвращает ((Real)0.5) * (slope[1] + slope[2])
442 Иначе
444   Возвращает slope[1]
```

<a id="sym-642910"></a>

## gte::IntpAkimaUniform2::Construct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 449 · function

```
void gte::IntpAkimaUniform2::Construct(Polynomial & poly,Real const F[2][2],Real const FX[2][2],Real const FY[2][2],Real const FXY[2][2])
```

AST · строки 449–491

```
452 Объявляет — Real dx = mXSpacing;
453 Объявляет — Real dy = mYSpacing;
454 Объявляет — Real invDX = ((Real)1) / dx, invDX2 = invDX*invDX;
455 Объявляет — Real invDY = ((Real)1) / dy, invDY2 = invDY*invDY;
456 Объявляет — Real b0, b1, b2, b3;
458 Записывает в poly.A(0, 0) значение F[0][0]
459 Записывает в poly.A(1, 0) значение FX[0][0]
460 Записывает в poly.A(0, 1) значение FY[0][0]
461 Записывает в poly.A(1, 1) значение FXY[0][0]
463 Записывает в b0 значение (F[1][0] - poly(0, 0, dx, (Real)0))*invDX2
464 Записывает в b1 значение (FX[1][0] - poly(1, 0, dx, (Real)0))*invDX
465 Записывает в poly.A(2, 0) значение ((Real)3)*b0 - b1
466 Записывает в poly.A(3, 0) значение (-((Real)2)*b0 + b1)*invDX
468 Записывает в b0 значение (F[0][1] - poly(0, 0, (Real)0, dy))*invDY2
469 Записывает в b1 значение (FY[0][1] - poly(0, 1, (Real)0, dy))*invDY
470 Записывает в poly.A(0, 2) значение ((Real)3)*b0 - b1
471 Записывает в poly.A(0, 3) значение (-((Real)2)*b0 + b1)*invDY
473 Записывает в b0 значение (FY[1][0] - poly(0, 1, dx, (Real)0))*invDX2
474 Записывает в b1 значение (FXY[1][0] - poly(1, 1, dx, (Real)0))*invDX
475 Записывает в poly.A(2, 1) значение ((Real)3)*b0 - b1
476 Записывает в poly.A(3, 1) значение (-((Real)2)*b0 + b1)*invDX
478 Записывает в b0 значение (FX[0][1] - poly(1, 0, (Real)0, dy))*invDY2
479 Записывает в b1 значение (FXY[0][1] - poly(1, 1, (Real)0, dy))*invDY
480 Записывает в poly.A(1, 2) значение ((Real)3)*b0 - b1
481 Записывает в poly.A(1, 3) значение (-((Real)2)*b0 + b1)*invDY
483 Записывает в b0 значение (F[1][1] - poly(0, 0, dx, dy))*invDX2*invDY2
484 Записывает в b1 значение (FX[1][1] - poly(1, 0, dx, dy))*invDX*invDY2
485 Записывает в b2 значение (FY[1][1] - poly(0, 1, dx, dy))*invDX2*invDY
486 Записывает в b3 значение (FXY[1][1] - poly(1, 1, dx, dy))*invDX*invDY
487 Записывает в poly.A(2, 2) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
488 Записывает в poly.A(3, 2) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDX
489 Записывает в poly.A(2, 3) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDY
490 Записывает в poly.A(3, 3) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDX*invDY
```

<a id="sym-642911"></a>

## gte::IntpAkimaUniform2::XLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 494 · function

```
void gte::IntpAkimaUniform2::XLookup(Real x,int & xIndex,Real & dx) const
```

AST · строки 494–507

```
496 Цикл — for (xIndex = 0; xIndex + 1 < mXBound; ++xIndex)
498   Если (x < mXMin + mXSpacing*(xIndex + 1))
500     Записывает в dx значение x - (mXMin + mXSpacing*xIndex)
501     Завершает вызов без значения
505 Операция — --xIndex
506 Записывает в dx значение x - (mXMin + mXSpacing*xIndex)
```

<a id="sym-642912"></a>

## gte::IntpAkimaUniform2::YLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 510 · function

```
void gte::IntpAkimaUniform2::YLookup(Real y,int & yIndex,Real & dy) const
```

AST · строки 510–523

```
512 Цикл — for (yIndex = 0; yIndex + 1 < mYBound; ++yIndex)
514   Если (y < mYMin + mYSpacing*(yIndex + 1))
516     Записывает в dy значение y - (mYMin + mYSpacing*yIndex)
517     Завершает вызов без значения
521 Операция — yIndex--
522 Записывает в dy значение y - (mYMin + mYSpacing*yIndex)
```

<a id="sym-642913"></a>

## gte::IntpAkimaUniform2::Polynomial::Polynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 526 · function

```
gte::IntpAkimaUniform2::Polynomial::Polynomial()
```

Границы Ctags · строки 526–529

```
528 Вызывает memset(&mCoeff[0][0], 0, 16 * sizeof(Real))
```

<a id="sym-642914"></a>

## gte::IntpAkimaUniform2::Polynomial::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 532 · function

```
Real & gte::IntpAkimaUniform2::Polynomial::A(int ix,int iy)
```

Границы Ctags · строки 532–535

```
534 Возвращает mCoeff[ix][iy]
```

<a id="sym-642915"></a>

## gte::IntpAkimaUniform2::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 538 · function

```
Real gte::IntpAkimaUniform2::Polynomial::operator ()(Real x,Real y) const
```

Границы Ctags · строки 538–547

```
540 Объявляет — Real B[4];
541 Цикл — for (int i = 0; i <= 3; ++i)
543   Записывает в B[i] значение mCoeff[i][0] + y*(mCoeff[i][1] + y*(mCoeff[i][2] + y*mCoeff[i][3]))
546 Возвращает B[0] + x*(B[1] + x*(B[2] + x*B[3]))
```

<a id="sym-642916"></a>

## gte::IntpAkimaUniform2::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform2.h, строка 550 · function

```
Real gte::IntpAkimaUniform2::Polynomial::operator ()(int xOrder,int yOrder,Real x,Real y) const
```

Границы Ctags · строки 550–625

```
553 Объявляет — Real xPow[4];
554 Выбор ветви — switch (xOrder)
556   Ветка 0
557     Записывает в xPow[0] значение (Real)1
558     Записывает в xPow[1] значение x
559     Записывает в xPow[2] значение x * x
560     Записывает в xPow[3] значение x * x * x
561     Выходит из ближайшего цикла или switch — break;
562   Ветка 1
563     Записывает в xPow[0] значение (Real)0
564     Записывает в xPow[1] значение (Real)1
565     Записывает в xPow[2] значение ((Real)2) * x
566     Записывает в xPow[3] значение ((Real)3) * x * x
567     Выходит из ближайшего цикла или switch — break;
568   Ветка 2
569     Записывает в xPow[0] значение (Real)0
570     Записывает в xPow[1] значение (Real)0
571     Записывает в xPow[2] значение (Real)2
572     Записывает в xPow[3] значение ((Real)6) * x
573     Выходит из ближайшего цикла или switch — break;
574   Ветка 3
575     Записывает в xPow[0] значение (Real)0
576     Записывает в xPow[1] значение (Real)0
577     Записывает в xPow[2] значение (Real)0
578     Записывает в xPow[3] значение (Real)6
579     Выходит из ближайшего цикла или switch — break;
580   Ветка default
581     Возвращает (Real)0
584 Объявляет — Real yPow[4];
585 Выбор ветви — switch (yOrder)
587   Ветка 0
588     Записывает в yPow[0] значение (Real)1
589     Записывает в yPow[1] значение y
590     Записывает в yPow[2] значение y * y
591     Записывает в yPow[3] значение y * y * y
592     Выходит из ближайшего цикла или switch — break;
593   Ветка 1
594     Записывает в yPow[0] значение (Real)0
595     Записывает в yPow[1] значение (Real)1
596     Записывает в yPow[2] значение ((Real)2) * y
597     Записывает в yPow[3] значение ((Real)3) * y * y
598     Выходит из ближайшего цикла или switch — break;
599   Ветка 2
600     Записывает в yPow[0] значение (Real)0
601     Записывает в yPow[1] значение (Real)0
602     Записывает в yPow[2] значение (Real)2
603     Записывает в yPow[3] значение ((Real)6) * y
604     Выходит из ближайшего цикла или switch — break;
605   Ветка 3
606     Записывает в yPow[0] значение (Real)0
607     Записывает в yPow[1] значение (Real)0
608     Записывает в yPow[2] значение (Real)0
609     Записывает в yPow[3] значение (Real)6
610     Выходит из ближайшего цикла или switch — break;
611   Ветка default
612     Возвращает (Real)0
615 Объявляет — Real p = (Real)0;
616 Цикл — for (int iy = 0; iy <= 3; ++iy)
618   Цикл — for (int ix = 0; ix <= 3; ++ix)
620     Обновляет p операцией += с mCoeff[ix][iy] * xPow[ix] * yPow[iy]
624 Возвращает p
```

<a id="sym-642917"></a>

## gte::IntpAkimaUniform3::~IntpAkimaUniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 30 · prototype

```
gte::IntpAkimaUniform3::~IntpAkimaUniform3()
```

[Разбор связанной реализации](symbols-0643.md#sym-642952)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-642918"></a>

## gte::IntpAkimaUniform3::IntpAkimaUniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 31 · prototype

```
gte::IntpAkimaUniform3::IntpAkimaUniform3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F)
```

[Разбор связанной реализации](symbols-0643.md#sym-642953)

<a id="sym-642919"></a>

## gte::IntpAkimaUniform3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 36 · prototype

```
int gte::IntpAkimaUniform3::GetXBound() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642954)

Комментарий исходника

```
Member access.
```

<a id="sym-642920"></a>

## gte::IntpAkimaUniform3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 37 · prototype

```
int gte::IntpAkimaUniform3::GetYBound() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642955)

<a id="sym-642921"></a>

## gte::IntpAkimaUniform3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 38 · prototype

```
int gte::IntpAkimaUniform3::GetZBound() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642956)

<a id="sym-642922"></a>

## gte::IntpAkimaUniform3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 39 · prototype

```
int gte::IntpAkimaUniform3::GetQuantity() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642957)

<a id="sym-642923"></a>

## gte::IntpAkimaUniform3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 40 · prototype

```
Real const * gte::IntpAkimaUniform3::GetF() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642958)

<a id="sym-642924"></a>

## gte::IntpAkimaUniform3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 41 · prototype

```
Real gte::IntpAkimaUniform3::GetXMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642959)

<a id="sym-642925"></a>

## gte::IntpAkimaUniform3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 42 · prototype

```
Real gte::IntpAkimaUniform3::GetXMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642960)

<a id="sym-642926"></a>

## gte::IntpAkimaUniform3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 43 · prototype

```
Real gte::IntpAkimaUniform3::GetXSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642961)

<a id="sym-642927"></a>

## gte::IntpAkimaUniform3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 44 · prototype

```
Real gte::IntpAkimaUniform3::GetYMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642962)

<a id="sym-642928"></a>

## gte::IntpAkimaUniform3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 45 · prototype

```
Real gte::IntpAkimaUniform3::GetYMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642963)

<a id="sym-642929"></a>

## gte::IntpAkimaUniform3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 46 · prototype

```
Real gte::IntpAkimaUniform3::GetYSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642964)

<a id="sym-642930"></a>

## gte::IntpAkimaUniform3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 47 · prototype

```
Real gte::IntpAkimaUniform3::GetZMin() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642965)

<a id="sym-642931"></a>

## gte::IntpAkimaUniform3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 48 · prototype

```
Real gte::IntpAkimaUniform3::GetZMax() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642966)

<a id="sym-642932"></a>

## gte::IntpAkimaUniform3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 49 · prototype

```
Real gte::IntpAkimaUniform3::GetZSpacing() const
```

[Разбор связанной реализации](symbols-0643.md#sym-642967)

<a id="sym-642933"></a>

## gte::IntpAkimaUniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 58 · prototype

```
Real gte::IntpAkimaUniform3::operator ()(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642968)

Комментарий исходника

```
Evaluate the function and its derivatives.  The functions clamp the
inputs to xmin <= x <= xmax, ymin <= y <= ymax, and zmin <= z <= zmax.
The first operator is for function evaluation.  The second operator is
for function or derivative evaluations.  The xOrder argument is the
order of the x-derivative, the yOrder argument is the order of the
y-derivative, and the zOrder argument is the order of the z-derivative.
All orders are zero to get the function value itself.
```

<a id="sym-642934"></a>

## gte::IntpAkimaUniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 59 · prototype

```
Real gte::IntpAkimaUniform3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642969)

<a id="sym-642935"></a>

## gte::IntpAkimaUniform3::Polynomial::Polynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 65 · prototype

```
gte::IntpAkimaUniform3::Polynomial::Polynomial()
```

[Разбор связанной реализации](symbols-0643.md#sym-642983)

<a id="sym-642936"></a>

## gte::IntpAkimaUniform3::Polynomial::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 70 · prototype

```
Real & gte::IntpAkimaUniform3::Polynomial::A(int ix,int iy,int iz)
```

[Разбор связанной реализации](symbols-0643.md#sym-642984)

Комментарий исходника

```
P(x,y,z) = sum_{i=0}^3 sum_{j=0}^3 sum_{k=0}^3 a_{ijk} x^i y^j z^k.
The tensor term A[ix][iy][iz] corresponds to the polynomial term
x^{ix} y^{iy} z^{iz}.
```

<a id="sym-642937"></a>

## gte::IntpAkimaUniform3::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 71 · prototype

```
Real gte::IntpAkimaUniform3::Polynomial::operator ()(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642985)

<a id="sym-642938"></a>

## gte::IntpAkimaUniform3::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 72 · prototype

```
Real gte::IntpAkimaUniform3::Polynomial::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642986)

<a id="sym-642939"></a>

## gte::IntpAkimaUniform3::GetFX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 79 · prototype

```
void gte::IntpAkimaUniform3::GetFX(Array3<Real> const & F,Array3<Real> & FX)
```

[Разбор связанной реализации](symbols-0643.md#sym-642970)

Комментарий исходника

```
Support for construction.
```

<a id="sym-642940"></a>

## gte::IntpAkimaUniform3::GetFY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 80 · prototype

```
void gte::IntpAkimaUniform3::GetFY(Array3<Real> const & F,Array3<Real> & FY)
```

[Разбор связанной реализации](symbols-0643.md#sym-642971)

<a id="sym-642941"></a>

## gte::IntpAkimaUniform3::GetFZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 81 · prototype

```
void gte::IntpAkimaUniform3::GetFZ(Array3<Real> const & F,Array3<Real> & FZ)
```

[Разбор связанной реализации](symbols-0643.md#sym-642972)

<a id="sym-642942"></a>

## gte::IntpAkimaUniform3::GetFXY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 82 · prototype

```
void gte::IntpAkimaUniform3::GetFXY(Array3<Real> const & F,Array3<Real> & FXY)
```

[Разбор связанной реализации](symbols-0643.md#sym-642973)

<a id="sym-642943"></a>

## gte::IntpAkimaUniform3::GetFXZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 83 · prototype

```
void gte::IntpAkimaUniform3::GetFXZ(Array3<Real> const & F,Array3<Real> & FXZ)
```

[Разбор связанной реализации](symbols-0643.md#sym-642974)

<a id="sym-642944"></a>

## gte::IntpAkimaUniform3::GetFYZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 84 · prototype

```
void gte::IntpAkimaUniform3::GetFYZ(Array3<Real> const & F,Array3<Real> & FYZ)
```

[Разбор связанной реализации](symbols-0643.md#sym-642975)

<a id="sym-642945"></a>

## gte::IntpAkimaUniform3::GetFXYZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 85 · prototype

```
void gte::IntpAkimaUniform3::GetFXYZ(Array3<Real> const & F,Array3<Real> & FXYZ)
```

[Разбор связанной реализации](symbols-0643.md#sym-642976)

<a id="sym-642946"></a>

## gte::IntpAkimaUniform3::GetPolynomials

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 86 · prototype

```
void gte::IntpAkimaUniform3::GetPolynomials(Array3<Real> const & F,Array3<Real> const & FX,Array3<Real> const & FY,Array3<Real> const & FZ,Array3<Real> const & FXY,Array3<Real> const & FXZ,Array3<Real> const & FYZ,Array3<Real> const & FXYZ)
```

[Разбор связанной реализации](symbols-0643.md#sym-642977)

<a id="sym-642947"></a>

## gte::IntpAkimaUniform3::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 90 · prototype

```
Real gte::IntpAkimaUniform3::ComputeDerivative(Real const * slope) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642978)

<a id="sym-642948"></a>

## gte::IntpAkimaUniform3::Construct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 91 · prototype

```
void gte::IntpAkimaUniform3::Construct(Polynomial & poly,Real const F[2][2][2],Real const FX[2][2][2],Real const FY[2][2][2],Real const FZ[2][2][2],Real const FXY[2][2][2],Real const FXZ[2][2][2],Real const FYZ[2][2][2],Real const FXYZ[2][2][2])
```

[Разбор связанной реализации](symbols-0643.md#sym-642979)

<a id="sym-642949"></a>

## gte::IntpAkimaUniform3::XLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 97 · prototype

```
void gte::IntpAkimaUniform3::XLookup(Real x,int & xIndex,Real & dx) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642980)

<a id="sym-642950"></a>

## gte::IntpAkimaUniform3::YLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 98 · prototype

```
void gte::IntpAkimaUniform3::YLookup(Real y,int & yIndex,Real & dy) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642981)

<a id="sym-642951"></a>

## gte::IntpAkimaUniform3::ZLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 99 · prototype

```
void gte::IntpAkimaUniform3::ZLookup(Real z,int & zIndex,Real & dz) const
```

[Разбор связанной реализации](symbols-0643.md#sym-642982)

<a id="sym-642952"></a>

## gte::IntpAkimaUniform3::~IntpAkimaUniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 111 · function

```
gte::IntpAkimaUniform3::~IntpAkimaUniform3()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-642953"></a>

## gte::IntpAkimaUniform3::IntpAkimaUniform3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 116 · function

```
gte::IntpAkimaUniform3::IntpAkimaUniform3(int xBound,int yBound,int zBound,Real xMin,Real xSpacing,Real yMin,Real ySpacing,Real zMin,Real zSpacing,Real const * F)
```

AST · строки 116–169

```
119 Инициализирует — : mXBound(xBound), mYBound(yBound), mZBound(zBound), mQuantity(xBound * yBound * zBound), mXMin(xMin), mXSpacing(xSpacing), mYMin(yMin), mYSpacing(ySpacing), mZMin(zMin), mZSpacing(zSpacing), mF(F), mPoly(xBound - 1, yBound - 1, zBound - 1)
135 Вызывает LogAssert(mXBound >= 3 && mYBound >= 3 && mZBound >= 3 && mF, "Invalid input.")
137 Вызывает LogAssert(mXSpacing > (Real)0 && mYSpacing > (Real)0 && mZSpacing > (Real)0, "Invalid input.")
140 Записывает в mXMax значение mXMin + mXSpacing * static_cast<Real>(mXBound - 1)
141 Записывает в mYMax значение mYMin + mYSpacing * static_cast<Real>(mYBound - 1)
142 Записывает в mZMax значение mZMin + mZSpacing * static_cast<Real>(mZBound - 1)
145 Объявляет — Array3<Real> Fmap(mXBound, mYBound, mZBound, const_cast<Real*>(mF));
148 Объявляет — Array3<Real> FX(mXBound, mYBound, mZBound);
149 Объявляет — Array3<Real> FY(mXBound, mYBound, mZBound);
150 Объявляет — Array3<Real> FZ(mXBound, mYBound, mZBound);
151 Вызывает GetFX(Fmap, FX)
152 Вызывает GetFX(Fmap, FY)
153 Вызывает GetFX(Fmap, FZ)
156 Объявляет — Array3<Real> FXY(mXBound, mYBound, mZBound);
157 Объявляет — Array3<Real> FXZ(mXBound, mYBound, mZBound);
158 Объявляет — Array3<Real> FYZ(mXBound, mYBound, mZBound);
159 Вызывает GetFX(Fmap, FXY)
160 Вызывает GetFX(Fmap, FXZ)
161 Вызывает GetFX(Fmap, FYZ)
164 Объявляет — Array3<Real> FXYZ(mXBound, mYBound, mZBound);
165 Вызывает GetFXYZ(Fmap, FXYZ)
168 Вызывает GetPolynomials(Fmap, FX, FY, FZ, FXY, FXZ, FYZ, FXYZ)
```

<a id="sym-642954"></a>

## gte::IntpAkimaUniform3::GetXBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 172 · function

```
int gte::IntpAkimaUniform3::GetXBound() const
```

AST · строки 172–175

```
174 Возвращает mXBound
```

<a id="sym-642955"></a>

## gte::IntpAkimaUniform3::GetYBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 178 · function

```
int gte::IntpAkimaUniform3::GetYBound() const
```

AST · строки 178–181

```
180 Возвращает mYBound
```

<a id="sym-642956"></a>

## gte::IntpAkimaUniform3::GetZBound

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 184 · function

```
int gte::IntpAkimaUniform3::GetZBound() const
```

AST · строки 184–187

```
186 Возвращает mZBound
```

<a id="sym-642957"></a>

## gte::IntpAkimaUniform3::GetQuantity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 190 · function

```
int gte::IntpAkimaUniform3::GetQuantity() const
```

AST · строки 190–193

```
192 Возвращает mQuantity
```

<a id="sym-642958"></a>

## gte::IntpAkimaUniform3::GetF

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 196 · function

```
Real const * gte::IntpAkimaUniform3::GetF() const
```

AST · строки 196–199

```
198 Возвращает mF
```

<a id="sym-642959"></a>

## gte::IntpAkimaUniform3::GetXMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 202 · function

```
Real gte::IntpAkimaUniform3::GetXMin() const
```

AST · строки 202–205

```
204 Возвращает mXMin
```

<a id="sym-642960"></a>

## gte::IntpAkimaUniform3::GetXMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 208 · function

```
Real gte::IntpAkimaUniform3::GetXMax() const
```

AST · строки 208–211

```
210 Возвращает mXMax
```

<a id="sym-642961"></a>

## gte::IntpAkimaUniform3::GetXSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 214 · function

```
Real gte::IntpAkimaUniform3::GetXSpacing() const
```

AST · строки 214–217

```
216 Возвращает mXSpacing
```

<a id="sym-642962"></a>

## gte::IntpAkimaUniform3::GetYMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 220 · function

```
Real gte::IntpAkimaUniform3::GetYMin() const
```

AST · строки 220–223

```
222 Возвращает mYMin
```

<a id="sym-642963"></a>

## gte::IntpAkimaUniform3::GetYMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 226 · function

```
Real gte::IntpAkimaUniform3::GetYMax() const
```

AST · строки 226–229

```
228 Возвращает mYMax
```

<a id="sym-642964"></a>

## gte::IntpAkimaUniform3::GetYSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 232 · function

```
Real gte::IntpAkimaUniform3::GetYSpacing() const
```

AST · строки 232–235

```
234 Возвращает mYSpacing
```

<a id="sym-642965"></a>

## gte::IntpAkimaUniform3::GetZMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 238 · function

```
Real gte::IntpAkimaUniform3::GetZMin() const
```

AST · строки 238–241

```
240 Возвращает mZMin
```

<a id="sym-642966"></a>

## gte::IntpAkimaUniform3::GetZMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 244 · function

```
Real gte::IntpAkimaUniform3::GetZMax() const
```

AST · строки 244–247

```
246 Возвращает mZMax
```

<a id="sym-642967"></a>

## gte::IntpAkimaUniform3::GetZSpacing

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 250 · function

```
Real gte::IntpAkimaUniform3::GetZSpacing() const
```

AST · строки 250–253

```
252 Возвращает mZSpacing
```

<a id="sym-642968"></a>

## gte::IntpAkimaUniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 256 · function

```
Real gte::IntpAkimaUniform3::operator ()(Real x,Real y,Real z) const
```

AST · строки 256–267

```
258 Записывает в x значение std::min(std::max(x, mXMin), mXMax)
259 Записывает в y значение std::min(std::max(y, mYMin), mYMax)
260 Записывает в z значение std::min(std::max(z, mZMin), mZMax)
261 Объявляет — int ix, iy, iz;
262 Объявляет — Real dx, dy, dz;
263 Вызывает XLookup(x, ix, dx)
264 Вызывает YLookup(y, iy, dy)
265 Вызывает ZLookup(z, iz, dz)
266 Возвращает mPoly[iz][iy][ix](dx, dy, dz)
```

<a id="sym-642969"></a>

## gte::IntpAkimaUniform3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 270 · function

```
Real gte::IntpAkimaUniform3::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

AST · строки 270–282

```
273 Записывает в x значение std::min(std::max(x, mXMin), mXMax)
274 Записывает в y значение std::min(std::max(y, mYMin), mYMax)
275 Записывает в z значение std::min(std::max(z, mZMin), mZMax)
276 Объявляет — int ix, iy, iz;
277 Объявляет — Real dx, dy, dz;
278 Вызывает XLookup(x, ix, dx)
279 Вызывает YLookup(y, iy, dy)
280 Вызывает ZLookup(z, iz, dz)
281 Возвращает mPoly[iz][iy][ix](xOrder, yOrder, zOrder, dx, dy, dz)
```

<a id="sym-642970"></a>

## gte::IntpAkimaUniform3::GetFX

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 285 · function

```
void gte::IntpAkimaUniform3::GetFX(Array3<Real> const & F,Array3<Real> & FX)
```

AST · строки 285–316

```
287 Объявляет — Array3<Real> slope(mXBound + 3, mYBound, mZBound);
288 Объявляет — Real invDX = ((Real)1) / mXSpacing;
289 Объявляет — int ix, iy, iz;
290 Цикл — for (iz = 0; iz < mZBound; ++iz)
292   Цикл — for (iy = 0; iy < mYBound; ++iy)
294     Цикл — for (ix = 0; ix < mXBound - 1; ++ix)
296       Записывает в slope[iz][iy][ix + 2] значение (F[iz][iy][ix + 1] - F[iz][iy][ix]) * invDX
299     Записывает в slope[iz][iy][1] значение ((Real)2) * slope[iz][iy][2] - slope[iz][iy][3]
300     Записывает в slope[iz][iy][0] значение ((Real)2) * slope[iz][iy][1] - slope[iz][iy][2]
301     Записывает в slope[iz][iy][mXBound + 1] значение ((Real)2) * slope[iz][iy][mXBound] - slope[iz][iy][mXBound - 1]
302     Записывает в slope[iz][iy][mXBound + 2] значение ((Real)2) * slope[iz][iy][mXBound + 1] - slope[iz][iy][mXBound]
306 Цикл — for (iz = 0; iz < mZBound; ++iz)
308   Цикл — for (iy = 0; iy < mYBound; ++iy)
310     Цикл — for (ix = 0; ix < mXBound; ++ix)
312       Записывает в FX[iz][iy][ix] значение ComputeDerivative(slope[iz][iy] + ix)
```

<a id="sym-642971"></a>

## gte::IntpAkimaUniform3::GetFY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 319 · function

```
void gte::IntpAkimaUniform3::GetFY(Array3<Real> const & F,Array3<Real> & FY)
```

AST · строки 319–350

```
321 Объявляет — Array3<Real> slope(mYBound + 3, mXBound, mZBound);
322 Объявляет — Real invDY = ((Real)1) / mYSpacing;
323 Объявляет — int ix, iy, iz;
324 Цикл — for (iz = 0; iz < mZBound; ++iz)
326   Цикл — for (ix = 0; ix < mXBound; ++ix)
328     Цикл — for (iy = 0; iy < mYBound - 1; ++iy)
330       Записывает в slope[iz][ix][iy + 2] значение (F[iz][iy + 1][ix] - F[iz][iy][ix]) * invDY
333     Записывает в slope[iz][ix][1] значение ((Real)2) * slope[iz][ix][2] - slope[iz][ix][3]
334     Записывает в slope[iz][ix][0] значение ((Real)2) * slope[iz][ix][1] - slope[iz][ix][2]
335     Записывает в slope[iz][ix][mYBound + 1] значение ((Real)2) * slope[iz][ix][mYBound] - slope[iz][ix][mYBound - 1]
336     Записывает в slope[iz][ix][mYBound + 2] значение ((Real)2) * slope[iz][ix][mYBound + 1] - slope[iz][ix][mYBound]
340 Цикл — for (iz = 0; iz < mZBound; ++iz)
342   Цикл — for (ix = 0; ix < mXBound; ++ix)
344     Цикл — for (iy = 0; iy < mYBound; ++iy)
346       Записывает в FY[iz][iy][ix] значение ComputeDerivative(slope[iz][ix] + iy)
```

<a id="sym-642972"></a>

## gte::IntpAkimaUniform3::GetFZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 353 · function

```
void gte::IntpAkimaUniform3::GetFZ(Array3<Real> const & F,Array3<Real> & FZ)
```

AST · строки 353–384

```
355 Объявляет — Array3<Real> slope(mZBound + 3, mXBound, mYBound);
356 Объявляет — Real invDZ = ((Real)1) / mZSpacing;
357 Объявляет — int ix, iy, iz;
358 Цикл — for (iy = 0; iy < mYBound; ++iy)
360   Цикл — for (ix = 0; ix < mXBound; ++ix)
362     Цикл — for (iz = 0; iz < mZBound - 1; ++iz)
364       Записывает в slope[iy][ix][iz + 2] значение (F[iz + 1][iy][ix] - F[iz][iy][ix]) * invDZ
367     Записывает в slope[iy][ix][1] значение ((Real)2) * slope[iy][ix][2] - slope[iy][ix][3]
368     Записывает в slope[iy][ix][0] значение ((Real)2) * slope[iy][ix][1] - slope[iy][ix][2]
369     Записывает в slope[iy][ix][mZBound + 1] значение ((Real)2) * slope[iy][ix][mZBound] - slope[iy][ix][mZBound - 1]
370     Записывает в slope[iy][ix][mZBound + 2] значение ((Real)2) * slope[iy][ix][mZBound + 1] - slope[iy][ix][mZBound]
374 Цикл — for (iy = 0; iy < mYBound; ++iy)
376   Цикл — for (ix = 0; ix < mXBound; ++ix)
378     Цикл — for (iz = 0; iz < mZBound; ++iz)
380       Записывает в FZ[iz][iy][ix] значение ComputeDerivative(slope[iy][ix] + iz)
```

<a id="sym-642973"></a>

## gte::IntpAkimaUniform3::GetFXY

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 387 · function

```
void gte::IntpAkimaUniform3::GetFXY(Array3<Real> const & F,Array3<Real> & FXY)
```

AST · строки 387–482

```
389 Объявляет — int xBoundM1 = mXBound - 1;
390 Объявляет — int yBoundM1 = mYBound - 1;
391 Объявляет — int ix0 = xBoundM1, ix1 = ix0 - 1, ix2 = ix1 - 1;
392 Объявляет — int iy0 = yBoundM1, iy1 = iy0 - 1, iy2 = iy1 - 1;
393 Объявляет — int ix, iy, iz;
395 Объявляет — Real invDXDY = ((Real)1) / (mXSpacing * mYSpacing);
396 Цикл — for (iz = 0; iz < mZBound; ++iz)
399   Записывает в FXY[iz][0][0] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iz][0][0] - ((Real)12)*F[iz][0][1] + ((Real)3)*F[iz][0][2] - ((Real)12)*F[iz][1][0] + ((Real)16)*F[iz][1][1] - ((Real)4)*F[iz][1][2] + ((Real)3)*F[iz][2][0] - ((Real)4)*F[iz][2][1] + F[iz][2][2])
410   Записывает в FXY[iz][0][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iz][0][ix0] - ((Real)12)*F[iz][0][ix1] + ((Real)3)*F[iz][0][ix2] - ((Real)12)*F[iz][1][ix0] + ((Real)16)*F[iz][1][ix1] - ((Real)4)*F[iz][1][ix2] + ((Real)3)*F[iz][2][ix0] - ((Real)4)*F[iz][2][ix1] + F[iz][2][ix2])
421   Записывает в FXY[iz][yBoundM1][0] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iz][iy0][0] - ((Real)12)*F[iz][iy0][1] + ((Real)3)*F[iz][iy0][2] - ((Real)12)*F[iz][iy1][0] + ((Real)16)*F[iz][iy1][1] - ((Real)4)*F[iz][iy1][2] + ((Real)3)*F[iz][iy2][0] - ((Real)4)*F[iz][iy2][1] + F[iz][iy2][2])
432   Записывает в FXY[iz][yBoundM1][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)9)*F[iz][iy0][ix0] - ((Real)12)*F[iz][iy0][ix1] + ((Real)3)*F[iz][iy0][ix2] - ((Real)12)*F[iz][iy1][ix0] + ((Real)16)*F[iz][iy1][ix1] - ((Real)4)*F[iz][iy1][ix2] + ((Real)3)*F[iz][iy2][ix0] - ((Real)4)*F[iz][iy2][ix1] + F[iz][iy2][ix2])
444   Цикл — for (ix = 1; ix < xBoundM1; ++ix)
446     Записывает в FXY[iz][0][ix] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iz][0][ix - 1] - F[iz][0][ix + 1]) - ((Real)4)*(F[iz][1][ix - 1] - F[iz][1][ix + 1]) + (F[iz][2][ix - 1] - F[iz][2][ix + 1]))
451     Записывает в FXY[iz][yBoundM1][ix] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iz][iy0][ix - 1] - F[iz][iy0][ix + 1]) - ((Real)4)*(F[iz][iy1][ix - 1] - F[iz][iy1][ix + 1]) + (F[iz][iy2][ix - 1] - F[iz][iy2][ix + 1]))
458   Цикл — for (iy = 1; iy < yBoundM1; ++iy)
460     Записывает в FXY[iz][iy][0] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iz][iy - 1][0] - F[iz][iy + 1][0]) - ((Real)4)*(F[iz][iy - 1][1] - F[iz][iy + 1][1]) + (F[iz][iy - 1][2] - F[iz][iy + 1][2]))
465     Записывает в FXY[iz][iy][xBoundM1] значение ((Real)0.25)*invDXDY*( ((Real)3)*(F[iz][iy - 1][ix0] - F[iz][iy + 1][ix0]) - ((Real)4)*(F[iz][iy - 1][ix1] - F[iz][iy + 1][ix1]) + (F[iz][iy - 1][ix2] - F[iz][iy + 1][ix2]))
472   Цикл — for (iy = 1; iy < yBoundM1; ++iy)
474     Цикл — for (ix = 1; ix < xBoundM1; ++ix)
476       Записывает в FXY[iz][iy][ix] значение ((Real)0.25)*invDXDY*( F[iz][iy - 1][ix - 1] - F[iz][iy - 1][ix + 1] - F[iz][iy + 1][ix - 1] + F[iz][iy + 1][ix + 1])
```

<a id="sym-642974"></a>

## gte::IntpAkimaUniform3::GetFXZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 485 · function

```
void gte::IntpAkimaUniform3::GetFXZ(Array3<Real> const & F,Array3<Real> & FXZ)
```

AST · строки 485–580

```
487 Объявляет — int xBoundM1 = mXBound - 1;
488 Объявляет — int zBoundM1 = mZBound - 1;
489 Объявляет — int ix0 = xBoundM1, ix1 = ix0 - 1, ix2 = ix1 - 1;
490 Объявляет — int iz0 = zBoundM1, iz1 = iz0 - 1, iz2 = iz1 - 1;
491 Объявляет — int ix, iy, iz;
493 Объявляет — Real invDXDZ = ((Real)1) / (mXSpacing * mZSpacing);
494 Цикл — for (iy = 0; iy < mYBound; ++iy)
497   Записывает в FXZ[0][iy][0] значение ((Real)0.25)*invDXDZ*( ((Real)9)*F[0][iy][0] - ((Real)12)*F[0][iy][1] + ((Real)3)*F[0][iy][2] - ((Real)12)*F[1][iy][0] + ((Real)16)*F[1][iy][1] - ((Real)4)*F[1][iy][2] + ((Real)3)*F[2][iy][0] - ((Real)4)*F[2][iy][1] + F[2][iy][2])
508   Записывает в FXZ[0][iy][xBoundM1] значение ((Real)0.25)*invDXDZ*( ((Real)9)*F[0][iy][ix0] - ((Real)12)*F[0][iy][ix1] + ((Real)3)*F[0][iy][ix2] - ((Real)12)*F[1][iy][ix0] + ((Real)16)*F[1][iy][ix1] - ((Real)4)*F[1][iy][ix2] + ((Real)3)*F[2][iy][ix0] - ((Real)4)*F[2][iy][ix1] + F[2][iy][ix2])
519   Записывает в FXZ[zBoundM1][iy][0] значение ((Real)0.25)*invDXDZ*( ((Real)9)*F[iz0][iy][0] - ((Real)12)*F[iz0][iy][1] + ((Real)3)*F[iz0][iy][2] - ((Real)12)*F[iz1][iy][0] + ((Real)16)*F[iz1][iy][1] - ((Real)4)*F[iz1][iy][2] + ((Real)3)*F[iz2][iy][0] - ((Real)4)*F[iz2][iy][1] + F[iz2][iy][2])
530   Записывает в FXZ[zBoundM1][iy][xBoundM1] значение ((Real)0.25)*invDXDZ*( ((Real)9)*F[iz0][iy][ix0] - ((Real)12)*F[iz0][iy][ix1] + ((Real)3)*F[iz0][iy][ix2] - ((Real)12)*F[iz1][iy][ix0] + ((Real)16)*F[iz1][iy][ix1] - ((Real)4)*F[iz1][iy][ix2] + ((Real)3)*F[iz2][iy][ix0] - ((Real)4)*F[iz2][iy][ix1] + F[iz2][iy][ix2])
542   Цикл — for (ix = 1; ix < xBoundM1; ++ix)
544     Записывает в FXZ[0][iy][ix] значение ((Real)0.25)*invDXDZ*( ((Real)3)*(F[0][iy][ix - 1] - F[0][iy][ix + 1]) - ((Real)4)*(F[1][iy][ix - 1] - F[1][iy][ix + 1]) + (F[2][iy][ix - 1] - F[2][iy][ix + 1]))
549     Записывает в FXZ[zBoundM1][iy][ix] значение ((Real)0.25)*invDXDZ*( ((Real)3)*(F[iz0][iy][ix - 1] - F[iz0][iy][ix + 1]) - ((Real)4)*(F[iz1][iy][ix - 1] - F[iz1][iy][ix + 1]) + (F[iz2][iy][ix - 1] - F[iz2][iy][ix + 1]))
556   Цикл — for (iz = 1; iz < zBoundM1; ++iz)
558     Записывает в FXZ[iz][iy][0] значение ((Real)0.25)*invDXDZ*( ((Real)3)*(F[iz - 1][iy][0] - F[iz + 1][iy][0]) - ((Real)4)*(F[iz - 1][iy][1] - F[iz + 1][iy][1]) + (F[iz - 1][iy][2] - F[iz + 1][iy][2]))
563     Записывает в FXZ[iz][iy][xBoundM1] значение ((Real)0.25)*invDXDZ*( ((Real)3)*(F[iz - 1][iy][ix0] - F[iz + 1][iy][ix0]) - ((Real)4)*(F[iz - 1][iy][ix1] - F[iz + 1][iy][ix1]) + (F[iz - 1][iy][ix2] - F[iz + 1][iy][ix2]))
570   Цикл — for (iz = 1; iz < zBoundM1; ++iz)
572     Цикл — for (ix = 1; ix < xBoundM1; ++ix)
574       Записывает в FXZ[iz][iy][ix] значение ((Real)0.25)*invDXDZ*( F[iz - 1][iy][ix - 1] - F[iz - 1][iy][ix + 1] - F[iz + 1][iy][ix - 1] + F[iz + 1][iy][ix + 1])
```

<a id="sym-642975"></a>

## gte::IntpAkimaUniform3::GetFYZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 583 · function

```
void gte::IntpAkimaUniform3::GetFYZ(Array3<Real> const & F,Array3<Real> & FYZ)
```

AST · строки 583–678

```
585 Объявляет — int yBoundM1 = mYBound - 1;
586 Объявляет — int zBoundM1 = mZBound - 1;
587 Объявляет — int iy0 = yBoundM1, iy1 = iy0 - 1, iy2 = iy1 - 1;
588 Объявляет — int iz0 = zBoundM1, iz1 = iz0 - 1, iz2 = iz1 - 1;
589 Объявляет — int ix, iy, iz;
591 Объявляет — Real invDYDZ = ((Real)1) / (mYSpacing * mZSpacing);
592 Цикл — for (ix = 0; ix < mXBound; ++ix)
595   Записывает в FYZ[0][0][ix] значение ((Real)0.25)*invDYDZ*( ((Real)9)*F[0][0][ix] - ((Real)12)*F[0][1][ix] + ((Real)3)*F[0][2][ix] - ((Real)12)*F[1][0][ix] + ((Real)16)*F[1][1][ix] - ((Real)4)*F[1][2][ix] + ((Real)3)*F[2][0][ix] - ((Real)4)*F[2][1][ix] + F[2][2][ix])
606   Записывает в FYZ[0][yBoundM1][ix] значение ((Real)0.25)*invDYDZ*( ((Real)9)*F[0][iy0][ix] - ((Real)12)*F[0][iy1][ix] + ((Real)3)*F[0][iy2][ix] - ((Real)12)*F[1][iy0][ix] + ((Real)16)*F[1][iy1][ix] - ((Real)4)*F[1][iy2][ix] + ((Real)3)*F[2][iy0][ix] - ((Real)4)*F[2][iy1][ix] + F[2][iy2][ix])
617   Записывает в FYZ[zBoundM1][0][ix] значение ((Real)0.25)*invDYDZ*( ((Real)9)*F[iz0][0][ix] - ((Real)12)*F[iz0][1][ix] + ((Real)3)*F[iz0][2][ix] - ((Real)12)*F[iz1][0][ix] + ((Real)16)*F[iz1][1][ix] - ((Real)4)*F[iz1][2][ix] + ((Real)3)*F[iz2][0][ix] - ((Real)4)*F[iz2][1][ix] + F[iz2][2][ix])
628   Записывает в FYZ[zBoundM1][yBoundM1][ix] значение ((Real)0.25)*invDYDZ*( ((Real)9)*F[iz0][iy0][ix] - ((Real)12)*F[iz0][iy1][ix] + ((Real)3)*F[iz0][iy2][ix] - ((Real)12)*F[iz1][iy0][ix] + ((Real)16)*F[iz1][iy1][ix] - ((Real)4)*F[iz1][iy2][ix] + ((Real)3)*F[iz2][iy0][ix] - ((Real)4)*F[iz2][iy1][ix] + F[iz2][iy2][ix])
640   Цикл — for (iy = 1; iy < yBoundM1; ++iy)
642     Записывает в FYZ[0][iy][ix] значение ((Real)0.25)*invDYDZ*( ((Real)3)*(F[0][iy - 1][ix] - F[0][iy + 1][ix]) - ((Real)4)*(F[1][iy - 1][ix] - F[1][iy + 1][ix]) + (F[2][iy - 1][ix] - F[2][iy + 1][ix]))
647     Записывает в FYZ[zBoundM1][iy][ix] значение ((Real)0.25)*invDYDZ*( ((Real)3)*(F[iz0][iy - 1][ix] - F[iz0][iy + 1][ix]) - ((Real)4)*(F[iz1][iy - 1][ix] - F[iz1][iy + 1][ix]) + (F[iz2][iy - 1][ix] - F[iz2][iy + 1][ix]))
654   Цикл — for (iz = 1; iz < zBoundM1; ++iz)
656     Записывает в FYZ[iz][0][ix] значение ((Real)0.25)*invDYDZ*( ((Real)3)*(F[iz - 1][0][ix] - F[iz + 1][0][ix]) - ((Real)4)*(F[iz - 1][1][ix] - F[iz + 1][1][ix]) + (F[iz - 1][2][ix] - F[iz + 1][2][ix]))
661     Записывает в FYZ[iz][yBoundM1][ix] значение ((Real)0.25)*invDYDZ*( ((Real)3)*(F[iz - 1][iy0][ix] - F[iz + 1][iy0][ix]) - ((Real)4)*(F[iz - 1][iy1][ix] - F[iz + 1][iy1][ix]) + (F[iz - 1][iy2][ix] - F[iz + 1][iy2][ix]))
668   Цикл — for (iz = 1; iz < zBoundM1; ++iz)
670     Цикл — for (iy = 1; iy < yBoundM1; ++iy)
672       Записывает в FYZ[iz][iy][ix] значение ((Real)0.25)*invDYDZ*( F[iz - 1][iy - 1][ix] - F[iz - 1][iy + 1][ix] - F[iz + 1][iy - 1][ix] + F[iz + 1][iy + 1][ix])
```

<a id="sym-642976"></a>

## gte::IntpAkimaUniform3::GetFXYZ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 681 · function

```
void gte::IntpAkimaUniform3::GetFXYZ(Array3<Real> const & F,Array3<Real> & FXYZ)
```

AST · строки 681–883

```
683 Объявляет — int xBoundM1 = mXBound - 1;
684 Объявляет — int yBoundM1 = mYBound - 1;
685 Объявляет — int zBoundM1 = mZBound - 1;
686 Объявляет — int ix, iy, iz, ix0, iy0, iz0;
688 Объявляет — Real invDXDYDZ = ((Real)1) / (mXSpacing * mYSpacing * mZSpacing);
692 Объявляет — Real CDer[3] = { -(Real)0.5, (Real)0, (Real)0.5 };
694 Объявляет — Real ODer[3] = { -(Real)1.5, (Real)2, -(Real)0.5 };
695 Объявляет — Real mask;
698 Записывает в FXYZ[0][0][0] значение (Real)0
699 Записывает в FXYZ[0][0][xBoundM1] значение (Real)0
700 Записывает в FXYZ[0][yBoundM1][0] значение (Real)0
701 Записывает в FXYZ[0][yBoundM1][xBoundM1] значение (Real)0
702 Записывает в FXYZ[zBoundM1][0][0] значение (Real)0
703 Записывает в FXYZ[zBoundM1][0][xBoundM1] значение (Real)0
704 Записывает в FXYZ[zBoundM1][yBoundM1][0] значение (Real)0
705 Записывает в FXYZ[zBoundM1][yBoundM1][xBoundM1] значение (Real)0
706 Цикл — for (iz = 0; iz <= 2; ++iz)
708   Цикл — for (iy = 0; iy <= 2; ++iy)
710     Цикл — for (ix = 0; ix <= 2; ++ix)
712       Записывает в mask значение invDXDYDZ*ODer[ix] * ODer[iy] * ODer[iz]
713       Обновляет FXYZ[0][0][0] операцией += с mask * F[iz][iy][ix]
714       Обновляет FXYZ[0][0][xBoundM1] операцией += с mask * F[iz][iy][xBoundM1 - ix]
715       Обновляет FXYZ[0][yBoundM1][0] операцией += с mask * F[iz][yBoundM1 - iy][ix]
716       Обновляет FXYZ[0][yBoundM1][xBoundM1] операцией += с mask * F[iz][yBoundM1 - iy][xBoundM1 - ix]
717       Обновляет FXYZ[zBoundM1][0][0] операцией += с mask * F[zBoundM1 - iz][iy][ix]
718       Обновляет FXYZ[zBoundM1][0][xBoundM1] операцией += с mask * F[zBoundM1 - iz][iy][xBoundM1 - ix]
719       Обновляет FXYZ[zBoundM1][yBoundM1][0] операцией += с mask * F[zBoundM1 - iz][yBoundM1 - iy][ix]
720       Обновляет FXYZ[zBoundM1][yBoundM1][xBoundM1] операцией += с mask * F[zBoundM1 - iz][yBoundM1 - iy][xBoundM1 - ix]
726 Цикл — for (ix0 = 1; ix0 < xBoundM1; ++ix0)
728   Записывает в FXYZ[0][0][ix0] значение (Real)0
729   Записывает в FXYZ[0][yBoundM1][ix0] значение (Real)0
730   Записывает в FXYZ[zBoundM1][0][ix0] значение (Real)0
731   Записывает в FXYZ[zBoundM1][yBoundM1][ix0] значение (Real)0
732   Цикл — for (iz = 0; iz <= 2; ++iz)
734     Цикл — for (iy = 0; iy <= 2; ++iy)
736       Цикл — for (ix = 0; ix <= 2; ++ix)
738         Записывает в mask значение invDXDYDZ*CDer[ix] * ODer[iy] * ODer[iz]
739         Обновляет FXYZ[0][0][ix0] операцией += с mask * F[iz][iy][ix0 + ix - 1]
740         Обновляет FXYZ[0][yBoundM1][ix0] операцией += с mask * F[iz][yBoundM1 - iy][ix0 + ix - 1]
741         Обновляет FXYZ[zBoundM1][0][ix0] операцией += с mask * F[zBoundM1 - iz][iy][ix0 + ix - 1]
742         Обновляет FXYZ[zBoundM1][yBoundM1][ix0] операцией += с mask * F[zBoundM1 - iz][yBoundM1 - iy][ix0 + ix - 1]
749 Цикл — for (iy0 = 1; iy0 < yBoundM1; ++iy0)
751   Записывает в FXYZ[0][iy0][0] значение (Real)0
752   Записывает в FXYZ[0][iy0][xBoundM1] значение (Real)0
753   Записывает в FXYZ[zBoundM1][iy0][0] значение (Real)0
754   Записывает в FXYZ[zBoundM1][iy0][xBoundM1] значение (Real)0
755   Цикл — for (iz = 0; iz <= 2; ++iz)
757     Цикл — for (iy = 0; iy <= 2; ++iy)
759       Цикл — for (ix = 0; ix <= 2; ++ix)
761         Записывает в mask значение invDXDYDZ*ODer[ix] * CDer[iy] * ODer[iz]
762         Обновляет FXYZ[0][iy0][0] операцией += с mask * F[iz][iy0 + iy - 1][ix]
763         Обновляет FXYZ[0][iy0][xBoundM1] операцией += с mask * F[iz][iy0 + iy - 1][xBoundM1 - ix]
764         Обновляет FXYZ[zBoundM1][iy0][0] операцией += с mask * F[zBoundM1 - iz][iy0 + iy - 1][ix]
765         Обновляет FXYZ[zBoundM1][iy0][xBoundM1] операцией += с mask * F[zBoundM1 - iz][iy0 + iy - 1][xBoundM1 - ix]
772 Цикл — for (iz0 = 1; iz0 < zBoundM1; ++iz0)
774   Записывает в FXYZ[iz0][0][0] значение (Real)0
775   Записывает в FXYZ[iz0][0][xBoundM1] значение (Real)0
776   Записывает в FXYZ[iz0][yBoundM1][0] значение (Real)0
777   Записывает в FXYZ[iz0][yBoundM1][xBoundM1] значение (Real)0
778   Цикл — for (iz = 0; iz <= 2; ++iz)
780     Цикл — for (iy = 0; iy <= 2; ++iy)
782       Цикл — for (ix = 0; ix <= 2; ++ix)
784         Записывает в mask значение invDXDYDZ*ODer[ix] * ODer[iy] * CDer[iz]
785         Обновляет FXYZ[iz0][0][0] операцией += с mask * F[iz0 + iz - 1][iy][ix]
786         Обновляет FXYZ[iz0][0][xBoundM1] операцией += с mask * F[iz0 + iz - 1][iy][xBoundM1 - ix]
787         Обновляет FXYZ[iz0][yBoundM1][0] операцией += с mask * F[iz0 + iz - 1][yBoundM1 - iy][ix]
788         Обновляет FXYZ[iz0][yBoundM1][xBoundM1] операцией += с mask * F[iz0 + iz - 1][yBoundM1 - iy][xBoundM1 - ix]
795 Цикл — for (iy0 = 1; iy0 < yBoundM1; ++iy0)
797   Цикл — for (ix0 = 1; ix0 < xBoundM1; ++ix0)
799     Записывает в FXYZ[0][iy0][ix0] значение (Real)0
800     Записывает в FXYZ[zBoundM1][iy0][ix0] значение (Real)0
801     Цикл — for (iz = 0; iz <= 2; ++iz)
803       Цикл — for (iy = 0; iy <= 2; ++iy)
805         Цикл — for (ix = 0; ix <= 2; ++ix)
807           Записывает в mask значение invDXDYDZ*CDer[ix] * CDer[iy] * ODer[iz]
808           Обновляет FXYZ[0][iy0][ix0] операцией += с mask * F[iz][iy0 + iy - 1][ix0 + ix - 1]
809           Обновляет FXYZ[zBoundM1][iy0][ix0] операцией += с mask * F[zBoundM1 - iz][iy0 + iy - 1][ix0 + ix - 1]
817 Цикл — for (iz0 = 1; iz0 < zBoundM1; ++iz0)
819   Цикл — for (ix0 = 1; ix0 < xBoundM1; ++ix0)
821     Записывает в FXYZ[iz0][0][ix0] значение (Real)0
822     Записывает в FXYZ[iz0][yBoundM1][ix0] значение (Real)0
823     Цикл — for (iz = 0; iz <= 2; ++iz)
825       Цикл — for (iy = 0; iy <= 2; ++iy)
827         Цикл — for (ix = 0; ix <= 2; ++ix)
829           Записывает в mask значение invDXDYDZ*CDer[ix] * ODer[iy] * CDer[iz]
830           Обновляет FXYZ[iz0][0][ix0] операцией += с mask * F[iz0 + iz - 1][iy][ix0 + ix - 1]
831           Обновляет FXYZ[iz0][yBoundM1][ix0] операцией += с mask * F[iz0 + iz - 1][yBoundM1 - iy][ix0 + ix - 1]
839 Цикл — for (iz0 = 1; iz0 < zBoundM1; ++iz0)
841   Цикл — for (iy0 = 1; iy0 < yBoundM1; ++iy0)
843     Записывает в FXYZ[iz0][iy0][0] значение (Real)0
844     Записывает в FXYZ[iz0][iy0][xBoundM1] значение (Real)0
845     Цикл — for (iz = 0; iz <= 2; ++iz)
847       Цикл — for (iy = 0; iy <= 2; ++iy)
849         Цикл — for (ix = 0; ix <= 2; ++ix)
851           Записывает в mask значение invDXDYDZ*ODer[ix] * CDer[iy] * CDer[iz]
852           Обновляет FXYZ[iz0][iy0][0] операцией += с mask * F[iz0 + iz - 1][iy0 + iy - 1][ix]
853           Обновляет FXYZ[iz0][iy0][xBoundM1] операцией += с mask * F[iz0 + iz - 1][iy0 + iy - 1][xBoundM1 - ix]
861 Цикл — for (iz0 = 1; iz0 < zBoundM1; ++iz0)
863   Цикл — for (iy0 = 1; iy0 < yBoundM1; ++iy0)
865     Цикл — for (ix0 = 1; ix0 < xBoundM1; ++ix0)
867       Записывает в FXYZ[iz0][iy0][ix0] значение (Real)0
869       Цикл — for (iz = 0; iz <= 2; ++iz)
871         Цикл — for (iy = 0; iy <= 2; ++iy)
873           Цикл — for (ix = 0; ix <= 2; ++ix)
875             Записывает в mask значение invDXDYDZ*CDer[ix] * CDer[iy] * CDer[iz]
876             Обновляет FXYZ[iz0][iy0][ix0] операцией += с mask * F[iz0 + iz - 1][iy0 + iy - 1][ix0 + ix - 1]
```

<a id="sym-642977"></a>

## gte::IntpAkimaUniform3::GetPolynomials

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 886 · function

```
void gte::IntpAkimaUniform3::GetPolynomials(Array3<Real> const & F,Array3<Real> const & FX,Array3<Real> const & FY,Array3<Real> const & FZ,Array3<Real> const & FXY,Array3<Real> const & FXZ,Array3<Real> const & FYZ,Array3<Real> const & FXYZ)
```

AST · строки 886–1097

```
890 Объявляет — int xBoundM1 = mXBound - 1;
891 Объявляет — int yBoundM1 = mYBound - 1;
892 Объявляет — int zBoundM1 = mZBound - 1;
893 Цикл — for (int iz = 0; iz < zBoundM1; ++iz)
895   Цикл — for (int iy = 0; iy < yBoundM1; ++iy)
897     Цикл — for (int ix = 0; ix < xBoundM1; ++ix)
901       Объявляет — Real G[2][2][2] = { { { F[iz][iy][ix], F[iz + 1][iy][ix] }, { F[iz][iy + 1][ix], F[iz + 1][iy + 1][ix] } }, { { F[iz][iy][ix + 1], F[iz + 1][iy][ix + 1] }, { F[iz][iy + 1][ix + 1], F[iz + 1][iy + 1][ix + 1] } } };
925       Объявляет — Real GX[2][2][2] = { { { FX[iz][iy][ix], FX[iz + 1][iy][ix] }, { FX[iz][iy + 1][ix], FX[iz + 1][iy + 1][ix] } }, { { FX[iz][iy][ix + 1], FX[iz + 1][iy][ix + 1] }, { FX[iz][iy + 1][ix + 1], FX[iz + 1][iy + 1][ix + 1] } } };
949       Объявляет — Real GY[2][2][2] = { { { FY[iz][iy][ix], FY[iz + 1][iy][ix] }, { FY[iz][iy + 1][ix], FY[iz + 1][iy + 1][ix] } }, { { FY[iz][iy][ix + 1], FY[iz + 1][iy][ix + 1] }, { FY[iz][iy + 1][ix + 1], FY[iz + 1][iy + 1][ix + 1] } } };
973       Объявляет — Real GZ[2][2][2] = { { { FZ[iz][iy][ix], FZ[iz + 1][iy][ix] }, { FZ[iz][iy + 1][ix], FZ[iz + 1][iy + 1][ix] } }, { { FZ[iz][iy][ix + 1], FZ[iz + 1][iy][ix + 1] }, { FZ[iz][iy + 1][ix + 1], FZ[iz + 1][iy + 1][ix + 1] } } };
997       Объявляет — Real GXY[2][2][2] = { { { FXY[iz][iy][ix], FXY[iz + 1][iy][ix] }, { FXY[iz][iy + 1][ix], FXY[iz + 1][iy + 1][ix] } }, { { FXY[iz][iy][ix + 1], FXY[iz + 1][iy][ix + 1] }, { FXY[iz][iy + 1][ix + 1], FXY[iz + 1][iy + 1][ix + 1] } } };
1021       Объявляет — Real GXZ[2][2][2] = { { { FXZ[iz][iy][ix], FXZ[iz + 1][iy][ix] }, { FXZ[iz][iy + 1][ix], FXZ[iz + 1][iy + 1][ix] } }, { { FXZ[iz][iy][ix + 1], FXZ[iz + 1][iy][ix + 1] }, { FXZ[iz][iy + 1][ix + 1], FXZ[iz + 1][iy + 1][ix + 1] } } };
1045       Объявляет — Real GYZ[2][2][2] = { { { FYZ[iz][iy][ix], FYZ[iz + 1][iy][ix] }, { FYZ[iz][iy + 1][ix], FYZ[iz + 1][iy + 1][ix] } }, { { FYZ[iz][iy][ix + 1], FYZ[iz + 1][iy][ix + 1] }, { FYZ[iz][iy + 1][ix + 1], FYZ[iz + 1][iy + 1][ix + 1] } } };
1069       Объявляет — Real GXYZ[2][2][2] = { { { FXYZ[iz][iy][ix], FXYZ[iz + 1][iy][ix] }, { FXYZ[iz][iy + 1][ix], FXYZ[iz + 1][iy + 1][ix] } }, { { FXYZ[iz][iy][ix + 1], FXYZ[iz + 1][iy][ix + 1] }, { FXYZ[iz][iy + 1][ix + 1], FXYZ[iz + 1][iy + 1][ix + 1] } } };
1093       Вызывает Construct(mPoly[iz][iy][ix], G, GX, GY, GZ, GXY, GXZ, GYZ, GXYZ)
```

<a id="sym-642978"></a>

## gte::IntpAkimaUniform3::ComputeDerivative

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1100 · function

```
Real gte::IntpAkimaUniform3::ComputeDerivative(Real const * slope) const
```

AST · строки 1100–1133

```
1102 Если (slope[1] != slope[2])
1104   Если (slope[0] != slope[1])
1106     Если (slope[2] != slope[3])
1108       Объявляет — Real ad0 = std::abs(slope[3] - slope[2]);
1109       Объявляет — Real ad1 = std::abs(slope[0] - slope[1]);
1110       Возвращает (ad0 * slope[1] + ad1 * slope[2]) / (ad0 + ad1)
1112     Иначе
1114       Возвращает slope[2]
1117   Иначе
1119     Если (slope[2] != slope[3])
1121       Возвращает slope[1]
1123     Иначе
1125       Возвращает ((Real)0.5) * (slope[1] + slope[2])
1129 Иначе
1131   Возвращает slope[1]
```

<a id="sym-642979"></a>

## gte::IntpAkimaUniform3::Construct

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1136 · function

```
void gte::IntpAkimaUniform3::Construct(Polynomial & poly,Real const F[2][2][2],Real const FX[2][2][2],Real const FY[2][2][2],Real const FZ[2][2][2],Real const FXY[2][2][2],Real const FXZ[2][2][2],Real const FYZ[2][2][2],Real const FXYZ[2][2][2])
```

AST · строки 1136–1305

```
1141 Объявляет — Real dx = mXSpacing, dy = mYSpacing, dz = mZSpacing;
1142 Объявляет — Real invDX = ((Real)1) / dx, invDX2 = invDX * invDX;
1143 Объявляет — Real invDY = ((Real)1) / dy, invDY2 = invDY * invDY;
1144 Объявляет — Real invDZ = ((Real)1) / dz, invDZ2 = invDZ * invDZ;
1145 Объявляет — Real b0, b1, b2, b3, b4, b5, b6, b7;
1147 Записывает в poly.A(0, 0, 0) значение F[0][0][0]
1148 Записывает в poly.A(1, 0, 0) значение FX[0][0][0]
1149 Записывает в poly.A(0, 1, 0) значение FY[0][0][0]
1150 Записывает в poly.A(0, 0, 1) значение FZ[0][0][0]
1151 Записывает в poly.A(1, 1, 0) значение FXY[0][0][0]
1152 Записывает в poly.A(1, 0, 1) значение FXZ[0][0][0]
1153 Записывает в poly.A(0, 1, 1) значение FYZ[0][0][0]
1154 Записывает в poly.A(1, 1, 1) значение FXYZ[0][0][0]
1157 Записывает в b0 значение (F[1][0][0] - poly(0, 0, 0, dx, (Real)0, (Real)0))*invDX2
1158 Записывает в b1 значение (FX[1][0][0] - poly(1, 0, 0, dx, (Real)0, (Real)0))*invDX
1159 Записывает в poly.A(2, 0, 0) значение ((Real)3)*b0 - b1
1160 Записывает в poly.A(3, 0, 0) значение (-((Real)2)*b0 + b1)*invDX
1162 Записывает в b0 значение (F[0][1][0] - poly(0, 0, 0, (Real)0, dy, (Real)0))*invDY2
1163 Записывает в b1 значение (FY[0][1][0] - poly(0, 1, 0, (Real)0, dy, (Real)0))*invDY
1164 Записывает в poly.A(0, 2, 0) значение ((Real)3)*b0 - b1
1165 Записывает в poly.A(0, 3, 0) значение (-((Real)2)*b0 + b1)*invDY
1167 Записывает в b0 значение (FY[1][0][0] - poly(0, 1, 0, dx, (Real)0, (Real)0))*invDX2
1168 Записывает в b1 значение (FXY[1][0][0] - poly(1, 1, 0, dx, (Real)0, (Real)0))*invDX
1169 Записывает в poly.A(2, 1, 0) значение ((Real)3)*b0 - b1
1170 Записывает в poly.A(3, 1, 0) значение (-((Real)2)*b0 + b1)*invDX
1172 Записывает в b0 значение (FX[0][1][0] - poly(1, 0, 0, (Real)0, dy, (Real)0))*invDY2
1173 Записывает в b1 значение (FXY[0][1][0] - poly(1, 1, 0, (Real)0, dy, (Real)0))*invDY
1174 Записывает в poly.A(1, 2, 0) значение ((Real)3)*b0 - b1
1175 Записывает в poly.A(1, 3, 0) значение (-((Real)2)*b0 + b1)*invDY
1177 Записывает в b0 значение (F[1][1][0] - poly(0, 0, 0, dx, dy, (Real)0))*invDX2*invDY2
1178 Записывает в b1 значение (FX[1][1][0] - poly(1, 0, 0, dx, dy, (Real)0))*invDX*invDY2
1179 Записывает в b2 значение (FY[1][1][0] - poly(0, 1, 0, dx, dy, (Real)0))*invDX2*invDY
1180 Записывает в b3 значение (FXY[1][1][0] - poly(1, 1, 0, dx, dy, (Real)0))*invDX*invDY
1181 Записывает в poly.A(2, 2, 0) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1182 Записывает в poly.A(3, 2, 0) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDX
1183 Записывает в poly.A(2, 3, 0) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDY
1184 Записывает в poly.A(3, 3, 0) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDX*invDY
1187 Записывает в b0 значение (F[0][0][1] - poly(0, 0, 0, (Real)0, (Real)0, dz))*invDZ2
1188 Записывает в b1 значение (FZ[0][0][1] - poly(0, 0, 1, (Real)0, (Real)0, dz))*invDZ
1189 Записывает в poly.A(0, 0, 2) значение ((Real)3)*b0 - b1
1190 Записывает в poly.A(0, 0, 3) значение (-((Real)2)*b0 + b1)*invDZ
1192 Записывает в b0 значение (FZ[1][0][0] - poly(0, 0, 1, dx, (Real)0, (Real)0))*invDX2
1193 Записывает в b1 значение (FXZ[1][0][0] - poly(1, 0, 1, dx, (Real)0, (Real)0))*invDX
1194 Записывает в poly.A(2, 0, 1) значение ((Real)3)*b0 - b1
1195 Записывает в poly.A(3, 0, 1) значение (-((Real)2)*b0 + b1)*invDX
1197 Записывает в b0 значение (FX[0][0][1] - poly(1, 0, 0, (Real)0, (Real)0, dz))*invDZ2
1198 Записывает в b1 значение (FXZ[0][0][1] - poly(1, 0, 1, (Real)0, (Real)0, dz))*invDZ
1199 Записывает в poly.A(1, 0, 2) значение ((Real)3)*b0 - b1
1200 Записывает в poly.A(1, 0, 3) значение (-((Real)2)*b0 + b1)*invDZ
1202 Записывает в b0 значение (F[1][0][1] - poly(0, 0, 0, dx, (Real)0, dz))*invDX2*invDZ2
1203 Записывает в b1 значение (FX[1][0][1] - poly(1, 0, 0, dx, (Real)0, dz))*invDX*invDZ2
1204 Записывает в b2 значение (FZ[1][0][1] - poly(0, 0, 1, dx, (Real)0, dz))*invDX2*invDZ
1205 Записывает в b3 значение (FXZ[1][0][1] - poly(1, 0, 1, dx, (Real)0, dz))*invDX*invDZ
1206 Записывает в poly.A(2, 0, 2) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1207 Записывает в poly.A(3, 0, 2) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDX
1208 Записывает в poly.A(2, 0, 3) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDZ
1209 Записывает в poly.A(3, 0, 3) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDX*invDZ
1212 Записывает в b0 значение (FZ[0][1][0] - poly(0, 0, 1, (Real)0, dy, (Real)0))*invDY2
1213 Записывает в b1 значение (FYZ[0][1][0] - poly(0, 1, 1, (Real)0, dy, (Real)0))*invDY
1214 Записывает в poly.A(0, 2, 1) значение ((Real)3)*b0 - b1
1215 Записывает в poly.A(0, 3, 1) значение (-((Real)2)*b0 + b1)*invDY
1217 Записывает в b0 значение (FY[0][0][1] - poly(0, 1, 0, (Real)0, (Real)0, dz))*invDZ2
1218 Записывает в b1 значение (FYZ[0][0][1] - poly(0, 1, 1, (Real)0, (Real)0, dz))*invDZ
1219 Записывает в poly.A(0, 1, 2) значение ((Real)3)*b0 - b1
1220 Записывает в poly.A(0, 1, 3) значение (-((Real)2)*b0 + b1)*invDZ
1222 Записывает в b0 значение (F[0][1][1] - poly(0, 0, 0, (Real)0, dy, dz))*invDY2*invDZ2
1223 Записывает в b1 значение (FY[0][1][1] - poly(0, 1, 0, (Real)0, dy, dz))*invDY*invDZ2
1224 Записывает в b2 значение (FZ[0][1][1] - poly(0, 0, 1, (Real)0, dy, dz))*invDY2*invDZ
1225 Записывает в b3 значение (FYZ[0][1][1] - poly(0, 1, 1, (Real)0, dy, dz))*invDY*invDZ
1226 Записывает в poly.A(0, 2, 2) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1227 Записывает в poly.A(0, 3, 2) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDY
1228 Записывает в poly.A(0, 2, 3) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDZ
1229 Записывает в poly.A(0, 3, 3) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDY*invDZ
1232 Записывает в b0 значение (FYZ[1][0][0] - poly(0, 1, 1, dx, (Real)0, (Real)0))*invDX2
1233 Записывает в b1 значение (FXYZ[1][0][0] - poly(1, 1, 1, dx, (Real)0, (Real)0))*invDX
1234 Записывает в poly.A(2, 1, 1) значение ((Real)3)*b0 - b1
1235 Записывает в poly.A(3, 1, 1) значение (-((Real)2)*b0 + b1)*invDX
1237 Записывает в b0 значение (FXZ[0][1][0] - poly(1, 0, 1, (Real)0, dy, (Real)0))*invDY2
1238 Записывает в b1 значение (FXYZ[0][1][0] - poly(1, 1, 1, (Real)0, dy, (Real)0))*invDY
1239 Записывает в poly.A(1, 2, 1) значение ((Real)3)*b0 - b1
1240 Записывает в poly.A(1, 3, 1) значение (-((Real)2)*b0 + b1)*invDY
1242 Записывает в b0 значение (FZ[1][1][0] - poly(0, 0, 1, dx, dy, (Real)0))*invDX2*invDY2
1243 Записывает в b1 значение (FXZ[1][1][0] - poly(1, 0, 1, dx, dy, (Real)0))*invDX*invDY2
1244 Записывает в b2 значение (FYZ[1][1][0] - poly(0, 1, 1, dx, dy, (Real)0))*invDX2*invDY
1245 Записывает в b3 значение (FXYZ[1][1][0] - poly(1, 1, 1, dx, dy, (Real)0))*invDX*invDY
1246 Записывает в poly.A(2, 2, 1) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1247 Записывает в poly.A(3, 2, 1) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDX
1248 Записывает в poly.A(2, 3, 1) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDY
1249 Записывает в poly.A(3, 3, 1) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDX*invDY
1252 Записывает в b0 значение (FXY[0][0][1] - poly(1, 1, 0, (Real)0, (Real)0, dz))*invDZ2
1253 Записывает в b1 значение (FXYZ[0][0][1] - poly(1, 1, 1, (Real)0, (Real)0, dz))*invDZ
1254 Записывает в poly.A(1, 1, 2) значение ((Real)3)*b0 - b1
1255 Записывает в poly.A(1, 1, 3) значение (-((Real)2)*b0 + b1)*invDZ
1257 Записывает в b0 значение (FY[1][0][1] - poly(0, 1, 0, dx, (Real)0, dz))*invDX2*invDZ2
1258 Записывает в b1 значение (FXY[1][0][1] - poly(1, 1, 0, dx, (Real)0, dz))*invDX*invDZ2
1259 Записывает в b2 значение (FYZ[1][0][1] - poly(0, 1, 1, dx, (Real)0, dz))*invDX2*invDZ
1260 Записывает в b3 значение (FXYZ[1][0][1] - poly(1, 1, 1, dx, (Real)0, dz))*invDX*invDZ
1261 Записывает в poly.A(2, 1, 2) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1262 Записывает в poly.A(3, 1, 2) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDX
1263 Записывает в poly.A(2, 1, 3) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDZ
1264 Записывает в poly.A(3, 1, 3) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDX*invDZ
1267 Записывает в b0 значение (FX[0][1][1] - poly(1, 0, 0, (Real)0, dy, dz))*invDY2*invDZ2
1268 Записывает в b1 значение (FXY[0][1][1] - poly(1, 1, 0, (Real)0, dy, dz))*invDY*invDZ2
1269 Записывает в b2 значение (FXZ[0][1][1] - poly(1, 0, 1, (Real)0, dy, dz))*invDY2*invDZ
1270 Записывает в b3 значение (FXYZ[0][1][1] - poly(1, 1, 1, (Real)0, dy, dz))*invDY*invDZ
1271 Записывает в poly.A(1, 2, 2) значение ((Real)9)*b0 - ((Real)3)*b1 - ((Real)3)*b2 + b3
1272 Записывает в poly.A(1, 3, 2) значение (-((Real)6)*b0 + ((Real)3)*b1 + ((Real)2)*b2 - b3)*invDY
1273 Записывает в poly.A(1, 2, 3) значение (-((Real)6)*b0 + ((Real)2)*b1 + ((Real)3)*b2 - b3)*invDZ
1274 Записывает в poly.A(1, 3, 3) значение (((Real)4)*b0 - ((Real)2)*b1 - ((Real)2)*b2 + b3)*invDY*invDZ
1277 Записывает в b0 значение (F[1][1][1] - poly(0, 0, 0, dx, dy, dz))*invDX2*invDY2*invDZ2
1278 Записывает в b1 значение (FX[1][1][1] - poly(1, 0, 0, dx, dy, dz))*invDX*invDY2*invDZ2
1279 Записывает в b2 значение (FY[1][1][1] - poly(0, 1, 0, dx, dy, dz))*invDX2*invDY*invDZ2
1280 Записывает в b3 значение (FZ[1][1][1] - poly(0, 0, 1, dx, dy, dz))*invDX2*invDY2*invDZ
1281 Записывает в b4 значение (FXY[1][1][1] - poly(1, 1, 0, dx, dy, dz))*invDX*invDY*invDZ2
1282 Записывает в b5 значение (FXZ[1][1][1] - poly(1, 0, 1, dx, dy, dz))*invDX*invDY2*invDZ
1283 Записывает в b6 значение (FYZ[1][1][1] - poly(0, 1, 1, dx, dy, dz))*invDX2*invDY*invDZ
1284 Записывает в b7 значение (FXYZ[1][1][1] - poly(1, 1, 1, dx, dy, dz))*invDX*invDY*invDZ
1285 Записывает в poly.A(2, 2, 2) значение ((Real)27)*b0 - ((Real)9)*b1 - ((Real)9)*b2 - ((Real)9)*b3 + ((Real)3)*b4 + ((Real)3)*b5 + ((Real)3)*b6 - b7
1287 Записывает в poly.A(3, 2, 2) значение (((Real)-18)*b0 + ((Real)9)*b1 + ((Real)6)*b2 + ((Real)6)*b3 - ((Real)3)*b4 - ((Real)3)*b5 - ((Real)2)*b6 + b7)*invDX
1289 Записывает в poly.A(2, 3, 2) значение (((Real)-18)*b0 + ((Real)6)*b1 + ((Real)9)*b2 + ((Real)6)*b3 - ((Real)3)*b4 - ((Real)2)*b5 - ((Real)3)*b6 + b7)*invDY
1291 Записывает в poly.A(2, 2, 3) значение (((Real)-18)*b0 + ((Real)6)*b1 + ((Real)6)*b2 + ((Real)9)*b3 - ((Real)2)*b4 - ((Real)3)*b5 - ((Real)3)*b6 + b7)*invDZ
1293 Записывает в poly.A(3, 3, 2) значение (((Real)12)*b0 - ((Real)6)*b1 - ((Real)6)*b2 - ((Real)4)*b3 + ((Real)3)*b4 + ((Real)2)*b5 + ((Real)2)*b6 - b7)* invDX*invDY
1296 Записывает в poly.A(3, 2, 3) значение (((Real)12)*b0 - ((Real)6)*b1 - ((Real)4)*b2 - ((Real)6)*b3 + ((Real)2)*b4 + ((Real)3)*b5 + ((Real)2)*b6 - b7)* invDX*invDZ
1299 Записывает в poly.A(2, 3, 3) значение (((Real)12)*b0 - ((Real)4)*b1 - ((Real)6)*b2 - ((Real)6)*b3 + ((Real)2)*b4 + ((Real)2)*b5 + ((Real)3)*b6 - b7)* invDY*invDZ
1302 Записывает в poly.A(3, 3, 3) значение (((Real)-8)*b0 + ((Real)4)*b1 + ((Real)4)*b2 + ((Real)4)*b3 - ((Real)2)*b4 - ((Real)2)*b5 - ((Real)2)*b6 + b7)* invDX*invDY*invDZ
```

<a id="sym-642980"></a>

## gte::IntpAkimaUniform3::XLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1308 · function

```
void gte::IntpAkimaUniform3::XLookup(Real x,int & xIndex,Real & dx) const
```

AST · строки 1308–1321

```
1310 Цикл — for (xIndex = 0; xIndex + 1 < mXBound; ++xIndex)
1312   Если (x < mXMin + mXSpacing*(xIndex + 1))
1314     Записывает в dx значение x - (mXMin + mXSpacing*xIndex)
1315     Завершает вызов без значения
1319 Операция — --xIndex
1320 Записывает в dx значение x - (mXMin + mXSpacing*xIndex)
```

<a id="sym-642981"></a>

## gte::IntpAkimaUniform3::YLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1324 · function

```
void gte::IntpAkimaUniform3::YLookup(Real y,int & yIndex,Real & dy) const
```

AST · строки 1324–1337

```
1326 Цикл — for (yIndex = 0; yIndex + 1 < mYBound; ++yIndex)
1328   Если (y < mYMin + mYSpacing*(yIndex + 1))
1330     Записывает в dy значение y - (mYMin + mYSpacing*yIndex)
1331     Завершает вызов без значения
1335 Операция — --yIndex
1336 Записывает в dy значение y - (mYMin + mYSpacing*yIndex)
```

<a id="sym-642982"></a>

## gte::IntpAkimaUniform3::ZLookup

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1340 · function

```
void gte::IntpAkimaUniform3::ZLookup(Real z,int & zIndex,Real & dz) const
```

AST · строки 1340–1353

```
1342 Цикл — for (zIndex = 0; zIndex + 1 < mZBound; ++zIndex)
1344   Если (z < mZMin + mZSpacing*(zIndex + 1))
1346     Записывает в dz значение z - (mZMin + mZSpacing*zIndex)
1347     Завершает вызов без значения
1351 Операция — --zIndex
1352 Записывает в dz значение z - (mZMin + mZSpacing*zIndex)
```

<a id="sym-642983"></a>

## gte::IntpAkimaUniform3::Polynomial::Polynomial

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1356 · function

```
gte::IntpAkimaUniform3::Polynomial::Polynomial()
```

Границы Ctags · строки 1356–1359

```
1358 Вызывает memset(&mCoeff[0][0][0], 0, 64 * sizeof(Real))
```

<a id="sym-642984"></a>

## gte::IntpAkimaUniform3::Polynomial::A

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1362 · function

```
Real & gte::IntpAkimaUniform3::Polynomial::A(int ix,int iy,int iz)
```

Границы Ctags · строки 1362–1365

```
1364 Возвращает mCoeff[ix][iy][iz]
```

<a id="sym-642985"></a>

## gte::IntpAkimaUniform3::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1368 · function

```
Real gte::IntpAkimaUniform3::Polynomial::operator ()(Real x,Real y,Real z) const
```

Границы Ctags · строки 1368–1388

```
1371 Объявляет — Real xPow[4] = { (Real)1, x, x * x, x * x * x };
1372 Объявляет — Real yPow[4] = { (Real)1, y, y * y, y * y * y };
1373 Объявляет — Real zPow[4] = { (Real)1, z, z * z, z * z * z };
1375 Объявляет — Real p = (Real)0;
1376 Цикл — for (int iz = 0; iz <= 3; ++iz)
1378   Цикл — for (int iy = 0; iy <= 3; ++iy)
1380     Цикл — for (int ix = 0; ix <= 3; ++ix)
1382       Обновляет p операцией += с mCoeff[ix][iy][iz] * xPow[ix] * yPow[iy] * zPow[iz]
1387 Возвращает p
```

<a id="sym-642986"></a>

## gte::IntpAkimaUniform3::Polynomial::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpAkimaUniform3.h, строка 1391 · function

```
Real gte::IntpAkimaUniform3::Polynomial::operator ()(int xOrder,int yOrder,int zOrder,Real x,Real y,Real z) const
```

Границы Ctags · строки 1391–1501

```
1394 Объявляет — Real xPow[4];
1395 Выбор ветви — switch (xOrder)
1397   Ветка 0
1398     Записывает в xPow[0] значение (Real)1
1399     Записывает в xPow[1] значение x
1400     Записывает в xPow[2] значение x * x
1401     Записывает в xPow[3] значение x * x * x
1402     Выходит из ближайшего цикла или switch — break;
1403   Ветка 1
1404     Записывает в xPow[0] значение (Real)0
1405     Записывает в xPow[1] значение (Real)1
1406     Записывает в xPow[2] значение ((Real)2) * x
1407     Записывает в xPow[3] значение ((Real)3) * x * x
1408     Выходит из ближайшего цикла или switch — break;
1409   Ветка 2
1410     Записывает в xPow[0] значение (Real)0
1411     Записывает в xPow[1] значение (Real)0
1412     Записывает в xPow[2] значение (Real)2
1413     Записывает в xPow[3] значение ((Real)6) * x
1414     Выходит из ближайшего цикла или switch — break;
1415   Ветка 3
1416     Записывает в xPow[0] значение (Real)0
1417     Записывает в xPow[1] значение (Real)0
1418     Записывает в xPow[2] значение (Real)0
1419     Записывает в xPow[3] значение (Real)6
1420     Выходит из ближайшего цикла или switch — break;
1421   Ветка default
1422     Возвращает (Real)0
1425 Объявляет — Real yPow[4];
1426 Выбор ветви — switch (yOrder)
1428   Ветка 0
1429     Записывает в yPow[0] значение (Real)1
1430     Записывает в yPow[1] значение y
1431     Записывает в yPow[2] значение y * y
1432     Записывает в yPow[3] значение y * y * y
1433     Выходит из ближайшего цикла или switch — break;
1434   Ветка 1
1435     Записывает в yPow[0] значение (Real)0
1436     Записывает в yPow[1] значение (Real)1
1437     Записывает в yPow[2] значение ((Real)2) * y
1438     Записывает в yPow[3] значение ((Real)3) * y * y
1439     Выходит из ближайшего цикла или switch — break;
1440   Ветка 2
1441     Записывает в yPow[0] значение (Real)0
1442     Записывает в yPow[1] значение (Real)0
1443     Записывает в yPow[2] значение (Real)2
1444     Записывает в yPow[3] значение ((Real)6) * y
1445     Выходит из ближайшего цикла или switch — break;
1446   Ветка 3
1447     Записывает в yPow[0] значение (Real)0
1448     Записывает в yPow[1] значение (Real)0
1449     Записывает в yPow[2] значение (Real)0
1450     Записывает в yPow[3] значение (Real)6
1451     Выходит из ближайшего цикла или switch — break;
1452   Ветка default
1453     Возвращает (Real)0
1456 Объявляет — Real zPow[4];
1457 Выбор ветви — switch (zOrder)
1459   Ветка 0
1460     Записывает в zPow[0] значение (Real)1
1461     Записывает в zPow[1] значение z
1462     Записывает в zPow[2] значение z * z
1463     Записывает в zPow[3] значение z * z * z
1464     Выходит из ближайшего цикла или switch — break;
1465   Ветка 1
1466     Записывает в zPow[0] значение (Real)0
1467     Записывает в zPow[1] значение (Real)1
1468     Записывает в zPow[2] значение ((Real)2) * z
1469     Записывает в zPow[3] значение ((Real)3) * z * z
1470     Выходит из ближайшего цикла или switch — break;
1471   Ветка 2
1472     Записывает в zPow[0] значение (Real)0
1473     Записывает в zPow[1] значение (Real)0
1474     Записывает в zPow[2] значение (Real)2
1475     Записывает в zPow[3] значение ((Real)6) * z
1476     Выходит из ближайшего цикла или switch — break;
1477   Ветка 3
1478     Записывает в zPow[0] значение (Real)0
1479     Записывает в zPow[1] значение (Real)0
1480     Записывает в zPow[2] значение (Real)0
1481     Записывает в zPow[3] значение (Real)6
1482     Выходит из ближайшего цикла или switch — break;
1483   Ветка default
1484     Возвращает (Real)0
1487 Объявляет — Real p = (Real)0;
1489 Цикл — for (int iz = 0; iz <= 3; ++iz)
1491   Цикл — for (int iy = 0; iy <= 3; ++iy)
1493     Цикл — for (int ix = 0; ix <= 3; ++ix)
1495       Обновляет p операцией += с mCoeff[ix][iy][iz] * xPow[ix] * yPow[iy] * zPow[iz]
1500 Возвращает p
```

<a id="sym-642987"></a>

## gte::IntpBSplineUniformShared::IntpBSplineUniformShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 60 · function

```
gte::IntpBSplineUniformShared::IntpBSplineUniformShared(int numDimensions,int const * degrees,Controls const & controls,typename Controls::Type ctZero,int cacheMode)
```

AST · строки 60–117

```
62 Инициализирует — : mNumDimensions(numDimensions), mDegree(numDimensions), mControls(&controls), mCTZero(ctZero), mCacheMode(cacheMode), mNumLocalControls(0), mDegreeP1(numDimensions), mNumControls(numDimensions), mTMin(numDimensions), mTMax(numDimensions), mBlender(numDimensions), mDCoefficient(numDimensions), mLMax(numDimensions), mPowerDSDT(numDimensions), mITuple(numDimensions), mJTuple(numDimensions), mKTuple(numDimensions), mLTuple(numDimensions), mSumIJTuple(numDimensions), mUTuple(numDimensions), mPTuple(numDimensions), mValid(IsValid(degrees))
86 Если (!mValid)
88   Завершает вызов без значения
91 Записывает в mNumLocalControls значение 1
92 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
94   Записывает в mDegree[dim] значение degrees[dim]
95   Записывает в mDegreeP1[dim] значение degrees[dim] + 1
96   Обновляет mNumLocalControls операцией *= с mDegreeP1[dim]
97   Записывает в mNumControls[dim] значение controls.GetSize(dim)
98   Записывает в mTMin[dim] значение (Real)-0.5
99   Записывает в mTMax[dim] значение static_cast<Real>(mNumControls[dim]) - (Real)0.5
100   Вызывает ComputeBlendingMatrix(mDegree[dim], mBlender[dim])
101   Вызывает ComputeDCoefficients(mDegree[dim], mDCoefficient[dim], mLMax[dim])
102   Вызывает ComputePowers(mDegree[dim], mNumControls[dim], mTMin[dim], mTMax[dim], mPowerDSDT[dim])
105 Если (mCacheMode == NO_CACHING)
107   Вызывает mPhi.resize(mNumDimensions)
108   Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
110     Вызывает mPhi[dim].resize(mDegreeP1[dim])
113 Иначе
115   Вызывает InitializeTensors()
```

<a id="sym-642988"></a>

## gte::IntpBSplineUniformShared::IntpBSplineUniformShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 120 · function

```
gte::IntpBSplineUniformShared::IntpBSplineUniformShared()
```

AST · строки 120–128

```
121 Инициализирует — : mNumDimensions(0), mControls(nullptr), mCTZero(), mCacheMode(0), mNumLocalControls(0)
127 Пустое тело функции.
```

<a id="sym-642989"></a>

## gte::IntpBSplineUniformShared::GetDegree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 147 · function

```
int gte::IntpBSplineUniformShared::GetDegree(int dim) const
```

Возвращает результат индексирования mDegree значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mDegree.

AST · строки 147–147

```
147 Возвращает mDegree[dim]
```

<a id="sym-642990"></a>

## gte::IntpBSplineUniformShared::GetNumControls

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 148 · function

```
int gte::IntpBSplineUniformShared::GetNumControls(int dim) const
```

Возвращает результат индексирования mNumControls значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mNumControls.

AST · строки 148–148

```
148 Возвращает mNumControls[dim]
```

<a id="sym-642991"></a>

## gte::IntpBSplineUniformShared::GetTMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 149 · function

```
Real gte::IntpBSplineUniformShared::GetTMin(int dim) const
```

Возвращает результат индексирования mTMin значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMin.

AST · строки 149–149

```
149 Возвращает mTMin[dim]
```

<a id="sym-642992"></a>

## gte::IntpBSplineUniformShared::GetTMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 150 · function

```
Real gte::IntpBSplineUniformShared::GetTMax(int dim) const
```

Возвращает результат индексирования mTMax значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа mTMax.

AST · строки 150–150

```
150 Возвращает mTMax[dim]
```

<a id="sym-642993"></a>

## gte::IntpBSplineUniformShared::GetCacheMode

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 151 · function

```
int gte::IntpBSplineUniformShared::GetCacheMode() const
```

AST · строки 151–151

```
151 Возвращает mCacheMode
```

<a id="sym-642994"></a>

## gte::IntpBSplineUniformShared::IntpBSplineUniformShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 155 · prototype

```
gte::IntpBSplineUniformShared::IntpBSplineUniformShared(IntpBSplineUniformShared const &)
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-642995"></a>

## gte::IntpBSplineUniformShared::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 156 · prototype

```
IntpBSplineUniformShared & gte::IntpBSplineUniformShared::operator =(IntpBSplineUniformShared const &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-642996"></a>

## gte::IntpBSplineUniformShared::IntpBSplineUniformShared

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 157 · prototype

```
gte::IntpBSplineUniformShared::IntpBSplineUniformShared(IntpBSplineUniformShared &&)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-642997"></a>

## gte::IntpBSplineUniformShared::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 158 · prototype

```
IntpBSplineUniformShared & gte::IntpBSplineUniformShared::operator =(IntpBSplineUniformShared &&)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-642998"></a>

## gte::IntpBSplineUniformShared::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 162 · function

```
bool gte::IntpBSplineUniformShared::IsValid(int const * degrees)
```

AST · строки 162–175

```
166 Цикл — for (int dim = 0; dim < mNumDimensions; ++dim)
168   Если (mControls->GetSize(dim) <= degrees[dim] + 1)
170     Вызывает LogError("Incompatible degree and number of controls.")
171     Возвращает false
174 Возвращает true
```

<a id="sym-642999"></a>

## gte::IntpBSplineUniformShared::ComputeBlendingMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 183 · function

```
void gte::IntpBSplineUniformShared::ComputeBlendingMatrix(int degree,std::vector<Real> & A)
```

AST · строки 183–261

```
185 Объявляет — int const degreeP1 = degree + 1;
186 Вызывает A.resize(degreeP1 * degreeP1)
188 Если (degree == 0)
190   Записывает в A[0] значение (Real)1
191   Завершает вызов без значения
195 Объявляет — std::vector<Polynomial1<Real>> P(degreeP1);
196 Записывает в P[0][0] значение (Real)1
199 Объявляет — Polynomial1<Real> L0(1);
200 Записывает в L0[0] значение (Real)0
203 Объявляет — Polynomial1<Real> L1(1);
206 Объявляет — Polynomial1<Real> sm1 = { (Real)-1, (Real)1 };
220 Цикл — for (int j = 1; j <= degree; ++j)
222   Объявляет — Real invJ = (Real)1 / (Real)j;
223   Записывает в L0[1] значение invJ
224   Записывает в L1[0] значение (Real)1 + invJ
225   Записывает в L1[1] значение -invJ
227   Цикл — for (int k = j; k >= 0; --k)
229     Объявляет — Polynomial1<Real> result = { (Real)0 };
231     Если (k > 0)
233       Обновляет result операцией += с L1 * P[k - 1].GetTranslation((Real)1)
236     Если (k < j)
238       Обновляет result операцией += с L0 * P[k]
241     Записывает в P[k] значение result
246 Объявляет — std::vector<Polynomial1<Real>> Q(degreeP1);
247 Цикл — for (int k = 0; k <= degree; ++k)
249   Записывает в Q[k] значение P[k].GetTranslation(static_cast<Real>(-k))
254 Цикл — for (int k = 0, row = degree; k <= degree; ++k, --row)
256   Цикл — for (int col = 0; col <= degree; ++col)
258     Записывает в A[col + degreeP1 * row] значение Q[k][col]
```

<a id="sym-643000"></a>

## gte::IntpBSplineUniformShared::ComputeDCoefficients

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteIntpBSplineUniform.h, строка 264 · function

```
void gte::IntpBSplineUniformShared::ComputeDCoefficients(int degree,std::vector<Real> & dCoefficients,std::vector<int> & ellMax)
```

AST · строки 264–289

```
267 Объявляет — int numDCoefficients = (degree + 1) * (degree + 2) / 2;
268 Вызывает dCoefficients.resize(numDCoefficients)
269 Цикл — for (int i = 0; i < numDCoefficients; ++i)
271   Записывает в dCoefficients[i] значение 1
274 Цикл — for (int order = 1, col0 = 0, col1 = degree + 1; order <= degree; ++order)
276   Операция — ++col0
277   Цикл — for (int c = order, m = 1; c <= degree; ++c, ++m, ++col0, ++col1)
279     Записывает в dCoefficients[col1] значение dCoefficients[col0] * m
283 Вызывает ellMax.resize(degree + 1)
284 Записывает в ellMax[0] значение degree
285 Цикл — for (int i0 = 0, i1 = 1; i1 <= degree; i0 = i1++)
287   Записывает в ellMax[i1] значение ellMax[i0] + degree - i0
```

