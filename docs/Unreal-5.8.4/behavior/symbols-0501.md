# Записи 500001–501000

[По модулям](README.md) · [Предыдущий том](symbols-0500.md) · [Следующий том](symbols-0502.md)

<a id="sym-500001"></a>

## TetMesh::TetVolumeStatistics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 312 · function

```
void TetMesh::TetVolumeStatistics(T & minVol,T & avgVol,T & maxVol,bool absValue) const
```

AST · строки 312–319

```
314 Объявляет — Eigen::VectorX<T> volumes = TetVolumes();
315 Если (absValue)
315   Записывает в volumes значение volumes.cwiseAbs()
316 Записывает в minVol значение volumes.minCoeff()
317 Записывает в maxVol значение volumes.maxCoeff()
318 Записывает в avgVol значение volumes.mean()
```

<a id="sym-500002"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 9–12

```
12 Записывает в m_triangles значение triangles
```

<a id="sym-500003"></a>

## TriangleBending::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 16 · function

```
void TriangleBending::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 16–148

```
18 Записывает в m_numVertices значение int(vertices.cols())
21 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
23   Объявляет — const int vID0 = m_triangles(0, i);
24   Объявляет — const int vID1 = m_triangles(1, i);
25   Объявляет — const int vID2 = m_triangles(2, i);
26   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
27   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
28   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
29   Если ((v1 - v0).cross(v2 - v0).norm() <= T(1e-10))
31     Вызывает CARBON_CRITICAL("Bending energy is not possible if triangles have degenerate triangles.")
34   Если ((vID0 < 0) || (vID0 >= m_numVertices) || (vID1 < 0) || (vID1 >= m_numVertices) || (vID2 < 0) || (vID2 > m_numVertices))
36     Вызывает CARBON_CRITICAL("Triangle index out of boudns.")
41 Операция — typedef std::pair<int, int> HalfEdge;
43 Объявляет — std::map<HalfEdge, int> halfEdgeMapping;
44 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
46   Объявляет — const int vID0 = m_triangles(0, i);
47   Объявляет — const int vID1 = m_triangles(1, i);
48   Объявляет — const int vID2 = m_triangles(2, i);
49   Записывает в halfEdgeMapping[HalfEdge(vID0, vID1)] значение vID2
50   Записывает в halfEdgeMapping[HalfEdge(vID1, vID2)] значение vID0
51   Записывает в halfEdgeMapping[HalfEdge(vID2, vID0)] значение vID1
55 Объявляет — int numConstraints = 0;
57 Перебор — for (auto&& edgeToVertex : halfEdgeMapping)
59   Объявляет — const int vID0 = edgeToVertex.first.first;
60   Объявляет — const int vID1 = edgeToVertex.first.second;
62   Если (vID0 < vID1)
64     Объявляет — auto it = halfEdgeMapping.find(HalfEdge(vID1, vID0));
65     Если (it != halfEdgeMapping.end())
67       Операция — numConstraints++
73 Вызывает m_trianglePairs.resize(4, numConstraints)
74 Вызывает m_K.resize(4, numConstraints)
75 Вызывает m_restBendingEnergy.resize(numConstraints)
76 Вызывает m_restAngle.resize(numConstraints)
77 Вызывает m_restEdgeAreaSqrt.resize(numConstraints)
78 Вызывает m_restOneOverEdgeAreaSqrt.resize(numConstraints)
79 Вызывает m_restEdgeLength.resize(numConstraints)
81 Объявляет — int constraint = 0;
82 Перебор — for (auto&& edgeToVertex : halfEdgeMapping)
84   Объявляет — const int vID0 = edgeToVertex.first.first;
85   Объявляет — const int vID1 = edgeToVertex.first.second;
86   Объявляет — const int vID2 = edgeToVertex.second;
88   Если (vID0 < vID1)
90     Объявляет — auto it = halfEdgeMapping.find(HalfEdge(vID1, vID0));
91     Если (it != halfEdgeMapping.end())
93       Объявляет — const int vID3 = it->second;
95       Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
96       Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
97       Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
98       Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(vID3);
100       Объявляет — const Eigen::Vector3<T> e0 = v1 - v0;
101       Объявляет — const Eigen::Vector3<T> e1 = v2 - v0;
102       Объявляет — const Eigen::Vector3<T> e2 = v3 - v0;
103       Объявляет — const Eigen::Vector3<T> e3 = v2 - v1;
104       Объявляет — const Eigen::Vector3<T> e4 = v3 - v1;
108       Объявляет — const T A1 = e0.cross(e1).norm() / T(2);
109       Объявляет — const T A2 = e0.cross(e2).norm() / T(2);
110       Объявляет — const T c01 = cotangent<T>(e0, e1);
111       Объявляет — const T c02 = cotangent<T>(e0, e2);
112       Объявляет — const T c03 = cotangent<T>(-e0, e3);
113       Объявляет — const T c04 = cotangent<T>(-e0, e4);
114       Объявляет — const T K0 = c03 + c04;
115       Объявляет — const T K1 = c01 + c02;
116       Объявляет — const T K2 = -c01 - c03;
117       Объявляет — const T K3 = -c02 - c04;
118       Объявляет — const T oneOverEdgeAreaSqrt = std::sqrt(T(3) / (A1 + A2));
119       Объявляет — const T w = oneOverEdgeAreaSqrt;
121       Записывает в m_trianglePairs.col(constraint) значение Eigen::Vector4i(vID0, vID1, vID2, vID3)
122       Записывает в m_K.col(constraint) значение Eigen::Vector4<T>(K0 * w, K1 * w, K2 * w, K3 * w)
124       Объявляет — const Eigen::Vector3<T>& bendingTerm = m_K(0, constraint) * v0 + m_K(1, constraint) * v1 + m_K(2, constraint) * v2 + m_K(3, constraint) * v3;
129       Записывает в m_restBendingEnergy[constraint] значение bendingTerm.norm()
132       Объявляет — const Eigen::Vector3<T>& n1 = e0.cross(e1);
133       Объявляет — const Eigen::Vector3<T>& n2 = e2.cross(e0);
134       Объявляет — T angle = clamped_acos(n1.normalized().dot(n2.normalized()));
135       Если (n1.cross(n2).dot(e0) > 0)
137         Записывает в angle значение -angle
139       Записывает в m_restAngle[constraint] значение angle
140       Записывает в m_restEdgeLength[constraint] значение e0.norm()
141       Записывает в m_restOneOverEdgeAreaSqrt[constraint] значение oneOverEdgeAreaSqrt
142       Записывает в m_restEdgeAreaSqrt[constraint] значение T(1) / oneOverEdgeAreaSqrt
144       Операция — constraint++
```

<a id="sym-500004"></a>

## TriangleBending::EvaluateQuadratic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 151 · function

```
DiffData<T> TriangleBending::EvaluateQuadratic(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

AST · строки 151–232

```
153 Объявляет — Vector<T> outputData(NumBendingTerms() * 3);
155 Объявляет — const T bendingWeightSqrt = std::sqrt(bendingWeight);
157 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
158 Если (vertices.HasJacobian())
160   Вызывает triplets.reserve(NumBendingTerms() * 12)
163 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
165   Объявляет — const int vID0 = m_trianglePairs(0, i);
166   Объявляет — const int vID1 = m_trianglePairs(1, i);
167   Объявляет — const int vID2 = m_trianglePairs(2, i);
168   Объявляет — const int vID3 = m_trianglePairs(3, i);
170   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
171   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
172   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
173   Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(vID3);
175   Объявляет — const Eigen::Vector3<T>& bendingTerm = m_K(0, i) * v0 + m_K(1, i) * v1 + m_K(2, i) * v2 + m_K(3, i) * v3;
179   Объявляет — const T bendingEnergy = bendingTerm.norm();
180   Объявляет — const T restBendingEnergy = m_restBendingEnergy[i];
182   Объявляет — Eigen::Vector3<T> targetBendingTerm = bendingTerm;
184   Если (bendingEnergy > 0)
186     Объявляет — const T ratio = restBendingEnergy / bendingEnergy;
187     Записывает в targetBendingTerm значение ratio * bendingTerm
189   Иначе
192     Записывает в targetBendingTerm значение (v1 - v0).cross(v2 - v0) + (v3 - v0).cross(v1 - v0)
193     Объявляет — const T l = targetBendingTerm.norm();
194     Если (l > T(1e-6))
196       Обновляет targetBendingTerm операцией *= с restBendingEnergy / l
198     Иначе
200       Записывает в targetBendingTerm значение Eigen::Vector3<T>(restBendingEnergy, 0, 0)
204   Записывает в outputData.segment(3 * i, 3) значение bendingWeightSqrt * (bendingTerm - targetBendingTerm)
206   Если (vertices.HasJacobian())
212     Цикл — for (int j = 0; j < 3; j++)
214       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID0 + j, bendingWeightSqrt * m_K(0, i)))
215       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID1 + j, bendingWeightSqrt * m_K(1, i)))
216       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID2 + j, bendingWeightSqrt * m_K(2, i)))
217       Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID3 + j, bendingWeightSqrt * m_K(3, i)))
222 Объявляет — JacobianConstPtr<T> Jacobian;
224 Если (vertices.HasJacobian())
226   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
227   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
228   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
231 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500005"></a>

## TriangleBending::EvaluateDihedral

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 235 · function

```
DiffData<T> TriangleBending::EvaluateDihedral(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

AST · строки 235–317

```
237 Объявляет — Vector<T> outputData(NumBendingTerms());
239 Объявляет — const T bendingWeightSqrt = std::sqrt(bendingWeight);
241 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
242 Если (vertices.HasJacobian())
244   Вызывает triplets.reserve(NumBendingTerms() * 12)
247 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
249   Объявляет — const int vID0 = m_trianglePairs(0, i);
250   Объявляет — const int vID1 = m_trianglePairs(1, i);
251   Объявляет — const int vID2 = m_trianglePairs(2, i);
252   Объявляет — const int vID3 = m_trianglePairs(3, i);
254   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
255   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
256   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
257   Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(vID3);
259   Объявляет — const Eigen::Vector3<T> e0 = v1 - v0;
260   Объявляет — const Eigen::Vector3<T> e1 = v2 - v0;
261   Объявляет — const Eigen::Vector3<T> e2 = v3 - v0;
262   Объявляет — const Eigen::Vector3<T> e3 = v2 - v1;
263   Объявляет — const Eigen::Vector3<T> e4 = v3 - v1;
265   Объявляет — const Eigen::Vector3<T>& n1 = e0.cross(e1);
266   Объявляет — const Eigen::Vector3<T>& n2 = e2.cross(e0);
267   Объявляет — T angle = clamped_acos(n1.normalized().dot(n2.normalized()));
268   Если (n1.cross(n2).dot(e0) > 0)
270     Записывает в angle значение -angle
275   Объявляет — const T w = bendingWeightSqrt * m_restEdgeLength[i] * m_restOneOverEdgeAreaSqrt[i];
276   Записывает в outputData[i] значение w * (angle - m_restAngle[i])
278   Если (vertices.HasJacobian())
284     Объявляет — const Eigen::Vector3<T> ddx1 = w * (e3.dot(e0) / (e0.norm() * n1.squaredNorm()) * n1 + e4.dot(e0) / (e0.norm() * n2.squaredNorm()) * n2);
285     Объявляет — const Eigen::Vector3<T> ddx2 = -w * (e1.dot(e0) / (e0.norm() * n1.squaredNorm()) * n1 + e2.dot(e0) / (e0.norm() * n2.squaredNorm()) * n2);
286     Объявляет — const Eigen::Vector3<T> ddx3 = w * e0.norm() / n1.squaredNorm() * n1;
287     Объявляет — const Eigen::Vector3<T> ddx4 = w * e0.norm() / n2.squaredNorm() * n2;
288     Цикл — for (int k = 0; k < 3; k++)
290       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID0 + k, ddx1[k]))
292     Цикл — for (int k = 0; k < 3; k++)
294       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID1 + k, ddx2[k]))
296     Цикл — for (int k = 0; k < 3; k++)
298       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID2 + k, ddx3[k]))
300     Цикл — for (int k = 0; k < 3; k++)
302       Вызывает triplets.push_back(Eigen::Triplet<T>(i, 3 * vID3 + k, ddx4[k]))
307 Объявляет — JacobianConstPtr<T> Jacobian;
309 Если (vertices.HasJacobian() && (triplets.size() > 0))
311   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
312   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
313   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
316 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500006"></a>

## TriangleBending::EvaluateAngles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 320 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateAngles(const Eigen::Matrix<T,3,-1> & vertices) const
```

AST · строки 320–347

```
322 Объявляет — const int numBendingTerms = int(m_trianglePairs.cols());
323 Объявляет — Eigen::VectorX<T> angles(numBendingTerms);
325 Цикл — for (int i = 0; i < NumBendingTerms(); i++)
327   Объявляет — const int vID0 = m_trianglePairs(0, i);
328   Объявляет — const int vID1 = m_trianglePairs(1, i);
329   Объявляет — const int vID2 = m_trianglePairs(2, i);
330   Объявляет — const int vID3 = m_trianglePairs(3, i);
332   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
333   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
334   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
335   Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(vID3);
337   Объявляет — const Eigen::Vector3<T>& n1 = (v1 - v0).cross(v2 - v0);
338   Объявляет — const Eigen::Vector3<T>& n2 = (v3 - v0).cross(v1 - v0);
339   Записывает в angles[i] значение clamped_acos(n1.normalized().dot(n2.normalized()))
340   Если (n1.cross(n2).dot(v1 - v0) > 0)
342     Записывает в angles[i] значение -angles[i]
346 Возвращает angles
```

<a id="sym-500007"></a>

## TriangleBending::EvaluateQuadraticPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 350 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateQuadraticPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 350–364

```
352 Объявляет — const Eigen::VectorX<T> quadraticBending = EvaluateQuadratic(vertices, T(1)).Value();
354 Объявляет — Eigen::VectorX<T> verticesQuadraticBending = Eigen::VectorX<T>::Zero(m_numVertices);
355 Цикл — for (int i = 0; i < int(m_trianglePairs.cols()); i++)
357   Объявляет — const int vID0 = m_trianglePairs(0, i);
358   Объявляет — const int vID1 = m_trianglePairs(1, i);
359   Записывает в verticesQuadraticBending[vID0] значение std::max<T>(verticesQuadraticBending[vID0], quadraticBending[i])
360   Записывает в verticesQuadraticBending[vID1] значение std::max<T>(verticesQuadraticBending[vID1], quadraticBending[i])
363 Возвращает verticesQuadraticBending
```

<a id="sym-500008"></a>

## TriangleBending::EvaluateDihedralPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleBending.cpp, строка 367 · function

```
Eigen::VectorX<T> TriangleBending::EvaluateDihedralPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 367–381

```
369 Объявляет — const Eigen::VectorX<T> dihedralBending = EvaluateDihedral(vertices, T(1)).Value();
371 Объявляет — Eigen::VectorX<T> verticesDihedralBending = Eigen::VectorX<T>::Zero(m_numVertices);
372 Цикл — for (int i = 0; i < int(m_trianglePairs.cols()); i++)
374   Объявляет — const int vID0 = m_trianglePairs(0, i);
375   Объявляет — const int vID1 = m_trianglePairs(1, i);
376   Записывает в verticesDihedralBending[vID0] значение std::max<T>(verticesDihedralBending[vID0], dihedralBending[i])
377   Записывает в verticesDihedralBending[vID1] значение std::max<T>(verticesDihedralBending[vID1], dihedralBending[i])
380 Возвращает verticesDihedralBending
```

<a id="sym-500009"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 7–10

```
10 Записывает в m_triangles значение triangles
```

<a id="sym-500010"></a>

## TriangleDeformationGradient::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 14 · function

```
void TriangleDeformationGradient::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 14–50

```
17 Цикл — for (int i = 0; i < NumTriangles(); i++)
19   Объявляет — const int vID0 = m_triangles(0, i);
20   Объявляет — const int vID1 = m_triangles(1, i);
21   Объявляет — const int vID2 = m_triangles(2, i);
22   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
23   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
24   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
25   Если ((v1 - v0).cross(v2 - v0).norm() <= T(1e-10))
27     Вызывает CARBON_CRITICAL("Deformation gradients are invalid if triangles have degenerate triangles.")
31 Вызывает m_invRestFrame3D.clear()
32 Вызывает m_invRestFrame3D.reserve(NumTriangles())
34 Цикл — for (int i = 0; i < NumTriangles(); i++)
37   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
38   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
39   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
40   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
41   Обновляет n3 операцией /= с std::sqrt(n3.norm())
43   Объявляет — Eigen::Matrix<T, 3, 3> restFrame3D;
44   Записывает в restFrame3D.col(0) значение v1 - v0
45   Записывает в restFrame3D.col(1) значение v2 - v0
46   Записывает в restFrame3D.col(2) значение n3
48   Вызывает m_invRestFrame3D.push_back(restFrame3D.inverse())
```

<a id="sym-500011"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 53 · function

```
Eigen::Matrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const Eigen::Matrix<T,3,-1> & vertices) const
```

AST · строки 53–84

```
55 Если (int(m_invRestFrame3D.size()) != NumTriangles())
57   Вызывает CARBON_CRITICAL("first call SetRestPose before calculating the deformation gradient")
60 Объявляет — Eigen::Matrix<T, 9, -1> gradients(9, NumTriangles());
62 Цикл — for (int i = 0; i < NumTriangles(); i++)
65   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
66   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
67   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
68   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
69   Если (n3.norm() > 0)
71     Обновляет n3 операцией /= с std::sqrt(n3.norm())
74   Объявляет — Eigen::Matrix<T, 3, 3> currFrame3D;
75   Записывает в currFrame3D.col(0) значение v1 - v0
76   Записывает в currFrame3D.col(1) значение v2 - v0
77   Записывает в currFrame3D.col(2) значение n3
79   Объявляет — Eigen::Matrix<T, 3, 3> G = currFrame3D * m_invRestFrame3D[i];
80   Записывает в gradients.col(i) значение Eigen::Map<const Eigen::Vector<T, 9>>(G.data(), G.size())
83 Возвращает gradients
```

<a id="sym-500012"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleDeformationGradient.cpp, строка 87 · function

```
DiffDataMatrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 87–146

```
89 Если (int(m_invRestFrame3D.size()) != NumTriangles())
91   Вызывает CARBON_CRITICAL("first call SetRestPose before calculating the deformation gradient")
94 Объявляет — Vector<T> gradients(9 * NumTriangles());
95 Объявляет — std::vector<Eigen::Triplet<T>> tripletsVertices;
96 Объявляет — const bool calculateJacobian = vertices.HasJacobian();
98 Цикл — for (int i = 0; i < NumTriangles(); i++)
101   Объявляет — const int vID0 = m_triangles(0, i);
102   Объявляет — const int vID1 = m_triangles(1, i);
103   Объявляет — const int vID2 = m_triangles(2, i);
104   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
105   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
106   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
107   Объявляет — Eigen::Vector3<T> n3 = (v1 - v0).cross((v2 - v0));
108   Если (n3.norm() > 0)
110     Обновляет n3 операцией /= с std::sqrt(n3.norm())
113   Объявляет — Eigen::Matrix<T, 3, 3> currFrame3D;
114   Записывает в currFrame3D.col(0) значение v1 - v0
115   Записывает в currFrame3D.col(1) значение v2 - v0
116   Записывает в currFrame3D.col(2) значение n3
118   Объявляет — Eigen::Matrix<T, 3, 3> G = currFrame3D * m_invRestFrame3D[i];
119   Записывает в gradients.segment(9 * i, 9) значение Eigen::Map<const Eigen::Vector<T, 9>>(G.data(), G.size())
121   Если (calculateJacobian)
123     Цикл — for (int k = 0; k < 3; k++)
125       Цикл — for (int j = 0; j < 3; j++)
127         Объявляет — const int row = 9 * i + 3 * k + j;
128         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID0 + j, -m_invRestFrame3D[i](0, k) - m_invRestFrame3D[i](1, k)))
129         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID1 + j, m_invRestFrame3D[i](0, k)))
130         Вызывает tripletsVertices.push_back(Eigen::Triplet<T>(row, 3 * vID2 + j, m_invRestFrame3D[i](1, k)))
136 Объявляет — JacobianConstPtr<T> Jacobian;
138 Если (calculateJacobian)
140   Объявляет — SparseMatrix<T> localJacobian(9 * NumTriangles(), vertices.Size());
141   Вызывает localJacobian.setFromTriplets(tripletsVertices.begin(), tripletsVertices.end())
142   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
145 Возвращает DiffDataMatrix<T, 9, -1>(9, NumTriangles(), DiffData<T>(std::move(gradients), Jacobian))
```

<a id="sym-500013"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Выполняет присваивание m_triangles из triangles. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 8–11

```
11 Записывает в m_triangles значение triangles
```

<a id="sym-500014"></a>

## TriangleStrain::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 15 · function

```
void TriangleStrain::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool useAreaWeight)
```

AST · строки 15–77

```
17 Объявляет — const int numTriangles = int(m_triangles.cols());
18 Записывает в m_numVertices значение int(vertices.cols())
20 Если (useAreaWeight)
22   Вызывает m_sqrtRestArea.resize(size_t(numTriangles))
24 Иначе
26   Вызывает m_sqrtRestArea.clear()
30 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
32   Объявляет — const int vID0 = m_triangles(0, i);
33   Объявляет — const int vID1 = m_triangles(1, i);
34   Объявляет — const int vID2 = m_triangles(2, i);
35   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(vID0);
36   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(vID1);
37   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(vID2);
39   Объявляет — T doubleArea = (v1 - v0).cross(v2 - v0).norm();
40   Если (doubleArea <= T(1e-10))
42     Вызывает CARBON_CRITICAL("Strain energy is not possible if triangles have degenerate triangles.")
44   Если ((vID0 < 0) || (vID0 >= m_numVertices) || (vID1 < 0) || (vID1 >= m_numVertices) || (vID2 < 0) || (vID2 > m_numVertices))
46     Вызывает CARBON_CRITICAL("Triangle index out of bounds.")
49   Если (useAreaWeight)
50     Записывает в m_sqrtRestArea[i] значение sqrt(abs(doubleArea) * T(0.5))
54 Вызывает m_invRestFrame2D.clear()
55 Вызывает m_invRestFrame2D.reserve(numTriangles)
57 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
60   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(m_triangles(0, i));
61   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(m_triangles(1, i));
62   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(m_triangles(2, i));
65   Объявляет — Eigen::Matrix<T, 3, 2> restFrame;
66   Записывает в restFrame.col(0) значение v1 - v0
67   Записывает в restFrame.col(1) значение v2 - v0
70   Объявляет — Eigen::Matrix<T, 3, 2> coord2D;
71   Записывает в coord2D.col(0) значение restFrame.col(0).normalized()
72   Записывает в coord2D.col(1) значение (restFrame.col(1) - restFrame.col(1).dot(coord2D.col(0)) * coord2D.col(0)).normalized()
73   Объявляет — const Eigen::Matrix<T, 2, 3> proj2D = coord2D.transpose();
75   Вызывает m_invRestFrame2D.push_back((proj2D * restFrame).inverse())
```

<a id="sym-500015"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 80 · function

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda,const T maxLambda) const
```

AST · строки 80–162

```
82 Объявляет — const int numTriangles = int(m_triangles.cols());
83 Объявляет — Vector<T> outputData(numTriangles * 6);
85 Если ( (inversionCheck.size() > 0) && (inversionCheck.size() != m_triangles.cols()) )
86   Вызывает CARBON_CRITICAL("Size of input vector (for inversions check) is different from the number of triangles")
89 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
90 Если (vertices.HasJacobian())
92   Вызывает triplets.reserve(numTriangles * 18)
95 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
97 Цикл — for (int i = 0; i < numTriangles; i++)
99   Объявляет — T coefficient = strainWeightSqrt;
100   Если (m_sqrtRestArea.size() > 1)
101     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
105   Объявляет — const int vID0 = m_triangles(0, i);
106   Объявляет — const int vID1 = m_triangles(1, i);
107   Объявляет — const int vID2 = m_triangles(2, i);
109   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
110   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
111   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
114   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
115   Записывает в currFrame.col(0) значение v1 - v0
116   Записывает в currFrame.col(1) значение v2 - v0
119   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * m_invRestFrame2D[i];
120   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(F, Eigen::ComputeThinU | Eigen::ComputeThinV);
121   Объявляет — Eigen::Vector2<T> S = svd.singularValues();
122   Записывает в S[0] значение std::clamp(S[0], minLambda, maxLambda)
123   Записывает в S[1] значение std::clamp(S[1], minLambda, maxLambda)
125   Если ((inversionCheck.size() > 0) && (inversionCheck[i] < 0))
128     Записывает в S[1] значение -S[1]
131   Объявляет — const Eigen::Matrix<T, 3, 2> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
133   Объявляет — const Eigen::Matrix<T, 3, 2> residual = coefficient * (currFrame * m_invRestFrame2D[i] - Fdash);
135   Записывает в outputData.segment(6 * i, 6) значение Eigen::Map<const Eigen::Vector<T, 6>>(residual.data(), residual.size())
137   Если (vertices.HasJacobian())
139     Цикл — for (int j = 0; j < 2; j++)
141       Цикл — for (int k = 0; k < 3; k++)
143         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID0 + k, -coefficient * (m_invRestFrame2D[i](0, j) + m_invRestFrame2D[i](1, j))))
145         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID1 + k, coefficient * m_invRestFrame2D[i](0, j)))
146         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID2 + k, coefficient * m_invRestFrame2D[i](1, j)))
152 Объявляет — JacobianConstPtr<T> Jacobian;
154 Если (vertices.HasJacobian())
156   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
157   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
158   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
161 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500016"></a>

## TriangleStrain::EvaluateGreenStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 165 · function

```
DiffData<T> TriangleStrain::EvaluateGreenStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 165–301

```
167 Объявляет — const int numTriangles = int(m_triangles.cols());
168 Объявляет — Vector<T> outputData(numTriangles * 3);
170 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
171 Если (vertices.HasJacobian())
173   Вызывает triplets.reserve(numTriangles * 27)
176 Цикл — for (int i = 0; i < numTriangles; i++)
179   Объявляет — T coefficient = strainWeight;
180   Если (m_sqrtRestArea.size() > 1)
181     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
205   Объявляет — const int vID0 = m_triangles(0, i);
206   Объявляет — const int vID1 = m_triangles(1, i);
207   Объявляет — const int vID2 = m_triangles(2, i);
209   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
210   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
211   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
223   Объявляет — const T e1e1 = (v1 - v0).dot(v1 - v0);
224   Объявляет — const T e2e2 = (v2 - v0).dot(v2 - v0);
225   Объявляет — const T e1e2 = (v1 - v0).dot(v2 - v0);
227   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[i];
228   Объявляет — Eigen::Vector<T, 3> GreenStrain2Db;
229   Записывает в GreenStrain2Db[0] значение coefficient * (e1e1 * K(0, 0) * K(0, 0) + T(2) * e1e2 * K(1, 0) * K(0, 0) + e2e2 * K(1, 0) * K(1, 0) - T(1.0))
230   Записывает в GreenStrain2Db[1] значение coefficient * (e1e1 * K(0, 1) * K(0, 1) + T(2) * e1e2 * K(1, 1) * K(0, 1) + e2e2 * K(1, 1) * K(1, 1) - T(1.0))
231   Записывает в GreenStrain2Db[2] значение coefficient * (std::sqrt(T(2)) * (e1e1 * K(0, 0) * K(0, 1) + e1e2 * K(1, 0) * K(0, 1) + e1e2 * K(0, 0) * K(1, 1) + e2e2 * K(1, 0) * K(1, 1)))
236   Записывает в outputData.segment(3 * i, 3) значение GreenStrain2Db
238   Если (vertices.HasJacobian())
240     Объявляет — Eigen::Matrix<T, 3, 3> dG_dE;
241     Записывает в dG_dE(0, 0) значение coefficient * K(0, 0) * K(0, 0)
242     Записывает в dG_dE(0, 1) значение coefficient * K(1, 0) * K(1, 0)
243     Записывает в dG_dE(0, 2) значение coefficient * T(2) * K(1, 0) * K(0, 0)
245     Записывает в dG_dE(1, 0) значение coefficient * K(0, 1) * K(0, 1)
246     Записывает в dG_dE(1, 1) значение coefficient * K(1, 1) * K(1, 1)
247     Записывает в dG_dE(1, 2) значение coefficient * T(2) * K(1, 1) * K(0, 1)
249     Записывает в dG_dE(2, 0) значение coefficient * std::sqrt(T(2)) * K(0, 0) * K(0, 1)
250     Записывает в dG_dE(2, 1) значение coefficient * std::sqrt(T(2)) * K(1, 0) * K(1, 1)
251     Записывает в dG_dE(2, 2) значение coefficient * std::sqrt(T(2)) * (K(1, 0) * K(0, 1) + K(0, 0) * K(1, 1))
261     Объявляет — Eigen::Matrix<T, 3, 9> dE_dV;
262     Цикл — for (int k = 0; k < 3; k++)
265       Записывает в dE_dV(0, 0 + k) значение T(2) * v0[k] - T(2) * v1[k]
266       Записывает в dE_dV(0, 3 + k) значение -dE_dV(0, 0 + k)
267       Записывает в dE_dV(0, 6 + k) значение T(0)
269       Записывает в dE_dV(1, 0 + k) значение T(2) * v0[k] - T(2) * v2[k]
270       Записывает в dE_dV(1, 3 + k) значение T(0)
271       Записывает в dE_dV(1, 6 + k) значение -dE_dV(1, 0 + k)
273       Записывает в dE_dV(2, 0 + k) значение T(2) * v0[k] - v1[k] - v2[k]
274       Записывает в dE_dV(2, 3 + k) значение v2[k] - v0[k]
275       Записывает в dE_dV(2, 6 + k) значение v1[k] - v0[k]
278     Объявляет — const Eigen::Matrix<T, 3, 9> dG_dV = dG_dE * dE_dV;
279     Цикл — for (int j = 0; j < 3; j++)
281       Цикл — for (int k = 0; k < 3; k++)
283         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID0 + k, dG_dV(j, 0 + k)))
284         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID1 + k, dG_dV(j, 3 + k)))
285         Вызывает triplets.push_back(Eigen::Triplet<T>(3 * i + j, 3 * vID2 + k, dG_dV(j, 6 + k)))
291 Объявляет — JacobianConstPtr<T> Jacobian;
293 Если (vertices.HasJacobian() && (triplets.size() > 0))
295   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
296   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
297   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
300 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500017"></a>

## TriangleStrain::EvaluateNHStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 304 · function

```
DiffData<T> TriangleStrain::EvaluateNHStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 304–410

```
306 Объявляет — const int numTriangles = int(m_triangles.cols());
307 Объявляет — Vector<T> outputData(numTriangles);
309 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
310 Если (vertices.HasJacobian())
312   Вызывает triplets.reserve(numTriangles * 9)
315 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
317 Цикл — for (int tri = 0; tri < numTriangles; tri++)
324   Объявляет — const int vIDs[3] = {m_triangles(0, tri), m_triangles(1, tri), m_triangles(2, tri)};
326   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vIDs[0]);
327   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vIDs[1]);
328   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vIDs[2]);
330   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
331   Записывает в currFrame.col(0) значение v1 - v0
332   Записывает в currFrame.col(1) значение v2 - v0
334   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[tri];
335   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * K;
337   Объявляет — Eigen::Vector<T, 3> FtF;
338   Записывает в FtF[0] значение F(0, 0) * F(0, 0) + F(1, 0) * F(1, 0) + F(2, 0) * F(2, 0)
339   Записывает в FtF[1] значение F(0, 1) * F(0, 1) + F(1, 1) * F(1, 1) + F(2, 1) * F(2, 1)
340   Записывает в FtF[2] значение F(0, 0) * F(0, 1) + F(1, 0) * F(1, 1) + F(2, 0) * F(2, 1)
342   Объявляет — T trC = FtF[0] + FtF[1];
344   Если (trC < T(0))
345     Записывает в trC значение T(0)
347   Объявляет — T sqrtTrC = std::sqrt(trC);
349   Объявляет — T coefficient = strainWeightSqrt;
350   Если (m_sqrtRestArea.size() > 1)
351     Записывает в coefficient значение coefficient * m_sqrtRestArea[tri]
353   Записывает в outputData[tri] значение coefficient * (sqrtTrC - sqrt(T(2)))
355   Если (vertices.HasJacobian())
357     Объявляет — T invSqrtTrC = T(1) / sqrtTrC;
358     Объявляет — Eigen::Vector<T, 6> dCdF_linear = Eigen::Vector<T, 6>::Zero(6);
359     Записывает в dCdF_linear.segment(0, 3) значение F.col(0) * invSqrtTrC
360     Записывает в dCdF_linear.segment(3, 3) значение F.col(1) * invSqrtTrC
362     Цикл — for (int i = 0; i < 2; i++) // dv1, dv2
364       Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
365       Цикл — for (int j = 0; j < 2; j++) // x, y, z
367         Цикл — for (int c = 0; c < 3; c++)
369           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame2D[tri](i, j)
372       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
374       Цикл — for (int c = 0; c < 3; c++)
376         Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[i + 1] + c, dWdx(c)))
382     Объявляет — const Eigen::Vector<T, 2> sum = Eigen::Matrix<T, 1, 2>(T(-1.0), T(-1.0)) * coefficient * m_invRestFrame2D[tri];
383     Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
384     Цикл — for (int j = 0; j < 2; j++) // x, y, z
386       Цикл — for (int c = 0; c < 3; c++)
388         Записывает в dFdx(3 * j + c, c) значение sum[j]
391     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
392     Цикл — for (int c = 0; c < 3; c++)
394       Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[0] + c, dWdx(c)))
400 Объявляет — JacobianConstPtr<T> Jacobian;
402 Если (vertices.HasJacobian() && (triplets.size() > 0))
404   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
405   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
406   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
409 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500018"></a>

## TriangleStrain::EvaluateProjectiveStrainPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 413 · function

```
Eigen::VectorX<T> TriangleStrain::EvaluateProjectiveStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 413–429

```
415 Объявляет — const Eigen::VectorX<T> projectiveStrain = EvaluateProjectiveStrain(vertices, T(1)).Value();
416 Объявляет — Eigen::VectorX<T> verticesProjectiveStrain = Eigen::VectorX<T>::Zero(m_numVertices);
418 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
420   Объявляет — const int vID0 = m_triangles(0, i);
421   Объявляет — const int vID1 = m_triangles(1, i);
422   Объявляет — const int vID2 = m_triangles(2, i);
423   Записывает в verticesProjectiveStrain[vID0] значение std::max<T>(verticesProjectiveStrain[vID0], projectiveStrain[i])
424   Записывает в verticesProjectiveStrain[vID1] значение std::max<T>(verticesProjectiveStrain[vID1], projectiveStrain[i])
425   Записывает в verticesProjectiveStrain[vID2] значение std::max<T>(verticesProjectiveStrain[vID2], projectiveStrain[i])
428 Возвращает verticesProjectiveStrain
```

<a id="sym-500019"></a>

## TriangleStrain::EvaluateGreenStrainPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 432 · function

```
Eigen::VectorX<T> TriangleStrain::EvaluateGreenStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 432–448

```
434 Объявляет — const Eigen::VectorX<T> greenStrain = EvaluateGreenStrain(vertices, T(1)).Value();
435 Объявляет — Eigen::VectorX<T> verticesGreenStrain = Eigen::VectorX<T>::Zero(m_numVertices);
437 Цикл — for (int i = 0; i < int(m_triangles.cols()); i++)
439   Объявляет — const int vID0 = m_triangles(0, i);
440   Объявляет — const int vID1 = m_triangles(1, i);
441   Объявляет — const int vID2 = m_triangles(2, i);
442   Записывает в verticesGreenStrain[vID0] значение std::max<T>(verticesGreenStrain[vID0], greenStrain[i])
443   Записывает в verticesGreenStrain[vID1] значение std::max<T>(verticesGreenStrain[vID1], greenStrain[i])
444   Записывает в verticesGreenStrain[vID2] значение std::max<T>(verticesGreenStrain[vID2], greenStrain[i])
447 Возвращает verticesGreenStrain
```

<a id="sym-500020"></a>

## TriangleStrain::EvaluateAreaLoss

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 451 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLoss(const DiffDataMatrix<T,3,-1> & vertices,T areaWeight) const
```

AST · строки 451–562

```
452 Объявляет — const int numTriangles = int(m_triangles.cols());
453 Объявляет — Vector<T> outputData(numTriangles);
455 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
456 Если (vertices.HasJacobian())
458   Вызывает triplets.reserve(numTriangles * 9)
461 Объявляет — const T areaWeightSqrt = sqrt(areaWeight);
463 Цикл — for (int tri = 0; tri < numTriangles; tri++)
470   Объявляет — const int vIDs[3] = {m_triangles(0, tri), m_triangles(1, tri), m_triangles(2, tri)};
472   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vIDs[0]);
473   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vIDs[1]);
474   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vIDs[2]);
476   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
477   Записывает в currFrame.col(0) значение v1 - v0
478   Записывает в currFrame.col(1) значение v2 - v0
480   Объявляет — const Eigen::Matrix<T, 2, 2> K = m_invRestFrame2D[tri];
481   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * K;
483   Объявляет — Eigen::Vector<T, 3> FtF;
484   Записывает в FtF[0] значение F(0, 0) * F(0, 0) + F(1, 0) * F(1, 0) + F(2, 0) * F(2, 0)
485   Записывает в FtF[1] значение F(0, 1) * F(0, 1) + F(1, 1) * F(1, 1) + F(2, 1) * F(2, 1)
486   Записывает в FtF[2] значение F(0, 0) * F(0, 1) + F(1, 0) * F(1, 1) + F(2, 0) * F(2, 1)
488   Объявляет — T coefficient = areaWeightSqrt;
489   Если (m_sqrtRestArea.size() > 1)
490     Записывает в coefficient значение coefficient * m_sqrtRestArea[tri]
493   Объявляет — T determinant = FtF[0] * FtF[1] - FtF[2] * FtF[2];
494   Если (determinant < 0)
496     Записывает в determinant значение T(0)
498   Объявляет — T sqrtDeterminant = sqrt(determinant);
499   Записывает в outputData[tri] значение coefficient * (sqrtDeterminant - T(1))
501   Если (vertices.HasJacobian())
504     Объявляет — Eigen::Matrix<T, 2, 2> adjFtF;
505     Записывает в adjFtF(0, 0) значение FtF[1]
506     Записывает в adjFtF(0, 1) значение - FtF[2]
507     Записывает в adjFtF(1, 0) значение - FtF[2]
508     Записывает в adjFtF(1, 1) значение FtF[0]
510     Объявляет — Eigen::Vector<T, 6> dCdF_linear = Eigen::Vector<T, 6>::Zero(6);
511     Записывает в dCdF_linear.segment(0, 3) значение F * adjFtF.col(0) / sqrtDeterminant
512     Записывает в dCdF_linear.segment(3, 3) значение F * adjFtF.col(1) / sqrtDeterminant
514     Цикл — for (int i = 0; i < 2; i++) // dv1, dv2
516       Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
517       Цикл — for (int j = 0; j < 2; j++) // x, y, z
519         Цикл — for (int c = 0; c < 3; c++)
521           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame2D[tri](i, j)
524       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
526       Цикл — for (int c = 0; c < 3; c++)
528         Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[i + 1] + c, dWdx(c)))
534     Объявляет — const Eigen::Vector<T, 2> sum = Eigen::Matrix<T, 1, 2>(T(-1.0), T(-1.0)) * coefficient * m_invRestFrame2D[tri];
535     Объявляет — Eigen::Matrix<T, 6, 3> dFdx = Eigen::Matrix<T, 6, 3>::Zero();
536     Цикл — for (int j = 0; j < 2; j++) // x, y, z
538       Цикл — for (int c = 0; c < 3; c++)
540         Записывает в dFdx(3 * j + c, c) значение sum[j]
543     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dCdF_linear;
544     Цикл — for (int c = 0; c < 3; c++)
546       Вызывает triplets.push_back(Eigen::Triplet<T>(tri, 3 * vIDs[0] + c, dWdx(c)))
552 Объявляет — JacobianConstPtr<T> Jacobian;
554 Если (vertices.HasJacobian() && (triplets.size() > 0))
556   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
557   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
558   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
561 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500021"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TriangleStrain.cpp, строка 565 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda,const T maxLambda) const
```

AST · строки 565–660

```
567 Объявляет — const int numTriangles = int(m_triangles.cols());
568 Объявляет — Vector<T> outputData(numTriangles * 6);
570 Если ((inversionCheck.size() > 0) && (inversionCheck.size() != m_triangles.cols()))
571   Вызывает CARBON_CRITICAL("Size of input vector (for inversions check) is different from the number of triangles")
574 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
575 Если (vertices.HasJacobian())
577   Вызывает triplets.reserve(numTriangles * 18)
580 Объявляет — const T areaWeightSqrt = sqrt(areaWeight);
582 Цикл — for (int i = 0; i < numTriangles; i++)
584   Объявляет — T coefficient = areaWeightSqrt;
585   Если (m_sqrtRestArea.size() > 1)
586     Записывает в coefficient значение coefficient * m_sqrtRestArea[i]
590   Объявляет — const int vID0 = m_triangles(0, i);
591   Объявляет — const int vID1 = m_triangles(1, i);
592   Объявляет — const int vID2 = m_triangles(2, i);
594   Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(vID0);
595   Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(vID1);
596   Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(vID2);
599   Объявляет — Eigen::Matrix<T, 3, 2> currFrame;
600   Записывает в currFrame.col(0) значение v1 - v0
601   Записывает в currFrame.col(1) значение v2 - v0
604   Объявляет — const Eigen::Matrix<T, 3, 2> F = currFrame * m_invRestFrame2D[i];
605   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(F, Eigen::ComputeThinU | Eigen::ComputeThinV);
606   Объявляет — Eigen::Vector2<T> S = svd.singularValues();
608   Объявляет — constexpr int innerIterations = 8;
609   Объявляет — Eigen::Vector2<T> d = Eigen::Vector<T, 2>::Zero();
610   Цикл — for (int it = 0; it < innerIterations; ++it)
612     Объявляет — const T currentArea = S[0] * S[1];
616     Объявляет — T f = T(0);
617     Если (currentArea < minLambda)
617       Записывает в f значение currentArea - minLambda
618     Если (currentArea > maxLambda)
618       Записывает в f значение currentArea - maxLambda
621     Объявляет — Eigen::Vector2<T> g(S[1], S[0]);
622     Записывает в d значение -((f - g.dot(d)) / g.dot(g)) * g
623     Записывает в S значение svd.singularValues() + d
625   Если ((inversionCheck.size() > 0) && (inversionCheck[i] < 0))
628     Записывает в S[1] значение -S[1]
631   Объявляет — const Eigen::Matrix<T, 3, 2> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
632   Объявляет — const Eigen::Matrix<T, 3, 2> residual = coefficient * (currFrame * m_invRestFrame2D[i] - Fdash);
633   Записывает в outputData.segment(6 * i, 6) значение Eigen::Map<const Eigen::Vector<T, 6>>(residual.data(), residual.size())
635   Если (vertices.HasJacobian())
637     Цикл — for (int j = 0; j < 2; j++)
639       Цикл — for (int k = 0; k < 3; k++)
641         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID0 + k, -coefficient * (m_invRestFrame2D[i](0, j) + m_invRestFrame2D[i](1, j))))
643         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID1 + k, coefficient * m_invRestFrame2D[i](0, j)))
644         Вызывает triplets.push_back(Eigen::Triplet<T>(6 * i + 3 * j + k, 3 * vID2 + k, coefficient * m_invRestFrame2D[i](1, j)))
650 Объявляет — JacobianConstPtr<T> Jacobian;
652 Если (vertices.HasJacobian())
654   Объявляет — SparseMatrix<T> localJacobian(int(outputData.size()), vertices.Size());
655   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
656   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
659 Возвращает DiffData<T>(std::move(outputData), Jacobian)
```

<a id="sym-500022"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–129

```
10 Объявляет — Mesh<T> triMesh = mesh;
11 Вызывает triMesh.Triangulate()
13 Объявляет — const Eigen::VectorX<T> vertexAreas = triMesh.VertexAreas();
14 Объявляет — Eigen::VectorX<T> normalizationWeights = Eigen::VectorX<T>::Zero(triMesh.NumVertices());
16 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
17 Вызывает triplets.reserve(triMesh.NumTriangles() * 12)
19 Цикл — for (int i = 0; i < triMesh.NumTriangles(); ++i)
21   Объявляет — const int vID0 = triMesh.Triangles()(0, i);
22   Объявляет — const int vID1 = triMesh.Triangles()(1, i);
23   Объявляет — const int vID2 = triMesh.Triangles()(2, i);
24   Объявляет — const Eigen::Vector3<T> v0 = triMesh.Vertices().col(vID0);
25   Объявляет — const Eigen::Vector3<T> v1 = triMesh.Vertices().col(vID1);
26   Объявляет — const Eigen::Vector3<T> v2 = triMesh.Vertices().col(vID2);
27   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
28   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
29   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
30   Если ((type == Type::COTAN) || (type == Type::UNIFORM))
32     Объявляет — T w0 = (type == Type::COTAN) ? cotangent<T>(e01, -e20) : T(1);
33     Объявляет — T w1 = (type == Type::COTAN) ? cotangent<T>(e12, -e01) : T(1);
34     Объявляет — T w2 = (type == Type::COTAN) ? cotangent<T>(e20, -e12) : T(1);
36     Обновляет normalizationWeights[vID0] операцией += с (w1 + w2)
37     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w1))
38     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID2, -w1))
39     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w2))
40     Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID1, -w2))
42     Обновляет normalizationWeights[vID1] операцией += с (w0 + w2)
43     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w0))
44     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID2, -w0))
45     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w2))
46     Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID0, -w2))
48     Обновляет normalizationWeights[vID2] операцией += с (w0 + w1)
49     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w0))
50     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID1, -w0))
51     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w1))
52     Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID0, -w1))
54   Иначе
54     Если (type == Type::MEANVALUE)
56       Объявляет — T cos0 = e01.dot(-e20);
57       Если (cos0 > 0)
57         Обновляет cos0 операцией /= с e01.norm() * e20.norm()
58       Объявляет — T cos1 = -e01.dot(e12);
59       Если (cos1 > 0)
59         Обновляет cos1 операцией /= с e01.norm() * e12.norm()
60       Объявляет — T cos2 = e20.dot(-e12);
61       Если (cos2 > 0)
61         Обновляет cos2 операцией /= с e20.norm() * e12.norm()
63       Объявляет — auto safe_tan_half = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
78       Объявляет — constexpr T eps = T(1e-6);
79       Объявляет — const T w01 = safe_tan_half(cos0) / std::max<T>(eps, e01.norm());
80       Объявляет — const T w02 = safe_tan_half(cos0) / std::max<T>(eps, e20.norm());
82       Объявляет — const T w10 = safe_tan_half(cos1) / std::max<T>(eps, e01.norm());
83       Объявляет — const T w12 = safe_tan_half(cos1) / std::max<T>(eps, e12.norm());
85       Объявляет — const T w20 = safe_tan_half(cos2) / std::max<T>(eps, e20.norm());
86       Объявляет — const T w21 = safe_tan_half(cos2) / std::max<T>(eps, e12.norm());
88       Обновляет normalizationWeights[vID0] операцией += с (w01 + w02)
89       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w02))
90       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID2, -w02))
91       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID0, w01))
92       Вызывает triplets.push_back(Eigen::Triplet<T>(vID0, vID1, -w01))
94       Обновляет normalizationWeights[vID1] операцией += с (w10 + w12)
95       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w12))
96       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID2, -w12))
97       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, w10))
98       Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID0, -w10))
100       Обновляет normalizationWeights[vID2] операцией += с (w20 + w21)
101       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w21))
102       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID1, -w21))
103       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID2, w20))
104       Вызывает triplets.push_back(Eigen::Triplet<T>(vID2, vID0, -w20))
108 Объявляет — std::vector<Eigen::Triplet<T>> extendedDimensionTriplets;
109 Вызывает extendedDimensionTriplets.reserve(triplets.size() * dim)
110 Перебор — for (const Eigen::Triplet<T>& triplet : triplets)
112   Объявляет — const int vID0 = triplet.row();
113   Объявляет — const int vID1 = triplet.col();
115   Объявляет — const T normalizedValue = triplet.value() / normalizationWeights[vID0];
118   Объявляет — const T areaWeightedValue = (vertexAreas[vID0] > 0) ? (normalizedValue / sqrt(vertexAreas[vID0])) : 0;
120   Цикл — for (int k = 0; k < dim; k++)
122     Вызывает extendedDimensionTriplets.push_back(Eigen::Triplet<T>(dim * vID0 + k, dim * vID1 + k, areaWeightedValue))
126 Объявляет — SparseMatrix<T> laplacianMatrix(triMesh.NumVertices() * dim, triMesh.NumVertices() * dim);
127 Вызывает laplacianMatrix.setFromTriplets(extendedDimensionTriplets.begin(), extendedDimensionTriplets.end())
128 Возвращает laplacianMatrix
```

<a id="sym-500023"></a>

## CARBON_NAMESPACE_BEGIN::__anon97dce4970102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 63 · function

```
CARBON_NAMESPACE_BEGIN::__anon97dce4970102(T cosAngle)
```

Лямбда AST · строки 63–76

```
63 Захват лямбды — []
64 Если (cosAngle >= 1)
66   Возвращает T(0)
68 Иначе
68   Если (cosAngle <= -1)
70     Возвращает T(1e6)
72   Иначе
74     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-500024"></a>

## VertexLaplacian::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 132 · function

```
void VertexLaplacian::SetRestPose(const Mesh<T> & mesh,Type type)
```

AST · строки 132–132

```
132 Записывает в m_laplacianMatrix значение LaplacianMatrix(mesh, type, 3)
```

<a id="sym-500025"></a>

## VertexLaplacian::EvaluateLaplacianOnOffsets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/VertexLaplacian.cpp, строка 136 · function

```
DiffDataMatrix<T,3,-1> VertexLaplacian::EvaluateLaplacianOnOffsets(const DiffDataMatrix<T,3,-1> & vertexOffsets,const T laplacianWeight) const
```

AST · строки 136–162

```
138 Если (vertexOffsets.Size() != m_laplacianMatrix.rows())
140   Вызывает CARBON_CRITICAL("size of vertex offsets and laplacian matrix does not match: {} vs {}", vertexOffsets.Size(), m_laplacianMatrix.rows())
143 Объявляет — const T laplacianWeightSqrt = std::sqrt(laplacianWeight);
144 Объявляет — Vector<T> outputData = laplacianWeightSqrt * (m_laplacianMatrix * vertexOffsets.Value());
146 Объявляет — JacobianConstPtr<T> Jacobian;
148 Если (vertexOffsets.HasJacobian())
150   Если (laplacianWeightSqrt != T(1))
152     Объявляет — SparseMatrix<T> localJacobian = laplacianWeightSqrt * m_laplacianMatrix;
153     Записывает в Jacobian значение vertexOffsets.Jacobian().Premultiply(localJacobian)
155   Иначе
157     Записывает в Jacobian значение vertexOffsets.Jacobian().Premultiply(m_laplacianMatrix)
161 Возвращает DiffDataMatrix<T, 3, -1>(3, vertexOffsets.Cols(), DiffData<T>(std::move(outputData), Jacobian))
```

<a id="sym-500026"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–110

```
12 Если (!element.IsObject())
14   Вызывает LOG_ERROR("params json is not an object")
15   Возвращает false
18 Объявляет — const auto& paramsMap = element.Object();
20 Если (paramsMap.contains("falloff_type") && paramsMap.at("falloff_type").IsString())
22   Объявляет — const std::string falloffTypeStr = paramsMap.at("falloff_type").Get<std::string>();
23   Если (falloffTypeStr == "Volume")
25     Записывает в falloffType значение FalloffType::Volume
27   Иначе
27     Если (falloffTypeStr == "Surface")
29       Записывает в falloffType значение FalloffType::Surface
31     Иначе
33       Вызывает LOG_ERROR("Unrecognized falloff_type parameter {}", falloffTypeStr)
34       Возвращает false
37 Иначе
39   Вызывает LOG_ERROR("Failed to find falloff_type parameter")
40   Возвращает false
43 Если (paramsMap.contains("exclusive_bind"))
45   Записывает в bExclusiveBind значение paramsMap.at("exclusive_bind").Boolean()
47 Иначе
49   Вызывает LOG_ERROR("Failed to find exclusive_bind parameter")
50   Возвращает false
54 Если (paramsMap.contains("max_distance") && paramsMap.at("max_distance").IsNumber())
56   Записывает в maxDistance значение static_cast<T>(paramsMap.at("max_distance").Get<float>())
58 Иначе
60   Вызывает LOG_ERROR("Failed to find max_distance parameter")
61   Возвращает false
64 Если (paramsMap.contains("weight_threshold") && paramsMap.at("weight_threshold").IsNumber())
66   Записывает в weightThreshold значение static_cast<T>(paramsMap.at("weight_threshold").Get<float>())
68 Иначе
70   Вызывает LOG_ERROR("Failed to find weight_threshold parameter")
71   Возвращает false
74 Если (paramsMap.contains("auto_weight_threshold"))
76   Записывает в bAutoWeightThreshold значение paramsMap.at("auto_weight_threshold").Boolean()
78 Иначе
80   Вызывает LOG_ERROR("Failed to find auto_weight_threshold parameter")
81   Возвращает false
84 Если (paramsMap.contains("normal_offset") && paramsMap.at("normal_offset").IsNumber())
86   Записывает в normalOffset значение static_cast<T>(paramsMap.at("normal_offset").Get<float>())
88 Иначе
90   Вызывает LOG_INFO("Optional normal_offset parameter not present")
91   Записывает в normalOffset значение 0
94 Если (paramsMap.contains("wrapped_mesh_vertex_indices_to_apply_to") && paramsMap.at("wrapped_mesh_vertex_indices_to_apply_to").IsArray())
96   Объявляет — std::vector<int> wrappedMeshVertexIndicesToApplyToVec = paramsMap.at("wrapped_mesh_vertex_indices_to_apply_to").Get<std::vector<int>>();
97   Записывает в wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi(int(wrappedMeshVertexIndicesToApplyToVec.size()))
98   Цикл — for (size_t i = 0; i < wrappedMeshVertexIndicesToApplyToVec.size(); ++i)
100     Записывает в wrappedMeshVertexIndicesToApplyTo(static_cast<int>(i)) значение wrappedMeshVertexIndicesToApplyToVec[i]
103 Иначе
105   Вызывает LOG_INFO("Optional wrapped_mesh_vertex_indices_to_apply_to parameter not present")
106   Записывает в wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
109 Возвращает true
```

<a id="sym-500027"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 113 · function

```
bool ToBinaryFile(FILE * pFile,const WrapDeformerParams<T> & params)
```

AST · строки 113–125

```
115 Объявляет — bool success = true;
116 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.version)
117 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.bExclusiveBind)
118 Обновляет success операцией &= с io::ToBinaryFile(pFile, static_cast<int>(params.falloffType))
119 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.maxDistance)
120 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.weightThreshold)
121 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.bAutoWeightThreshold)
122 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.normalOffset)
123 Обновляет success операцией &= с io::ToBinaryFile(pFile, params.wrappedMeshVertexIndicesToApplyTo)
124 Возвращает success
```

<a id="sym-500028"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 128 · function

```
bool FromBinaryFile(FILE * pFile,WrapDeformerParams<T> & params)
```

AST · строки 128–162

```
130 Объявляет — bool success = true;
131 Объявляет — int32_t version;
132 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
133 Если (success && version == 2)
135   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bExclusiveBind)
136   Объявляет — int falloffType;
137   Обновляет success операцией &= с io::FromBinaryFile(pFile, falloffType)
138   Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
139   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.maxDistance)
140   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.weightThreshold)
141   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bAutoWeightThreshold)
142   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.normalOffset)
143   Обновляет success операцией &= с io::FromBinaryFile(pFile, params.wrappedMeshVertexIndicesToApplyTo)
145 Иначе
145   Если (success && version == 1)
147     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bExclusiveBind)
148     Объявляет — int falloffType;
149     Обновляет success операцией &= с io::FromBinaryFile(pFile, falloffType)
150     Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
151     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.maxDistance)
152     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.weightThreshold)
153     Обновляет success операцией &= с io::FromBinaryFile(pFile, params.bAutoWeightThreshold)
154     Записывает в params.normalOffset значение 0
155     Записывает в params.wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
157   Иначе
159     Записывает в success значение false
161 Возвращает success
```

<a id="sym-500029"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 165 · function

```
void WrapDeformer::Init(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh,const WrapDeformerParams<T> & params)
```

AST · строки 165–169

```
167 Вызывает SetMeshes(driverMesh, wrappedMesh)
168 Вызывает Init(params)
```

<a id="sym-500030"></a>

## WrapDeformer::SetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 172 · function

```
void WrapDeformer::SetMeshes(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh)
```

AST · строки 172–181

```
174 Записывает в m_driverMesh значение driverMesh
175 Записывает в m_wrappedMesh значение wrappedMesh
177 Если (driverMesh && driverMesh->NumQuads() > 0)
179   Вызывает CARBON_CRITICAL("Driver mesh must contain triangles only; please re-triangulate it")
```

<a id="sym-500031"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 184 · function

```
void WrapDeformer::Init(const WrapDeformerParams<T> & params)
```

AST · строки 184–320

```
186 Если (!m_driverMesh || !m_wrappedMesh)
188   Вызывает CARBON_CRITICAL("driver and wrapped meshes must be initialized in order to Initialize the WrapDeformer")
191 Записывает в m_wrappingParams значение params
193 Если (m_wrappingParams.falloffType != WrapDeformerParams<T>::FalloffType::Volume)
195   Вызывает CARBON_CRITICAL("Only a FalloffType of Volume is implemented currently; Surface falloff is not allowed")
199 Цикл — for (int i = 0; i < params.wrappedMeshVertexIndicesToApplyTo.size(); ++i)
201   Если (params.wrappedMeshVertexIndicesToApplyTo(i) >= m_wrappedMesh->NumVertices() || params.wrappedMeshVertexIndicesToApplyTo(i) < 0)
203     Вызывает CARBON_CRITICAL("wrappedMeshVertexIndicesToApplyTo value {} is out of range for the wrappedMesh", params.wrappedMeshVertexIndicesToApplyTo(i))
207 Объявляет — AABBTree<T> driverAabbTree(m_driverMesh->Vertices().transpose(), m_driverMesh->Triangles().transpose());
209 Вызывает m_driverMeshCorrespondenceClosestPointData.clear()
210 Вызывает m_driverMeshCorrespondenceClosestPointData.resize(m_wrappedMesh->Vertices().cols(), {})
213 Объявляет — T maxDistance = m_wrappingParams.maxDistance;
216 Если (std::fabs(m_wrappingParams.maxDistance) < std::numeric_limits<T>::epsilon())
218   Записывает в maxDistance значение std::numeric_limits<T>::max()
221 Если (m_wrappingParams.bExclusiveBind)
223   Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
225     Объявляет — auto [tID, bcWeights, dist] = driverAabbTree.getClosestPoint(m_wrappedMesh->Vertices().col(vID).transpose(), maxDistance);
226     Если (tID >= 0)
228       Объявляет — BarycentricCoordinates<T> bc(m_driverMesh->Triangles().col(tID), bcWeights.transpose());
229       Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение { ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1) }
231     Иначе
233       Вызывает LOG_WARNING("No closest point found in range for vertex {}", vID)
237 Иначе
239   Если (m_wrappingParams.bAutoWeightThreshold)
244     Объявляет — T maxMinDistanceSq = 0;
245     Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
247       Объявляет — auto [tID, bcWeights, distSq] = driverAabbTree.getClosestPoint(m_wrappedMesh->Vertices().col(vID).transpose(), std::numeric_limits<T>::max());
248       Если (distSq > maxMinDistanceSq)
250         Записывает в maxMinDistanceSq значение distSq
254     Записывает в maxDistance значение std::sqrt(maxMinDistanceSq)
259   Цикл — for (int vID = 0; vID < m_wrappedMesh->Vertices().cols(); ++vID)
261     Объявляет — auto closestPoints = driverAabbTree.getAllPointsWithinDistance(m_wrappedMesh->Vertices().col(vID).transpose(), maxDistance + std::numeric_limits<T>::epsilon());
263     Если (closestPoints.empty())
265       Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение {}
267     Иначе
269       Объявляет — T totalWeight = 0;
270       Вызывает m_driverMeshCorrespondenceClosestPointData[vID].resize(closestPoints.size())
271       Цикл — for (size_t i = 0; i < closestPoints.size(); ++i)
273         Объявляет — BarycentricCoordinates<T> bc(m_driverMesh->Triangles().col(std::get<0>(closestPoints[i])), std::get<1>(closestPoints[i]).transpose());
274         Объявляет — const T dist = std::sqrt(std::get<2>(closestPoints[i]));
276         Если (dist < std::numeric_limits<T>::epsilon())
278           Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение { ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1.0f) }
280           Записывает в totalWeight значение 1.0f
281           Выходит из ближайшего цикла или switch — break;
283         Иначе
285           Записывает в m_driverMeshCorrespondenceClosestPointData[vID][i] значение ClosestPointData<T>(m_driverMesh->Vertices(), m_wrappedMesh->Vertices().col(vID).transpose(), bc, 1 / dist)
287           Обновляет totalWeight операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].weight
292       Объявляет — T newTotalWeight = 0;
293       Объявляет — std::vector<size_t> pointsToUse;
294       Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData[vID].size(); ++i)
296         Обновляет m_driverMeshCorrespondenceClosestPointData[vID][i].weight операцией /= с totalWeight
297         Если (m_driverMeshCorrespondenceClosestPointData[vID][i].weight >= m_wrappingParams.weightThreshold)
299           Обновляет newTotalWeight операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].weight
300           Вызывает pointsToUse.emplace_back(i)
305       Если (!m_wrappingParams.bAutoWeightThreshold)
308         Объявляет — std::vector<ClosestPointData<T>> finalNormalizedPoints;
309         Цикл — for (size_t i = 0; i < pointsToUse.size(); ++i)
311           Объявляет — ClosestPointData<T> reweightedData = m_driverMeshCorrespondenceClosestPointData[vID][pointsToUse[i]];
312           Обновляет reweightedData.weight операцией /= с newTotalWeight
313           Вызывает finalNormalizedPoints.emplace_back(reweightedData)
315         Записывает в m_driverMeshCorrespondenceClosestPointData[vID] значение finalNormalizedPoints
```

<a id="sym-500032"></a>

## WrapDeformer::Params

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 323 · function

```
const WrapDeformerParams<T> & WrapDeformer::Params() const
```

Границы Ctags · строки 323–326

```
325 Возвращает m_wrappingParams
```

<a id="sym-500033"></a>

## WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 329 · function

```
void WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates(std::vector<BarycentricCoordinates<T>> & driverMeshClosestPointBarycentricCoordinates) const
```

AST · строки 329–349

```
331 Если (!m_driverMesh)
333   Вызывает CARBON_CRITICAL("wrap deformer is not initialized")
336 Вызывает driverMeshClosestPointBarycentricCoordinates.resize(m_driverMeshCorrespondenceClosestPointData.size())
337 Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData.size(); ++i)
339   Объявляет — T highestWeight = 0;
340   Цикл — for (size_t j = 0; j < m_driverMeshCorrespondenceClosestPointData[i].size(); ++j)
342     Если (m_driverMeshCorrespondenceClosestPointData[i][j].weight >= highestWeight)
344       Записывает в highestWeight значение m_driverMeshCorrespondenceClosestPointData[i][j].weight
345       Записывает в driverMeshClosestPointBarycentricCoordinates[i] значение m_driverMeshCorrespondenceClosestPointData[i][j].bcs
```

<a id="sym-500034"></a>

## WrapDeformer::Deform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 353 · function

```
void WrapDeformer::Deform(const Eigen::Matrix<T,3,-1> & deformedDriverMeshVertices,Eigen::Matrix<T,3,-1> & deformedWrappedMeshVertices) const
```

AST · строки 353–400

```
355 Если (!m_driverMesh)
357   Вызывает CARBON_CRITICAL("wrap deformer is not initialized")
360 Если (deformedDriverMeshVertices.cols() != m_driverMesh->Vertices().cols())
362   Вызывает CARBON_CRITICAL("incorrect number of driver vertices for wrap deformer")
365 Объявляет — Eigen::Matrix<T, 3, -1> origVertices = deformedWrappedMeshVertices;
367 Если (deformedWrappedMeshVertices.cols() == 0)
369   Записывает в deformedWrappedMeshVertices значение m_wrappedMesh->Vertices()
371 Иначе
371   Если (deformedWrappedMeshVertices.cols() != m_wrappedMesh->Vertices().cols())
373     Вызывает CARBON_CRITICAL("deformedWrappedMeshVertices must either be empty or the correct size for the wrapped mesh")
377 Объявляет — Eigen::VectorXi wrappedMeshVertexIndicesToApplyTo = m_wrappingParams.wrappedMeshVertexIndicesToApplyTo;
378 Если (m_wrappingParams.wrappedMeshVertexIndicesToApplyTo.size() == 0)
380   Вызывает wrappedMeshVertexIndicesToApplyTo.resize(deformedWrappedMeshVertices.cols())
381   Цикл — for (int i = 0; i < wrappedMeshVertexIndicesToApplyTo.size(); ++i)
383     Записывает в wrappedMeshVertexIndicesToApplyTo[i] значение i
386 Цикл — for (int j = 0; j < wrappedMeshVertexIndicesToApplyTo.size(); ++j)
388   Объявляет — int vID = wrappedMeshVertexIndicesToApplyTo(j);
390   Если (m_driverMeshCorrespondenceClosestPointData[vID].size() > 0)
392     Объявляет — Eigen::Vector<T, 3> weightedSum = Eigen::Vector<T, 3>::Zero();
393     Цикл — for (size_t i = 0; i < m_driverMeshCorrespondenceClosestPointData[vID].size(); ++i)
395       Обновляет weightedSum операцией += с m_driverMeshCorrespondenceClosestPointData[vID][i].CalculateTransformedPoint(deformedDriverMeshVertices, m_wrappingParams.normalOffset) * m_driverMeshCorrespondenceClosestPointData[vID][i].weight
397     Записывает в deformedWrappedMeshVertices.col(vID) значение weightedSum
```

<a id="sym-500035"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 403 · function

```
bool ToBinaryFile(FILE * pFile,const WrapDeformer<T> & wrapDeformer)
```

AST · строки 403–412

```
405 Объявляет — bool success = true;
406 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_version)
407 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_driverMesh)
408 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_wrappedMesh)
409 Обновляет success операцией &= с io::ToBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
410 Обновляет success операцией &= с ToBinaryFile(pFile, wrapDeformer.m_wrappingParams)
411 Возвращает success
```

<a id="sym-500036"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 415 · function

```
bool FromBinaryFile(FILE * pFile,WrapDeformer<T> & wrapDeformer)
```

AST · строки 415–445

```
417 Объявляет — bool success = true;
418 Объявляет — int32_t version;
419 Обновляет success операцией &= с io::FromBinaryFile<int32_t>(pFile, version)
420 Если (success && version == 2)
422   Объявляет — std::shared_ptr<Mesh<T>> driverMesh, wrappedMesh;
423   Обновляет success операцией &= с io::FromBinaryFile(pFile, driverMesh)
424   Обновляет success операцией &= с io::FromBinaryFile(pFile, wrappedMesh)
425   Вызывает wrapDeformer.SetMeshes(driverMesh, wrappedMesh)
426   Обновляет success операцией &= с io::FromBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
427   Обновляет success операцией &= с FromBinaryFile(pFile, wrapDeformer.m_wrappingParams)
429 Иначе
429   Если (success && version == 1)
431     Объявляет — std::shared_ptr<Mesh<T>> driverMesh = std::make_shared<Mesh<T>>();
432     Обновляет success операцией &= с io::FromBinaryFile(pFile, *driverMesh)
433     Записывает в wrapDeformer.m_driverMesh значение driverMesh
434     Объявляет — std::shared_ptr<Mesh<T>> wrappedMesh = std::make_shared<Mesh<T>>();
435     Обновляет success операцией &= с io::FromBinaryFile(pFile, *wrappedMesh)
436     Записывает в wrapDeformer.m_wrappedMesh значение wrappedMesh
437     Обновляет success операцией &= с io::FromBinaryFile(pFile, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
438     Обновляет success операцией &= с FromBinaryFile(pFile, wrapDeformer.m_wrappingParams)
440   Иначе
442     Записывает в success значение false
444 Возвращает success
```

<a id="sym-500037"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 468 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformerParams<T> & params)
```

AST · строки 468–510

```
470 Если (!stream)
472   Возвращает false
475 Объявляет — bool success = true;
476 Объявляет — int32_t version;
478 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
480 Если (success && version == 2)
482   Обновляет success операцией &= с io::FromBinaryFile(stream, params.bExclusiveBind)
483   Объявляет — int falloffType;
484   Обновляет success операцией &= с io::FromBinaryFile(stream, falloffType)
485   Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
486   Обновляет success операцией &= с io::FromBinaryFile(stream, params.maxDistance)
487   Обновляет success операцией &= с io::FromBinaryFile(stream, params.weightThreshold)
488   Обновляет success операцией &= с io::FromBinaryFile(stream, params.bAutoWeightThreshold)
489   Обновляет success операцией &= с io::FromBinaryFile(stream, params.normalOffset)
490   Обновляет success операцией &= с io::FromBinaryFile(stream, params.wrappedMeshVertexIndicesToApplyTo)
492 Иначе
492   Если (success && version == 1)
494     Обновляет success операцией &= с io::FromBinaryFile(stream, params.bExclusiveBind)
495     Объявляет — int falloffType;
496     Обновляет success операцией &= с io::FromBinaryFile(stream, falloffType)
497     Записывает в params.falloffType значение static_cast<typename WrapDeformerParams<T>::FalloffType>(falloffType)
498     Обновляет success операцией &= с io::FromBinaryFile(stream, params.maxDistance)
499     Обновляет success операцией &= с io::FromBinaryFile(stream, params.weightThreshold)
500     Обновляет success операцией &= с io::FromBinaryFile(stream, params.bAutoWeightThreshold)
501     Записывает в params.normalOffset значение 0
502     Записывает в params.wrappedMeshVertexIndicesToApplyTo значение Eigen::VectorXi()
504   Иначе
506     Записывает в success значение false
509 Возвращает success
```

<a id="sym-500038"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/WrapDeformer.cpp, строка 513 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformer<T> & wrapDeformer)
```

AST · строки 513–551

```
515 Если (!stream)
517   Возвращает false
520 Объявляет — bool success = true;
521 Объявляет — int32_t version;
523 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
525 Если (success && version == 2)
527   Объявляет — std::shared_ptr<Mesh<T>> driverMesh, wrappedMesh;
528   Обновляет success операцией &= с io::FromBinaryFile(stream, driverMesh)
529   Обновляет success операцией &= с io::FromBinaryFile(stream, wrappedMesh)
530   Вызывает wrapDeformer.SetMeshes(driverMesh, wrappedMesh)
531   Обновляет success операцией &= с io::FromBinaryFile(stream, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
532   Обновляет success операцией &= с FromBinaryFile(stream, wrapDeformer.m_wrappingParams)
534 Иначе
534   Если (success && version == 1)
536     Объявляет — std::shared_ptr<Mesh<T>> driverMesh = std::make_shared<Mesh<T>>();
537     Обновляет success операцией &= с io::FromBinaryFile(stream, *driverMesh)
538     Записывает в wrapDeformer.m_driverMesh значение driverMesh
539     Объявляет — std::shared_ptr<Mesh<T>> wrappedMesh = std::make_shared<Mesh<T>>();
540     Обновляет success операцией &= с io::FromBinaryFile(stream, *wrappedMesh)
541     Записывает в wrapDeformer.m_wrappedMesh значение wrappedMesh
542     Обновляет success операцией &= с io::FromBinaryFile(stream, wrapDeformer.m_driverMeshCorrespondenceClosestPointData)
543     Обновляет success операцией &= с FromBinaryFile(stream, wrapDeformer.m_wrappingParams)
545   Иначе
547     Записывает в success значение false
550 Возвращает success
```

<a id="sym-500039"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 13 · prototype

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<T,Options> & A,sparse_matrix_t & mklA)
```

Реализация для этой записи пока не установлена.

<a id="sym-500040"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 16 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<float,Eigen::ColMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 16–20

```
18 Возвращает mkl_sparse_s_create_csc(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (float*)A.valuePtr())
```

<a id="sym-500041"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 23 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<float,Eigen::RowMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 23–27

```
25 Возвращает mkl_sparse_s_create_csr(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (float*)A.valuePtr())
```

<a id="sym-500042"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 30 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<double,Eigen::ColMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 30–34

```
32 Возвращает mkl_sparse_d_create_csc(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (double*)A.valuePtr())
```

<a id="sym-500043"></a>

## impl::CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 37 · function

```
sparse_status_t impl::CreateMKLSparseMatrix(const Eigen::SparseMatrix<double,Eigen::RowMajor> & A,sparse_matrix_t & mklA)
```

AST · строки 37–41

```
39 Возвращает mkl_sparse_d_create_csr(&mklA, SPARSE_INDEX_BASE_ZERO, int(A.rows()), int(A.cols()), (int*)A.outerIndexPtr(), (int*)A.outerIndexPtr() + 1, (int*)A.innerIndexPtr(), (double*)A.valuePtr())
```

<a id="sym-500044"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 44 · prototype

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,T ** values)
```

Реализация для этой записи пока не установлена.

<a id="sym-500045"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 54 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,float ** values)
```

Возвращает результат mkl_sparse_s_export_csc с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–64

```
63 Возвращает mkl_sparse_s_export_csc(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-500046"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 67 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,float ** values)
```

Возвращает результат mkl_sparse_s_export_csr с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–77

```
76 Возвращает mkl_sparse_s_export_csr(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-500047"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 80 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,double ** values)
```

Возвращает результат mkl_sparse_d_export_csc с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–90

```
89 Возвращает mkl_sparse_d_export_csc(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-500048"></a>

## impl::ExportMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 93 · function

```
sparse_status_t impl::ExportMKLSparseMatrix(sparse_matrix_t A,sparse_index_base_t * indexing,MKL_INT * rows,MKL_INT * cols,MKL_INT ** inner_start,MKL_INT ** inner_end,MKL_INT ** inner_index,double ** values)
```

Возвращает результат mkl_sparse_d_export_csr с аргументами A, indexing, rows, cols, inner_start, inner_end, inner_index, values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–103

```
102 Возвращает mkl_sparse_d_export_csr(A, indexing, rows, cols, inner_start, inner_end, inner_index, values)
```

<a id="sym-500049"></a>

## impl::CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 107 · function

```
void impl::CreateEigenSparseMatrix(int rows,int cols,int * inner_start,int * inner_end,int * inner_index,T * values,Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 107–126

```
109 Вызывает A.resize(rows, cols)
110 Объявляет — int totalNonZeros = 0;
111 Цикл — for (int i = 0; i < int(A.outerSize()); i++)
113   Обновляет totalNonZeros операцией += с inner_end[i] - inner_start[i]
115 Вызывает A.resizeNonZeros(totalNonZeros)
116 Объявляет — int counter = 0;
117 Цикл — for (int i = 0; i < int(A.outerSize()); i++)
119   Записывает в A.outerIndexPtr()[i] значение counter
120   Объявляет — const int nonZeros = inner_end[i] - inner_start[i];
121   Вызывает memcpy(A.innerIndexPtr() + counter, inner_index + inner_start[i], sizeof(int) * nonZeros)
122   Вызывает memcpy(A.valuePtr() + counter, values + inner_start[i], sizeof(T) * nonZeros)
123   Обновляет counter операцией += с nonZeros
125 Записывает в A.outerIndexPtr()[A.outerSize()] значение totalNonZeros
```

<a id="sym-500050"></a>

## CreateMKLSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 132 · function

```
sparse_matrix_t CreateMKLSparseMatrix(const Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 132–147

```
134 Объявляет — sparse_matrix_t mklA = nullptr;
135 Если (!A.isCompressed())
137   Вызывает CARBON_CRITICAL("can only convert compressed matrice to mkl")
140 Объявляет — sparse_status_t status = impl::CreateMKLSparseMatrix(A, mklA);
142 Если (status != SPARSE_STATUS_SUCCESS)
144   Вызывает CARBON_CRITICAL("failure to allocate mkl matrix {}", status)
146 Возвращает mklA
```

<a id="sym-500051"></a>

## CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 156 · function

```
void CreateEigenSparseMatrix(sparse_matrix_t mklA,Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 156–171

```
158 Объявляет — sparse_index_base_t indexing;
159 Объявляет — MKL_INT rows, cols;
160 Объявляет — MKL_INT* inner_start;
161 Объявляет — MKL_INT* inner_end;
162 Объявляет — MKL_INT* inner_index;
163 Объявляет — T* values;
165 Объявляет — sparse_status_t status = impl::ExportMKLSparseMatrix<T, Options>(mklA, &indexing, &rows, &cols, &inner_start, &inner_end, &inner_index, &values);
166 Если ((status != SPARSE_STATUS_SUCCESS) || (indexing == SPARSE_INDEX_BASE_ONE))
168   Вызывает CARBON_CRITICAL("failure to export mkl matrix {}", status)
170 Вызывает impl::CreateEigenSparseMatrix<T>(rows, cols, inner_start, inner_end, inner_index, values, A)
```

<a id="sym-500052"></a>

## ComputeAtA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 180 · function

```
void ComputeAtA(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AtA)
```

AST · строки 180–203

```
182 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
184 Объявляет — sparse_matrix_t mklAtA = nullptr;
185 Объявляет — matrix_descr descrA { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
186 Объявляет — sparse_status_t status = mkl_sparse_sp2m(SPARSE_OPERATION_TRANSPOSE, descrA, mklA, SPARSE_OPERATION_NON_TRANSPOSE, descrA, mklA, SPARSE_STAGE_FULL_MULT, &mklAtA);
190 Если (status != SPARSE_STATUS_SUCCESS)
192   Вызывает mkl_sparse_destroy(mklA)
193   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", std::to_string(status))
197 Вызывает mkl_sparse_order(mklAtA)
199 Вызывает CreateEigenSparseMatrix(mklAtA, AtA)
201 Вызывает mkl_sparse_destroy(mklA)
202 Вызывает mkl_sparse_destroy(mklAtA)
```

<a id="sym-500053"></a>

## ComputeAAt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 212 · function

```
void ComputeAAt(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AAt)
```

AST · строки 212–235

```
214 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
216 Объявляет — sparse_matrix_t mklAAt = nullptr;
217 Объявляет — matrix_descr descrA { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
218 Объявляет — sparse_status_t status = mkl_sparse_sp2m(SPARSE_OPERATION_NON_TRANSPOSE, descrA, mklA, SPARSE_OPERATION_TRANSPOSE, descrA, mklA, SPARSE_STAGE_FULL_MULT, &mklAAt);
222 Если (status != SPARSE_STATUS_SUCCESS)
224   Вызывает mkl_sparse_destroy(mklA)
225   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", status)
229 Вызывает mkl_sparse_order(mklAAt)
231 Вызывает CreateEigenSparseMatrix(mklAAt, AAt)
233 Вызывает mkl_sparse_destroy(mklA)
234 Вызывает mkl_sparse_destroy(mklAAt)
```

<a id="sym-500054"></a>

## ComputeAAt_UpperOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/MKLWrapper.cpp, строка 244 · function

```
void ComputeAAt_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AAt)
```

AST · строки 244–264

```
246 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
248 Объявляет — sparse_matrix_t mklAAt = nullptr;
249 Объявляет — sparse_status_t status = mkl_sparse_syrk(SPARSE_OPERATION_NON_TRANSPOSE, mklA, &mklAAt);
251 Если (status != SPARSE_STATUS_SUCCESS)
253   Вызывает mkl_sparse_destroy(mklA)
254   Вызывает CARBON_CRITICAL("failure to perform sparse AtA {}", status)
258 Вызывает mkl_sparse_order(mklAAt)
260 Вызывает CreateEigenSparseMatrix(mklAAt, AAt)
262 Вызывает mkl_sparse_destroy(mklA)
263 Вызывает mkl_sparse_destroy(mklAAt)
```

<a id="sym-500055"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–43

```
14 Вызывает CARBON_PRECONDITION(A.rows() == out.size(), "Number of rows of A ({}) does not match size of output ({})", A.rows(), out.size())
15 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
17 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
19   Записывает в out.noalias() значение A * x
20   Ветка препроцессора — #else
21     Если (taskThreadPool && (A.rows() > 1000))
23       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
24       Объявляет — const int blockSize = int(A.rows()) / numAvailableThreads;
25       Объявляет — const int lastBlockSize = int(A.rows()) - (numAvailableThreads - 1) * blockSize;
27       Объявляет — TaskFutures taskFutures;
28       Вызывает taskFutures.Reserve(numAvailableThreads)
29       Цикл — for (int ri = 0; ri < numAvailableThreads; ++ri)
31         Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r){ const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize; out.segment(r * blockSize, rb).noalias() = A.block(r * blockSize, 0, rb, A.cols()) * x; }, ri)))
36       Вызывает taskFutures.Wait()
38     Иначе
40       Записывает в out.noalias() значение A * x
```

<a id="sym-500056"></a>

## CARBON_NAMESPACE_BEGIN::__anone51b38c10102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 31 · function

```
CARBON_NAMESPACE_BEGIN::__anone51b38c10102(int r)
```

Лямбда AST · строки 31–34

```
31 Захват лямбды — [&]
32 Объявляет — const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize;
33 Записывает в out.segment(r * blockSize, rb).noalias() значение A.block(r * blockSize, 0, rb, A.cols()) * x
```

<a id="sym-500057"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 50 · function

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & b,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

AST · строки 50–89

```
58 Вызывает CARBON_PRECONDITION(out.size() == b.size(), "Size of output ({}) does not match size of b ({})", out.size(), b.size())
59 Вызывает CARBON_PRECONDITION(A.rows() == b.size(), "Number of rows of A ({}) does not match size of b ({})", A.rows(), b.size())
60 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
62 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
64   Записывает в out.noalias() значение A * x + b
65   Ветка препроцессора — #else
67     Если (taskThreadPool && (A.rows() > 1000))
69       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
70       Объявляет — const int blockSize = int(A.rows()) / numAvailableThreads;
71       Объявляет — const int lastBlockSize = int(A.rows()) - (numAvailableThreads - 1) * blockSize;
73       Объявляет — TaskFutures taskFutures;
74       Вызывает taskFutures.Reserve(numAvailableThreads)
75       Цикл — for (int ri = 0; ri < numAvailableThreads; ++ri)
77         Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r){ const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize; out.segment(r * blockSize, rb).noalias() = b.segment(r * blockSize, rb) + A.block(r * blockSize, 0, rb, A.cols()) * x; }, ri)))
82       Вызывает taskFutures.Wait()
84     Иначе
86       Записывает в out.noalias() значение A * x + b
```

<a id="sym-500058"></a>

## ParallelNoAliasGEMV::__anone51b38c10202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 77 · function

```
ParallelNoAliasGEMV::__anone51b38c10202(int r)
```

Лямбда AST · строки 77–80

```
77 Захват лямбды — [&]
78 Объявляет — const int rb = (r == numAvailableThreads - 1) ? lastBlockSize : blockSize;
79 Записывает в out.segment(r * blockSize, rb).noalias() значение b.segment(r * blockSize, rb) + A.block(r * blockSize, 0, rb, A.cols()) * x
```

<a id="sym-500059"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 93 · function

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

AST · строки 93–113

```
98 Вызывает CARBON_PRECONDITION(A.rows() == out.size(), "Number of rows of A ({}) does not match size of output ({})", A.rows(), out.size())
99 Вызывает CARBON_PRECONDITION(A.cols() == x.size(), "Number of columns of A ({}) does not match size of x ({}).", A.cols(), x.size())
102 Если (taskThreadPool && (A.rows() > 1000))
104   Объявляет — auto func = [&](int start, int end) { out.segment(start, end - start).noalias() = A.block(start, 0, end - start, A.cols()) * x; };
107   Вызывает taskThreadPool->AddTaskRangeAndWait((int)A.rows(), func)
109 Иначе
111   Записывает в out.noalias() значение A * x
```

<a id="sym-500060"></a>

## ParallelNoAliasGEMV::__anone51b38c10302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 104 · function

```
ParallelNoAliasGEMV::__anone51b38c10302(int start, int end)
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — [&]
105 Записывает в out.segment(start, end - start).noalias() значение A.block(start, 0, end - start, A.cols()) * x
```

<a id="sym-500061"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 121 · function

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

AST · строки 121–171

```
125 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
126 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
128 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
130   Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с A.transpose() * A
131   Ветка препроцессора — #else
133     Если (taskThreadPool && (A.rows() > 1000))
135       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
137       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
138       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
139       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
141       Объявляет — TaskFutures taskFutures;
142       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
143       Цикл — for (int ri = 0; ri < numSplits; ++ri)
145         Цикл — for (int ci = 0; ci <= ri; ++ci)
147           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() += A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() += A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } }, ri, ci)))
164       Вызывает taskFutures.Wait()
166     Иначе
168       Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с A.transpose() * A
```

<a id="sym-500062"></a>

## ParallelAtALowerAdd::__anone51b38c10402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 147 · function

```
ParallelAtALowerAdd::__anone51b38c10402(int r, int c)
```

Лямбда AST · строки 147–161

```
147 Захват лямбды — [&]
148 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
149 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
150 Если (r == c)
152   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() операцией += с A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
156 Иначе
158   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() операцией += с A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
```

<a id="sym-500063"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 179 · function

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,T scale,TaskThreadPool * taskThreadPool)
```

AST · строки 179–230

```
184 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
185 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
187 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
189   Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с scale * (A.transpose() * A)
190   Ветка препроцессора — #else
192     Если (taskThreadPool && (A.rows() > 1000))
194       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
196       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
197       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
198       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
200       Объявляет — TaskFutures taskFutures;
201       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
202       Цикл — for (int ri = 0; ri < numSplits; ++ri)
204         Цикл — for (int ci = 0; ci <= ri; ++ci)
206           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() += scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() += scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)); } }, ri, ci)))
223       Вызывает taskFutures.Wait()
225     Иначе
227       Обновляет AtA.template triangularView<Eigen::Lower>() операцией += с scale * (A.transpose() * A)
```

<a id="sym-500064"></a>

## ParallelAtALowerAdd::__anone51b38c10502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 206 · function

```
ParallelAtALowerAdd::__anone51b38c10502(int r, int c)
```

Лямбда AST · строки 206–220

```
206 Захват лямбды — [&]
207 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
208 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
209 Если (r == c)
211   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() операцией += с scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb))
215 Иначе
217   Обновляет AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() операцией += с scale * (A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb))
```

<a id="sym-500065"></a>

## ParallelAtALower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 233 · function

```
void ParallelAtALower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

AST · строки 233–283

```
237 Вызывает CARBON_PRECONDITION(AtA.rows() == AtA.cols(), "AtA is not square: {}x{}", AtA.rows(), AtA.cols())
238 Вызывает CARBON_PRECONDITION(AtA.rows() == A.cols(), "Number of columns of A ({}) does not match AtA ({})", A.cols(), AtA.cols())
240 Ветка препроцессора — #if defined(EIGEN_USE_BLAS)
242   Записывает в AtA.template triangularView<Eigen::Lower>() значение A.transpose() * A
243   Ветка препроцессора — #else
245     Если (taskThreadPool && (A.rows() > 1000))
247       Объявляет — const int numAvailableThreads = std::max(int(taskThreadPool->NumThreads()), 1);
249       Объявляет — const int numSplits = std::max(int((-1.0f + sqrt(1.0f + 8.0f * float(numAvailableThreads))) / 2.0f), 1);
250       Объявляет — const int blockSize = int(AtA.rows()) / numSplits;
251       Объявляет — const int lastBlockSize = int(AtA.rows()) - (numSplits - 1) * blockSize;
253       Объявляет — TaskFutures taskFutures;
254       Вызывает taskFutures.Reserve(numSplits * (numSplits + 1) / 2)
255       Цикл — for (int ri = 0; ri < numSplits; ++ri)
257         Цикл — for (int ci = 0; ci <= ri; ++ci)
259           Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind([&](int r, int c){ const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize; const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize; if (r == c) { AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() = A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } else { AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() = A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb); } }, ri, ci)))
276       Вызывает taskFutures.Wait()
278     Иначе
280       Записывает в AtA.template triangularView<Eigen::Lower>() значение A.transpose() * A
```

<a id="sym-500066"></a>

## ParallelAtALower::__anone51b38c10602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/math/ParallelBLAS.cpp, строка 259 · function

```
ParallelAtALower::__anone51b38c10602(int r, int c)
```

Лямбда AST · строки 259–273

```
259 Захват лямбды — [&]
260 Объявляет — const int rb = (r == numSplits - 1) ? lastBlockSize : blockSize;
261 Объявляет — const int cb = (c == numSplits - 1) ? lastBlockSize : blockSize;
262 Если (r == c)
264   Записывает в AtA.block(r * blockSize, c * blockSize, rb, cb).template triangularView<Eigen::Lower>() значение A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
268 Иначе
270   Записывает в AtA.block(r * blockSize, c * blockSize, rb, cb).noalias() значение A.block(0, r * blockSize, A.rows(), rb).transpose() * A.block(0, c * blockSize, A.rows(), cb)
```

<a id="sym-500067"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–94

```
15 Объявляет — JsonElement json = ReadJson(ReadFile(filename));
16 Если (!json.IsArray())
17   Вызывает LOG_ERROR("json camera file should contains an array as top level")
18   Возвращает false
21 Объявляет — std::vector<MetaShapeCamera<T>> newCameras;
22 Объявляет — int cameraCounter = 0;
23 Цикл — for (int i = 0; i < static_cast<int>(json.Size()); ++i)
24   Если (!json[i].Contains("metadata"))
25     Вызывает LOG_ERROR("json camera file should contain an array of objects that have a metadata field")
26     Возвращает false
29   Если (json[i]["metadata"]["type"].Get<std::string>() == "camera")
31     Объявляет — MetaShapeCamera<T> camera;
32     Вызывает camera.SetCameraID(cameraCounter)
33     Обновляет cameraCounter операцией += с 1
35     Вызывает camera.SetLabel(json[i]["metadata"]["name"].Get<std::string>())
36     Вызывает camera.SetWidth(json[i]["image_size_x"].Get<int>())
37     Вызывает camera.SetHeight(json[i]["image_size_y"].Get<int>())
38     Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix<T, 3, 3>::Identity();
39     Если (json[i].Contains("fx") && json[i].Contains("fy") && json[i].Contains("cx") && json[i].Contains("cy"))
40       Записывает в intrinsics(0, 0) значение json[i]["fy"].Get<T>()
41       Записывает в intrinsics(1, 1) значение json[i]["fy"].Get<T>()
42       Записывает в intrinsics(0, 2) значение json[i]["cx"].Get<T>()
43       Записывает в intrinsics(1, 2) значение json[i]["cy"].Get<T>()
44       Вызывает camera.SetIntrinsics(intrinsics)
45     Иначе
46       Вызывает LOG_ERROR("camera calibration is missing one of fx, fy, cx, cy")
47       Возвращает false
50     Объявляет — Eigen::Matrix<T, 4, 4> extrinsics;
51     Цикл — for (int c = 0; c < 4; ++c)
52       Цикл — for (int r = 0; r < 4; ++r)
53         Записывает в extrinsics(r, c) значение json[i]["transform"][4 * r + c].Get<T>()
57     Вызывает camera.SetExtrinsics(extrinsics)
59     Если (json[i]["distortion_model"].Get<std::string>() == "opencv")
60       Объявляет — auto valueOrNull = [](const JsonElement& j, const char* label) { return j.Contains(label) ? j[label].Get<T>() : T(0); };
61       Объявляет — const T k1 = valueOrNull(json[i], "k1");
62       Объявляет — const T k2 = valueOrNull(json[i], "k2");
63       Объявляет — const T k3 = valueOrNull(json[i], "k3");
64       Объявляет — const T k4 = valueOrNull(json[i], "k4");
65       Объявляет — const T k5 = valueOrNull(json[i], "k5");
66       Объявляет — const T k6 = valueOrNull(json[i], "k6");
67       Объявляет — const T p1 = valueOrNull(json[i], "p1");
68       Объявляет — const T p2 = valueOrNull(json[i], "p2");
69       Объявляет — const T b1 = (json[i]["fx"].Get<T>() - json[i]["fy"].Get<T>());
70       Объявляет — const T b2 = valueOrNull(json[i], "s");
71       Если ( k5 != T(0) || k6 != T(0))
72         Вызывает LOG_ERROR("metashape camera does not support k5, and k6 parameter")
73         Возвращает false
75       Если (k4 != T(0))
76         Вызывает camera.SetRadialDistortion(Eigen::Vector<T, 4>(k1, k2, k3, k4))
78       Иначе
79         Вызывает camera.SetRadialDistortion(Eigen::Vector<T, 4>(k1, k2, k3, T(0)))
81       Вызывает camera.SetTangentialDistortion(Eigen::Vector<T, 4>(p2, p1, T(0), T(0)))
82       Вызывает camera.SetSkew(Eigen::Vector<T, 2>(T(b1), T(b2)))
83     Иначе
84       Вызывает LOG_ERROR("no valid distortion model defined")
85       Возвращает false
88     Вызывает newCameras.push_back(camera)
92 Вызывает cameras.swap(newCameras)
93 Возвращает true
```

<a id="sym-500068"></a>

## CARBON_NAMESPACE_BEGIN::__anon847887cd0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 60 · function

```
CARBON_NAMESPACE_BEGIN::__anon847887cd0102(const JsonElement& j, const char* label)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает j.Contains(label) ? j[label].Get<T>() : T(0)
```

<a id="sym-500069"></a>

## WriteMetaShapeCamerasToJsonFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 100 · function

```
bool WriteMetaShapeCamerasToJsonFile(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

AST · строки 100–164

```
102 Объявляет — JsonElement json(JsonElement::JsonType::Array);
103 Перебор — for (const MetaShapeCamera<T>& camera : cameras)
105   Объявляет — JsonElement jsonMeta(JsonElement::JsonType::Object);
106   Вызывает jsonMeta.Insert("type", JsonElement("camera"))
107   Вызывает jsonMeta.Insert("version", JsonElement(0))
108   Вызывает jsonMeta.Insert("name", JsonElement(camera.Label()))
109   Вызывает jsonMeta.Insert("camera", JsonElement(camera.Label()))
111   Объявляет — JsonElement jsonCamera(JsonElement::JsonType::Object);
112   Вызывает jsonCamera.Insert("metadata", std::move(jsonMeta))
114   Вызывает jsonCamera.Insert("image_size_x", JsonElement(camera.Width()))
115   Вызывает jsonCamera.Insert("image_size_y", JsonElement(camera.Height()))
117   Если (camera.Skew().squaredNorm() > 0)
118     Вызывает jsonCamera.Insert("fx", JsonElement(camera.Intrinsics()(0, 0) + camera.Skew()[0]))
119     Вызывает jsonCamera.Insert("fy", JsonElement(camera.Intrinsics()(1, 1)))
120     Вызывает jsonCamera.Insert("s", JsonElement(camera.Skew()[1]))
122   Иначе
123     Вызывает jsonCamera.Insert("fx", JsonElement(camera.Intrinsics()(0, 0)))
124     Вызывает jsonCamera.Insert("fy", JsonElement(camera.Intrinsics()(1, 1)))
126   Вызывает jsonCamera.Insert("cx", JsonElement(camera.Intrinsics()(0,2)))
127   Вызывает jsonCamera.Insert("cy", JsonElement(camera.Intrinsics()(1,2)))
129   Если (camera.Intrinsics()(0, 1) != T(0))
130     Вызывает LOG_ERROR("failed to write camera parameters as intrinsics skew is not supported")
131     Возвращает false
134   Вызывает jsonCamera.Insert("distortion_model", JsonElement("opencv"))
135   Вызывает jsonCamera.Insert("k1", JsonElement(camera.RadialDistortion()[0]))
136   Вызывает jsonCamera.Insert("k2", JsonElement(camera.RadialDistortion()[1]))
137   Вызывает jsonCamera.Insert("k3", JsonElement(camera.RadialDistortion()[2]))
139   Если (camera.RadialDistortion()[3] != T(0))
140     Вызывает jsonCamera.Insert("k4", JsonElement(camera.RadialDistortion()[3]))
143   Вызывает jsonCamera.Insert("p1", JsonElement(camera.TangentialDistortion()[1]))
144   Вызывает jsonCamera.Insert("p2", JsonElement(camera.TangentialDistortion()[0]))
145   Если (camera.TangentialDistortion()[2] != T(0) || camera.TangentialDistortion()[3] != T(0))
146     Вызывает LOG_ERROR("failed to write camera parameters as extended tangential distortion is not supported")
147     Возвращает false
150   Объявляет — JsonElement jsonTransform(JsonElement::JsonType::Array);
151   Объявляет — const Eigen::Matrix<T, 4, 4> transform = camera.Extrinsics().Matrix();
152   Цикл — for (int r = 0; r < 4; ++r)
153     Цикл — for (int c = 0; c < 4; ++c)
154       Вызывает jsonTransform.Append(JsonElement(transform(r, c)))
157   Вызывает jsonCamera.Insert("transform", std::move(jsonTransform))
158   Вызывает json.Append(std::move(jsonCamera))
161 Вызывает WriteFile(filename, WriteJson(json, /*tabs=*/1))
163 Возвращает true
```

<a id="sym-500070"></a>

## writeXmp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 170 · function

```
void writeXmp(const std::string & filename,const std::string & calibrationPrior,const int group,T rcFocalLength,T principalPointU,T principalPointV,T skew,T aspectRatio,const Eigen::Vector<T,4> & radialDistortion,const Eigen::Vector<T,4> & tangentialDistortion,const Eigen::Matrix3<T> & rotation,const Eigen::Vector3<T> & translation)
```

AST · строки 170–253

```
183 Объявляет — std::ofstream file;
184 Вызывает file.open(filename)
186 Объявляет — auto position = -rotation.transpose() * translation;
188 Операция — file << "<x:xmpmeta xmlns:x=\"adobe:ns:meta / \">" << std::endl
189 Операция — file << "  "
190 Операция — file << "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">" << std::endl
191 Операция — file << "    "
192 Операция — file << "<rdf:Description xcr:Version=\"3\" xcr:PosePrior=\"" << calibrationPrior << "\"" << " xcr:DistortionPrior=\"" << calibrationPrior << "\"" << " xcr:Coordinates=\"absolute\"" << std::endl
195 Операция — file << "       "
196 Операция — file << "xcr:DistortionModel=\"brown3t2\"" << std::endl
197 Операция — file << "       "
198 Операция — file << "xcr:FocalLength35mm=\"" << std::setprecision(8) << rcFocalLength << "\" xcr:Skew=\"" << skew << "\"" << std::endl
199 Операция — file << "       "
200 Операция — file << "xcr:AspectRatio=\"" << std::setprecision(8) << aspectRatio << "\" xcr:PrincipalPointU=\"" << std::setprecision(8) << principalPointU << "\"" << std::endl
202 Операция — file << "       "
203 Операция — file << "xcr:PrincipalPointV=\"" << std::setprecision(8) << principalPointV << "\" xcr:CalibrationPrior=\"" << calibrationPrior << "\"" << std::endl
205 Операция — file << "       "
206 Операция — file << "xcr:CalibrationGroup=\"" << group << "\" xcr:DistortionGroup=\"" << group << "\"" << " xcr:LockedPoseGroup=\"" << group << "\"" << " xcr:InTexturing=\"" << group << "\"" << std::endl
209 Операция — file << "       "
210 Операция — file << "xcr:InMeshing=\"" << group << "\" xmlns:xcr=\"http://www.capturingreality.com/ns/xcr/1.1#\">" << std::endl
211 Операция — file << "      "
212 Операция — file << "<xcr:Rotation>"
213 Цикл — for (int j = 0; j < rotation.rows(); j++)
215   Цикл — for (int k = 0; k < rotation.cols(); k++)
217     Если ((j == 2) && (k == 2))
219       Операция — file << std::setprecision(8) << std::to_string(rotation(j, k))
221     Иначе
223       Операция — file << std::setprecision(8) << rotation(j, k) << " "
227 Операция — file << "</xcr:Rotation>" << std::endl
228 Операция — file << "      "
229 Операция — file << "<xcr:Position>"
230 Цикл — for (int j = 0; j < position.size(); j++)
232   Если (j == 2)
234     Операция — file << std::setprecision(8) << std::to_string(position(j))
236   Иначе
238     Операция — file << std::setprecision(8) << position(j) << " "
241 Операция — file << "</xcr:Position>" << std::endl
242 Операция — file << "      "
243 Операция — file << "<xcr:DistortionCoeficients>"
244 Операция — file << radialDistortion(0) << " " << radialDistortion(1) << " " << radialDistortion(2) << " " << radialDistortion(3) << " " << tangentialDistortion(0) << " " << tangentialDistortion(1) << "</xcr:DistortionCoeficients>" << std::endl
246 Операция — file << "    "
247 Операция — file << "</rdf:Description>" << std::endl
248 Операция — file << "  "
249 Операция — file << "</rdf:RDF>" << std::endl
250 Операция — file << "</x:xmpmeta>" << std::endl
252 Вызывает file.close()
```

<a id="sym-500071"></a>

## WriteMetaShapeCamerasToXmpFolder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 256 · function

```
bool WriteMetaShapeCamerasToXmpFolder(const std::string & folderPath,const std::vector<MetaShapeCamera<T>> & cameras,int type)
```

AST · строки 256–300

```
258 Объявляет — std::string calibrationPrior = "exact";
260 Если (type == 0)
262   Записывает в calibrationPrior значение "initial"
265 Объявляет — const int group = 1;
266 Объявляет — const T rcSensorWidth = 36.0;
268 Перебор — for (const auto &camera : cameras)
270   Объявляет — T f = camera.Intrinsics()(0, 0) + camera.Skew()(0);
272   Объявляет — T cameraImageWidth = (T)(std::max(camera.Width(), camera.Height()));
273   Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
274   Объявляет — T rcFocalLength = f * rcPixelSize;
275   Объявляет — T aspectRatio = camera.Intrinsics()(1, 1) / f;
277   Объявляет — T principalPointU = (camera.Intrinsics()(0, 2) - (T)camera.Width() / T(2)) / cameraImageWidth;
278   Объявляет — T principalPointV = (camera.Intrinsics()(1, 2) - (T)camera.Height() / T(2)) / cameraImageWidth;
279   Объявляет — const T skew = T(camera.Skew()(1) / cameraImageWidth);
280   Объявляет — Eigen::Matrix3<T> rotation = camera.Extrinsics().Linear();
281   Объявляет — Eigen::Vector3<T> translation = camera.Extrinsics().Translation();
282   Объявляет — auto radialDistortion = camera.RadialDistortion();
283   Объявляет — auto tangentialDistortion = camera.TangentialDistortion();
284   Объявляет — std::string filename = folderPath + camera.Label() + ".xmp";
285   Вызывает writeXmp<T>(filename, calibrationPrior, group, rcFocalLength, principalPointU, principalPointV, skew, aspectRatio, radialDistortion, tangentialDistortion, rotation, translation)
299 Возвращает true
```

<a id="sym-500072"></a>

## ExtractAttr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 305 · function

```
bool ExtractAttr(const std::string & s,const std::string & key,std::string & out)
```

AST · строки 305–316

```
307 Объявляет — std::string pattern = key + "=\"([^\"]*)\"";
308 Объявляет — std::regex r(pattern, std::regex_constants::ECMAScript);
309 Объявляет — std::smatch m;
310 Если (std::regex_search(s, m, r))
312   Записывает в out значение m[1]
313   Возвращает true
315 Возвращает false
```

<a id="sym-500073"></a>

## ExtractTag

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 318 · function

```
bool ExtractTag(const std::string & s,const std::string & tag,std::string & out)
```

AST · строки 318–329

```
320 Объявляет — std::string pattern = "<" + tag + R"(>\s*([^<]*)\s*</)" + tag + ">";
321 Объявляет — std::regex r(pattern, std::regex_constants::ECMAScript);
322 Объявляет — std::smatch m;
323 Если (std::regex_search(s, m, r))
325   Записывает в out значение m[1]
326   Возвращает true
328 Возвращает false
```

<a id="sym-500074"></a>

## ParseDoubles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 331 · function

```
std::vector<double> ParseDoubles(const std::string & s)
```

AST · строки 331–338

```
333 Объявляет — std::vector<double> v;
334 Объявляет — std::istringstream iss(s);
335 Объявляет — std::string tok;
336 Цикл с условием — while (iss >> tok)
336   Вызывает v.push_back(std::stod(tok))
337 Возвращает v
```

<a id="sym-500075"></a>

## ParseDouble

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 340 · function

```
double ParseDouble(const std::string & s)
```

AST · строки 340–340

```
340 Возвращает s.empty() ? 0.0 : std::stod(s)
```

<a id="sym-500076"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 343 · function

```
RealityCaptureCamera<T> ParseRealityCaptureXmp(const std::string & path)
```

AST · строки 343–389

```
345 Объявляет — std::string xml = ReadFile(path);
346 Объявляет — RealityCaptureCamera<T> c;
347 Вызывает c.rotation.setIdentity()
348 Вызывает c.position.setZero()
349 Записывает в c.distortion значение Eigen::VectorX<T>::Zero(6)
350 Объявляет — std::string v;
351 Если (ExtractAttr(xml, "xcr:FocalLength35mm", v))
351   Записывает в c.focalLength35mm значение static_cast<T>(ParseDouble(v))
352 Если (ExtractAttr(xml, "xcr:Skew", v))
352   Записывает в c.skew значение static_cast<T>(ParseDouble(v))
353 Если (ExtractAttr(xml, "xcr:AspectRatio", v))
353   Записывает в c.aspectRatio значение static_cast<T>(ParseDouble(v))
354 Если (ExtractAttr(xml, "xcr:PrincipalPointU", v))
354   Записывает в c.principalPointU значение static_cast<T>(ParseDouble(v))
355 Если (ExtractAttr(xml, "xcr:PrincipalPointV", v))
355   Записывает в c.principalPointV значение static_cast<T>(ParseDouble(v))
356 Если (ExtractTag(xml, "xcr:Rotation", v))
358   Объявляет — auto d = ParseDoubles(v);
359   Если (d.size() >= 9)
361     Объявляет — Eigen::Matrix<T, 3, 3> Rr;
362     Цикл — for (int i = 0; i < 3; i++)
364       Цикл — for (int j = 0; j < 3; j++)
366         Записывает в Rr(i, j) значение (T)d[i * 3 + j]
369     Записывает в c.rotation значение Rr
372 Если (ExtractTag(xml, "xcr:Position", v))
374   Объявляет — auto d = ParseDoubles(v);
375   Если (d.size() >= 3)
377     Операция — c.position << (T)d[0], (T)d[1], (T)d[2]
380 Если (ExtractTag(xml, "xcr:DistortionCoeficients", v))
382   Объявляет — auto d = ParseDoubles(v);
383   Цикл — for (size_t i = 0; i < std::min(d.size(), static_cast<size_t>(c.distortion.size())); i++)
385     Записывает в c.distortion(i) значение (T)d[i]
388 Возвращает c
```

<a id="sym-500077"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 391 · prototype

```
RealityCaptureCamera ParseRealityCaptureXmp(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-500078"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 392 · prototype

```
RealityCaptureCamera ParseRealityCaptureXmp(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-500079"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 395 · function

```
MetaShapeCamera<T> RealityCaptureToMetashapeCamera(T width,T height,const RealityCaptureCamera<T> & rc)
```

AST · строки 395–433

```
397 Объявляет — const T rcSensorWidth = T(36);
398 Объявляет — T cameraImageWidth = std::max(width, height);
399 Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
400 Объявляет — T f = rc.focalLength35mm / rcPixelSize;
401 Объявляет — Eigen::Matrix3<T> K = Eigen::Matrix3<T>::Identity();
402 Записывает в K(0, 0) значение f
403 Записывает в K(1, 1) значение rc.aspectRatio * f
404 Записывает в K(0, 2) значение rc.principalPointU * cameraImageWidth + width / T(2)
405 Записывает в K(1, 2) значение rc.principalPointV * cameraImageWidth + height / T(2)
407 Объявляет — Eigen::Vector2<T> s = Eigen::Vector2<T>::Zero();
408 Записывает в s[1] значение rc.skew * cameraImageWidth
409 Объявляет — Eigen::Matrix3<T> R = rc.rotation;
410 Объявляет — Eigen::Vector3<T> C = rc.position;
411 Объявляет — Eigen::Vector3<T> t = -R * C;
413 Объявляет — Affine<T, 3, 3> extrinsics;
414 Вызывает extrinsics.SetLinear(R)
415 Вызывает extrinsics.SetTranslation(t)
416 Объявляет — MetaShapeCamera<T> out;
417 Вызывает out.SetIntrinsics(K)
418 Вызывает out.SetSkew(s)
419 Вызывает out.SetExtrinsics(extrinsics)
421 Объявляет — Eigen::Vector4<T> radDist = Eigen::Vector4<T>::Zero();
422 Записывает в radDist(0) значение rc.distortion(0)
423 Записывает в radDist(1) значение rc.distortion(1)
424 Записывает в radDist(2) значение rc.distortion(2)
425 Вызывает out.SetRadialDistortion(radDist)
427 Объявляет — Eigen::Vector4<T> dist = Eigen::Vector4<T>::Zero();
428 Записывает в dist(0) значение rc.distortion(3)
429 Записывает в dist(1) значение rc.distortion(4)
430 Вызывает out.SetTangentialDistortion(dist)
432 Возвращает out
```

<a id="sym-500080"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 435 · prototype

```
MetaShapeCamera RealityCaptureToMetashapeCamera(float width,float height,const RealityCaptureCamera<float> & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-500081"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/CameraSerialization.cpp, строка 436 · prototype

```
MetaShapeCamera RealityCaptureToMetashapeCamera(double width,double height,const RealityCaptureCamera<double> & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-500082"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 18 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 18–48

```
23 Объявляет — std::ifstream stream(filename);
24 Если (!stream.is_open())
26   Возвращает false
29 Объявляет — T tx, ty, tz;
30 Объявляет — T rx, ry, rz;
31 Объявляет — T sx, sy, sz;
32 Операция — stream >> tx >> ty >> tz >> rx >> ry >> rz >> sx >> sy >> sz
33 Если (stream.bad())
35   Возвращает false
38 Объявляет — constexpr T deg2rad = T(CARBON_PI / 180.0);
39 Вызывает transform.SetLinear(EulerXYZ<T>(deg2rad * rx, deg2rad * ry, deg2rad * rz))
40 Вызывает transform.SetTranslation(Eigen::Vector3<T>(tx, ty, tz))
41 Записывает в scale значение sx
42 Если ((fabs(sx - sy) > T(1e-6)) || (fabs(sx - sz) > T(1e-6)))
44   Вызывает CARBON_CRITICAL("assymmetric scaling is not supported")
47 Возвращает true
```

<a id="sym-500083"></a>

## ReadMetaShapeCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 51 · function

```
bool ReadMetaShapeCameras(const std::string & filename,std::vector<MetaShapeCamera<T>> & cameras,const Affine<T,3,3> & metashapeToWorldTransform,const T metashapeToWorldScale)
```

AST · строки 51–224

```
56 Объявляет — using namespace TITAN_NAMESPACE;
58 Вызывает cameras.clear()
60 Объявляет — std::map<int, MetaShapeCamera<T>> sensors;
62 Объявляет — XMLElement element = ReadXML(TITAN_NAMESPACE::ReadFile(filename));
63 Если (element.Name() != "document")
65   Вызывает CARBON_CRITICAL("xml file does not start with root node \"document\", but {}", element.Name())
67 Объявляет — XMLElement* xmlChunk = element.UniqueChild("chunk");
68 Объявляет — XMLElement* xmlSensors = xmlChunk->UniqueChild("sensors");
69 Объявляет — std::vector<XMLElement*> allXmlSensor = xmlSensors->ChildrenWithName("sensor");
71 Перебор — for (auto xmlSensor : allXmlSensor)
73   Объявляет — const int id = std::stoi(xmlSensor->Attribute("id"));
74   Объявляет — XMLElement* xmlResolution = xmlSensor->UniqueChild("resolution");
75   Объявляет — const int width = std::stoi(xmlResolution->Attribute("width"));
76   Объявляет — const int height = std::stoi(xmlResolution->Attribute("height"));
77   Объявляет — XMLElement* xmlCalibration = xmlSensor->UniqueChild("calibration");
78   Объявляет — auto GetDoubleValueFromElementIfExists = [](XMLElement* node, const std::string& name) { double value = 0; XMLElement* child = node->UniqueChild</*failIfNotUnique=*/false>(name); if (child) { value = std::stod(child->Text()); } return value; };
87   Объявляет — const double f = GetDoubleValueFromElementIfExists(xmlCalibration, "f");
88   Объявляет — const double cx = GetDoubleValueFromElementIfExists(xmlCalibration, "cx");
89   Объявляет — const double cy = GetDoubleValueFromElementIfExists(xmlCalibration, "cy");
90   Объявляет — const double b1 = GetDoubleValueFromElementIfExists(xmlCalibration, "b1");
91   Объявляет — const double b2 = GetDoubleValueFromElementIfExists(xmlCalibration, "b2");
92   Объявляет — const double k1 = GetDoubleValueFromElementIfExists(xmlCalibration, "k1");
93   Объявляет — const double k2 = GetDoubleValueFromElementIfExists(xmlCalibration, "k2");
94   Объявляет — const double k3 = GetDoubleValueFromElementIfExists(xmlCalibration, "k3");
95   Объявляет — const double k4 = GetDoubleValueFromElementIfExists(xmlCalibration, "k4");
96   Объявляет — const double p1 = GetDoubleValueFromElementIfExists(xmlCalibration, "p1");
97   Объявляет — const double p2 = GetDoubleValueFromElementIfExists(xmlCalibration, "p2");
98   Объявляет — const double p3 = GetDoubleValueFromElementIfExists(xmlCalibration, "p3");
99   Объявляет — const double p4 = GetDoubleValueFromElementIfExists(xmlCalibration, "p4");
101   Объявляет — MetaShapeCamera<T> sensor;
102   Вызывает sensor.SetWidth(width)
103   Вызывает sensor.SetHeight(height)
104   Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix<T, 3, 3>::Identity();
105   Записывает в intrinsics(0, 0) значение T(f)
106   Записывает в intrinsics(1, 1) значение T(f)
107   Записывает в intrinsics(0, 2) значение T(width) / T(2) + T(cx)
108   Записывает в intrinsics(1, 2) значение T(height) / T(2) + T(cy)
109   Вызывает sensor.SetIntrinsics(intrinsics)
110   Вызывает sensor.SetRadialDistortion(Eigen::Vector<T, 4>(T(k1), T(k2), T(k3), T(k4)))
111   Вызывает sensor.SetTangentialDistortion(Eigen::Vector<T, 4>(T(p1), T(p2), T(p3), T(p4)))
112   Вызывает sensor.SetSkew(Eigen::Vector<T, 2>(T(b1), T(b2)))
113   Вызывает sensor.SetSensorID(id)
115   Записывает в sensors[id] значение sensor
119 Объявляет — double scale = 1.0;
120 Объявляет — Eigen::Matrix4d globalTransform = Eigen::Matrix4d::Identity();
122 Объявляет — XMLElement* transformElement = xmlChunk->UniqueChild</*failIfNotUnique=*/false>("transform");
123 Если (transformElement)
125   Объявляет — XMLElement* rotationElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("rotation");
126   Если (rotationElement)
128     Объявляет — std::stringstream ss;
129     Операция — ss << rotationElement->Text()
130     Цикл — for (int j = 0; j < 3; j++)
132       Цикл — for (int i = 0; i < 3; i++)
134         Объявляет — double t;
135         Операция — ss >> t
136         Записывает в globalTransform(j, i) значение t
140   Объявляет — XMLElement* translationElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("translation");
141   Если (translationElement)
143     Объявляет — std::stringstream ss;
144     Операция — ss << translationElement->Text()
145     Объявляет — Eigen::Vector3d translation;
146     Цикл — for (int j = 0; j < 3; j++)
148       Объявляет — double t;
149       Операция — ss >> t
150       Записывает в globalTransform(j, 3) значение t
153   Объявляет — XMLElement* scaleElement = transformElement->UniqueChild</*failIfNotUnique=*/false>("scale");
154   Если (scaleElement)
156     Записывает в scale значение std::stod(scaleElement->Text())
160 Объявляет — XMLElement* xmlCameras = xmlChunk->UniqueChild</*failIfNotUnique=*/false>("cameras");
161 Объявляет — std::vector<XMLElement*> allXmlCamera = xmlCameras->ChildrenWithName("camera");
164 Объявляет — std::vector<XMLElement*> allXmlGroup = xmlCameras->ChildrenWithName("group");
165 Перебор — for (XMLElement* xmlGroup : allXmlGroup)
167   Объявляет — std::vector<XMLElement*> allGroupXmlCamera = xmlGroup->ChildrenWithName("camera");
168   Вызывает allXmlCamera.insert(allXmlCamera.end(), allGroupXmlCamera.begin(), allGroupXmlCamera.end())
172 Перебор — for (XMLElement* xmlCamera : allXmlCamera)
174   Объявляет — const int sensorId = std::stoi(xmlCamera->Attribute("sensor_id"));
175   Если (sensors.find(sensorId) == sensors.end())
177     Вызывает CARBON_CRITICAL("sensor id {} does not exist", sensorId)
180   Объявляет — MetaShapeCamera<T> camera = sensors[sensorId];
182   Вызывает camera.SetLabel(xmlCamera->Attribute("label"))
183   Объявляет — const int cameraId = std::stoi(xmlCamera->Attribute("id"));
184   Вызывает camera.SetCameraID(cameraId)
186   Объявляет — XMLElement* cameraTransformElement = xmlCamera->UniqueChild</*failIfNotUnique=*/false>("transform");
187   Если (cameraTransformElement)
189     Объявляет — std::stringstream ss;
190     Операция — ss << cameraTransformElement->Text()
191     Объявляет — Eigen::Matrix4d transform;
192     Цикл — for (int j = 0; j < 4; j++)
194       Цикл — for (int i = 0; i < 4; i++)
196         Объявляет — double t;
197         Операция — ss >> t
198         Записывает в transform(j, i) значение t
204     Обновляет transform(0, 3) операцией *= с scale
205     Обновляет transform(1, 3) операцией *= с scale
206     Обновляет transform(2, 3) операцией *= с scale
207     Записывает в transform значение globalTransform * transform
210     Обновляет transform(0, 3) операцией *= с double(metashapeToWorldScale)
211     Обновляет transform(1, 3) операцией *= с double(metashapeToWorldScale)
212     Обновляет transform(2, 3) операцией *= с double(metashapeToWorldScale)
213     Записывает в transform значение metashapeToWorldTransform.Matrix().template cast<double>() * transform
216     Объявляет — Affine<T, 3, 3> aff;
217     Вызывает aff.SetMatrix(transform.inverse().cast<T>())
218     Вызывает camera.SetExtrinsics(aff)
220   Вызывает cameras.push_back(camera)
223 Возвращает true
```

<a id="sym-500084"></a>

## ReadMetaShapeCameras::__anon79e959bc0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 78 · function

```
ReadMetaShapeCameras::__anon79e959bc0102(XMLElement* node, const std::string& name)
```

Лямбда AST · строки 78–86

```
78 Захват лямбды — []
79 Объявляет — double value = 0;
80 Объявляет — XMLElement* child = node->UniqueChild</*failIfNotUnique=*/false>(name);
81 Если (child)
83   Записывает в value значение std::stod(child->Text())
85 Возвращает value
```

<a id="sym-500085"></a>

## WriteMetaShapeCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 227 · function

```
bool WriteMetaShapeCameras(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

AST · строки 227–292

```
229 Объявляет — using namespace TITAN_NAMESPACE;
231 Объявляет — XMLElement xmlRoot("document");
232 Объявляет — XMLElement& xmlChunk = xmlRoot.AddChild("chunk");
233 Объявляет — XMLElement& xmlSensors = xmlChunk.AddChild("sensors");
234 Объявляет — XMLElement& xmlCameras = xmlChunk.AddChild("cameras");
236 Объявляет — auto CreateAndAddElement = [&](XMLElement& parent, const char* name, T value) { XMLElement& p = parent.AddChild(name); p.SetText(fmt::to_string(value)); };
241 Цикл — for (int i = 0; i < int(cameras.size()); ++i)
243   Объявляет — const MetaShapeCamera<T>& camera = cameras[i];
244   Объявляет — XMLElement& xmlSensor = xmlSensors.AddChild("sensor");
245   Вызывает xmlSensor.AddAttribute("id", fmt::to_string(i))
246   Объявляет — XMLElement& xmlResolution = xmlSensor.AddChild("resolution");
247   Вызывает xmlResolution.AddAttribute("width", fmt::to_string(camera.Width()))
248   Вызывает xmlResolution.AddAttribute("height", fmt::to_string(camera.Height()))
249   Объявляет — XMLElement& xmlCalibration = xmlSensor.AddChild("calibration");
250   Объявляет — const auto& intrinsics = camera.Intrinsics();
251   Объявляет — const auto& radialDistortion = camera.RadialDistortion();
252   Объявляет — const auto& tangentialDistortion = camera.TangentialDistortion();
253   Объявляет — const auto& skew = camera.Skew();
254   Если (intrinsics(0, 0) != intrinsics(1, 1))
256     Вызывает CARBON_CRITICAL("metashape camera only supports the same focal length for fx and fy")
258   Вызывает CreateAndAddElement(xmlCalibration, "f", intrinsics(0, 0))
259   Вызывает CreateAndAddElement(xmlCalibration, "cx", intrinsics(0, 2) - camera.Width() / T(2))
260   Вызывает CreateAndAddElement(xmlCalibration, "cy", intrinsics(1, 2) - camera.Height() / T(2))
261   Вызывает CreateAndAddElement(xmlCalibration, "k1", radialDistortion(0))
262   Вызывает CreateAndAddElement(xmlCalibration, "k2", radialDistortion(1))
263   Вызывает CreateAndAddElement(xmlCalibration, "k3", radialDistortion(2))
264   Вызывает CreateAndAddElement(xmlCalibration, "k4", radialDistortion(3))
265   Вызывает CreateAndAddElement(xmlCalibration, "p1", tangentialDistortion(0))
266   Вызывает CreateAndAddElement(xmlCalibration, "p2", tangentialDistortion(1))
267   Вызывает CreateAndAddElement(xmlCalibration, "p3", tangentialDistortion(2))
268   Вызывает CreateAndAddElement(xmlCalibration, "p4", tangentialDistortion(3))
269   Вызывает CreateAndAddElement(xmlCalibration, "b1", skew(0))
270   Вызывает CreateAndAddElement(xmlCalibration, "b2", skew(1))
272   Объявляет — XMLElement& xmlCamera = xmlCameras.AddChild("camera");
273   Вызывает xmlCamera.AddAttribute("sensor_id", fmt::to_string(i))
274   Вызывает xmlCamera.AddAttribute("label", camera.Label())
275   Вызывает xmlCamera.AddAttribute("id", fmt::to_string(camera.CameraID()))
276   Объявляет — XMLElement& xmlTransform = xmlCamera.AddChild("transform");
277   Объявляет — Eigen::Matrix<T, 4, 4> aff = camera.Extrinsics().Matrix().inverse();
278   Объявляет — std::stringstream ss;
279   Цикл — for (int j = 0; j < 4; ++j)
281     Цикл — for (int k = 0; k < 4; ++k)
283       Операция — ss << aff(j, k) << " "
286   Вызывает xmlTransform.SetText(ss.str())
289 Вызывает TITAN_NAMESPACE::WriteFile(filename, WriteXML(xmlRoot))
291 Возвращает true
```

<a id="sym-500086"></a>

## WriteMetaShapeCameras::__anon79e959bc0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/MetaShapeSerialization.cpp, строка 236 · function

```
WriteMetaShapeCameras::__anon79e959bc0202(XMLElement& parent, const char* name, T value)
```

Лямбда AST · строки 236–239

```
236 Захват лямбды — [&]
237 Объявляет — XMLElement& p = parent.AddChild(name);
238 Вызывает p.SetText(fmt::to_string(value))
```

<a id="sym-500087"></a>

## ObjParseHelper::parse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 28 · prototype

```
void ObjParseHelper::parse(const char * data,size_t size)
```

[Разбор связанной реализации](symbols-0501.md#sym-500119)

<a id="sym-500088"></a>

## ObjParseHelper::hasError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 30 · function

```
bool ObjParseHelper::hasError() const
```

AST · строки 30–30

```
30 Возвращает (m_error != ObjFileReader<T>::ErrorType::NONE)
```

<a id="sym-500089"></a>

## ObjParseHelper::getError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 31 · function

```
ObjFileReader<T>::ErrorType ObjParseHelper::getError() const
```

AST · строки 31–31

```
31 Возвращает m_error
```

<a id="sym-500090"></a>

## ObjParseHelper::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 33 · function

```
size_t ObjParseHelper::NumVertices() const
```

Возвращает результат m_vertices.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает m_vertices.size()
```

<a id="sym-500091"></a>

## ObjParseHelper::NumColors

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 34 · function

```
size_t ObjParseHelper::NumColors() const
```

Возвращает результат m_colors.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает m_colors.size()
```

<a id="sym-500092"></a>

## ObjParseHelper::NumNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 35 · function

```
size_t ObjParseHelper::NumNormals() const
```

Возвращает результат m_normals.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает m_normals.size()
```

<a id="sym-500093"></a>

## ObjParseHelper::NumTexcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 36 · function

```
size_t ObjParseHelper::NumTexcoords() const
```

Возвращает результат m_uvs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает m_uvs.size()
```

<a id="sym-500094"></a>

## ObjParseHelper::NumTris

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 37 · function

```
size_t ObjParseHelper::NumTris() const
```

Возвращает результат m_tris.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает m_tris.size()
```

<a id="sym-500095"></a>

## ObjParseHelper::NumQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 38 · function

```
size_t ObjParseHelper::NumQuads() const
```

Возвращает результат m_quads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает m_quads.size()
```

<a id="sym-500096"></a>

## ObjParseHelper::NumTexTris

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 39 · function

```
size_t ObjParseHelper::NumTexTris() const
```

Возвращает результат m_tex_tris.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает m_tex_tris.size()
```

<a id="sym-500097"></a>

## ObjParseHelper::NumTexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 40 · function

```
size_t ObjParseHelper::NumTexQuads() const
```

Возвращает результат m_tex_quads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает m_tex_quads.size()
```

<a id="sym-500098"></a>

## ObjParseHelper::Vertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 42 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Vertices() const
```

AST · строки 42–45

```
44 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_vertices.data(), 3, m_vertices.size())
```

<a id="sym-500099"></a>

## ObjParseHelper::Colors

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 47 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Colors() const
```

AST · строки 47–50

```
49 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_colors.data(), 3, m_colors.size())
```

<a id="sym-500100"></a>

## ObjParseHelper::Normals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 52 · function

```
Eigen::Map<const Eigen::Matrix<T,3,-1>> ObjParseHelper::Normals() const
```

AST · строки 52–55

```
54 Возвращает Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)m_normals.data(), 3, m_normals.size())
```

<a id="sym-500101"></a>

## ObjParseHelper::Texcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 57 · function

```
Eigen::Map<const Eigen::Matrix<T,2,-1>> ObjParseHelper::Texcoords() const
```

AST · строки 57–57

```
57 Возвращает Eigen::Map<const Eigen::Matrix<T, 2, -1>>((const T*)m_uvs.data(), 2, m_uvs.size())
```

<a id="sym-500102"></a>

## ObjParseHelper::Tris

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 58 · function

```
Eigen::Map<const Eigen::Matrix<int,3,-1>> ObjParseHelper::Tris() const
```

AST · строки 58–61

```
60 Возвращает Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)m_tris.data(), 3, m_tris.size())
```

<a id="sym-500103"></a>

## ObjParseHelper::Quads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 63 · function

```
Eigen::Map<const Eigen::Matrix<int,4,-1>> ObjParseHelper::Quads() const
```

AST · строки 63–66

```
65 Возвращает Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)m_quads.data(), 4, m_quads.size())
```

<a id="sym-500104"></a>

## ObjParseHelper::TexTris

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 68 · function

```
Eigen::Map<const Eigen::Matrix<int,3,-1>> ObjParseHelper::TexTris() const
```

AST · строки 68–71

```
70 Возвращает Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)m_tex_tris.data(), 3, m_tex_tris.size())
```

<a id="sym-500105"></a>

## ObjParseHelper::TexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 73 · function

```
Eigen::Map<const Eigen::Matrix<int,4,-1>> ObjParseHelper::TexQuads() const
```

AST · строки 73–76

```
75 Возвращает Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)m_tex_quads.data(), 4, m_tex_quads.size())
```

<a id="sym-500106"></a>

## ObjParseHelper::getChar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 85 · prototype

```
int ObjParseHelper::getChar()
```

[Разбор связанной реализации](symbols-0501.md#sym-500120)

<a id="sym-500107"></a>

## ObjParseHelper::putBackChar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 86 · prototype

```
void ObjParseHelper::putBackChar()
```

[Разбор связанной реализации](symbols-0501.md#sym-500121)

<a id="sym-500108"></a>

## ObjParseHelper::eatWhiteSpace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 87 · prototype

```
void ObjParseHelper::eatWhiteSpace()
```

[Разбор связанной реализации](symbols-0501.md#sym-500122)

<a id="sym-500109"></a>

## ObjParseHelper::expectEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 88 · prototype

```
void ObjParseHelper::expectEndOfLineOrFile()
```

[Разбор связанной реализации](symbols-0501.md#sym-500124)

<a id="sym-500110"></a>

## ObjParseHelper::isAtEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 89 · prototype

```
bool ObjParseHelper::isAtEndOfLineOrFile()
```

[Разбор связанной реализации](symbols-0501.md#sym-500123)

<a id="sym-500111"></a>

## ObjParseHelper::checkSlash

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 90 · prototype

```
bool ObjParseHelper::checkSlash()
```

[Разбор связанной реализации](symbols-0501.md#sym-500125)

<a id="sym-500112"></a>

## ObjParseHelper::getTokenFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 91 · prototype

```
TokenType ObjParseHelper::getTokenFromStream()
```

[Разбор связанной реализации](symbols-0501.md#sym-500126)

<a id="sym-500113"></a>

## ObjParseHelper::parseVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 92 · prototype

```
void ObjParseHelper::parseVertex()
```

[Разбор связанной реализации](symbols-0501.md#sym-500129)

<a id="sym-500114"></a>

## ObjParseHelper::parseNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 93 · prototype

```
void ObjParseHelper::parseNormal()
```

[Разбор связанной реализации](symbols-0501.md#sym-500130)

<a id="sym-500115"></a>

## ObjParseHelper::parseUV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 94 · prototype

```
void ObjParseHelper::parseUV()
```

[Разбор связанной реализации](symbols-0501.md#sym-500131)

<a id="sym-500116"></a>

## ObjParseHelper::parseFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 95 · prototype

```
void ObjParseHelper::parseFace()
```

[Разбор связанной реализации](symbols-0501.md#sym-500132)

<a id="sym-500117"></a>

## ObjParseHelper::getValueFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 96 · prototype

```
T ObjParseHelper::getValueFromStream()
```

[Разбор связанной реализации](symbols-0501.md#sym-500127)

<a id="sym-500118"></a>

## ObjParseHelper::getIndexFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 97 · prototype

```
int ObjParseHelper::getIndexFromStream()
```

[Разбор связанной реализации](symbols-0501.md#sym-500128)

<a id="sym-500119"></a>

## ObjParseHelper::parse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 118 · function

```
void ObjParseHelper::parse(const char * data,size_t size)
```

AST · строки 118–166

```
120 Вызывает m_vertices.clear()
121 Вызывает m_colors.clear()
122 Вызывает m_normals.clear()
123 Вызывает m_uvs.clear()
124 Вызывает m_tris.clear()
125 Вызывает m_quads.clear()
126 Вызывает m_tex_tris.clear()
127 Вызывает m_tex_quads.clear()
129 Записывает в m_data значение data
130 Записывает в m_size значение size
131 Записывает в m_pos значение 0
132 Записывает в m_error значение ObjFileReader<T>::ErrorType::NONE
134 Цикл с условием — while (!hasError())
136   Объявляет — TokenType tok = getTokenFromStream();
139   Выбор ветви — switch (tok)
141     Ветка NONE_TOK
142       Выходит из ближайшего цикла или switch — break;
143     Ветка VERTEX_TOK
144       Вызывает parseVertex()
145       Выходит из ближайшего цикла или switch — break;
146     Ветка UV_TOK
147       Вызывает parseUV()
148       Выходит из ближайшего цикла или switch — break;
149     Ветка NORMAL_TOK
150       Вызывает parseNormal()
151       Выходит из ближайшего цикла или switch — break;
152     Ветка FACE_TOK
153       Вызывает parseFace()
154       Выходит из ближайшего цикла или switch — break;
155     Ветка NEW_LINE_TOK
156       Выходит из ближайшего цикла или switch — break;
157     Ветка COMMENT_TOK
158       Выходит из ближайшего цикла или switch — break;
159     Ветка EOF_TOK
160       Завершает вызов без значения
161     Ветка default
162       Записывает в m_error значение ObjFileReader<T>::ErrorType::SYNTAX
163       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-500120"></a>

## ObjParseHelper::getChar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 169 · function

```
int ObjParseHelper::getChar()
```

AST · строки 169–173

```
171 Если (m_pos == m_size)
171   Возвращает EOF
172 Возвращает m_data[m_pos++]
```

<a id="sym-500121"></a>

## ObjParseHelper::putBackChar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 176 · function

```
void ObjParseHelper::putBackChar()
```

AST · строки 176–176

```
176 Операция — --m_pos
```

<a id="sym-500122"></a>

## ObjParseHelper::eatWhiteSpace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 179 · function

```
void ObjParseHelper::eatWhiteSpace()
```

AST · строки 179–190

```
181 Объявляет — int c = getChar();
182 Цикл с условием — while (c == ' ' || c == '\t')
184   Записывает в c значение getChar()
186 Если (c != EOF)
188   Вызывает putBackChar()
```

<a id="sym-500123"></a>

## ObjParseHelper::isAtEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 193 · function

```
bool ObjParseHelper::isAtEndOfLineOrFile()
```

AST · строки 193–203

```
195 Вызывает eatWhiteSpace()
196 Объявляет — int c = getChar();
197 Если ((c == '\n') || (c == '\r') || (c == EOF))
199   Возвращает true
201 Вызывает putBackChar()
202 Возвращает false
```

<a id="sym-500124"></a>

## ObjParseHelper::expectEndOfLineOrFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 206 · function

```
void ObjParseHelper::expectEndOfLineOrFile()
```

AST · строки 206–212

```
208 Если (!isAtEndOfLineOrFile())
210   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
```

<a id="sym-500125"></a>

## ObjParseHelper::checkSlash

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 215 · function

```
bool ObjParseHelper::checkSlash()
```

AST · строки 215–228

```
217 Вызывает eatWhiteSpace()
218 Если (m_pos < m_size)
220   Если (m_data[m_pos] == '/')
222     Операция — m_pos++
223     Возвращает true
225   Возвращает false
227 Возвращает false
```

<a id="sym-500126"></a>

## ObjParseHelper::getTokenFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 231 · function

```
ObjParseHelper<T>::TokenType ObjParseHelper::getTokenFromStream()
```

AST · строки 231–304

```
233 Вызывает eatWhiteSpace()
234 Объявляет — int c = getChar();
235 Если (c == EOF)
237   Возвращает EOF_TOK
240 Если ((c >= 'a') && (c <= 'z'))
242   Если (c == 'v')
244     Записывает в c значение getChar()
245     Если (c == 't')
247       Возвращает UV_TOK
249     Иначе
249       Если (c == 'n')
251         Возвращает NORMAL_TOK
253       Иначе
255         Возвращает VERTEX_TOK
258   Иначе
258     Если (c == 'f')
260       Возвращает FACE_TOK
263   Записывает в c значение getChar()
264   Цикл с условием — while (c != '\n' && c != '\r' && c != EOF)
266     Записывает в c значение getChar()
268   Если (c != EOF)
270     Вызывает putBackChar()
272   Возвращает COMMENT_TOK
274 Если (c == '#')
276   Цикл — for (;;)
278     Записывает в c значение getChar()
279     Если ((c == '\n') || (c == '\r') || (c == EOF))
281       Если (c != EOF)
283         Вызывает putBackChar()
285       Возвращает COMMENT_TOK
289 Если (c == '/')
291   Возвращает SLASH_TOK
293 Если ((c == '\r') || (c == '\n'))
295   Возвращает NEW_LINE_TOK
297 Если (c == 0)
299   Возвращает EOF_TOK
301 Записывает в m_error значение ObjFileReader<T>::ErrorType::LEXER
303 Возвращает NONE_TOK
```

<a id="sym-500127"></a>

## ObjParseHelper::getValueFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 307 · function

```
T ObjParseHelper::getValueFromStream()
```

AST · строки 307–332

```
309 Вызывает eatWhiteSpace()
310 Объявляет — int c = getChar();
311 Если ((c == '-') || (c == '+') || ((c >= '0') && (c <= '9')) || (c == '.'))
313   Вызывает m_buffer.clear()
314   Цикл с условием — while (c == '-' || c == '+' || (c >= '0' && c <= '9') || c == '.' || c == 'e' || c == 'E')
316     Вызывает m_buffer.push_back((char)c)
317     Записывает в c значение getChar()
319   Если (c != EOF)
321     Вызывает putBackChar()
323   Вызывает m_buffer.push_back(0)
324   Объявляет — T value = T(atof(&m_buffer[0]));
325   Возвращает value
327 Иначе
329   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
330   Возвращает 0
```

<a id="sym-500128"></a>

## ObjParseHelper::getIndexFromStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 335 · function

```
int ObjParseHelper::getIndexFromStream()
```

AST · строки 335–358

```
337 Вызывает eatWhiteSpace()
338 Объявляет — int c = getChar();
339 Если ((c >= '0') && (c <= '9'))
341   Объявляет — int value = 0;
342   Цикл с условием — while (c >= '0' && c <= '9')
344     Записывает в value значение value * 10 + (c - '0')
345     Записывает в c значение getChar()
347   Если (c != EOF)
349     Вызывает putBackChar()
351   Возвращает value
353 Иначе
355   Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_TOK
356   Возвращает -1
```

<a id="sym-500129"></a>

## ObjParseHelper::parseVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 361 · function

```
void ObjParseHelper::parseVertex()
```

AST · строки 361–384

```
363 Объявляет — T x = getValueFromStream();
364 Объявляет — T y = getValueFromStream();
365 Объявляет — T z = getValueFromStream();
367 Если (hasError())
367   Завершает вызов без значения
369 Вызывает m_vertices.push_back(Eigen::Vector3<T>(x, y, z))
371 Если (isAtEndOfLineOrFile())
373   Завершает вызов без значения
377 Объявляет — T r = getValueFromStream();
378 Объявляет — T g = getValueFromStream();
379 Объявляет — T b = getValueFromStream();
380 Вызывает expectEndOfLineOrFile()
381 Если (hasError())
381   Завершает вызов без значения
383 Вызывает m_colors.push_back(Eigen::Vector3<T>(r, g, b))
```

<a id="sym-500130"></a>

## ObjParseHelper::parseNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 387 · function

```
void ObjParseHelper::parseNormal()
```

AST · строки 387–396

```
389 Объявляет — T x = getValueFromStream();
390 Объявляет — T y = getValueFromStream();
391 Объявляет — T z = getValueFromStream();
392 Вызывает expectEndOfLineOrFile()
393 Если (hasError())
393   Завершает вызов без значения
395 Вызывает m_normals.push_back(Eigen::Vector3<T>(x, y, z))
```

<a id="sym-500131"></a>

## ObjParseHelper::parseUV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 399 · function

```
void ObjParseHelper::parseUV()
```

AST · строки 399–408

```
401 Объявляет — T u = getValueFromStream();
402 Объявляет — T v = getValueFromStream();
404 Вызывает expectEndOfLineOrFile()
405 Если (hasError())
405   Завершает вызов без значения
407 Вызывает m_uvs.push_back(Eigen::Vector2<T>(u, T(1) - v))
```

<a id="sym-500132"></a>

## ObjParseHelper::parseFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 411 · function

```
void ObjParseHelper::parseFace()
```

AST · строки 411–459

```
413 Объявляет — std::vector<Eigen::Vector3i> face;
414 Цикл — for (; !hasError();)
416   Если (isAtEndOfLineOrFile())
418     Выходит из ближайшего цикла или switch — break;
421   Объявляет — const int vID = getIndexFromStream();
422   Объявляет — Eigen::Vector3i vertex(vID - 1, -1, -1);
423   Если (checkSlash())
425     Если (checkSlash())
428       Записывает в vertex[2] значение getIndexFromStream() - 1
430     Иначе
433       Записывает в vertex[1] значение getIndexFromStream() - 1
434       Если (checkSlash())
437         Записывает в vertex[2] значение getIndexFromStream() - 1
442   Вызывает face.push_back(vertex)
445 Если (face.size() == 3)
447   Вызывает m_tris.push_back(Eigen::Vector3i(face[0][0], face[1][0], face[2][0]))
448   Вызывает m_tex_tris.push_back(Eigen::Vector3i(face[0][1], face[1][1], face[2][1]))
450 Иначе
450   Если (face.size() == 4)
452     Вызывает m_quads.push_back(Eigen::Vector4i(face[0][0], face[1][0], face[2][0], face[3][0]))
453     Вызывает m_tex_quads.push_back(Eigen::Vector4i(face[0][1], face[1][1], face[2][1], face[3][1]))
455   Иначе
457     Записывает в m_error значение ObjFileReader<T>::ErrorType::UNEXPECTED_FACE_SIZE
```

<a id="sym-500133"></a>

## splitStringEvenlyBasedOnWhitespace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 461 · function

```
std::vector<size_t> splitStringEvenlyBasedOnWhitespace(const std::string & data,size_t numParts)
```

AST · строки 461–481

```
463 Если (numParts <= 1)
465   Возвращает { 0, data.size() }
467 Объявляет — std::vector<size_t> splitPositions = { 0 };
468 Объявляет — const size_t totalSize = data.size();
469 Объявляет — const size_t partSize = totalSize / numParts;
470 Цикл — for (size_t k = 1; k < numParts; ++k)
472   Объявляет — size_t proposedSplit = k * partSize;
473   Цикл с условием — while (proposedSplit < totalSize && data[proposedSplit] != '\n' && data[proposedSplit] != '\r')
475     Операция — proposedSplit++
477   Вызывает splitPositions.push_back(proposedSplit)
479 Вызывает splitPositions.push_back(totalSize)
480 Возвращает splitPositions
```

<a id="sym-500134"></a>

## ObjFileReader::readObj

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 484 · function

```
bool ObjFileReader::readObj(const std::string & filename,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

AST · строки 484–492

```
486 Объявляет — const bool success = readObjFromString(ReadFile(filename), mesh, taskThreadPool);
487 Если (!success)
489   Вызывает LOG_ERROR("failed to read obj from file {}", filename)
491 Возвращает success
```

<a id="sym-500135"></a>

## ObjFileReader::readObjFromString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 495 · function

```
bool ObjFileReader::readObjFromString(const std::string & streamData,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

AST · строки 495–599

```
497 Объявляет — const size_t numParts = taskThreadPool ? taskThreadPool->NumThreads() : 1U;
498 Объявляет — const std::vector<size_t> splits = splitStringEvenlyBasedOnWhitespace(streamData, numParts);
500 Объявляет — std::vector<ObjParseHelper<T>> multipleHelpers(splits.size() - 1);
501 Объявляет — auto parseFunc = [&](size_t i){ multipleHelpers[i].parse(streamData.data() + splits[i], splits[i + 1] - splits[i]); };
505 Объявляет — TITAN_NAMESPACE::TaskFutures taskFutures;
506 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
508   Если (taskThreadPool)
510     Вызывает taskFutures.Add(taskThreadPool->AddTask(std::bind(parseFunc, k)))
512   Иначе
514     Вызывает parseFunc(k)
517 Если (taskThreadPool)
519   Вызывает taskFutures.Wait()
521 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
523   Если (multipleHelpers[k].hasError())
525     Вызывает LOG_ERROR("error reading obj: {} ({})", ErrorTypeToString(multipleHelpers[k].getError()), multipleHelpers[k].getError())
526     Возвращает false
531 Объявляет — Mesh<T> newMesh;
532 Объявляет — size_t numVertices = 0;
533 Объявляет — size_t numTriangles = 0;
534 Объявляет — size_t numQuads = 0;
535 Объявляет — size_t numTexcoords = 0;
536 Объявляет — size_t numTexTris = 0;
537 Объявляет — size_t numTexQuads = 0;
538 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
540   Обновляет numVertices операцией += с multipleHelpers[k].NumVertices()
541   Обновляет numTriangles операцией += с multipleHelpers[k].NumTris()
542   Обновляет numQuads операцией += с multipleHelpers[k].NumQuads()
543   Обновляет numTexcoords операцией += с multipleHelpers[k].NumTexcoords()
544   Обновляет numTexTris операцией += с multipleHelpers[k].NumTexTris()
545   Обновляет numTexQuads операцией += с multipleHelpers[k].NumTexQuads()
548 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numVertices);
549 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTriangles);
550 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
551 Объявляет — Eigen::Matrix<T, 2, -1> texcoords(2, numTexcoords);
552 Объявляет — Eigen::Matrix<int, 3, -1> tex_tris(3, numTexTris);
553 Объявляет — Eigen::Matrix<int, 4, -1> tex_quads(4, numTexQuads);
555 Объявляет — size_t indexVertices = 0;
556 Объявляет — size_t indexTriangles = 0;
557 Объявляет — size_t indexQuads = 0;
558 Объявляет — size_t indexTexcoords = 0;
559 Объявляет — size_t indexTexTris = 0;
560 Объявляет — size_t indexTexQuads = 0;
561 Цикл — for (size_t k = 0; k < multipleHelpers.size(); ++k)
563   Записывает в vertices.block(0, indexVertices, 3, multipleHelpers[k].NumVertices()) значение multipleHelpers[k].Vertices()
564   Обновляет indexVertices операцией += с multipleHelpers[k].NumVertices()
565   Записывает в tris.block(0, indexTriangles, 3, multipleHelpers[k].NumTris()) значение multipleHelpers[k].Tris()
566   Обновляет indexTriangles операцией += с multipleHelpers[k].NumTris()
567   Записывает в quads.block(0, indexQuads, 4, multipleHelpers[k].NumQuads()) значение multipleHelpers[k].Quads()
568   Обновляет indexQuads операцией += с multipleHelpers[k].NumQuads()
569   Записывает в texcoords.block(0, indexTexcoords, 2, multipleHelpers[k].NumTexcoords()) значение multipleHelpers[k].Texcoords()
570   Обновляет indexTexcoords операцией += с multipleHelpers[k].NumTexcoords()
571   Записывает в tex_tris.block(0, indexTexTris, 3, multipleHelpers[k].NumTexTris()) значение multipleHelpers[k].TexTris()
572   Обновляет indexTexTris операцией += с multipleHelpers[k].NumTexTris()
573   Записывает в tex_quads.block(0, indexTexQuads, 4, multipleHelpers[k].NumTexQuads()) значение multipleHelpers[k].TexQuads()
574   Обновляет indexTexQuads операцией += с multipleHelpers[k].NumTexQuads()
577 Вызывает newMesh.SetVertices(vertices)
578 Вызывает newMesh.SetTriangles(tris)
579 Вызывает newMesh.SetQuads(quads)
580 Если (texcoords.cols() > 0)
582   Вызывает newMesh.SetTexcoords(texcoords)
583   Вызывает newMesh.SetTexTriangles(tex_tris)
584   Вызывает newMesh.SetTexQuads(tex_quads)
587 Если (newMesh.HasTexcoords())
589   Если ((newMesh.TexTriangles().cols() != newMesh.Triangles().cols()) || (newMesh.TexQuads().cols() != newMesh.Quads().cols()))
592     Вызывает LOG_ERROR("error reading obj: {} ({})", ErrorTypeToString(ErrorType::FACES_WITHOUT_UVS), ErrorType::FACES_WITHOUT_UVS)
593     Возвращает false
596 Вызывает std::swap(mesh, newMesh)
598 Возвращает true
```

<a id="sym-500136"></a>

## ObjFileReader::readObjFromString::__anona3b0c90a0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 501 · function

```
ObjFileReader::readObjFromString::__anona3b0c90a0102(size_t i)
```

Лямбда AST · строки 501–503

```
501 Захват лямбды — [&]
502 Вызывает multipleHelpers[i].parse(streamData.data() + splits[i], splits[i + 1] - splits[i])
```

<a id="sym-500137"></a>

## ObjFileReader::ErrorTypeToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 602 · function

```
const char * ObjFileReader::ErrorTypeToString(ErrorType errorType)
```

AST · строки 602–614

```
604 Выбор ветви — switch (errorType)
606   Ветка ErrorType::NONE
606     Возвращает "no error"
607   Ветка ErrorType::LEXER
607     Возвращает "lexer error"
608   Ветка ErrorType::SYNTAX
608     Возвращает "syntax error"
609   Ветка ErrorType::FACES_WITHOUT_UVS
609     Возвращает "faces are missing uvs"
610   Ветка ErrorType::UNEXPECTED_TOK
610     Возвращает "unexpected token"
611   Ветка ErrorType::UNEXPECTED_FACE_SIZE
611     Возвращает "unsupported face size"
612   Ветка default
612     Возвращает "unknown error"
```

<a id="sym-500138"></a>

## ObjFileWriter::writeObj

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/serialization/ObjFileFormat.cpp, строка 617 · function

```
void ObjFileWriter::writeObj(const Mesh<T> & mesh,const std::string & filename,bool withTexture,bool withNormals)
```

AST · строки 617–717

```
619 Объявляет — FILE* pFile = nullptr;
620 Ветка препроцессора — #ifdef _MSC_VER
621   Вызывает fopen_s(&pFile, filename.c_str(), "w")
622   Ветка препроцессора — #else
623     Записывает в pFile значение fopen(filename.c_str(), "w")
625 Если (pFile)
627   Вызывает fprintf(pFile, "# This file is generated by ObjFileWriter.\n")
628   Вызывает fprintf(pFile, "# number of vertices: %d\n", mesh.NumVertices())
629   Вызывает fprintf(pFile, "# number of tris: %d\n", mesh.NumTriangles())
630   Вызывает fprintf(pFile, "# number of quads: %d\n", mesh.NumQuads())
632   Цикл — for (int i = 0; i < mesh.NumVertices(); i++)
634     Вызывает fprintf(pFile, "v %f %f %f\n", mesh.Vertices()(0, i), mesh.Vertices()(1, i), mesh.Vertices()(2, i))
637   Если (withTexture)
639     Цикл — for (int i = 0; i < (int)mesh.Texcoords().cols(); i++)
641       Вызывает fprintf(pFile, "vt %f %f\n", mesh.Texcoords()(0, i), (T(1) - mesh.Texcoords()(1, i)))
645   Записывает в withNormals значение withNormals && mesh.HasVertexNormals()
646   Если (withNormals)
648     Цикл — for (int i = 0; i < mesh.NumVertices(); i++)
650       Вызывает fprintf(pFile, "vn %f %f %f\n", mesh.VertexNormals()(0, i), mesh.VertexNormals()(1, i), mesh.VertexNormals()(2, i))
654   Цикл — for (int i = 0; i < mesh.NumTriangles(); i++)
656     Если (withNormals)
658       Если (withTexture && (mesh.Triangles().cols() == mesh.TexTriangles().cols()))
660         Вызывает fprintf(pFile, "f %d/%d/%d %d/%d/%d %d/%d/%d\n", (mesh.Triangles()(0, i) + 1), (mesh.TexTriangles()(0, i) + 1), (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.TexTriangles()(1, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.TexTriangles()(2, i) + 1), (mesh.Triangles()(2, i) + 1))
665       Иначе
667         Вызывает fprintf(pFile, "f %d//%d %d//%d %d//%d\n", (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.Triangles()(2, i) + 1))
673     Иначе
675       Если (withTexture && (mesh.Triangles().cols() == mesh.TexTriangles().cols()))
677         Вызывает fprintf(pFile, "f %d/%d %d/%d %d/%d\n", (mesh.Triangles()(0, i) + 1), (mesh.TexTriangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.TexTriangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1), (mesh.TexTriangles()(2, i) + 1))
682       Иначе
684         Вызывает fprintf(pFile, "f %d %d %d\n", (mesh.Triangles()(0, i) + 1), (mesh.Triangles()(1, i) + 1), (mesh.Triangles()(2, i) + 1))
692   Цикл — for (int i = 0; i < mesh.NumQuads(); i++)
694     Если (withTexture && (mesh.Quads().cols() == mesh.TexQuads().cols()))
696       Вызывает fprintf(pFile, "f %d/%d %d/%d %d/%d %d/%d\n", (mesh.Quads()(0, i) + 1), (mesh.TexQuads()(0, i) + 1), (mesh.Quads()(1, i) + 1), (mesh.TexQuads()(1, i) + 1), (mesh.Quads()(2, i) + 1), (mesh.TexQuads()(2, i) + 1), (mesh.Quads()(3, i) + 1), (mesh.TexQuads()(3, i) + 1))
702     Иначе
704       Вызывает fprintf(pFile, "f %d %d %d %d\n", (mesh.Quads()(0, i) + 1), (mesh.Quads()(1, i) + 1), (mesh.Quads()(2, i) + 1), (mesh.Quads()(3, i) + 1))
711   Вызывает fclose(pFile)
713 Иначе
715   Вызывает LOG_ERROR("failed to open {} for writing", filename)
```

<a id="sym-500139"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 9 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-500140"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 12 · prototype

```
T PredictionReductionErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-500141"></a>

## L1

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 15 · function

```
T L1(const T x)
```

Возвращает результат std::abs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает std::abs(x)
```

<a id="sym-500142"></a>

## SaturatedL1

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 18 · function

```
T SaturatedL1(const T x,const T m)
```

AST · строки 18–18

```
18 Возвращает std::tanh(m * std::abs(x)) / m
```

<a id="sym-500143"></a>

## SaturatedL1Gradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 21 · function

```
T SaturatedL1Gradient(const T x,const T m)
```

AST · строки 21–35

```
23 Если (x > 0)
25   Объявляет — const T h = std::tanh(m * x);
26   Объявляет — const T g = (T(1) - h * h);
27   Возвращает g
29 Иначе
31   Объявляет — const T h = std::tanh(-m * x);
32   Объявляет — const T g = -(T(1) - h * h);
33   Возвращает g
```

<a id="sym-500144"></a>

## L1CoordinateSolve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 63 · function

```
T L1CoordinateSolve(const T currX,const T b,const T JtJ,const T l1Reg)
```

AST · строки 63–85

```
65 Объявляет — T newXj = 0;
66 Объявляет — const T acc2 = b + currX * JtJ;
67 Если (acc2 > l1Reg)
70   Объявляет — const T g = l1Reg;
71   Записывает в newXj значение (acc2 - g) / JtJ
73 Иначе
73   Если (acc2 < -l1Reg)
76     Объявляет — const T g = -l1Reg;
77     Записывает в newXj значение (acc2 - g) / JtJ
79   Иначе
82     Записывает в newXj значение 0
84 Возвращает newXj
```

<a id="sym-500145"></a>

## SaturatedL1CoordinateSolve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 107 · function

```
T SaturatedL1CoordinateSolve(const T currX,const T currDx,const T b,const T JtJ,const T l1Reg,const T m)
```

AST · строки 107–129

```
109 Объявляет — T newXj = 0;
110 Объявляет — const T acc2 = b + currX * JtJ;
111 Если (acc2 > l1Reg)
114   Объявляет — const T g = (currX + currDx > 0) ? SaturatedL1Gradient<T>(currX + currDx, m) * l1Reg : l1Reg;
115   Записывает в newXj значение (acc2 - g) / JtJ
117 Иначе
117   Если (acc2 < -l1Reg)
120     Объявляет — const T g = (currX + currDx < 0) ? SaturatedL1Gradient<T>(currX + currDx, m) * l1Reg : -l1Reg;
121     Записывает в newXj значение (acc2 - g) / JtJ
123   Иначе
126     Записывает в newXj значение 0
128 Возвращает newXj
```

<a id="sym-500146"></a>

## SolveCoordinateDescent

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 147 · function

```
Vector<T> SolveCoordinateDescent(const Eigen::Matrix<T,-1,-1> & JtJ,const Eigen::VectorX<T> & Jtb,const Eigen::VectorX<T> & currX,const std::vector<Bounds<T>> & bounds,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 147–183

```
153 Объявляет — Vector<T> dx = Vector<T>::Zero(Jtb.size());
154 Цикл — for (int gsIter = 0; gsIter < settings.coordinateDescentIterations; ++gsIter)
157   Цикл — for (int r = 0; r < int(Jtb.size()); ++r)
159     Если (JtJ(r, r) == 0)
159       Переходит к следующей итерации — continue;
160     Объявляет — const T acc = Jtb[r] - JtJ.col(r).dot(dx) + JtJ(r, r) * dx[r];
161     Если (bounds[r].valid)
164       Объявляет — const int idx = bounds[r].valueIndex;
165       Объявляет — const T newXj = settings.useSaturatedL1 ? SaturatedL1CoordinateSolve<T>(currX[idx], dx[r], acc, JtJ(r, r), settings.l1reg * bounds[r].regScaling, settings.saturatedL1_m * bounds[r].regScaling) : L1CoordinateSolve<T>(currX[idx], acc, JtJ(r, r), settings.l1reg * bounds[r].regScaling);
173       Записывает в dx[r] значение clamp<T>(newXj, bounds[r].lowerBound, bounds[r].upperBound) - currX[idx]
175     Иначе
177       Записывает в dx[r] значение acc / JtJ(r, r)
182 Возвращает dx
```

<a id="sym-500147"></a>

## EvaluateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 186 · function

```
T EvaluateRegularization(const Eigen::VectorX<T> & x,const Eigen::VectorX<T> & dx,const std::vector<Bounds<T>> & bounds,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 186–217

```
191 Если (settings.l1reg == 0)
191   Возвращает 0
193 Объявляет — T cost = 0;
194 Если (settings.useSaturatedL1)
196   Цикл — for (size_t i = 0; i < bounds.size(); ++i)
198     Если (bounds[i].valid)
200       Объявляет — const int idx = bounds[i].valueIndex;
201       Обновляет cost операцией += с SaturatedL1<T>((x[idx] + dx[i]) * bounds[i].regScaling, settings.saturatedL1_m * bounds[i].regScaling)
205 Иначе
207   Цикл — for (size_t i = 0; i < bounds.size(); ++i)
209     Если (bounds[i].valid)
211       Объявляет — const int idx = bounds[i].valueIndex;
212       Обновляет cost операцией += с L1<T>((x[idx] + dx[i]) * bounds[i].regScaling)
216 Возвращает settings.l1reg * cost
```

<a id="sym-500148"></a>

## EvaluateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 220 · function

```
T EvaluateRegularization(const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 220–249

```
222 Если (settings.l1reg == 0)
222   Возвращает 0
224 Объявляет — T cost = 0;
225 Перебор — for (auto boundedVectorVariable : boundedVectorVariables)
227   Если (boundedVectorVariable)
229     Объявляет — const auto& vec = boundedVectorVariable->Value();
230     Если (settings.useSaturatedL1)
232       Цикл — for (Eigen::Index i = 0; i < vec.size(); ++i)
234         Объявляет — const T regScale = boundedVectorVariable->RegularizationScaling()[i];
235         Обновляет cost операцией += с SaturatedL1<T>(vec[i] * regScale, settings.saturatedL1_m * regScale)
238     Иначе
240       Цикл — for (Eigen::Index i = 0; i < vec.size(); ++i)
242         Объявляет — const T regScale = boundedVectorVariable->RegularizationScaling()[i];
243         Обновляет cost операцией += с L1<T>(vec[i] * regScale)
248 Возвращает settings.l1reg * cost
```

<a id="sym-500149"></a>

## UpdateBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 252 · function

```
void UpdateBounds(std::vector<Bounds<T>> & bounds,const Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables)
```

AST · строки 252–290

```
254 Объявляет — const int numTotalVariables = context.UpdateSize();
255 Если (static_cast<int>(bounds.size()) != numTotalVariables)
257   Объявляет — std::vector<Bounds<T>> newBounds(numTotalVariables);
258   Цикл — for (size_t j = 0; j < boundedVectorVariables.size(); ++j)
260     Объявляет — const auto* boundedVectorVariable = boundedVectorVariables[j];
261     Если (boundedVectorVariable)
263       Объявляет — const typename Context<T>::VariableInfo& variableInfo = context.GetVariableInfo(boundedVectorVariable);
264       Если (boundedVectorVariable->BoundsAreEnforced())
267         Цикл — for (int k = 0; k < variableInfo.cols; ++k)
269           Записывает в newBounds[variableInfo.colOffset + k].valid значение true
270           Записывает в newBounds[variableInfo.colOffset + k].lowerBound значение boundedVectorVariable->Bounds()(0, k)
271           Записывает в newBounds[variableInfo.colOffset + k].upperBound значение boundedVectorVariable->Bounds()(1, k)
272           Записывает в newBounds[variableInfo.colOffset + k].valueIndex значение variableInfo.rowOffset + k
273           Записывает в newBounds[variableInfo.colOffset + k].regScaling значение boundedVectorVariable->RegularizationScaling()[k]
276       Иначе
279         Цикл — for (int k = 0; k < variableInfo.cols; ++k)
281           Записывает в newBounds[variableInfo.colOffset + k].valid значение true
282           Записывает в newBounds[variableInfo.colOffset + k].valueIndex значение variableInfo.rowOffset + k
283           Записывает в newBounds[variableInfo.colOffset + k].regScaling значение boundedVectorVariable->RegularizationScaling()[k]
288   Вызывает std::swap(bounds, newBounds)
```

<a id="sym-500150"></a>

## BoundedCoordinateDescentSolver::SolveCostFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 293 · function

```
bool BoundedCoordinateDescentSolver::SolveCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

AST · строки 293–424

```
300 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
303 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
306 Объявляет — std::vector<Bounds<T>> bounds;
308 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
310   Объявляет — Cost<T> cost = costFunction(&context);
312   Если (!cost.HasJacobian())
314     Вызывает CARBON_CRITICAL("data is missing the jacobian")
318   Вызывает UpdateBounds<T>(bounds, context, boundedVectorVariables)
320   Объявляет — const Vector<T> currX = context.Value();
321   Объявляет — const Vector<T> fx = cost.Value();
322   Объявляет — const T regularizationError = EvaluateRegularization<T>(boundedVectorVariables, settings);
323   Объявляет — const T residualError = T(0.5) * cost.Value().squaredNorm() + regularizationError;
327   Если (residualError < residualErrorStoppingCriterion)
329     Возвращает true
335   Объявляет — Eigen::VectorX<T> Jtb = Eigen::VectorX<T>::Zero(cost.Cols());
337   Вызывает cost.AddJtx(Jtb, fx, T(-1))
338   Объявляет — Eigen::Matrix<T, -1, -1> JtJlower = Eigen::Matrix<T, -1, -1>::Zero(cost.Cols(), cost.Cols());
339   Вызывает cost.AddDenseJtJLower(JtJlower, T(1), threadPool)
340   Объявляет — const Eigen::Matrix<T, -1, -1> JtJ = JtJlower.template selfadjointView<Eigen::Lower>();
343   Объявляет — const Eigen::VectorX<T> dx = SolveCoordinateDescent(JtJ, Jtb, currX, bounds, settings);
345   Объявляет — const T newRegularizationError = EvaluateRegularization<T>(currX, dx, bounds, settings);
348   Объявляет — Eigen::VectorX<T> dval = fx;
349   Вызывает cost.AddJx(dval, dx, T(1))
350   Объявляет — const T predictedResidual = T(0.5) * dval.squaredNorm() + newRegularizationError;
351   Объявляет — const T predictedReduction = residualError - predictedResidual;
359   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
362     Возвращает true
365   Вызывает context.Update(dx)
368   Объявляет — T newResidualError = EvaluateCostFunction(costFunction, boundedVectorVariables, settings);
369   Объявляет — T actualReduction = residualError - newResidualError;
373   Объявляет — const T alpha = T(0.25);
374   Объявляет — T currStep = T(1.0);
375   Объявляет — int lineSearchIter = 0;
378   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
381     Операция — lineSearchIter++
389     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
390     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
392       Вызывает CARBON_CRITICAL("Bounded Coordinate Descent: quadratic interpolation in line search has failed.")
395     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
398     Вызывает context.Set(currX)
399     Вызывает context.Update(nextStep * dx)
401     Записывает в newResidualError значение EvaluateCostFunction(costFunction, boundedVectorVariables, settings)
402     Объявляет — const T newActualReduction = residualError - newResidualError;
405     Если (newActualReduction < actualReduction)
408       Вызывает context.Set(currX)
409       Вызывает context.Update(currStep * dx)
410       Выходит из ближайшего цикла или switch — break;
412     Записывает в actualReduction значение newActualReduction
413     Записывает в currStep значение nextStep
416   Если (actualReduction <= 0)
419     Возвращает true
423 Возвращает true
```

<a id="sym-500151"></a>

## BoundedCoordinateDescentSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 427 · function

```
bool BoundedCoordinateDescentSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

AST · строки 427–439

```
433 Объявляет — auto costFunction = [&](Context<T>* context) -> Cost<T> { Cost<T> cost; cost.Add(evaluationFunction(context), T(1)); return cost; };
438 Возвращает SolveCostFunction(costFunction, context, boundedVectorVariables, settings, threadPool)
```

<a id="sym-500152"></a>

## BoundedCoordinateDescentSolver::Solve::__anond29ab54d0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 433 · function

```
Cost<T> BoundedCoordinateDescentSolver::Solve::__anond29ab54d0202(Context<T>* context)
```

Лямбда AST · строки 433–437

```
433 Захват лямбды — [&]
434 Объявляет — Cost<T> cost;
435 Вызывает cost.Add(evaluationFunction(context), T(1))
436 Возвращает cost
```

<a id="sym-500153"></a>

## BoundedCoordinateDescentSolver::EvaluateCostFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 442 · function

```
T BoundedCoordinateDescentSolver::EvaluateCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 442–447

```
446 Возвращает T(0.5) * costFunction(nullptr).Value().squaredNorm() + EvaluateRegularization(boundedVectorVariables, settings)
```

<a id="sym-500154"></a>

## BoundedCoordinateDescentSolver::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/BoundedCoordinateDescentSolver.cpp, строка 450 · function

```
T BoundedCoordinateDescentSolver::Evaluate(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

AST · строки 450–455

```
454 Возвращает T(0.5) * evaluationFunction(nullptr).Value().squaredNorm() + EvaluateRegularization(boundedVectorVariables, settings)
```

<a id="sym-500155"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 22 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Возвращает результат float с аргументами 1e-3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–24

```
24 Возвращает float(1e-3)
```

<a id="sym-500156"></a>

## DiagonalRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 25 · function

```
double DiagonalRegularization()
```

Возвращает результат double с аргументами 1e-7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает double(1e-7)
```

<a id="sym-500157"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 27 · function

```
float ResidualErrorStoppingCriterion()
```

Возвращает результат float с аргументами 1e-8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает float(1e-8)
```

<a id="sym-500158"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 28 · function

```
double ResidualErrorStoppingCriterion()
```

Возвращает результат double с аргументами 1e-12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает double(1e-12)
```

<a id="sym-500159"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 30 · function

```
float PredictionReductionErrorStoppingCriterion()
```

Возвращает результат float с аргументами 1e-6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает float(1e-6)
```

<a id="sym-500160"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 31 · function

```
double PredictionReductionErrorStoppingCriterion()
```

Возвращает результат double с аргументами 1e-8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает double(1e-8)
```

<a id="sym-500161"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 35 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

AST · строки 35–233

```
38 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
41 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
43 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
44   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
45   Ветка препроцессора — #else
47     Объявляет — PCG<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
52 Объявляет — PatternCheck<T> jtjPatternChecker;
54 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
56   Объявляет — DiffData<T> diffData = evaluationFunction(&context);
57   Если (!diffData.HasJacobian())
59     Вызывает CARBON_CRITICAL("data is missing the jacobian")
61   Объявляет — const Vector<T> fx = diffData.Value();
62   Объявляет — const T residualError = diffData.Value().squaredNorm();
64   Объявляет — const Vector<T> currX = context.Value();
68   Если (residualError < residualErrorStoppingCriterion)
70     Возвращает true
75   Объявляет — const int numTotalVariables = context.UpdateSize();
76   Объявляет — SparseMatrix<T> Jt = diffData.Jacobian().AsSparseMatrix()->transpose();
82   Объявляет — Eigen::VectorXi mapping;
83   Вызывает DiscardEmptyInnerDimensions(Jt, mapping)
85   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> JtJ;
86   Если (settings.optimizeForRectangularDenseJacobian)
88     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> J(*diffData.Jacobian().AsSparseMatrix());
89     Объявляет — Eigen::Matrix<T, -1, -1> JtJDense = Eigen::Matrix<T, -1, -1>::Zero(J.cols(), J.cols());
91     Вызывает ParallelAtALowerAdd<T>(JtJDense, J, TaskThreadPool::GlobalInstance(true).get())
93     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> temp = JtJDense.template selfadjointView<Eigen::Lower>();
94     Записывает в JtJ значение Eigen::SparseMatrix<T, Eigen::RowMajor>(temp.sparseView())
96   Иначе
98     Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
99       Вызывает mkl::ComputeAAt(Jt, JtJ)
100       Ветка препроцессора — #else
101         Записывает в JtJ значение Jt * Jt.transpose()
105   Если (settings.reg > 0)
107     Цикл — for (int i = 0; i < JtJ.cols(); i++)
111       Обновляет JtJ.coeffRef(i, i) операцией += с settings.reg
115   Объявляет — const Vector<T> Jtb = -Jt * fx;
117   Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
118     Если (jtjPatternChecker.checkAndUpdatePattern(JtJ))
120       Вызывает solver.analyzePattern(JtJ)
123     Вызывает solver.factorize(JtJ)
125     Если (solver.info() != Eigen::Success)
127       Вызывает CARBON_CRITICAL("Gauss Newton: failed to analyze matrix - singularity?")
130     Объявляет — const Vector<T> dx = solver.solve(Jtb);
131     Ветка препроцессора — #else
132       Объявляет — const Vector<T> dx = solver.Solve(settings.cgIterations, JtJ, Jtb, Eigen::VectorX<T>());
134   Объявляет — const T normStep = dx.norm();
135   Объявляет — const T stepRegCost = normStep * normStep * settings.reg;
136   Объявляет — const T predictedReduction = Jtb.dot(dx) - stepRegCost;
144   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
147     Возвращает true
150   Объявляет — Vector<T> finalDx;
151   Если (numTotalVariables > int(dx.size()))
154     Записывает в finalDx значение Vector<T>::Zero(numTotalVariables)
155     Цикл — for (int i = 0; i < int(mapping.size()); i++)
157       Если (mapping[i] >= 0)
159         Записывает в finalDx[i] значение dx[mapping[i]]
163   Иначе
165     Записывает в finalDx значение dx
167   Вызывает context.Update(finalDx)
170   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm() + stepRegCost;
172   Объявляет — T actualReduction = residualError - newResidualError;
175   Объявляет — const T alpha = T(0.25);
176   Объявляет — T currStep = T(1.0);
177   Объявляет — int lineSearchIter = 0;
180   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
183     Операция — lineSearchIter++
191     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
192     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
194       Вызывает CARBON_CRITICAL("Gauss Newton: quadratic interpolation has failed.")
197     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
200     Вызывает context.Set(currX)
201     Вызывает context.Update(nextStep * finalDx)
203     Записывает в newResidualError значение evaluationFunction(nullptr).Value().squaredNorm() + nextStep * nextStep * stepRegCost
204     Объявляет — T newActualReduction = residualError - newResidualError;
207     Если (newActualReduction < actualReduction)
210       Вызывает context.Set(currX)
211       Вызывает context.Update(currStep * finalDx)
212       Выходит из ближайшего цикла или switch — break;
214     Иначе
216       Записывает в actualReduction значение newActualReduction
217       Записывает в currStep значение nextStep
221   Если (actualReduction <= 0)
223     Если (predictedReduction / residualError > T(10) * predictionReductionStoppingCriterion)
225       Вызывает LOG_VERBOSE("Gauss Newton - last info: {} {} {}", normStep, predictedReduction / residualError, predictionReductionStoppingCriterion)
226       Вызывает LOG_INFO("Gauss Newton, iteration {}: failed to further reduce the error, despite no stopping criterion was hit.", iter)
228     Возвращает true
232 Возвращает true
```

<a id="sym-500162"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/GaussNewtonSolver.cpp, строка 236 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

AST · строки 236–386

```
238 Объявляет — const T residualErrorStoppingCriterion = ResidualErrorStoppingCriterion<T>();
239 Объявляет — const T predictionReductionStoppingCriterion = PredictionReductionErrorStoppingCriterion<T>();
241 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
242   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
243   Ветка препроцессора — #else
244     Объявляет — PCG<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
247 Объявляет — PatternCheck<T> jtjPatternChecker;
249 Цикл — for (int iter = 0; iter < settings.iterations; ++iter)
251   Объявляет — Cost<T> cost = evaluationFunction(&context);
252   Если (!cost.HasJacobian())
254     Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
256   Объявляет — const Vector<T> fx = cost.Value();
257   Объявляет — const T residualError = fx.squaredNorm();
259   Объявляет — const Vector<T> currX = context.Value();
261   Если (residualError < residualErrorStoppingCriterion)
263     Возвращает true
266   Объявляет — const int numTotalVariables = context.UpdateSize();
267   Объявляет — const int numCols = cost.Cols();
270   Объявляет — Vector<T> Jtb = Vector<T>::Zero(numCols);
271   Вызывает cost.AddJtx(Jtb, fx, T(-1))
273   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> JtJ;
274   Если (settings.useDenseJtJAccumulation)
276     Объявляет — Eigen::Matrix<T, -1, -1> JtJDense = Eigen::Matrix<T, -1, -1>::Zero(numCols, numCols);
277     Вызывает cost.AddDenseJtJLower(JtJDense, T(1), TaskThreadPool::GlobalInstance(true).get())
278     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> JtJFull = JtJDense.template selfadjointView<Eigen::Lower>();
279     Записывает в JtJ значение JtJFull.sparseView()
281   Иначе
284     Объявляет — std::vector<Eigen::Triplet<T>> triplets;
285     Вызывает cost.AddSparseJtJLower(triplets, T(1))
286     Объявляет — SparseMatrix<T> JtJLower(numCols, numCols);
287     Вызывает JtJLower.setFromTriplets(triplets.begin(), triplets.end())
288     Записывает в JtJ значение SparseMatrix<T>(JtJLower.template selfadjointView<Eigen::Lower>())
291   Если (settings.reg > 0)
293     Цикл — for (int i = 0; i < JtJ.cols(); i++)
295       Обновляет JtJ.coeffRef(i, i) операцией += с settings.reg
299   Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
300     Если (jtjPatternChecker.checkAndUpdatePattern(JtJ))
302       Вызывает solver.analyzePattern(JtJ)
305     Вызывает solver.factorize(JtJ)
307     Если (solver.info() != Eigen::Success)
309       Вызывает CARBON_CRITICAL("Gauss Newton: failed to analyze matrix - singularity?")
312     Объявляет — const Vector<T> dx = solver.solve(Jtb);
313     Ветка препроцессора — #else
314       Объявляет — const Vector<T> dx = solver.Solve(settings.cgIterations, JtJ, Jtb, Eigen::VectorX<T>());
316   Объявляет — const T normStep = dx.norm();
317   Объявляет — const T stepRegCost = normStep * normStep * settings.reg;
318   Объявляет — const T predictedReduction = Jtb.dot(dx) - stepRegCost;
320   Если (predictedReduction / residualError < predictionReductionStoppingCriterion)
322     Возвращает true
325   Объявляет — Vector<T> finalDx;
326   Если (numCols < numTotalVariables)
328     Записывает в finalDx значение Vector<T>::Zero(numTotalVariables)
329     Записывает в finalDx.head(numCols) значение dx
331   Иначе
333     Записывает в finalDx значение dx
335   Вызывает context.Update(finalDx)
337   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm() + stepRegCost;
338   Объявляет — T actualReduction = residualError - newResidualError;
340   Объявляет — const T alpha = T(0.25);
341   Объявляет — T currStep = T(1.0);
342   Объявляет — int lineSearchIter = 0;
344   Цикл с условием — while (actualReduction < alpha * currStep * predictedReduction && lineSearchIter < settings.maxLineSearchIterations)
346     Операция — lineSearchIter++
348     Объявляет — const T quadraticStep = -(-predictedReduction) / (2 * (newResidualError - residualError - (-predictedReduction)));
349     Если ((quadraticStep <= 0) || (quadraticStep >= 1.0))
351       Вызывает CARBON_CRITICAL("Gauss Newton: quadratic interpolation has failed.")
353     Объявляет — const T nextStep = (quadraticStep > T(0.05)) ? quadraticStep * currStep : T(0.25) * currStep;
355     Вызывает context.Set(currX)
356     Вызывает context.Update(nextStep * finalDx)
358     Записывает в newResidualError значение evaluationFunction(nullptr).Value().squaredNorm() + nextStep * nextStep * stepRegCost
359     Объявляет — T newActualReduction = residualError - newResidualError;
361     Если (newActualReduction < actualReduction)
363       Вызывает context.Set(currX)
364       Вызывает context.Update(currStep * finalDx)
365       Выходит из ближайшего цикла или switch — break;
367     Иначе
369       Записывает в actualReduction значение newActualReduction
370       Записывает в currStep значение nextStep
374   Если (actualReduction <= 0)
376     Если (predictedReduction / residualError > T(10) * predictionReductionStoppingCriterion)
378       Вызывает LOG_VERBOSE("Gauss Newton - last info: {} {} {}", normStep, predictedReduction / residualError, predictionReductionStoppingCriterion)
379       Вызывает LOG_INFO("Gauss Newton, iteration {}: failed to further reduce the error, despite no stopping criterion was hit.", iter)
381     Возвращает true
385 Возвращает true
```

<a id="sym-500163"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–199

```
19 Если (historySize <= 0)
20   Вызывает CARBON_CRITICAL("LBFGSSolver: historySize must be positive, got {}", historySize)
22 Если (iterations <= 0)
23   Возвращает true
26 Объявляет — auto WrapIndex = [](int value, int mod) -> int { // Defensive check - should never trigger due to validation above if (mod <= 0) { CARBON_CRITICAL("WrapIndex: invalid mod value {}", mod); } const int r = value % mod; return (r < 0) ? (r + mod) : r; };
37 Объявляет — auto getEnergyAndGradient = [&]() { DiffData<T> diffData = evaluationFunction(&context); if (!diffData.HasJacobian()) { CARBON_CRITICAL("data is missing the jacobian"); } const Vector<T> fx = diffData.Value(); const T residualError = diffData.Value().squaredNorm(); // the gradient can be calculated as 2 Jt r Vector<T> g = Vector<T>::Zero(diffData.Jacobian().Cols()); diffData.Jacobian().AddJtx(g, fx, T(2)); return std::make_pair(residualError, g); };
57 Объявляет — Vector<T> x;
58 Объявляет — Vector<T> g;
59 Объявляет — Vector<T> newG;
60 Объявляет — Vector<T> dx;
61 Объявляет — Vector<T> prevX;
62 Объявляет — Vector<T> prevG;
63 Объявляет — int currentHistorySize = -1;
64 Объявляет — int currentIndex = -2;
65 Объявляет — T residualError = T(0.0);
66 Объявляет — T prevResidualError = std::numeric_limits<T>::infinity();
67 Объявляет — int smallDeltaCount = 0;
68 Объявляет — T alpha = T(1.0);
70 Цикл — for (int iter = 0; iter < iterations; ++iter)
73   Записывает в currentHistorySize значение std::min(currentHistorySize + 1, historySize)
74   Записывает в currentIndex значение WrapIndex(currentIndex + 1, historySize)
76   Записывает в std::tie(residualError, g) значение getEnergyAndGradient()
78   Записывает в x значение context.Value()
81   Если (residualError < residualErrorStoppingCriterion)
83     Возвращает true
85   Если (absDeltaStoppingCriterion > T(0) && std::isfinite(prevResidualError))
87     Объявляет — const T absDelta = std::abs(prevResidualError - residualError);
88     Если (absDelta < absDeltaStoppingCriterion)
89       Операция — ++smallDeltaCount
90       Если (smallDeltaCount >= absDeltaStoppingWindow)
91         Возвращает true
93     Иначе
94       Записывает в smallDeltaCount значение 0
97   Записывает в prevResidualError значение residualError
99   Если (currentHistorySize == 0)
102     Записывает в dx значение -g
104     Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
106   Иначе
109     Записывает в s[currentIndex] значение x - prevX
110     Записывает в y[currentIndex] значение g - prevG
111     Объявляет — const auto ys = y[currentIndex].dot(s[currentIndex]);
114     Если (ys > T(1e-7))
116       Записывает в p[currentIndex] значение T(1.0) / ys
118       Объявляет — const auto yk = ys / y[currentIndex].squaredNorm();
120       Записывает в dx значение g
122       Цикл — for (int i = 0; i < currentHistorySize; ++i)
124         Объявляет — const auto index = WrapIndex(currentIndex - i, historySize);
125         Записывает в a[index] значение s[index].dot(dx) * p[index]
126         Обновляет dx операцией -= с y[index] * a[index]
129       Обновляет dx операцией *= с yk
132       Цикл — for (int i = 0; i < currentHistorySize; ++i)
134         Объявляет — const auto index = WrapIndex(currentIndex - currentHistorySize + 1 + i, historySize);
135         Объявляет — const auto b = y[index].dot(dx) * p[index];
136         Обновляет dx операцией += с s[index] * (a[index] - b)
139       Записывает в dx значение -dx
141       Записывает в alpha значение T(1.0)
143     Иначе
146       Записывает в currentHistorySize значение 0
147       Записывает в currentIndex значение -1
148       Записывает в dx значение -g
149       Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
153   Записывает в prevX значение x
154   Записывает в prevG значение g
156   Объявляет — auto gtd = g.dot(dx);
158   Если (gtd >= T(0.0))
160     Записывает в currentHistorySize значение 0
161     Записывает в currentIndex значение -1
162     Записывает в dx значение -g
163     Записывает в alpha значение std::min(T(0.1), T(0.1) / dx.cwiseAbs().sum())
164     Записывает в gtd значение g.dot(dx)
167   Если (-gtd / residualError < predictionReductionStoppingCriterion)
169     Возвращает true
172   Вызывает context.Update(alpha * dx)
175   Объявляет — T newResidualError;
176   Записывает в std::tie(newResidualError, newG) значение getEnergyAndGradient()
177   Объявляет — auto newGtd = newG.dot(dx);
181   Объявляет — const auto d1 = gtd + newGtd - T(3.0) * (residualError - newResidualError) / (0.0 - alpha);
182   Объявляет — const auto d2_square = std::max(T(0.0), T(d1 * d1 - gtd * newGtd));
183   Объявляет — const auto d2 = std::sqrt(d2_square);
184   Объявляет — const auto step = alpha - alpha * ((newGtd + d2 - d1) / (newGtd - gtd + T(2.0) * d2));
185   Объявляет — const auto alpha_new = std::min(std::max(T(step), T(0.0)), T(100.0));
187   Если (alpha_new == T(0.0))
190     Возвращает true
193   Вызывает context.Update((alpha_new - alpha) * dx)
198 Возвращает true
```

<a id="sym-500164"></a>

## CARBON_NAMESPACE_BEGIN::__anon5f94c52c0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 27 · function

```
int CARBON_NAMESPACE_BEGIN::__anon5f94c52c0102(int value, int mod)
```

Лямбда AST · строки 27–34

```
26 Захват лямбды — []
29 Если (mod <= 0)
30   Вызывает CARBON_CRITICAL("WrapIndex: invalid mod value {}", mod)
32 Объявляет — const int r = value % mod;
33 Возвращает (r < 0) ? (r + mod) : r
```

<a id="sym-500165"></a>

## CARBON_NAMESPACE_BEGIN::__anon5f94c52c0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/LBFGSSolver.cpp, строка 38 · function

```
CARBON_NAMESPACE_BEGIN::__anon5f94c52c0202()
```

Лямбда AST · строки 38–52

```
37 Захват лямбды — [&]
39 Объявляет — DiffData<T> diffData = evaluationFunction(&context);
40 Если (!diffData.HasJacobian())
42   Вызывает CARBON_CRITICAL("data is missing the jacobian")
44 Объявляет — const Vector<T> fx = diffData.Value();
45 Объявляет — const T residualError = diffData.Value().squaredNorm();
48 Объявляет — Vector<T> g = Vector<T>::Zero(diffData.Jacobian().Cols());
49 Вызывает diffData.Jacobian().AddJtx(g, fx, T(2))
51 Возвращает std::make_pair(residualError, g)
```

<a id="sym-500166"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/LMSolver.cpp, строка 21 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 21–147

```
31 Объявляет — int nu = 2;
33 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
34   Объявляет — Eigen::PardisoLDLT<Eigen::SparseMatrix<T>> solver;
35   Ветка препроцессора — #else
37     Объявляет — Eigen::SparseLU<Eigen::SparseMatrix<T>> solver;
40 Объявляет — PatternCheck<T> jtjPatternChecker;
42 Объявляет — DiffData<T> diffData = evaluationFunction(&context);
43 Объявляет — Vector<T> fx = diffData.Value();
44 Объявляет — T residualError = fx.squaredNorm();
45 Объявляет — Vector<T> currX = context.Value();
46 Объявляет — T normCurrX = currX.norm();
47 Объявляет — Eigen::SparseMatrix<T> J = *(diffData.Jacobian().AsSparseMatrix());
48 Объявляет — int numVariables = int(J.cols());
53 Объявляет — Eigen::Matrix<int, -1, 1> mapping;
54 Вызывает DiscardEmptyInnerDimensions(J, mapping)
56 Объявляет — Eigen::SparseMatrix<T> JtJ = J.transpose() * J;
57 Объявляет — const int numVariableVariables = int(JtJ.cols());
58 Объявляет — Eigen::SparseMatrix<T> E = (Eigen::Matrix<T, Eigen::Dynamic, Eigen::Dynamic>::Identity(numVariableVariables, numVariableVariables)).sparseView();
59 Объявляет — Vector<T> Jtb = -J.transpose() * fx;
60 Объявляет — T gradNorm = Jtb.squaredNorm();
61 Объявляет — bool found = (gradNorm <= epsilon1);
62 Объявляет — int k = 0;
63 Объявляет — const T maxDiagonalCoeff = JtJ.diagonal().maxCoeff();
64 Объявляет — T mu = maxDiagonalCoeff * T(1e-3);
66 Цикл с условием — while (!found && k < iterations)
68   Обновляет k операцией += с 1
74   Объявляет — Eigen::SparseMatrix<T> LMJtJ = JtJ + mu * E;
75   Если (jtjPatternChecker.checkAndUpdatePattern(LMJtJ))
77     Вызывает solver.analyzePattern(LMJtJ)
80   Вызывает solver.factorize(LMJtJ)
82   Если (solver.info() != Eigen::Success)
85     Вызывает printf("failed to analyze matrix\n")
86     Возвращает false
88   Объявляет — const Vector<T> dx = solver.solve(Jtb);
89   Объявляет — const T normStep = dx.norm();
91   Если (normStep <= epsilon2 * (normCurrX + epsilon2))
94     Возвращает true
97   Объявляет — Vector<T> finalDx = dx;
98   Если (numVariables > int(dx.size()))
101     Записывает в finalDx значение Vector<T>::Zero(numVariables)
102     Цикл — for (int i = 0; i < int(mapping.size()); i++)
104       Если (mapping[i] >= 0)
106         Записывает в finalDx[i] значение dx[mapping[i]]
110   Вызывает context.Update(finalDx)
111   Объявляет — T newResidualError = evaluationFunction(nullptr).Value().squaredNorm();
112   Объявляет — T actualReduction = residualError - newResidualError;
113   Объявляет — T predictedReduction = 0.5 * dx.transpose() * (mu * dx + Jtb);
115   Если (actualReduction / predictedReduction > 0)
118     Записывает в diffData значение evaluationFunction(&context)
119     Записывает в currX значение context.Value()
120     Записывает в normCurrX значение currX.norm()
121     Записывает в fx значение diffData.Value()
122     Записывает в J значение *(diffData.Jacobian().AsSparseMatrix())
123     Записывает в numVariables значение int(J.cols())
124     Записывает в residualError значение fx.squaredNorm()
126     Вызывает DiscardEmptyInnerDimensions(J, mapping)
128     Записывает в JtJ значение J.transpose() * J
129     Записывает в Jtb значение -J.transpose() * fx
130     Записывает в gradNorm значение Jtb.squaredNorm()
131     Записывает в mu значение mu * T(std::max(1.0 / 3.0, 1.0 - std::pow(2.0 * actualReduction / predictedReduction - 1.0, 3)))
134     Записывает в nu значение 2
136     Записывает в found значение (gradNorm <= epsilon1)
138   Иначе
140     Записывает в mu значение mu * nu
141     Записывает в nu значение 2 * nu
142     Вызывает context.Set(currX)
146 Возвращает true
```

<a id="sym-500167"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/solver/SimpleGaussNewtonSolver.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–59

```
22 Объявляет — bool found = false;
23 Объявляет — Eigen::MatrixX<T> JtJ;
24 Объявляет — Vector<T> Jtb;
25 Объявляет — int k = 0;
26 Цикл с условием — while (!found && k < iterations)
27   Обновляет k операцией += с 1
29   Объявляет — Cost<T> cost = costFunction(&context);
30   Объявляет — Vector<T> fx = cost.Value();
31   Объявляет — Vector<T> currX = context.Value();
32   Объявляет — T normCurrX = currX.norm();
34   Если (regularization <= T(0.0))
35     Записывает в JtJ значение Eigen::MatrixX<T>::Identity(currX.rows(), currX.rows()) * fx.cwiseAbs().maxCoeff()
37   Иначе
38     Записывает в JtJ значение Eigen::MatrixX<T>::Identity(currX.rows(), currX.rows()) * regularization
40   Записывает в Jtb значение Vector<T>::Zero(currX.rows())
41   Вызывает cost.AddDenseJtJLower(JtJ, T(1), threadPool)
42   Вызывает cost.AddJtx(Jtb, fx, T(-1))
44   Объявляет — T gradNorm = Jtb.squaredNorm();
45   Записывает в found значение (gradNorm <= epsilon1)
47   Объявляет — const Vector<T> dx = JtJ.template selfadjointView<Eigen::Lower>().llt().solve(Jtb);
48   Объявляет — const T normStep = dx.norm();
50   Если (normStep <= epsilon2 * (normCurrX + epsilon2))
52     Возвращает true
55   Вызывает context.Update(dx)
58 Возвращает true
```

<a id="sym-500168"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/BilateralFilter.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–48

```
13 Объявляет — std::vector<Eigen::VectorXf> OutFiltered;
15 Объявляет — long long num_dimensions = 0ull;
16 Если (!InUnfiltered.empty())
18   Записывает в num_dimensions значение InUnfiltered.begin()->size()
20 Вызывает OutFiltered.assign(InUnfiltered.size(), Eigen::VectorXf(num_dimensions))
22 Объявляет — auto half_width = static_cast<long long>(std::max(std::round(2.0f * InDomainStdDev), 1.0f));
25 Объявляет — auto gaussian_filter = CreateGaussianFilter(half_width, InDomainStdDev);
27 Объявляет — long long offset = -half_width;
28 Цикл — for (size_t i = 0; i < InUnfiltered.size(); ++i, offset++)
30   Цикл — for (long long k = 0; k < num_dimensions; ++k)
32     Объявляет — float sum1 = 0.0f;
33     Объявляет — float sum2 = 0.0f;
34     Цикл — for (long long j = 0; j < static_cast<long long>(gaussian_filter.size()); ++j)
36       Объявляет — const auto index = std::min(std::max(offset + j, 0ll), static_cast<long long>(InUnfiltered.size()) - 1ll);
37       Объявляет — const auto dx = InUnfiltered[index][k] - InUnfiltered[i][k];
38       Объявляет — auto gx = std::exp(-(dx * dx) / (2.0f * InRangeStdDev * InRangeStdDev));
40       Обновляет sum1 операцией += с gx * gaussian_filter[j]
41       Обновляет sum2 операцией += с InUnfiltered[index][k] * gx * gaussian_filter[j]
43     Записывает в OutFiltered[i][k] значение sum2 / sum1
47 Возвращает OutFiltered
```

<a id="sym-500169"></a>

## BilateralFilter::CorrelatedFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/BilateralFilter.cpp, строка 50 · function

```
std::vector<Eigen::VectorXf> BilateralFilter::CorrelatedFilter(const std::vector<Eigen::VectorXf> & InUnfiltered,const float & InDomainStdDev,const float & InRangeStdDev)
```

AST · строки 50–86

```
54 Объявляет — std::vector<Eigen::VectorXf> OutFiltered;
56 Объявляет — long long num_dimensions = 0ull;
57 Если (!InUnfiltered.empty())
59   Записывает в num_dimensions значение InUnfiltered.begin()->size()
61 Вызывает OutFiltered.assign(InUnfiltered.size(), Eigen::VectorXf(num_dimensions))
63 Объявляет — auto half_width = static_cast<long long>(std::max(std::round(2.0f * InDomainStdDev), 1.0f));
66 Объявляет — auto gaussian_filter = CreateGaussianFilter(half_width, InDomainStdDev);
68 Объявляет — long long offset = -half_width;
69 Цикл — for (size_t i = 0; i < InUnfiltered.size(); ++i, offset++)
71   Объявляет — float sum = 0.0f;
72   Объявляет — Eigen::VectorXf dimension_sums(num_dimensions);
73   Вызывает dimension_sums.setZero()
74   Цикл — for (long long j = 0; j < static_cast<long long>(gaussian_filter.size()); ++j)
76     Объявляет — const auto index = std::min(std::max(offset + j, 0ll), static_cast<long long>(InUnfiltered.size()) - 1ll);
77     Объявляет — const auto gx = std::exp(-(InUnfiltered[index] - InUnfiltered[i]).squaredNorm() / (2.0f * InRangeStdDev * InRangeStdDev));
79     Обновляет sum операцией += с gx * gaussian_filter[j]
80     Обновляет dimension_sums операцией += с InUnfiltered[index] * gx * gaussian_filter[j]
82   Записывает в OutFiltered[i] значение dimension_sums / sum
85 Возвращает OutFiltered
```

<a id="sym-500170"></a>

## BilateralFilter::CreateGaussianFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/BilateralFilter.cpp, строка 88 · function

```
std::vector<float> BilateralFilter::CreateGaussianFilter(const long long & InHalfWidth,const float & InDomainStdDev)
```

AST · строки 88–103

```
90 Объявляет — std::vector<float> OutGaussianFilter(2ll * InHalfWidth + 1ll);
91 Вызывает std::iota(OutGaussianFilter.begin(), OutGaussianFilter.end(), -static_cast<float>(InHalfWidth))
92 Объявляет — float sum = 0.0;
93 Перебор — for (auto& elem : OutGaussianFilter)
95   Записывает в elem значение std::exp(-(elem * elem) / (2.0f * InDomainStdDev * InDomainStdDev))
96   Обновляет sum операцией += с elem
98 Перебор — for (auto& elem : OutGaussianFilter)
100   Обновляет elem операцией /= с sum
102 Возвращает OutGaussianFilter
```

<a id="sym-500171"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–17

```
14 Вызывает std::transform(configParameters.begin(), configParameters.end(), std::back_inserter(m_paramOrder), [](const auto& pair) -> std::string { return pair.first; })
```

<a id="sym-500172"></a>

## CARBON_NAMESPACE_BEGIN::__anona38e10710102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 14 · function

```
std::string CARBON_NAMESPACE_BEGIN::__anona38e10710102(const auto& pair)
```

Лямбда AST · строки 14–16

```
14 Захват лямбды — []
15 Возвращает pair.first
```

<a id="sym-500173"></a>

## Configuration::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 19 · function

```
void Configuration::Set(const Configuration & other,bool ignoreUnknownKeys)
```

AST · строки 19–50

```
21 Если (other.m_configName != m_configName)
23   Вызывает CARBON_CRITICAL("configuration names do not match: {} vs {}", m_configName, other.m_configName)
25 Перебор — for (auto&& [key, value] : other.m_configParameters)
27   Если (m_configParameters.find(key) != m_configParameters.end())
29     Записывает в m_configParameters[key] значение value
31   Иначе
33     Если (!ignoreUnknownKeys)
35       Вызывает CARBON_CRITICAL("key {} is not part of configuration {}", key, m_configName)
37     Иначе
39       Вызывает LOG_WARNING("key {} is not part of configuration {}", key, m_configName)
43 Перебор — for (auto&& [key, value] : m_configParameters)
45   Если (other.m_configParameters.find(key) == other.m_configParameters.end())
47     Вызывает LOG_WARNING("key {} is not set by input for configuration {}", key, m_configName)
```

<a id="sym-500174"></a>

## Configuration::StringConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 52 · function

```
std::map<std::string,std::string> Configuration::StringConfiguration() const
```

AST · строки 52–60

```
54 Объявляет — std::map<std::string, std::string> dict;
55 Перебор — for (auto&& [key, value] : m_configParameters)
57   Записывает в dict[key] значение value.AsString()
59 Возвращает dict
```

<a id="sym-500175"></a>

## Configuration::SetStringConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 62 · function

```
void Configuration::SetStringConfiguration(const std::map<std::string,std::string> & config,bool ignoreUnknownKeys)
```

AST · строки 62–75

```
64 Перебор — for (auto&& [key, value] : config)
66   Если (m_configParameters.find(key) != m_configParameters.end())
68     Вызывает m_configParameters[key].Set(value)
70   Иначе
70     Если (!ignoreUnknownKeys)
72       Вызывает CARBON_CRITICAL("key {} is not part of configuration {}", key, m_configName)
```

<a id="sym-500176"></a>

## Configuration::HasParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 77 · function

```
bool Configuration::HasParameter(const std::string & name) const
```

AST · строки 77–77

```
77 Возвращает (m_configParameters.find(name) != m_configParameters.end())
```

<a id="sym-500177"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 79 · function

```
const ConfigurationParameter & Configuration::operator [](const std::string & name) const
```

Границы Ctags · строки 79–87

```
81 Объявляет — auto it = m_configParameters.find(name);
82 Если (it != m_configParameters.end())
84   Возвращает it->second
86 Вызывает CARBON_CRITICAL("{} is not part of the configuration {}", name, m_configName)
```

<a id="sym-500178"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 89 · function

```
ConfigurationParameter & Configuration::operator [](const std::string & name)
```

Границы Ctags · строки 89–97

```
91 Объявляет — auto it = m_configParameters.find(name);
92 Если (it != m_configParameters.end())
94   Возвращает it->second
96 Вызывает CARBON_CRITICAL("{} is not part of the configuration {}", name, m_configName)
```

<a id="sym-500179"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 99 · function

```
const std::map<std::string,ConfigurationParameter> & Configuration::Parameters() const
```

Границы Ctags · строки 99–99

```
99 Возвращает m_configParameters
```

<a id="sym-500180"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 100 · function

```
std::map<std::string,ConfigurationParameter> & Configuration::Parameters()
```

Границы Ctags · строки 100–100

```
100 Возвращает m_configParameters
```

<a id="sym-500181"></a>

## Configuration::Name

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 102 · function

```
const std::string & Configuration::Name() const
```

Границы Ctags · строки 102–102

```
102 Возвращает m_configName
```

<a id="sym-500182"></a>

## Configuration::AddParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 104 · function

```
void Configuration::AddParameter(const std::string & key,ConfigurationParameter && value)
```

AST · строки 104–112

```
106 Если (HasParameter(key))
108   Вызывает CARBON_CRITICAL("config already contains a parameter with key '{}'", key)
110 Вызывает m_configParameters.emplace(key, value)
111 Вызывает m_paramOrder.emplace_back(key)
```

<a id="sym-500183"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 114 · function

```
void Configuration::AddConfiguration(const std::string & key,const Configuration & config)
```

AST · строки 114–122

```
116 Если (HasParameter(key))
118   Вызывает CARBON_CRITICAL("config already contains a parameter with key '{}'", key)
120 Вызывает m_configParameters.emplace(key, ConfigurationParameter(config))
121 Вызывает m_paramOrder.emplace_back(key)
```

<a id="sym-500184"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 124 · function

```
void Configuration::AddConfiguration(const Configuration & config)
```

AST · строки 124–124

```
124 Вызывает AddConfiguration(config.Name(), config)
```

<a id="sym-500185"></a>

## Configuration::AddConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 126 · function

```
void Configuration::AddConfigurations(const std::vector<Configuration> & configs)
```

AST · строки 126–132

```
128 Перебор — for (const auto& config : configs)
130   Вызывает AddConfiguration(config)
```

<a id="sym-500186"></a>

## Configuration::ToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 134 · function

```
JsonElement Configuration::ToJson() const
```

AST · строки 134–172

```
136 Объявляет — JsonElement json(JsonElement::JsonType::Object);
139 Объявляет — auto toJsonElement = [](const ConfigurationParameter& param) { if (param.IsType<bool>()) { return JsonElement(param.Value<bool>()); } else if (param.IsType<int>()) { return JsonElement(param.Value<int>()); } else if (param.IsType<double>()) { return JsonElement(param.Value<double>()); } else if (param.IsType<float>()) { return JsonElement(param.Value<float>()); } else if (param.IsType<Configuration>()) { return param.Value<Configuration>().ToJson(); } else { return JsonElement(param.AsString()); } };
166 Перебор — for (const auto& [paramName, param] : Parameters())
168   Вызывает json.Insert(paramName, toJsonElement(param))
171 Возвращает json
```

<a id="sym-500187"></a>

## Configuration::ToJson::__anona38e10710202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 139 · function

```
Configuration::ToJson::__anona38e10710202(const ConfigurationParameter& param)
```

Лямбда AST · строки 139–164

```
139 Захват лямбды — []
140 Если (param.IsType<bool>())
142   Возвращает JsonElement(param.Value<bool>())
144 Иначе
144   Если (param.IsType<int>())
146     Возвращает JsonElement(param.Value<int>())
148   Иначе
148     Если (param.IsType<double>())
150       Возвращает JsonElement(param.Value<double>())
152     Иначе
152       Если (param.IsType<float>())
154         Возвращает JsonElement(param.Value<float>())
156       Иначе
156         Если (param.IsType<Configuration>())
158           Возвращает param.Value<Configuration>().ToJson()
160         Иначе
162           Возвращает JsonElement(param.AsString())
```

<a id="sym-500188"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 174 · function

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys)
```

Передаёт управление FromJson с аргументами json, unspecifiedKeys, unknownKeys, "". Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает FromJson(json, unspecifiedKeys, unknownKeys, "")
```

<a id="sym-500189"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/utils/Configuration.cpp, строка 179 · function

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys,const std::string & prefix)
```

AST · строки 179–260

```
184 Перебор — for (auto&& [key, value] : json.Object())
186   Объявляет — auto it = Parameters().find(key);
187   Если (it != Parameters().end())
189     Объявляет — ConfigurationParameter& param = it->second;
190     Выбор ветви — switch (value.Type())
192       Ветка JsonElement::JsonType::True
192         Вызывает param.Set(true)
193         Выходит из ближайшего цикла или switch — break;
194       Ветка JsonElement::JsonType::False
194         Вызывает param.Set(false)
195         Выходит из ближайшего цикла или switch — break;
196       Ветка JsonElement::JsonType::String
196         Вызывает param.Set(value.String())
197         Выходит из ближайшего цикла или switch — break;
198       Ветка JsonElement::JsonType::Int
200         Если (param.IsType<double>())
202           Вызывает param.Set(value.Value<double>())
204         Иначе
204           Если (param.IsType<float>())
206             Вызывает param.Set(value.Value<float>())
208           Иначе
210             Вызывает param.Set(value.Value<int>())
212         Выходит из ближайшего цикла или switch — break;
213       Ветка JsonElement::JsonType::Double
215         Если (param.IsType<double>())
217           Вызывает param.Set(value.Value<double>())
219         Иначе
219           Если (param.IsType<float>())
221             Вызывает param.Set(value.Value<float>())
223           Иначе
225             Вызывает CARBON_CRITICAL("json double can only be assigned to float/double configuration parameters")
227         Выходит из ближайшего цикла или switch — break;
228       Ветка JsonElement::JsonType::Object
230         Если (param.IsType<Configuration>())
232           Вызывает param.Value<Configuration>().FromJson(value, unspecifiedKeys, unknownKeys, prefix + ":" + key)
234         Иначе
236           Вызывает CARBON_CRITICAL("json objects can only be assigned to configurations")
238         Выходит из ближайшего цикла или switch — break;
239       Ветка JsonElement::JsonType::Null
240       Ветка JsonElement::JsonType::Array
242         Вызывает CARBON_CRITICAL("configuration parameter does not support json type {}", value.Type())
246   Иначе
248     Вызывает unknownKeys.push_back(prefix + ":" + key)
252 Перебор — for (auto&& [key, value] : Parameters())
254   Объявляет — auto it = json.Object().find(key);
255   Если (it == json.Object().end())
257     Вызывает unspecifiedKeys.push_back(prefix + ":" + key)
```

<a id="sym-500190"></a>

## AssetGenerationConfiguration::AssetGenerationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 33 · prototype

```
AssetGenerationConfiguration::AssetGenerationConfiguration()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500191"></a>

## AssetGenerationConfiguration::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 36 · prototype

```
bool AssetGenerationConfiguration::Load(const std::string & filenameOrData)
```

Комментарий исходника

```
! Load data from either file or the data directly.
```

<a id="sym-500192"></a>

## AssetGenerationConfiguration::LoadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 48 · prototype

```
bool AssetGenerationConfiguration::LoadJson(const std::string & jsonString,const std::string & baseDir)
```

[Разбор связанной реализации](symbols-0502.md#sym-501192)

<a id="sym-500193"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 77 · prototype

```
bool ToBinaryFile(FILE * pFile,const AssetGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501204)

<a id="sym-500194"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 80 · prototype

```
bool FromBinaryFile(FILE * pFile,AssetGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501205)

<a id="sym-500195"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 83 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,AssetGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501206)

<a id="sym-500196"></a>

## AssetGeneration::AssetGeneration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 93 · prototype

```
AssetGeneration::AssetGeneration()
```

[Разбор связанной реализации](symbols-0502.md#sym-501195)

<a id="sym-500197"></a>

## AssetGeneration::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 96 · prototype

```
void AssetGeneration::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0502.md#sym-501196)

Комментарий исходника

```
! Set a threadpool for parallelization of  asset generation tasks (if not set, the default global threadpool will be used)
```

<a id="sym-500198"></a>

## AssetGeneration::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 99 · prototype

```
bool AssetGeneration::Init(const AssetGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501197)

Комментарий исходника

```
! Initialize the asset generation object from a configuration
```

<a id="sym-500199"></a>

## AssetGeneration::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 102 · prototype

```
bool AssetGeneration::Apply(const std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0HeadEyeTeethMeshVertices,std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0AssetVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501198)

Комментарий исходника

```
! Perform asset generation once initialized given head, teeth and eye meshes (which must be triangulated) and return the results as a map of mesh name to asset vertices
```

<a id="sym-500200"></a>

## AssetGeneration::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 105 · prototype

```
bool AssetGeneration::LoadModelBinary(const std::string & assetGenerationModelFile)
```

[Разбор связанной реализации](symbols-0502.md#sym-501203)

Комментарий исходника

```
! load from a binary asset generation model filename
```

<a id="sym-500201"></a>

## AssetGeneration::SaveModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGeneration.h, строка 108 · prototype

```
bool AssetGeneration::SaveModelBinary(const std::string & assetGenerationModelFile) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501202)

Комментарий исходника

```
! save to a binary asset generation model filename
```

<a id="sym-500202"></a>

## AssetGenerationWrapper::AssetGenerationWrapper

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 14 · prototype

```
AssetGenerationWrapper::AssetGenerationWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-500203"></a>

## AssetGenerationWrapper::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 16 · prototype

```
bool AssetGenerationWrapper::LoadModelBinary(const std::string & path)
```

[Разбор связанной реализации](symbols-0502.md#sym-501208)

<a id="sym-500204"></a>

## AssetGenerationWrapper::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 18 · prototype

```
std::string AssetGenerationWrapper::Apply(const std::string & lod0HeadEyeTeethMeshVerticesJson) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501209)

<a id="sym-500205"></a>

## LodGenerationWrapper::LodGenerationWrapper

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 29 · prototype

```
LodGenerationWrapper::LodGenerationWrapper()
```

[Разбор связанной реализации](symbols-0502.md#sym-501210)

<a id="sym-500206"></a>

## LodGenerationWrapper::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 31 · prototype

```
bool LodGenerationWrapper::LoadModelBinary(const std::string & path,const int & option=0)
```

[Разбор связанной реализации](symbols-0502.md#sym-501211)

<a id="sym-500207"></a>

## LodGenerationWrapper::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/AssetGenerationWrapper.h, строка 33 · prototype

```
std::string LodGenerationWrapper::Apply(const std::string & lod0HeadEyeTeethMeshVerticesJson) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501212)

<a id="sym-500208"></a>

## CollisionConstraints::Data::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 28 · function

```
void CollisionConstraints::Data::Clear()
```

AST · строки 28–33

```
30 Вызывает srcCollisionIDs.clear()
31 Вызывает targetCollisionBCs.clear()
32 Вызывает targetNormals.clear()
```

<a id="sym-500209"></a>

## CollisionConstraints::Data::NumCollisions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 35 · function

```
int CollisionConstraints::Data::NumCollisions() const
```

AST · строки 35–35

```
35 Возвращает static_cast<int>(srcCollisionIDs.size())
```

<a id="sym-500210"></a>

## CollisionConstraints::Data::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 38 · prototype

```
DiffData<T> CollisionConstraints::Data::Evaluate(const DiffDataMatrix<T,3,-1> & srcVertices,const DiffDataMatrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501220)

Комментарий исходника

```
! Evaluate collision constraints
```

<a id="sym-500211"></a>

## CollisionConstraints::CollisionConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 43 · prototype

```
CollisionConstraints::CollisionConstraints()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500212"></a>

## CollisionConstraints::~CollisionConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 44 · prototype

```
CollisionConstraints::~CollisionConstraints()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500213"></a>

## CollisionConstraints::CollisionConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 45 · prototype

```
CollisionConstraints::CollisionConstraints(CollisionConstraints &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500214"></a>

## CollisionConstraints::CollisionConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 46 · prototype

```
CollisionConstraints::CollisionConstraints(CollisionConstraints &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500215"></a>

## CollisionConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 47 · prototype

```
CollisionConstraints & CollisionConstraints::operator =(CollisionConstraints &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500216"></a>

## CollisionConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 48 · prototype

```
CollisionConstraints & CollisionConstraints::operator =(const CollisionConstraints &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500217"></a>

## CollisionConstraints::SetSourceTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 51 · prototype

```
void CollisionConstraints::SetSourceTopology(const Mesh<T> & mesh,const std::vector<int> & srcMask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501214)

Комментарий исходника

```
! Set the mask for the source mesh
```

<a id="sym-500218"></a>

## CollisionConstraints::SetTargetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 54 · prototype

```
void CollisionConstraints::SetTargetTopology(const Mesh<T> & mesh,const std::vector<int> & targetMask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501215)

Комментарий исходника

```
! Set the mask for the target mesh (can be the same mesh as the source mesh)
```

<a id="sym-500219"></a>

## CollisionConstraints::CalculateCollisions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 56 · prototype

```
std::shared_ptr<const Data> CollisionConstraints::CalculateCollisions(const Mesh<T> & srcMesh,const Mesh<T> & targetMesh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-500220"></a>

## CollisionConstraints::CalculateCollisions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 59 · prototype

```
std::shared_ptr<const Data> CollisionConstraints::CalculateCollisions(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

Комментарий исходника

```
! Calculate collision points and the collision normal (calculates the required vertex normals on the fly)
```

<a id="sym-500221"></a>

## CollisionConstraints::CalculateCollisions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CollisionConstraints.h, строка 62 · prototype

```
std::shared_ptr<const Data> CollisionConstraints::CalculateCollisions(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & srcNormals,const Eigen::Matrix<T,3,-1> & targetVertices,const Eigen::Matrix<T,3,-1> & targetNormals) const
```

Комментарий исходника

```
! Calculate collision points and the collision normal
```

<a id="sym-500222"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/CompareDNAs.h, строка 9 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0502.md#sym-501221)

<a id="sym-500223"></a>

## DMTNormalizationConstraint::EvaluateRegionsSumEquals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DMTNormalizationConstraint.h, строка 14 · function

```
DiffData<T> DMTNormalizationConstraint::EvaluateRegionsSumEquals(const DiffData<T> & vec,int numRegions)
```

AST · строки 14–45

```
16 Объявляет — const int numValues = vec.Size();
17 Объявляет — const int numCharacters = numValues / numRegions;
18 Объявляет — Vector<T> result(numRegions);
19 Цикл — for (int i = 0; i < numRegions; i++)
21   Записывает в result[i] значение -1.0
22   Цикл — for (int j = 0; j < numCharacters; j++)
24     Обновляет result[i] операцией += с vec.Value()[j * numRegions + i]
27 Объявляет — JacobianConstPtr<T> Jacobian;
28 Если (vec.HasJacobian() && (vec.Jacobian().NonZeros() > 0))
30   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
31   Вызывает triplets.reserve(numRegions * numCharacters)
32   Цикл — for (int i = 0; i < numRegions; ++i)
34     Цикл — for (int j = 0; j < numCharacters; ++j)
36       Вызывает triplets.push_back(Eigen::Triplet<T>(i, j * numRegions + i, 1))
40   Объявляет — SparseMatrix<T> localJacobian(numRegions, numRegions * numCharacters);
41   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
42   Записывает в Jacobian значение vec.Jacobian().Premultiply(localJacobian)
44 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-500224"></a>

## DMTSymmetryConstraint::EvaluateSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DMTSymmetryConstraint.h, строка 13 · function

```
DiffData<T> DMTSymmetryConstraint::EvaluateSymmetry(const DiffData<T> & vec,int numRegions,std::vector<std::pair<int,int>> vecPair)
```

AST · строки 13–48

```
15 Объявляет — const int numValues = vec.Size();
16 Объявляет — const int numCharacters = numValues / numRegions;
17 Объявляет — const int numPairs = static_cast<int>(vecPair.size());
19 Объявляет — Vector<T> result(numPairs * numCharacters);
20 Цикл — for (int i = 0; i < numCharacters; i++)
22   Цикл — for (int j = 0; j < numPairs; j++)
24     Записывает в result[j * numCharacters + i] значение vec.Value()[i * numRegions + vecPair[j].first] - vec.Value()[i * numRegions + vecPair[j].second]
28 Объявляет — JacobianConstPtr<T> Jacobian;
29 Если (vec.HasJacobian() && (vec.Jacobian().NonZeros() > 0))
31   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
32   Вызывает triplets.reserve(numPairs * numCharacters * 2)
33   Цикл — for (int i = 0; i < numCharacters; ++i)
35     Цикл — for (int j = 0; j < numPairs; ++j)
37       Вызывает triplets.push_back(Eigen::Triplet<T>(j * numCharacters + i, i * numRegions + vecPair[j].first, 1))
38       Вызывает triplets.push_back(Eigen::Triplet<T>(j * numCharacters + i, i * numRegions + vecPair[j].second, -1))
42   Объявляет — SparseMatrix<T> localJacobian(numPairs * numCharacters, numValues);
43   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
44   Записывает в Jacobian значение vec.Jacobian().Premultiply(localJacobian)
47 Возвращает DiffData<T>(std::move(result), Jacobian)
```

<a id="sym-500225"></a>

## DepthmapConstraints::DepthmapConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 29 · function

```
DepthmapConstraints::DepthmapConstraints(const Camera<float> & camera,const Eigen::Matrix<float,4,-1> & depthAndNormals)
```

AST · строки 29–30

```
29 Инициализирует — : m_camera(camera), m_depthAndNormals(depthAndNormals)
30 Пустое тело функции.
```

<a id="sym-500226"></a>

## DepthmapConstraints::SetVertexMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 32 · function

```
void DepthmapConstraints::SetVertexMask(const std::vector<int> & vertexMask)
```

Выполняет присваивание m_vertexMask из vertexMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в m_vertexMask значение vertexMask
```

<a id="sym-500227"></a>

## DepthmapConstraints::VertexMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 33 · function

```
const std::vector<int> & DepthmapConstraints::VertexMask() const
```

Границы Ctags · строки 33–33

```
33 Возвращает m_vertexMask
```

<a id="sym-500228"></a>

## DepthmapConstraints::SetupDepthConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 35 · prototype

```
void DepthmapConstraints::SetupDepthConstraints(const Eigen::Transform<float,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<float,3,-1> & vertices,const Eigen::Matrix<float,3,-1> & normals,VertexConstraints<float,1,1> & vertexConstraints)
```

[Разбор связанной реализации](symbols-0502.md#sym-501227)

<a id="sym-500229"></a>

## DepthmapConstraints::ClearDynamicDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 41 · prototype

```
void DepthmapConstraints::ClearDynamicDistanceThreshold(float initialThreshold=1e6f)
```

Комментарий исходника

```
! Clear the dynamic distance threshold which is dynamically adapted in @see SetupDepthConstraints().
```

<a id="sym-500230"></a>

## DepthmapConstraints::SetDynamicDistanceThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 42 · prototype

```
void DepthmapConstraints::SetDynamicDistanceThreshold(float threshold)
```

[Разбор связанной реализации](symbols-0502.md#sym-501224)

<a id="sym-500231"></a>

## DepthmapConstraints::SetDynamicActorDistanceThresholds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 45 · prototype

```
void DepthmapConstraints::SetDynamicActorDistanceThresholds(float minimumActorDistance,float maximumActorDistance,bool useDynamicActorDistanceWeight)
```

[Разбор связанной реализации](symbols-0502.md#sym-501225)

Комментарий исходника

```
! Set the dynamic actor distance threshold which is dynamically adapted in @see SetupDepthConstraints().
```

<a id="sym-500232"></a>

## DepthmapConstraints::GetOptions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 47 · function

```
const Options & DepthmapConstraints::GetOptions() const
```

Границы Ctags · строки 47–47

```
47 Возвращает m_options
```

<a id="sym-500233"></a>

## DepthmapConstraints::GetOptions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 48 · function

```
Options & DepthmapConstraints::GetOptions()
```

Границы Ctags · строки 48–48

```
48 Возвращает m_options
```

<a id="sym-500234"></a>

## DepthmapConstraints::GetCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 50 · function

```
const Camera<float> & DepthmapConstraints::GetCamera() const
```

Границы Ctags · строки 50–50

```
50 Возвращает m_camera
```

<a id="sym-500235"></a>

## DepthmapConstraints::DepthAndNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DepthmapConstraints.h, строка 51 · function

```
const Eigen::Matrix<float,4,-1> & DepthmapConstraints::DepthAndNormals() const
```

Границы Ctags · строки 51–51

```
51 Возвращает m_depthAndNormals
```

<a id="sym-500236"></a>

## DmtModel::DmtModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 27 · prototype

```
DmtModel::DmtModel(std::shared_ptr<const PatchBlendModel<T>> patchBlendModel,const std::vector<int> & patchModelSymmetries,const std::shared_ptr<TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0502.md#sym-501229)

<a id="sym-500237"></a>

## DmtModel::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 31 · prototype

```
std::shared_ptr<DmtModel> DmtModel::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-500238"></a>

## DmtModel::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 33 · prototype

```
void DmtModel::Init(const std::vector<int> & vertexIndices,int vertexIndexOffset,bool singleRegionPerLandmark,T regularizationWeight)
```

[Разбор связанной реализации](symbols-0502.md#sym-501231)

<a id="sym-500239"></a>

## DmtModel::ForwardDmtDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 36 · prototype

```
void DmtModel::ForwardDmtDelta(typename PatchBlendModel<T>::State & state,int landmarkIndex,const Eigen::Vector3<T> & delta,bool symmetric,float pcaThreshold) const
```

Комментарий исходника

```
! @solve for delta pca parameters based on landmark delta. The landmark delta should be in model space (not canonical)
```

<a id="sym-500240"></a>

## DmtModel::ForwardDmtDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 39 · prototype

```
void DmtModel::ForwardDmtDelta(typename PatchBlendModel<T>::State & state,int landmarkIndex,const Eigen::Vector3<T> & delta,const SolveOptions & solveOptions) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501235)

Комментарий исходника

```
! @solve for delta pca parameters based on landmark delta. The landmark delta should be in model space (not canonical)
```

<a id="sym-500241"></a>

## DmtModel::GetRegularizationWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 42 · function

```
float DmtModel::GetRegularizationWeight() const
```

AST · строки 42–42

```
42 Возвращает m_regularizationWeight
```

<a id="sym-500242"></a>

## DmtModel::CreateForwardSolveMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 46 · prototype

```
void DmtModel::CreateForwardSolveMatrices(std::shared_ptr<Data> modelData,T regularizationWeight)
```

[Разбор связанной реализации](symbols-0502.md#sym-501232)

Комментарий исходника

```
! Create forward solve matrices i.e. min || A * x - markers || + reg || x ||
```

<a id="sym-500243"></a>

## DmtModel::Data::HasSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 90 · function

```
bool DmtModel::Data::HasSymmetry(int idx) const
```

AST · строки 90–90

```
90 Возвращает idx >= 0 && idx < (int)symmetries.size() && symmetries[idx] >= 0
```

<a id="sym-500244"></a>

## DmtModel::Data::GetSymmetricIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 93 · function

```
int DmtModel::Data::GetSymmetricIndex(int idx) const
```

AST · строки 93–93

```
93 Возвращает (idx >= 0 && idx < (int)symmetries.size()) ? symmetries[idx] : -1
```

<a id="sym-500245"></a>

## DmtModel::Data::IsSelfSymmetric

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/DmtModel.h, строка 96 · function

```
bool DmtModel::Data::IsSelfSymmetric(int idx) const
```

AST · строки 96–96

```
96 Возвращает (GetSymmetricIndex(idx) == idx)
```

<a id="sym-500246"></a>

## SculptFittingOptimization::RegisterPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 43 · prototype

```
SculptFittingState<T> SculptFittingOptimization::RegisterPose(const Eigen::Matrix<T,3,-1> & targetVertices,const SculptFittingState<T> & previousState,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> model,const SculptFittingParams<T> & params,const Eigen::VectorX<T> & mask)
```

Комментарий исходника

```
! @solve to target vertices
```

<a id="sym-500247"></a>

## SculptFittingOptimization::RegisterPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 51 · prototype

```
SculptFittingState<T> SculptFittingOptimization::RegisterPose(const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::map<std::string,Eigen::VectorX<T>> & masks,const std::map<std::string,std::pair<int,int>> & targetToModelMapping,const SculptFittingState<T> & previousState,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> model,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501246)

Комментарий исходника

```
! @solve to target vertices
```

<a id="sym-500248"></a>

## SculptFittingOptimization::RegisterPoseProjectToLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 60 · prototype

```
SculptFittingState<T> SculptFittingOptimization::RegisterPoseProjectToLinear(const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::map<std::string,std::pair<int,int>> & targetToModelMapping,const SculptFittingState<T> & previousState,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> model,const Eigen::Matrix<T,-1,-1> & linearModel,const Eigen::Vector<T,-1> & linearModelMean,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501239)

Комментарий исходника

```
! @solve to target vertices, while projecting the parameters to the linear model defined with
```

<a id="sym-500249"></a>

## SculptFittingOptimization::RegisterMultiplePosesProjectToLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 70 · prototype

```
std::vector<SculptFittingState<T>> SculptFittingOptimization::RegisterMultiplePosesProjectToLinear(const std::vector<std::map<std::string,Eigen::Matrix<T,3,-1>>> & targetVertices,const std::vector<std::map<std::string,std::pair<int,int>>> & targetToModelMapping,const std::vector<SculptFittingState<T>> & previousStates,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::vector<std::shared_ptr<IdentityBlendModel<T>>> models,const std::vector<Eigen::Matrix<T,-1,-1>> & linearModels,const std::vector<Eigen::Vector<T,-1>> & linearModelsMeans,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501241)

Комментарий исходника

```
! @solve to target vertices, for multiple expressions, while projecting the parameters to the linear model
```

<a id="sym-500250"></a>

## SculptFittingOptimization::RegisterMultiplePosesPerRegionProjectToLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 80 · prototype

```
std::vector<SculptFittingState<T>> SculptFittingOptimization::RegisterMultiplePosesPerRegionProjectToLinear(const std::vector<std::map<std::string,Eigen::Matrix<T,3,-1>>> & targetVertices,const std::vector<std::map<std::string,std::pair<int,int>>> & targetToModelMapping,const std::vector<SculptFittingState<T>> & previousStates,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::vector<std::shared_ptr<IdentityBlendModel<T>>> models,const std::vector<std::vector<Eigen::Matrix<T,-1,-1>>> & linearModels,const std::vector<std::vector<Eigen::Vector<T,-1>>> & linearModelsMeans,const std::vector<std::map<std::string,Eigen::Matrix<T,-1,1>>> & inputMasks,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501243)

<a id="sym-500251"></a>

## SculptFittingOptimization::RegisterPoseJointsOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 92 · prototype

```
SculptFittingState<T> SculptFittingOptimization::RegisterPoseJointsOnly(const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::map<std::string,std::pair<int,int>> & targetToModelMapping,const SculptFittingState<T> & previousState,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> model,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501252)

Комментарий исходника

```
! @solve to target vertices only with joints
```

<a id="sym-500252"></a>

## SculptFittingOptimization::RegisterPoseJointsOnlyProjectToLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 100 · prototype

```
SculptFittingState<T> SculptFittingOptimization::RegisterPoseJointsOnlyProjectToLinear(const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::map<std::string,std::pair<int,int>> & targetToModelMapping,const SculptFittingState<T> & previousState,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> model,const Eigen::Matrix<T,-1,-1> & linearModel,const Eigen::Vector<T,-1> & linearModelMean,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501250)

Комментарий исходника

```
! @solve to target vertices only with joints, while projecting the parameters to the linear model defined with
```

<a id="sym-500253"></a>

## SculptFittingOptimization::RegisterMultiplePosesJointsOnlyProjectToLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 110 · prototype

```
std::vector<SculptFittingState<T>> SculptFittingOptimization::RegisterMultiplePosesJointsOnlyProjectToLinear(const std::vector<std::map<std::string,Eigen::Matrix<T,3,-1>>> & targetVertices,const std::vector<std::map<std::string,std::pair<int,int>>> & targetToModelMapping,const std::vector<SculptFittingState<T>> & previousStates,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const std::shared_ptr<IdentityBlendModel<T>> jointsModel,const std::vector<Eigen::Matrix<T,-1,-1>> & linearModels,const std::vector<Eigen::Vector<T,-1>> & linearModelsMeans,const SculptFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501248)

Комментарий исходника

```
! @solve to target vertices only with joints, for multiple expressions, while projecting the parameters to the linear model defined with
```

<a id="sym-500254"></a>

## ExpressionParametersFittingOptimization::RegisterPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ExpressionFitting.h, строка 140 · prototype

```
Eigen::VectorX<T> ExpressionParametersFittingOptimization::RegisterPose(const Eigen::Matrix<T,3,-1> & targetJointDeltas,const Eigen::Matrix<T,3,-1> & targetBlendshapeDeltas,const Eigen::VectorX<T> & previousParams,const std::shared_ptr<IdentityBlendModel<T>> & model,const ExpressionParametersFittingParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501254)

Комментарий исходника

```
! @solve to target joint deltas and blendshape deltas
```

<a id="sym-500255"></a>

## EyeAssetGeneratorParams::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 39 · prototype

```
bool EyeAssetGeneratorParams::ReadJson(const JsonElement & element)
```

Реализация для этой записи пока не установлена.

<a id="sym-500256"></a>

## EyeAssetGenerator::EyeAssetGenerator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 51 · prototype

```
EyeAssetGenerator::EyeAssetGenerator()
```

[Разбор связанной реализации](symbols-0502.md#sym-501259)

<a id="sym-500257"></a>

## EyeAssetGenerator::SetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 57 · prototype

```
void EyeAssetGenerator::SetMeshes(const std::shared_ptr<const Mesh<T>> & headMesh,const std::shared_ptr<const Mesh<T>> & eyeLeftMesh,const std::shared_ptr<const Mesh<T>> & eyeRightMesh,const std::shared_ptr<const Mesh<T>> & eyeAssetMesh)
```

[Разбор связанной реализации](symbols-0502.md#sym-501269)

Комментарий исходника

```
set the archetype (LOD0) head mesh, left and right eye meshes, asset mesh. Note that this does NOT 
re-initialize the other internals of the class and can be used as a means to (re)set the meshes if they have been stored separately from the class
```

<a id="sym-500258"></a>

## EyeAssetGenerator::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 61 · prototype

```
void EyeAssetGenerator::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0502.md#sym-501260)

Комментарий исходника

```
! Set a threadpool for parallelization of eye asset generation tasks (if not set, the default global threadpool will be used)
```

<a id="sym-500259"></a>

## EyeAssetGenerator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 65 · prototype

```
void EyeAssetGenerator::Init(const std::shared_ptr<const Mesh<T>> & headMesh,const std::shared_ptr<const Mesh<T>> & eyeLeftMesh,const std::shared_ptr<const Mesh<T>> & eyeRightMesh,const std::shared_ptr<const Mesh<T>> & eyeAssetMesh,const EyeAssetGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501271)

Комментарий исходника

```
! initialize the generator from the archetype (LOD0) head mesh, left and right eye meshes, asset mesh, plus parameters. headMesh and eye asset mesh must be triangulated
```

<a id="sym-500260"></a>

## EyeAssetGenerator::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 69 · prototype

```
void EyeAssetGenerator::Apply(const Eigen::Matrix<T,3,-1> & deformedHeadMeshVertices,const Eigen::Matrix<T,3,-1> & deformedEyeLeftMeshVertices,const Eigen::Matrix<T,3,-1> & deformedEyeRightMeshVertices,Eigen::Matrix<T,3,-1> & deformedEyeAssetMeshVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501272)

Комментарий исходника

```
! apply the generator to the driver mesh vertices to give deformedEyeAssetMeshVertices as a result; deformedHeadMeshVertices, deformedEyeLeftMeshVertices, deformedEyeRightMeshVertices, deformedCartilageMeshVertices  must contain the correct number of vertices
```

<a id="sym-500261"></a>

## EyeAssetGenerator::FixCaruncleIntersection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 76 · prototype

```
void EyeAssetGenerator::FixCaruncleIntersection(const EyeAssetGenerator<T> & eyeshellAsset,const EyeAssetGenerator<T> & eyeEdgeAsset,Eigen::Matrix<T,3,-1> & deformedEyeshellAssetMeshVertices,Eigen::Matrix<T,3,-1> & deformedEyeEdgeAssetMeshVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501261)

Комментарий исходника

```
simple heuristic helper function which helps fix any intersections between the caruncle regions of an eyeshell and an eyeEdge asset.
this is not perfect but is very simple and uses simple user-defined vertex correspondence and vertex normals for the eyeshell asset to define whether the meshes are overlapping
```

<a id="sym-500262"></a>

## EyeAssetGenerator::InitializeAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 88 · prototype

```
void EyeAssetGenerator::InitializeAsset()
```

[Разбор связанной реализации](symbols-0502.md#sym-501263)

<a id="sym-500263"></a>

## EyeAssetGenerator::ApplyAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 89 · prototype

```
void EyeAssetGenerator::ApplyAsset(const Eigen::Matrix<T,3,-1> & deformedHeadMeshVertices,const Eigen::Matrix<T,3,-1> & deformedEyeLeftMeshVertices,const Eigen::Matrix<T,3,-1> & deformedEyeRightMeshVertices,Eigen::Matrix<T,3,-1> & deformedAssetVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501273)

<a id="sym-500264"></a>

## EyeAssetGenerator::CheckAssetVertexIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 91 · prototype

```
bool EyeAssetGenerator::CheckAssetVertexIndices(const Eigen::VectorXi & vertexIndices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501270)

<a id="sym-500265"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 119 · prototype

```
bool ToBinaryFile(FILE * pFile,const EyeAssetGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501257)

<a id="sym-500266"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 122 · prototype

```
bool FromBinaryFile(FILE * pFile,EyeAssetGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501258)

<a id="sym-500267"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 125 · prototype

```
bool ToBinaryFile(FILE * pFile,const EyeAssetGenerator<T> & eyeAssetGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501278)

<a id="sym-500268"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 128 · prototype

```
bool FromBinaryFile(FILE * pFile,EyeAssetGenerator<T> & eyeAssetGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501279)

<a id="sym-500269"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 131 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyeAssetGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501280)

<a id="sym-500270"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeAssetGenerator.h, строка 134 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyeAssetGenerator<T> & eyeAssetGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501281)

<a id="sym-500271"></a>

## EyeballConstraints::EyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 32 · prototype

```
EyeballConstraints::EyeballConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501283)

<a id="sym-500272"></a>

## EyeballConstraints::~EyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 33 · prototype

```
EyeballConstraints::~EyeballConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501284)

<a id="sym-500273"></a>

## EyeballConstraints::EyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 34 · prototype

```
EyeballConstraints::EyeballConstraints(EyeballConstraints &&)
```

[Разбор связанной реализации](symbols-0502.md#sym-501285)

<a id="sym-500274"></a>

## EyeballConstraints::EyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 35 · prototype

```
EyeballConstraints::EyeballConstraints(EyeballConstraints &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500275"></a>

## EyeballConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 36 · prototype

```
EyeballConstraints & EyeballConstraints::operator =(EyeballConstraints &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-500276"></a>

## EyeballConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 37 · prototype

```
EyeballConstraints & EyeballConstraints::operator =(const EyeballConstraints &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500277"></a>

## EyeballConstraints::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 39 · prototype

```
const Configuration & EyeballConstraints::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501287)

<a id="sym-500278"></a>

## EyeballConstraints::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 41 · prototype

```
void EyeballConstraints::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501288)

<a id="sym-500279"></a>

## EyeballConstraints::SetEyeballMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 44 · prototype

```
void EyeballConstraints::SetEyeballMesh(const Mesh<T> & eyeballMesh)
```

[Разбор связанной реализации](symbols-0502.md#sym-501295)

Комментарий исходника

```
! Set the eyeball mesh.
```

<a id="sym-500280"></a>

## EyeballConstraints::SetTargetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 47 · function

```
void EyeballConstraints::SetTargetVertexWeights(const VertexWeights<T> & interfaceVertexWeights)
```

Передаёт управление SetInterfaceVertices с аргументами interfaceVertexWeights. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает SetInterfaceVertices(interfaceVertexWeights)
```

<a id="sym-500281"></a>

## EyeballConstraints::SetInfluenceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 50 · prototype

```
void EyeballConstraints::SetInfluenceVertices(const VertexWeights<T> & influenceVertexWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501289)

Комментарий исходника

```
! Set the vertices that are influenced by the eyeball.
```

<a id="sym-500282"></a>

## EyeballConstraints::InfluenceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 51 · prototype

```
const VertexWeights<T> & EyeballConstraints::InfluenceVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501290)

<a id="sym-500283"></a>

## EyeballConstraints::SetInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 54 · prototype

```
void EyeballConstraints::SetInterfaceVertices(const VertexWeights<T> & interfaceVertexWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501293)

Комментарий исходника

```
! Set the vertices that lie on the eyeball.
```

<a id="sym-500284"></a>

## EyeballConstraints::InterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 55 · prototype

```
const VertexWeights<T> & EyeballConstraints::InterfaceVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501294)

<a id="sym-500285"></a>

## EyeballConstraints::GetEyeballDistances

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 58 · prototype

```
std::vector<T> EyeballConstraints::GetEyeballDistances(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501296)

Комментарий исходника

```
! Calculate for each vertex the distance to the eyeball
```

<a id="sym-500286"></a>

## EyeballConstraints::GetEyeballDistances

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 61 · prototype

```
std::vector<T> EyeballConstraints::GetEyeballDistances(const Eigen::Matrix<T,3,-1> & vertices,const std::vector<int> & vIDs) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501297)

Комментарий исходника

```
! Calculate for each vertex the distance to the eyeball
```

<a id="sym-500287"></a>

## EyeballConstraints::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 64 · prototype

```
void EyeballConstraints::SetRestPose(const Eigen::Matrix<T,3,-1> & eyeballVertices,const Eigen::Matrix<T,3,-1> & targetVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501298)

Комментарий исходника

```
! Set the eyeball rest pose. This is only required for influence vertices.
```

<a id="sym-500288"></a>

## EyeballConstraints::SetEyeballPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 67 · prototype

```
void EyeballConstraints::SetEyeballPose(const Eigen::Matrix<T,3,-1> & eyeballVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501299)

Комментарий исходника

```
! Set the current eyeball pose.
```

<a id="sym-500289"></a>

## EyeballConstraints::EvaluateEyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 70 · prototype

```
DiffData<T> EyeballConstraints::EvaluateEyeballConstraints(const DiffDataMatrix<T,3,-1> & eyeballVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501300)

Комментарий исходника

```
! Evaluate the eyeball constraints.
```

<a id="sym-500290"></a>

## EyeballConstraints::SetupEyeballConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 73 · prototype

```
void EyeballConstraints::SetupEyeballConstraints(const Eigen::Matrix<T,3,-1> & vertices,VertexConstraints<T,1,1> & vertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501301)

Комментарий исходника

```
! Setup the eyeball constraints
```

<a id="sym-500291"></a>

## EyeballConstraints::SetupEyeballInterfaceConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 76 · prototype

```
void EyeballConstraints::SetupEyeballInterfaceConstraints(const Eigen::Matrix<T,3,-1> & vertices,const VertexWeights<T> & interfaceVertexWeights,T eyeballWeight,VertexConstraints<T,1,1> & vertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501302)

Комментарий исходника

```
! Setup the eyeball interface constraints
```

<a id="sym-500292"></a>

## EyeballConstraints::SetupEyeballInfluenceConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 82 · prototype

```
void EyeballConstraints::SetupEyeballInfluenceConstraints(const Eigen::Matrix<T,3,-1> & vertices,const VertexWeights<T> & influenceVertexWeights,const std::vector<T> & influenceEyeballDistances,T eyeballWeight,VertexConstraints<T,1,1> & vertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501303)

Комментарий исходника

```
! Setup the eyeball influence constraints
```

<a id="sym-500293"></a>

## EyeballConstraints::Project

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 89 · prototype

```
Eigen::Matrix<T,3,-1> EyeballConstraints::Project(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501304)

Комментарий исходника

```
! Project the vertices that are interface vertices onto the eyeball, the influence vertices are projected to the reference distance
```

<a id="sym-500294"></a>

## EyeballConstraints::ProjectOntoEyeball

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 92 · prototype

```
Eigen::Matrix<T,3,-1> EyeballConstraints::ProjectOntoEyeball(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501305)

Комментарий исходника

```
! Project the vertices onto the eyeball
```

<a id="sym-500295"></a>

## EyeballConstraints::ProjectOntoEyeball

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 95 · prototype

```
Eigen::Matrix<T,3,-1> EyeballConstraints::ProjectOntoEyeball(const Eigen::Matrix<T,3,-1> & vertices,const std::vector<int> & vIDs) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501306)

Комментарий исходника

```
! Project the vertices onto the eyeball
```

<a id="sym-500296"></a>

## EyeballConstraints::SetInfluenceEyeballDistances

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 98 · prototype

```
void EyeballConstraints::SetInfluenceEyeballDistances(const std::vector<T> & distances)
```

[Разбор связанной реализации](symbols-0502.md#sym-501291)

Комментарий исходника

```
! Set the distances of the influence vertices to the eyeball
```

<a id="sym-500297"></a>

## EyeballConstraints::InfluenceEyeballDistances

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 101 · prototype

```
const std::vector<T> & EyeballConstraints::InfluenceEyeballDistances() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501292)

Комментарий исходника

```
! @return the distances of the influence vertices to the eyeball
```

<a id="sym-500298"></a>

## EyeballConstraints::GetClosestEyeballPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyeballConstraints.h, строка 111 · prototype

```
EyeballMatch EyeballConstraints::GetClosestEyeballPosition(const Eigen::Vector3<T> & vertex,bool useClosestEyeballPosition) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501282)

Комментарий исходника

```
@brief Get the closest eyeball position to @p vertex.

@param vertex The query vertex.
@param useClosestEyeballPosition   Whether to use the true closest point, otherwise the correspondence is found by
                                   intersecting the ray from the eyeball center to the vertex with the eyeball mesh.
@return EyeballMatch  The found correspondence.
```

<a id="sym-500299"></a>

## EyelashesGeneratorParams::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 25 · prototype

```
bool EyelashesGeneratorParams::ReadJson(const JsonElement & element)
```

Реализация для этой записи пока не установлена.

<a id="sym-500300"></a>

## EyelashesGenerator::EyelashesGenerator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 37 · function

```
EyelashesGenerator::EyelashesGenerator()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-500301"></a>

## EyelashesGenerator::SetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 43 · prototype

```
void EyelashesGenerator::SetMeshes(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & eyelashesMesh)
```

[Разбор связанной реализации](symbols-0502.md#sym-501310)

Комментарий исходника

```
set the driver mesh and eyelashes mesh. Note that this does NOT 
re-initialize the other internals of the class and can be used as a means to (re)set the meshes if they have been stored separately from the class
```

<a id="sym-500302"></a>

## EyelashesGenerator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 46 · prototype

```
bool EyelashesGenerator::Init(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & eyelashesMesh,const EyelashesGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501311)

Комментарий исходника

```
! initialize the generator from the driver mesh, the eyelashes mesh, and parameters. Returns true if initialized successfully, false otherwise
```

<a id="sym-500303"></a>

## EyelashesGenerator::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 49 · prototype

```
void EyelashesGenerator::Apply(const Eigen::Matrix<T,3,-1> & deformedDriverMeshVertices,Eigen::Matrix<T,3,-1> & deformedEyelashesMeshVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501312)

Комментарий исходника

```
! apply the generator to the driver mesh vertices to give deformedEyelashesMeshVertices as a result; deformedDriverMeshVertices must contain the correct number of vertices
```

<a id="sym-500304"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 66 · prototype

```
bool ToBinaryFile(FILE * pFile,const EyelashesGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501308)

<a id="sym-500305"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 69 · prototype

```
bool FromBinaryFile(FILE * pFile,EyelashesGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501309)

<a id="sym-500306"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 72 · prototype

```
bool ToBinaryFile(FILE * pFile,const EyelashesGenerator<T> & eyelashesGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501313)

<a id="sym-500307"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 75 · prototype

```
bool FromBinaryFile(FILE * pFile,EyelashesGenerator<T> & eyelashesGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501314)

<a id="sym-500308"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 78 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyelashesGeneratorParams<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501315)

<a id="sym-500309"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/EyelashesGenerator.h, строка 81 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyelashesGenerator<T> & eyelashesGenerator)
```

[Разбор связанной реализации](symbols-0502.md#sym-501316)

<a id="sym-500310"></a>

## FlowConstraints::FlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 34 · prototype

```
FlowConstraints::FlowConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501317)

<a id="sym-500311"></a>

## FlowConstraints::~FlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 35 · prototype

```
FlowConstraints::~FlowConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501318)

<a id="sym-500312"></a>

## FlowConstraints::FlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 36 · prototype

```
FlowConstraints::FlowConstraints(FlowConstraints && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501319)

<a id="sym-500313"></a>

## FlowConstraints::FlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 37 · prototype

```
FlowConstraints::FlowConstraints(const FlowConstraints & other)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500314"></a>

## FlowConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 38 · prototype

```
FlowConstraints & FlowConstraints::operator =(FlowConstraints && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500315"></a>

## FlowConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 39 · prototype

```
FlowConstraints & FlowConstraints::operator =(const FlowConstraints & other)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500316"></a>

## FlowConstraints::SetFlowData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 42 · prototype

```
void FlowConstraints::SetFlowData(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501323)

Комментарий исходника

```
! Set FlowData
```

<a id="sym-500317"></a>

## FlowConstraints::SetFlowWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 45 · prototype

```
void FlowConstraints::SetFlowWeight(T weight)
```

[Разбор связанной реализации](symbols-0502.md#sym-501321)

Комментарий исходника

```
! Set the flow weight
```

<a id="sym-500318"></a>

## FlowConstraints::FlowWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 46 · prototype

```
T FlowConstraints::FlowWeight() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501322)

<a id="sym-500319"></a>

## FlowConstraints::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 48 · prototype

```
Cost<T> FlowConstraints::Evaluate(const DiffDataMatrix<T,3,-1> & vertices,std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> * debugFlowConstraints=nullptr)
```

[Разбор связанной реализации](symbols-0502.md#sym-501324)

<a id="sym-500320"></a>

## FlowConstraints::SetupFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 51 · prototype

```
void FlowConstraints::SetupFlowConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,VertexConstraints<T,2,1> & flowConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501325)

<a id="sym-500321"></a>

## FlowConstraints::FlowData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/FlowConstraints.h, строка 55 · prototype

```
const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & FlowConstraints::FlowData() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501326)

<a id="sym-500322"></a>

## GridDeformation::GridDeformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 16 · function

```
GridDeformation::GridDeformation(int gridSizeX,int gridSizeY,int gridSizeZ)
```

AST · строки 16–22

```
17 Инициализирует — : m_gridSizeX(gridSizeX) , m_gridSizeY(gridSizeY) , m_gridSizeZ(gridSizeZ)
21 Записывает в m_vertexOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, gridSizeX * gridSizeY * gridSizeZ)
```

<a id="sym-500323"></a>

## GridDeformation::GridDeformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 24 · function

```
GridDeformation::GridDeformation(int gridSize)
```

AST · строки 24–24

```
24 Инициализирует — : GridDeformation(gridSize, gridSize, gridSize)
24 Пустое тело функции.
```

<a id="sym-500324"></a>

## GridDeformation::GridDeformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 26 · function

```
GridDeformation::GridDeformation(int gridSizeX,int gridSizeY,int gridSizeZ,const Eigen::Vector3<T> & minGridPoint,const Eigen::Vector3<T> & maxGridPoint,const Eigen::Matrix<T,3,-1> & vertexOffsets)
```

AST · строки 26–44

```
32 Инициализирует — : m_gridSizeX(gridSizeX) , m_gridSizeY(gridSizeY) , m_gridSizeZ(gridSizeZ) , m_minGridPoint(minGridPoint) , m_maxGridPoint(maxGridPoint) , m_vertexOffsets(vertexOffsets)
39 Вызывает CARBON_ASSERT(gridSizeX > 1, "grid size in x dimension needs to be > 1")
40 Вызывает CARBON_ASSERT(gridSizeY > 1, "grid size in y dimension needs to be > 1")
41 Вызывает CARBON_ASSERT(gridSizeZ > 1, "grid size in z dimension needs to be > 1")
42 Вызывает CARBON_ASSERT(vertexOffsets.cols() == gridSizeX * gridSizeY * gridSizeZ, "number of vertex offsets do not match grid dimensions")
43 Вызывает UpdateDelta()
```

<a id="sym-500325"></a>

## GridDeformation::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 46 · function

```
void GridDeformation::Init(Eigen::Ref<const Eigen::Matrix<T,3,-1>> srcVertices)
```

AST · строки 46–51

```
48 Записывает в m_minGridPoint значение srcVertices.rowwise().minCoeff() - Eigen::Vector<T, 3>::Constant(T(1e-6))
49 Записывает в m_maxGridPoint значение srcVertices.rowwise().maxCoeff() + Eigen::Vector<T, 3>::Constant(T(1e-6))
50 Вызывает UpdateDelta()
```

<a id="sym-500326"></a>

## GridDeformation::GridSizeX

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 53 · function

```
int GridDeformation::GridSizeX() const
```

AST · строки 53–53

```
53 Возвращает m_gridSizeX
```

<a id="sym-500327"></a>

## GridDeformation::GridSizeY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 54 · function

```
int GridDeformation::GridSizeY() const
```

AST · строки 54–54

```
54 Возвращает m_gridSizeY
```

<a id="sym-500328"></a>

## GridDeformation::GridSizeZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 55 · function

```
int GridDeformation::GridSizeZ() const
```

AST · строки 55–55

```
55 Возвращает m_gridSizeZ
```

<a id="sym-500329"></a>

## GridDeformation::GetMinGridPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 57 · function

```
const Eigen::Vector<T,3> & GridDeformation::GetMinGridPoint() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_minGridPoint
```

<a id="sym-500330"></a>

## GridDeformation::GetMaxGridPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 58 · function

```
const Eigen::Vector<T,3> & GridDeformation::GetMaxGridPoint() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_maxGridPoint
```

<a id="sym-500331"></a>

## GridDeformation::GetDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 59 · function

```
const Eigen::Vector<T,3> & GridDeformation::GetDelta() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_delta
```

<a id="sym-500332"></a>

## GridDeformation::EvaluateGridPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 61 · function

```
Eigen::Vector3<T> GridDeformation::EvaluateGridPosition(const Eigen::Vector3<T> & pt)
```

AST · строки 61–61

```
61 Возвращает EvaluateGridPosition(GetGridPosition(pt))
```

<a id="sym-500333"></a>

## GridDeformation::EvaluateGridTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 63 · function

```
Affine<T,3,3> GridDeformation::EvaluateGridTransform(const Eigen::Vector3<T> & pt)
```

AST · строки 63–63

```
63 Возвращает EvaluateGridTransform(GetGridPosition(pt))
```

<a id="sym-500334"></a>

## GridDeformation::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 65 · function

```
void GridDeformation::Solve(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & targetVertices,T boundaryWeight=T (10),int maxIterations=100,const Eigen::VectorX<T> & areaPerVertex=Eigen::VectorX<T> ())
```

AST · строки 65–159

```
71 Объявляет — Eigen::Matrix<T, 3, -1> gridVertices(3, GridSizeX() * GridSizeY() * GridSizeZ());
72 Объявляет — const int numVertices = int(targetVertices.cols());
73 Объявляет — Eigen::VectorX<T> weightPerVertex = areaPerVertex;
74 Если (areaPerVertex.size() == 0)
76   Записывает в weightPerVertex значение Eigen::VectorX<T>::Ones(numVertices)
78 Иначе
80   Объявляет — const T averageWeight = weightPerVertex.sum() / T(numVertices) + T(1e-9);
81   Цикл — for (int i = 0; i < weightPerVertex.size(); ++i)
83     Записывает в weightPerVertex[i] значение sqrt(weightPerVertex[i] / averageWeight)
88 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
89 Объявляет — int numRows = 0;
90 Цикл — for (int z = 0; z < GridSizeZ(); ++z)
92   Цикл — for (int y = 0; y < GridSizeY(); ++y)
94     Цикл — for (int x = 0; x < GridSizeX(); ++x)
96       Записывает в gridVertices.col(GridToIndex(x, y, z)) значение m_minGridPoint + Eigen::Vector3<T>(m_delta[0] * x, m_delta[1] * y, m_delta[2] * z)
97       Если ((x >= 0) && (x < GridSizeX() - 1))
99         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x + 1, y, z), T(1)))
100         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x, y, z), -T(1)))
101         Операция — numRows++
103       Если ((y >= 0) && (y < GridSizeY() - 1))
105         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x, y + 1, z), T(1)))
106         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x, y, z), -T(1)))
107         Операция — numRows++
109       Если ((z >= 0) && (z < GridSizeZ() - 1))
111         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x, y, z + 1), T(1)))
112         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, GridToIndex(x, y, z), -T(1)))
113         Операция — numRows++
119 Объявляет — const int numRegularizationTerms = numRows;
121 Цикл — for (int i = 0; i < numVertices; ++i)
123   Объявляет — GridPosition gridPos = GetGridPosition(srcVertices.col(i));
124   Цикл — for (int zc = 0; zc < 2; ++zc)
126     Цикл — for (int yc = 0; yc < 2; ++yc)
128       Цикл — for (int xc = 0; xc < 2; ++xc)
130         Объявляет — auto [gridIndex, gridWeight] = EvaluateGridPositionWeight(gridPos, xc, yc, zc);
131         Вызывает triplets.push_back(Eigen::Triplet<T>(numRows, gridIndex, boundaryWeight * gridWeight * weightPerVertex[i]))
135   Операция — numRows++
138 Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> A(numRows, GridSizeX() * GridSizeY() * GridSizeZ());
139 Вызывает A.setFromTriplets(triplets.begin(), triplets.end())
141 Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> AtA = A.transpose() * A;
142 Объявляет — PCG<Eigen::SparseMatrix<T, Eigen::RowMajor>> solver;
144 Цикл — for (int dim = 0; dim < 3; ++dim)
146   Объявляет — Eigen::VectorX<T> b(numRows);
147   Цикл — for (int i = 0; i < numRegularizationTerms; ++i)
149     Записывает в b[i] значение 0
151   Цикл — for (int i = 0; i < numVertices; ++i)
153     Записывает в b[i + numRegularizationTerms] значение weightPerVertex[i] * boundaryWeight * (targetVertices(dim, i) - srcVertices(dim, i))
155   Записывает в m_vertexOffsets.row(dim) значение solver.Solve(maxIterations, AtA, A.transpose() * b, Eigen::VectorX<T>()).transpose()
157   Вызывает LOG_VERBOSE("estimated grid solve err for dim {}: {}", dim, solver.TolError())
```

<a id="sym-500335"></a>

## GridDeformation::GetGridPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 171 · function

```
GridPosition GridDeformation::GetGridPosition(const Eigen::Vector3<T> & pt) const
```

AST · строки 171–183

```
173 Объявляет — const T xg = clamp<T>((pt[0] - m_minGridPoint[0]) / m_delta[0], 0, GridSizeX() - T(1.00001));
174 Объявляет — const T yg = clamp<T>((pt[1] - m_minGridPoint[1]) / m_delta[1], 0, GridSizeY() - T(1.00001));
175 Объявляет — const T zg = clamp<T>((pt[2] - m_minGridPoint[2]) / m_delta[2], 0, GridSizeZ() - T(1.00001));
176 Объявляет — const int xi = int(floor(xg));
177 Объявляет — const int yi = int(floor(yg));
178 Объявляет — const int zi = int(floor(zg));
179 Объявляет — const T xw = xg - xi;
180 Объявляет — const T yw = yg - yi;
181 Объявляет — const T zw = zg - zi;
182 Возвращает GridPosition{ xi, yi, zi, xw, yw, zw }
```

<a id="sym-500336"></a>

## GridDeformation::GridToIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 186 · function

```
int GridDeformation::GridToIndex(int x,int y,int z) const
```

AST · строки 186–189

```
188 Возвращает z * (m_gridSizeX * m_gridSizeY) + y * (m_gridSizeX) + x
```

<a id="sym-500337"></a>

## GridDeformation::EvaluateGridPositionWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 191 · function

```
std::pair<int,T> GridDeformation::EvaluateGridPositionWeight(const GridPosition & gridPos,int xc,int yc,int zc) const
```

AST · строки 191–197

```
193 Объявляет — const T xw = (xc > 0) ? gridPos.xw : (T(1.0) - gridPos.xw);
194 Объявляет — const T yw = (yc > 0) ? gridPos.yw : (T(1.0) - gridPos.yw);
195 Объявляет — const T zw = (zc > 0) ? gridPos.zw : (T(1.0) - gridPos.zw);
196 Возвращает { GridToIndex(gridPos.xi + xc, gridPos.yi + yc, gridPos.zi + zc), xw* yw* zw }
```

<a id="sym-500338"></a>

## GridDeformation::EvaluateGridPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 199 · function

```
Eigen::Vector3<T> GridDeformation::EvaluateGridPosition(const GridPosition & gridPos) const
```

AST · строки 199–214

```
201 Объявляет — Eigen::Vector3<T> result(0, 0, 0);
202 Цикл — for (int zc = 0; zc < 2; ++zc)
204   Цикл — for (int yc = 0; yc < 2; ++yc)
206     Цикл — for (int xc = 0; xc < 2; ++xc)
208       Объявляет — auto [gridIndex, weight] = EvaluateGridPositionWeight(gridPos, xc, yc, zc);
209       Обновляет result операцией += с m_vertexOffsets.col(gridIndex) * weight
213 Возвращает result
```

<a id="sym-500339"></a>

## GridDeformation::EvaluateGridTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 216 · function

```
Affine<T,3,3> GridDeformation::EvaluateGridTransform(const GridPosition & gridPos)
```

AST · строки 216–234

```
218 Объявляет — Eigen::Matrix<T, 3, -1> src(3, 8), target(3, 8);
219 Цикл — for (int zc = 0; zc < 2; ++zc)
221   Цикл — for (int yc = 0; yc < 2; ++yc)
223     Цикл — for (int xc = 0; xc < 2; ++xc)
225       Объявляет — auto [gridIndex, _] = EvaluateGridPositionWeight(gridPos, xc, yc, zc);
226       Объявляет — Eigen::Vector3<T> srcPt((gridPos.xi + xc) * m_delta[0], (gridPos.yi + yc) * m_delta[1], (gridPos.zi + zc) * m_delta[2]);
227       Объявляет — Eigen::Vector3<T> targetPt = srcPt + m_vertexOffsets.col(GridToIndex(gridPos.xi + xc, gridPos.yi + yc, gridPos.zi + zc));
228       Записывает в src.col(zc * 4 + yc * 2 + xc) значение srcPt
229       Записывает в target.col(zc * 4 + yc * 2 + xc) значение targetPt
233 Возвращает Procrustes<T, 3>::AlignRigid(src, target)
```

<a id="sym-500340"></a>

## GridDeformation::UpdateDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/GridDeformation.h, строка 236 · function

```
void GridDeformation::UpdateDelta()
```

AST · строки 236–241

```
238 Записывает в m_delta[0] значение (m_maxGridPoint[0] - m_minGridPoint[0]) / T(m_gridSizeX - 1)
239 Записывает в m_delta[1] значение (m_maxGridPoint[1] - m_minGridPoint[1]) / T(m_gridSizeY - 1)
240 Записывает в m_delta[2] значение (m_maxGridPoint[2] - m_minGridPoint[2]) / T(m_gridSizeZ - 1)
```

<a id="sym-500341"></a>

## ICPConstraints::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 26 · function

```
const char * ICPConstraints::ConfigName()
```

AST · строки 26–26

```
26 Возвращает "ICP Constraints Configuration"
```

<a id="sym-500342"></a>

## ICPConstraints::ICPConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 28 · prototype

```
ICPConstraints::ICPConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501327)

<a id="sym-500343"></a>

## ICPConstraints::~ICPConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 29 · prototype

```
ICPConstraints::~ICPConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501328)

<a id="sym-500344"></a>

## ICPConstraints::ICPConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 30 · prototype

```
ICPConstraints::ICPConstraints(ICPConstraints &&)
```

[Разбор связанной реализации](symbols-0502.md#sym-501329)

<a id="sym-500345"></a>

## ICPConstraints::ICPConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 31 · prototype

```
ICPConstraints::ICPConstraints(ICPConstraints &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500346"></a>

## ICPConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 32 · prototype

```
ICPConstraints & ICPConstraints::operator =(ICPConstraints &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-500347"></a>

## ICPConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 33 · prototype

```
ICPConstraints & ICPConstraints::operator =(const ICPConstraints &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500348"></a>

## ICPConstraints::SetCorrespondenceSearchVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 36 · prototype

```
void ICPConstraints::SetCorrespondenceSearchVertexWeights(const VertexWeights<T> & vertexWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501333)

Комментарий исходника

```
! Sets the correspondence search vertex weights
```

<a id="sym-500349"></a>

## ICPConstraints::SetTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 39 · prototype

```
void ICPConstraints::SetTargetMesh(const Mesh<T> & targetMesh)
```

[Разбор связанной реализации](symbols-0502.md#sym-501334)

Комментарий исходника

```
! Set the target mesh
```

<a id="sym-500350"></a>

## ICPConstraints::TargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 42 · prototype

```
const Eigen::Vector<T,-1> & ICPConstraints::TargetWeights() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501335)

Комментарий исходника

```
! @returns the target vertex weights for the target mesh.
```

<a id="sym-500351"></a>

## ICPConstraints::SetTargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 45 · prototype

```
void ICPConstraints::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501336)

Комментарий исходника

```
! Set custom target vertex weights for the target mesh.
```

<a id="sym-500352"></a>

## ICPConstraints::AddTargetDepthAndNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 48 · prototype

```
void ICPConstraints::AddTargetDepthAndNormals(const std::shared_ptr<const DepthmapData<T>> & depthmapData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501337)

Комментарий исходника

```
! Set the target depthmap and normals
```

<a id="sym-500353"></a>

## ICPConstraints::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 50 · prototype

```
const Configuration & ICPConstraints::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501331)

<a id="sym-500354"></a>

## ICPConstraints::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 52 · prototype

```
void ICPConstraints::SetConfiguration(const Configuration & config,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0502.md#sym-501332)

<a id="sym-500355"></a>

## ICPConstraints::ClearPreviousCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 55 · prototype

```
void ICPConstraints::ClearPreviousCorrespondences()
```

[Разбор связанной реализации](symbols-0502.md#sym-501338)

Комментарий исходника

```
! Clears any correspondences.
```

<a id="sym-500356"></a>

## ICPConstraints::HasCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 58 · prototype

```
bool ICPConstraints::HasCorrespondences() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501339)

Комментарий исходника

```
! @returns True if ICP correspondences have been set up using SetupCorrespondences() or EvaluateICP()
```

<a id="sym-500357"></a>

## ICPConstraints::SetupCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 61 · prototype

```
void ICPConstraints::SetupCorrespondences(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals)
```

[Разбор связанной реализации](symbols-0502.md#sym-501342)

Комментарий исходника

```
! Find the correspondences and store the result internally (which is then used for EvaluateICP)
```

<a id="sym-500358"></a>

## ICPConstraints::EvaluateICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 67 · prototype

```
Cost<T> ICPConstraints::EvaluateICP(const DiffDataMatrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501340)

Комментарий исходника

```
Evaluate the ICP constraint.
@param[in] vertices  The differentiable input vertices.
```

<a id="sym-500359"></a>

## ICPConstraints::EvaluateICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 75 · prototype

```
Cost<T> ICPConstraints::EvaluateICP(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,bool searchCorrespondences)
```

[Разбор связанной реализации](symbols-0502.md#sym-501341)

Комментарий исходника

```
Evaluate the ICP constraint. First finds correspondences if @p searchCorrespondences is True or if no correspondences hav been set up.
@param[in] vertices  The differentiable input vertices.
@param[in] normals   The normals that should be used when searching correspondences (only needs to be set when searchCorrespondences=true)
@param[in] searchCorrespondences  If True then new correspendences are found using SetupCorrespondences, otherwise the current correspondences are used.
```

<a id="sym-500360"></a>

## ICPConstraints::FindCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 78 · prototype

```
void ICPConstraints::FindCorrespondences(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,typename MeshCorrespondenceSearch<T>::Result & correspondences) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501343)

Комментарий исходника

```
! Finds the correspondences and stores the result in @p correspondences
```

<a id="sym-500361"></a>

## ICPConstraints::SetupICPConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ICPConstraints.h, строка 85 · prototype

```
void ICPConstraints::SetupICPConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,VertexConstraints<T,1,1> & point2SurfaceVertexConstraints,VertexConstraints<T,3,1> & point2PointVertexConstraints)
```

[Разбор связанной реализации](symbols-0502.md#sym-501344)

Комментарий исходника

```
Alternative way to set up ICP constraints
```

<a id="sym-500362"></a>

## IdentityBlendModel::IdentityBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 35 · prototype

```
IdentityBlendModel::IdentityBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501347)

<a id="sym-500363"></a>

## IdentityBlendModel::~IdentityBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 36 · prototype

```
IdentityBlendModel::~IdentityBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501348)

<a id="sym-500364"></a>

## IdentityBlendModel::IdentityBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 37 · prototype

```
IdentityBlendModel::IdentityBlendModel(IdentityBlendModel && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501349)

<a id="sym-500365"></a>

## IdentityBlendModel::IdentityBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 38 · prototype

```
IdentityBlendModel::IdentityBlendModel(const IdentityBlendModel & other)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500366"></a>

## IdentityBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 39 · prototype

```
IdentityBlendModel & IdentityBlendModel::operator =(IdentityBlendModel && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500367"></a>

## IdentityBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 40 · prototype

```
IdentityBlendModel & IdentityBlendModel::operator =(const IdentityBlendModel & other)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500368"></a>

## IdentityBlendModel::Reduce

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 42 · prototype

```
std::shared_ptr<IdentityBlendModel> IdentityBlendModel::Reduce(const std::vector<int> & vertexIds) const
```

Реализация для этой записи пока не установлена.

<a id="sym-500369"></a>

## IdentityBlendModel::SetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 45 · prototype

```
void IdentityBlendModel::SetModel(Eigen::Matrix<T,D,-1> && mean,std::vector<RegionData> && regionsData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501351)

Комментарий исходника

```
! Set the model data
```

<a id="sym-500370"></a>

## IdentityBlendModel::LoadModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 70 · prototype

```
void IdentityBlendModel::LoadModelJson(const std::string & identityModelFile)
```

[Разбор связанной реализации](symbols-0502.md#sym-501353)

Комментарий исходника

```
! Load model from json file
```

<a id="sym-500371"></a>

## IdentityBlendModel::LoadModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 73 · prototype

```
void IdentityBlendModel::LoadModelJson(const TITAN_NAMESPACE::JsonElement & identityJson)
```

[Разбор связанной реализации](symbols-0502.md#sym-501355)

Комментарий исходника

```
! Load model from JsonElement object
```

<a id="sym-500372"></a>

## IdentityBlendModel::SaveModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 76 · prototype

```
void IdentityBlendModel::SaveModelJson(const std::string & identityModelFile) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501358)

Комментарий исходника

```
! Save model to json file
```

<a id="sym-500373"></a>

## IdentityBlendModel::SaveModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 79 · prototype

```
TITAN_NAMESPACE::JsonElement IdentityBlendModel::SaveModelJson() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501357)

Комментарий исходника

```
! @returns the model as JsonElement object
```

<a id="sym-500374"></a>

## IdentityBlendModel::SaveModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 82 · prototype

```
void IdentityBlendModel::SaveModelBinary(const std::string & filename) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501356)

Комментарий исходника

```
! Save model to binary file
```

<a id="sym-500375"></a>

## IdentityBlendModel::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 85 · prototype

```
bool IdentityBlendModel::LoadModelBinary(const std::string & identityModelFile)
```

[Разбор связанной реализации](symbols-0502.md#sym-501354)

Комментарий исходника

```
! Load model from binary file
```

<a id="sym-500376"></a>

## IdentityBlendModel::NumParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 88 · prototype

```
int IdentityBlendModel::NumParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501359)

Комментарий исходника

```
! @returns the number of parameters of the model
```

<a id="sym-500377"></a>

## IdentityBlendModel::NumRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 91 · prototype

```
int IdentityBlendModel::NumRegions() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501360)

Комментарий исходника

```
! @returns the number of regions in the model
```

<a id="sym-500378"></a>

## IdentityBlendModel::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 94 · prototype

```
int IdentityBlendModel::NumVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501361)

Комментарий исходника

```
! @returns the number of vertices in the model
```

<a id="sym-500379"></a>

## IdentityBlendModel::DefaultParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 97 · prototype

```
Vector<T> IdentityBlendModel::DefaultParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501362)

Комментарий исходника

```
! @returns default parameters resulting in an average face
```

<a id="sym-500380"></a>

## IdentityBlendModel::Base

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 100 · prototype

```
const Eigen::Matrix<T,D,-1> & IdentityBlendModel::Base() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501363)

Комментарий исходника

```
! @returns the base shape
```

<a id="sym-500381"></a>

## IdentityBlendModel::ModelMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 103 · prototype

```
SparseMatrixConstPtr<T> IdentityBlendModel::ModelMatrix() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501364)

Комментарий исходника

```
! @returns the model matrix
```

<a id="sym-500382"></a>

## IdentityBlendModel::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 106 · prototype

```
Eigen::Matrix<T,D,-1> IdentityBlendModel::Evaluate(const Vector<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501365)

Комментарий исходника

```
! @returns the evaluated model for the parameters
```

<a id="sym-500383"></a>

## IdentityBlendModel::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 109 · prototype

```
DiffDataMatrix<T,D,-1> IdentityBlendModel::Evaluate(const DiffData<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501366)

Комментарий исходника

```
! @returns the evaluated model for the parameters
```

<a id="sym-500384"></a>

## IdentityBlendModel::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 112 · prototype

```
DiffData<T> IdentityBlendModel::EvaluateRegularization(const DiffData<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501367)

Комментарий исходника

```
! @returns evaluates the regularization on the parameters
```

<a id="sym-500385"></a>

## IdentityBlendModel::RegionName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 115 · prototype

```
const std::string & IdentityBlendModel::RegionName(int regionIndex) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501368)

Комментарий исходника

```
! @returns the name of the region at index @p regionIndex in the model.
```

<a id="sym-500386"></a>

## IdentityBlendModel::ModeNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 118 · prototype

```
const std::vector<std::string> & IdentityBlendModel::ModeNames(int regionIndex) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501369)

Комментарий исходника

```
! @returns the name of the modes for a certain region.
```

<a id="sym-500387"></a>

## IdentityBlendModel::RegionRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 121 · prototype

```
const std::vector<std::pair<int,int>> & IdentityBlendModel::RegionRanges() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501373)

Комментарий исходника

```
! @returns for each region the indeces [startIndex, endIndex) in the parameter array.
```

<a id="sym-500388"></a>

## IdentityBlendModel::RegionVertexIds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 124 · prototype

```
const Eigen::VectorXi & IdentityBlendModel::RegionVertexIds(int regionIndex) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501370)

Комментарий исходника

```
! @returns the vertex ids used for a certain region.
```

<a id="sym-500389"></a>

## IdentityBlendModel::RegionWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 127 · prototype

```
const Eigen::VectorX<T> & IdentityBlendModel::RegionWeights(int regionIndex) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501371)

Комментарий исходника

```
! @returns the blending weights for a certain region.
```

<a id="sym-500390"></a>

## IdentityBlendModel::RegionModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 130 · prototype

```
const Eigen::Matrix<T,-1,-1> & IdentityBlendModel::RegionModes(int regionIndex) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501372)

Комментарий исходника

```
! @returns the mode matrix for a certain region.
```

<a id="sym-500391"></a>

## IdentityBlendModel::UpdateBlendModelMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/IdentityBlendModel.h, строка 133 · prototype

```
void IdentityBlendModel::UpdateBlendModelMatrix()
```

[Разбор связанной реализации](symbols-0502.md#sym-501352)

<a id="sym-500392"></a>

## ImageConstraints::ImageConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 35 · prototype

```
ImageConstraints::ImageConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501374)

<a id="sym-500393"></a>

## ImageConstraints::~ImageConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 36 · prototype

```
ImageConstraints::~ImageConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501375)

<a id="sym-500394"></a>

## ImageConstraints::ImageConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 37 · prototype

```
ImageConstraints::ImageConstraints(ImageConstraints && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501376)

<a id="sym-500395"></a>

## ImageConstraints::ImageConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 38 · prototype

```
ImageConstraints::ImageConstraints(const ImageConstraints & other)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500396"></a>

## ImageConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 39 · prototype

```
ImageConstraints & ImageConstraints::operator =(ImageConstraints && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500397"></a>

## ImageConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 40 · prototype

```
ImageConstraints & ImageConstraints::operator =(const ImageConstraints & other)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500398"></a>

## ImageConstraints::SetImageConstraintsData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 43 · prototype

```
void ImageConstraints::SetImageConstraintsData(const std::map<std::string,std::shared_ptr<const ImageConstraintsData<T>>> & imageConstraintsData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501379)

Комментарий исходника

```
! Set Image constraints data
```

<a id="sym-500399"></a>

## ImageConstraints::SetWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 46 · prototype

```
void ImageConstraints::SetWeight(T weight)
```

[Разбор связанной реализации](symbols-0502.md#sym-501378)

Комментарий исходника

```
! Set the weight for image constraints
```

<a id="sym-500400"></a>

## ImageConstraints::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 48 · prototype

```
Cost<T> ImageConstraints::Evaluate(const DiffDataMatrix<T,3,-1> & vertices,std::map<std::string,std::shared_ptr<const ImageConstraintsData<T>>> * debugImageConstraints=nullptr)
```

[Разбор связанной реализации](symbols-0502.md#sym-501380)

<a id="sym-500401"></a>

## ImageConstraints::SetupImageConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ImageConstraints.h, строка 51 · prototype

```
void ImageConstraints::SetupImageConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,VertexConstraints<T,1,1> & flowConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501381)

<a id="sym-500402"></a>

## LinearModel::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearModel.h, строка 18 · function

```
const Eigen::VectorX<T> LinearModel::Evaluate(const Eigen::VectorX<T> & coeffs) const
```

AST · строки 18–21

```
20 Возвращает mean + modes * coeffs
```

<a id="sym-500403"></a>

## LinearVertexModel::LinearVertexModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 28 · prototype

```
LinearVertexModel::LinearVertexModel()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500404"></a>

## LinearVertexModel::LinearVertexModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 29 · function

```
LinearVertexModel::LinearVertexModel(const Eigen::Matrix<T,3,-1> & base,const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & modes)
```

Передаёт управление Create с аргументами base, modes. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Create(base, modes)
```

<a id="sym-500405"></a>

## LinearVertexModel::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 34 · function

```
void LinearVertexModel::Create(const Eigen::Matrix<T,3,-1> & base,const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & modes)
```

AST · строки 34–43

```
36 Записывает в m_base значение base
37 Записывает в m_modes значение modes
38 Вызывает m_modes.conservativeResize(m_modes.rows(), m_modes.cols() + 7)
39 Вызывает m_modes.rightCols(7).setZero()
40 Вызывает SetTranslationModes()
41 Вызывает SetRotationModes(m_base)
42 Вызывает SetScaleMode(m_base)
```

<a id="sym-500406"></a>

## LinearVertexModel::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 45 · function

```
int LinearVertexModel::NumVertices() const
```

AST · строки 45–45

```
45 Возвращает int(m_base.cols())
```

<a id="sym-500407"></a>

## LinearVertexModel::NumTotalModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 46 · function

```
int LinearVertexModel::NumTotalModes() const
```

AST · строки 46–46

```
46 Возвращает int(m_modes.cols())
```

<a id="sym-500408"></a>

## LinearVertexModel::NumPCAModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 47 · function

```
int LinearVertexModel::NumPCAModes() const
```

AST · строки 47–47

```
47 Возвращает std::max<int>(0, NumTotalModes() - 7)
```

<a id="sym-500409"></a>

## LinearVertexModel::EvaluateLinearized

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 49 · function

```
void LinearVertexModel::EvaluateLinearized(const Eigen::VectorX<T> & coeffs,EvaluationMode evaluationMode,Eigen::Matrix<T,3,-1> & output,TaskThreadPool * taskThreadPool=TaskThreadPool::GlobalInstance (false).get ()) const
```

AST · строки 49–53

```
51 Вызывает output.resize(3, m_base.cols())
52 Вызывает ParallelNoAliasGEMV<T>(Eigen::Map<Eigen::VectorX<T>>(output.data(), output.size()), BaseAsVector(), Modes(evaluationMode), coeffs, taskThreadPool)
```

<a id="sym-500410"></a>

## LinearVertexModel::EvaluateLinearized

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 55 · function

```
Eigen::Matrix<T,3,-1> LinearVertexModel::EvaluateLinearized(const Eigen::VectorX<T> & coeffs,EvaluationMode evaluationMode,TaskThreadPool * taskThreadPool=TaskThreadPool::GlobalInstance (false).get ()) const
```

AST · строки 55–60

```
57 Объявляет — Eigen::Matrix<T, 3, -1> output;
58 Вызывает EvaluateLinearized(coeffs, evaluationMode, output, taskThreadPool)
59 Возвращает output
```

<a id="sym-500411"></a>

## LinearVertexModel::EvaluateLinearized

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 70 · function

```
void LinearVertexModel::EvaluateLinearized(const Eigen::VectorX<T> & coeffs,EvaluationMode evaluationMode,LinearVertexModel & output,bool forceCopyModes=false) const
```

AST · строки 70–76

```
72 Вызывает EvaluateLinearized(coeffs, evaluationMode, output.MutableBase())
73 Если (forceCopyModes || output.MutableModes().cols() != m_modes.cols() || output.MutableModes().rows() != m_modes.rows())
74   Записывает в output.MutableModes() значение m_modes
```

<a id="sym-500412"></a>

## LinearVertexModel::SetTranslationModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 78 · function

```
void LinearVertexModel::SetTranslationModes()
```

AST · строки 78–83

```
80 Цикл — for (int vID = 0; vID < int(m_base.cols()); ++vID)
81   Записывает в m_modes.block(3 * vID, NumPCAModes() + 3, 3, 3) значение Eigen::Matrix<T, 3, 3>::Identity()
```

<a id="sym-500413"></a>

## LinearVertexModel::SetRotationModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 85 · function

```
void LinearVertexModel::SetRotationModes(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 85–98

```
87 Объявляет — T* matPtr = (T*)m_modes.data();
88 Объявляет — const T* vertPtr = (const T*)vertices.data();
89 Цикл — for (int vID = 0; vID < int(vertices.cols()); ++vID)
91   Записывает в matPtr[(3 * vID + 0) * NumTotalModes() + NumPCAModes() + 1] значение T(2) * vertPtr[3 * vID + 2]
92   Записывает в matPtr[(3 * vID + 0) * NumTotalModes() + NumPCAModes() + 2] значение - T(2) * vertPtr[3 * vID + 1]
93   Записывает в matPtr[(3 * vID + 1) * NumTotalModes() + NumPCAModes() + 0] значение - T(2) * vertPtr[3 * vID + 2]
94   Записывает в matPtr[(3 * vID + 1) * NumTotalModes() + NumPCAModes() + 2] значение T(2) * vertPtr[3 * vID + 0]
95   Записывает в matPtr[(3 * vID + 2) * NumTotalModes() + NumPCAModes() + 0] значение T(2) * vertPtr[3 * vID + 1]
96   Записывает в matPtr[(3 * vID + 2) * NumTotalModes() + NumPCAModes() + 1] значение - T(2) * vertPtr[3 * vID + 0]
```

<a id="sym-500414"></a>

## LinearVertexModel::SetScaleMode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 100 · function

```
void LinearVertexModel::SetScaleMode(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 100–103

```
102 Записывает в m_modes.block(0, NumTotalModes() - 1, m_modes.rows(), 1) значение Eigen::Map<const Eigen::VectorX<T>>(vertices.data(), vertices.size())
```

<a id="sym-500415"></a>

## LinearVertexModel::Modes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 105 · function

```
Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> LinearVertexModel::Modes(EvaluationMode evaluationMode) const
```

AST · строки 105–112

```
106 Выбор ветви — switch (evaluationMode)
107   Ветка default
108   Ветка EvaluationMode::STATIC
108     Возвращает m_modes.leftCols(NumPCAModes())
109   Ветка EvaluationMode::RIGID
109     Возвращает m_modes.leftCols(NumTotalModes() - 1)
110   Ветка EvaluationMode::RIGID_SCALE
110     Возвращает m_modes
```

<a id="sym-500416"></a>

## LinearVertexModel::Base

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 114 · function

```
const Eigen::Matrix<T,3,-1> & LinearVertexModel::Base() const
```

Границы Ctags · строки 114–114

```
114 Возвращает m_base
```

<a id="sym-500417"></a>

## LinearVertexModel::BaseAsVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 115 · function

```
Eigen::Ref<const Eigen::VectorX<T>> LinearVertexModel::BaseAsVector() const
```

AST · строки 115–115

```
115 Возвращает Eigen::Map<const Eigen::VectorX<T>>(m_base.data(), m_base.size())
```

<a id="sym-500418"></a>

## LinearVertexModel::MutableBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 118 · function

```
Eigen::Matrix<T,3,-1> & LinearVertexModel::MutableBase()
```

Границы Ctags · строки 118–118

```
118 Возвращает m_base
```

<a id="sym-500419"></a>

## LinearVertexModel::MutableModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 121 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & LinearVertexModel::MutableModes()
```

Границы Ctags · строки 121–121

```
121 Возвращает m_modes
```

<a id="sym-500420"></a>

## LinearVertexModel::Translate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 124 · function

```
void LinearVertexModel::Translate(const Eigen::Vector3<T> & translation)
```

AST · строки 124–129

```
126 Обновляет m_base.colwise() операцией += с translation
127 Вызывает SetRotationModes(m_base)
128 Вызывает SetScaleMode(m_base)
```

<a id="sym-500421"></a>

## LinearVertexModel::Resample

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LinearVertexModel.h, строка 132 · function

```
void LinearVertexModel::Resample(const std::vector<int> & newToOldMap)
```

AST · строки 132–143

```
133 Объявляет — const int numNewVertices = int(newToOldMap.size());
134 Объявляет — Eigen::Matrix<T, 3, -1> subsampledBase(3, numNewVertices);
135 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> subsampledModes(3 * numNewVertices, m_modes.cols());
136 Цикл — for (size_t newId = 0; newId < newToOldMap.size(); ++newId)
137   Объявляет — int oldId = newToOldMap[newId];
138   Записывает в subsampledBase.col(newId) значение m_base.col(oldId)
139   Записывает в subsampledModes.block(3 * newId, 0, 3, m_modes.cols()) значение m_modes.block(3 * oldId, 0, 3, m_modes.cols())
141 Записывает в m_base значение subsampledBase
142 Записывает в m_modes значение subsampledModes
```

<a id="sym-500422"></a>

## LipClosureConstraintsData::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 25 · function

```
void LipClosureConstraintsData::Clear()
```

AST · строки 25–31

```
27 Вызывает srcIDs.clear()
28 Вызывает targetBCs.clear()
29 Вызывает normals.clear()
30 Вызывает weights.clear()
```

<a id="sym-500423"></a>

## LipClosureConstraintsData::NumConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 33 · function

```
int LipClosureConstraintsData::NumConstraints() const
```

AST · строки 33–33

```
33 Возвращает static_cast<int>(srcIDs.size())
```

<a id="sym-500424"></a>

## LipClosureConstraints::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 43 · function

```
const char * LipClosureConstraints::ConfigName()
```

AST · строки 43–43

```
43 Возвращает "Lip Closure Constraints"
```

<a id="sym-500425"></a>

## LipClosureConstraints::LipClosureConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 46 · prototype

```
LipClosureConstraints::LipClosureConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501412)

<a id="sym-500426"></a>

## LipClosureConstraints::~LipClosureConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 47 · prototype

```
LipClosureConstraints::~LipClosureConstraints()
```

[Разбор связанной реализации](symbols-0502.md#sym-501413)

<a id="sym-500427"></a>

## LipClosureConstraints::LipClosureConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 48 · prototype

```
LipClosureConstraints::LipClosureConstraints(LipClosureConstraints &&)
```

[Разбор связанной реализации](symbols-0502.md#sym-501414)

<a id="sym-500428"></a>

## LipClosureConstraints::LipClosureConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 49 · prototype

```
LipClosureConstraints::LipClosureConstraints(LipClosureConstraints &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500429"></a>

## LipClosureConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 50 · prototype

```
LipClosureConstraints & LipClosureConstraints::operator =(LipClosureConstraints &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-500430"></a>

## LipClosureConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 51 · prototype

```
LipClosureConstraints & LipClosureConstraints::operator =(const LipClosureConstraints &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500431"></a>

## LipClosureConstraints::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 54 · prototype

```
void LipClosureConstraints::SetTopology(const Mesh<T> & mesh,const std::vector<int> & upperLipMask,const std::vector<std::vector<int>> & upperContourLines,const std::vector<int> & lowerLipMask,const std::vector<std::vector<int>> & lowerContourLines,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0502.md#sym-501419)

Комментарий исходника

```
! Set the topology with mask for lower and upper lips
```

<a id="sym-500432"></a>

## LipClosureConstraints::SetLipClosure

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 62 · prototype

```
void LipClosureConstraints::SetLipClosure(const LipClosure3D<T> & lipClosure3D)
```

[Разбор связанной реализации](symbols-0502.md#sym-501420)

Комментарий исходника

```
! Set the lip closure data (i.e. determine lip closure from landmarks)
```

<a id="sym-500433"></a>

## LipClosureConstraints::ResetLipClosure

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 65 · prototype

```
void LipClosureConstraints::ResetLipClosure()
```

[Разбор связанной реализации](symbols-0502.md#sym-501421)

Комментарий исходника

```
! Reset the lip closure data
```

<a id="sym-500434"></a>

## LipClosureConstraints::ValidLipClosure

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 68 · prototype

```
bool LipClosureConstraints::ValidLipClosure() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501422)

Комментарий исходника

```
! @returns True if the lip closure constraint can be calculated using lip closure landmarks
```

<a id="sym-500435"></a>

## LipClosureConstraints::CalculateLipClosureData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 71 · prototype

```
void LipClosureConstraints::CalculateLipClosureData(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,const Eigen::Transform<T,3,Eigen::Affine> & toCamerasTransform,bool useLandmarks,const Eigen::Transform<T,3,Eigen::Affine> & toFaceTransform,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0502.md#sym-501423)

Комментарий исходника

```
! Calculate lip closure constraints.
```

<a id="sym-500436"></a>

## LipClosureConstraints::EvaluateLipClosure

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 79 · prototype

```
void LipClosureConstraints::EvaluateLipClosure(const Eigen::Matrix<T,3,-1> & vertices,VertexConstraints<T,3,1> & lipClosureVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501434)

Комментарий исходника

```
! Evaluate simple lip closure constraints.
```

<a id="sym-500437"></a>

## LipClosureConstraints::EvaluateLipClosure

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 80 · prototype

```
void LipClosureConstraints::EvaluateLipClosure(const Eigen::Matrix<T,3,-1> & vertices,VertexConstraints<T,3,4> & lipClosureVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501435)

<a id="sym-500438"></a>

## LipClosureConstraints::GetLipClosureData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 83 · prototype

```
void LipClosureConstraints::GetLipClosureData(LipClosureConstraintsData<T> & lipClosureConstraintsData) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501436)

Комментарий исходника

```
! Retrieve current closure
```

<a id="sym-500439"></a>

## LipClosureConstraints::Config

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 85 · prototype

```
Configuration & LipClosureConstraints::Config()
```

[Разбор связанной реализации](symbols-0502.md#sym-501416)

<a id="sym-500440"></a>

## LipClosureConstraints::Config

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LipClosureConstraints.h, строка 86 · prototype

```
const Configuration & LipClosureConstraints::Config() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501417)

<a id="sym-500441"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/LoadNeckFalloffMasks.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0502.md#sym-501437)

<a id="sym-500442"></a>

## MeshContourPoint::FindContourChange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshContourPoint.h, строка 21 · prototype

```
MeshContourPoint MeshContourPoint::FindContourChange(const std::vector<int> & vIDs,const Eigen::Ref<const Eigen::Matrix<T,3,-1>> & vertices,const Eigen::Matrix<T,3,-1> & normals,const Camera<T> & camera)
```

Комментарий исходника

```
Finds the position where the contour line switches from front facing to back facing i.e. it finds where the actual contour is on the mesh.
The search is from start to end and it will return the first switch.
```

<a id="sym-500443"></a>

## MeshContourPoint::FindContourChanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshContourPoint.h, строка 31 · prototype

```
std::vector<MeshContourPoint> MeshContourPoint::FindContourChanges(const std::vector<std::vector<int>> & multiple_vIDs,const Eigen::Ref<const Eigen::Matrix<T,3,-1>> & vertices,const Eigen::Matrix<T,3,-1> & normals,const Camera<T> & camera)
```

Комментарий исходника

```
Finds multiple contour points.
@see FindContourChange()
```

<a id="sym-500444"></a>

## MeshContourPoint::FindContourChangesAndOcclusions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshContourPoint.h, строка 40 · prototype

```
std::pair<std::vector<MeshContourPoint>,std::vector<MeshContourPoint>> MeshContourPoint::FindContourChangesAndOcclusions(const std::vector<std::vector<int>> & vIDsForContourA,const std::vector<std::vector<int>> & vIDsForContourB,const Eigen::Ref<const Eigen::Matrix<T,3,-1>> & vertices,const Eigen::Matrix<T,3,-1> & normals,const Camera<T> & camera)
```

Комментарий исходника

```
Finds multiple contour points and occlusions.
@see FindContourChange()
```

<a id="sym-500445"></a>

## MeshContourPoint::UpdateContourBasedOnOcclusions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshContourPoint.h, строка 59 · prototype

```
void MeshContourPoint::UpdateContourBasedOnOcclusions(std::vector<MeshContourPoint> & contourA,const std::vector<MeshContourPoint> & contourB)
```

Комментарий исходника

```
Determines for each contour point whether it is occluded by the other contour.
Algorithm:
- search for closest point on curve of contourB
- check whether the contour is occluded by checking the location relative to the curve and the depth
Known issue: in many cases the lips self intersect (even in neutral) and in that case one lip contour
is set as occluded and the other is not (based on depth), though it would be correct if both are set
as occluded.
TODO: to determine if a point is truly occluded we could search along a contour line and find the point
where the line is not occluded anymore and compare the depth there.
```

<a id="sym-500446"></a>

## MeshLandmarks::MeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 31 · prototype

```
MeshLandmarks::MeshLandmarks()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500447"></a>

## MeshLandmarks::DeserializeJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 34 · prototype

```
bool MeshLandmarks::DeserializeJson(const JsonElement & json,const Mesh<T> & mesh,const std::string & meshName=DEFAULT_MESH_NAME)
```

[Разбор связанной реализации](symbols-0502.md#sym-501447)

Комментарий исходника

```
! loads all landmarks and curves from stream that are part of mesh @p meshName.
```

<a id="sym-500448"></a>

## MeshLandmarks::DeserializeJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 37 · prototype

```
bool MeshLandmarks::DeserializeJson(const std::string & data,const Mesh<T> & mesh,const std::string & meshName=DEFAULT_MESH_NAME)
```

[Разбор связанной реализации](symbols-0502.md#sym-501446)

Комментарий исходника

```
! loads all landmarks and curves from stream that are part of mesh @p meshName.
```

<a id="sym-500449"></a>

## MeshLandmarks::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 40 · prototype

```
bool MeshLandmarks::Load(const std::string & filename,const Mesh<T> & mesh,const std::string & meshName=DEFAULT_MESH_NAME)
```

[Разбор связанной реализации](symbols-0502.md#sym-501449)

Комментарий исходника

```
! loads all landmarks and curves from file @p filename that are pare of mesh @p meshName.
```

<a id="sym-500450"></a>

## MeshLandmarks::Save

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 43 · prototype

```
void MeshLandmarks::Save(const std::string & filename,const std::string & meshName="") const
```

[Разбор связанной реализации](symbols-0502.md#sym-501451)

Комментарий исходника

```
! Saves the mesh landmarks to a JSON file
```

<a id="sym-500451"></a>

## MeshLandmarks::Append

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 46 · prototype

```
void MeshLandmarks::Append(const std::string & filename,const std::string & meshName="") const
```

[Разбор связанной реализации](symbols-0502.md#sym-501452)

Комментарий исходника

```
! Appends the mesh landmarks to a JSON file
```

<a id="sym-500452"></a>

## MeshLandmarks::SerializeJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 48 · prototype

```
std::string MeshLandmarks::SerializeJson(std::string & previousData,const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501450)

<a id="sym-500453"></a>

## MeshLandmarks::LandmarksBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 50 · function

```
const std::map<std::string,BarycentricCoordinates<T>> & MeshLandmarks::LandmarksBarycentricCoordinates() const
```

Границы Ctags · строки 50–53

```
52 Возвращает m_meshLandmarksBarycentricCoordinates
```

<a id="sym-500454"></a>

## MeshLandmarks::HasLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 55 · function

```
bool MeshLandmarks::HasLandmark(const std::string & name) const
```

AST · строки 55–58

```
57 Возвращает m_meshLandmarksBarycentricCoordinates.find(name) != m_meshLandmarksBarycentricCoordinates.end()
```

<a id="sym-500455"></a>

## MeshLandmarks::MeshCurvesBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 60 · function

```
const std::map<std::string,std::vector<BarycentricCoordinates<T>>> & MeshLandmarks::MeshCurvesBarycentricCoordinates() const
```

Границы Ctags · строки 60–63

```
62 Возвращает m_meshCurvesBarycentricCoordinates
```

<a id="sym-500456"></a>

## MeshLandmarks::HasCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 65 · function

```
bool MeshLandmarks::HasCurve(const std::string & name) const
```

AST · строки 65–68

```
67 Возвращает m_meshCurvesBarycentricCoordinates.find(name) != m_meshCurvesBarycentricCoordinates.end()
```

<a id="sym-500457"></a>

## MeshLandmarks::InnerLowerLipContourLines

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 70 · function

```
const std::vector<std::vector<int>> & MeshLandmarks::InnerLowerLipContourLines() const
```

Границы Ctags · строки 70–70

```
70 Возвращает m_innerLowerLipContourLines
```

<a id="sym-500458"></a>

## MeshLandmarks::InnerUpperLipContourLines

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 71 · function

```
const std::vector<std::vector<int>> & MeshLandmarks::InnerUpperLipContourLines() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_innerUpperLipContourLines
```

<a id="sym-500459"></a>

## MeshLandmarks::Contours

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 73 · function

```
const std::map<std::string,std::vector<std::vector<int>>> & MeshLandmarks::Contours() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_contours
```

<a id="sym-500460"></a>

## MeshLandmarks::HasContour

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 75 · function

```
bool MeshLandmarks::HasContour(const std::string & name) const
```

AST · строки 75–78

```
77 Возвращает m_contours.find(name) != m_contours.end()
```

<a id="sym-500461"></a>

## MeshLandmarks::Contour

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 84 · function

```
const std::vector<std::vector<int>> & MeshLandmarks::Contour(const std::string & name)
```

Границы Ctags · строки 84–84

```
84 Возвращает m_contours.find(name)->second
```

<a id="sym-500462"></a>

## MeshLandmarks::AddLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 86 · function

```
void MeshLandmarks::AddLandmark(const std::string & name,const BarycentricCoordinates<T> & landmark)
```

AST · строки 86–86

```
86 Записывает в m_meshLandmarksBarycentricCoordinates[name] значение landmark
```

<a id="sym-500463"></a>

## MeshLandmarks::AddCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 88 · function

```
void MeshLandmarks::AddCurve(const std::string & name,const std::vector<BarycentricCoordinates<T>> & curve)
```

AST · строки 88–88

```
88 Записывает в m_meshCurvesBarycentricCoordinates[name] значение curve
```

<a id="sym-500464"></a>

## MeshLandmarks::MergeCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 90 · prototype

```
void MeshLandmarks::MergeCurves(const std::vector<std::string> & curveNames,const std::string & newCurveName,bool removePreviousCurves)
```

[Разбор связанной реализации](symbols-0502.md#sym-501453)

<a id="sym-500465"></a>

## MeshLandmarks::GetAllVertexIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 93 · prototype

```
std::set<int> MeshLandmarks::GetAllVertexIndices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501461)

Комментарий исходника

```
! get all the vertices that are used by landmarks, mesh curves, and contour lines.
```

<a id="sym-500466"></a>

## MeshLandmarks::Remap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 96 · prototype

```
bool MeshLandmarks::Remap(const std::map<int,int> & oldIndexToNewIndex)
```

[Разбор связанной реализации](symbols-0502.md#sym-501462)

Комментарий исходника

```
! remap the mesh landmarks. @returns True if mapping was successful, false if the map does not map all of the vertex IDs.
```

<a id="sym-500467"></a>

## MeshLandmarks::IsLoop

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 99 · prototype

```
bool MeshLandmarks::IsLoop(const std::string & curveName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501464)

Комментарий исходника

```
! @returns True if the curve is a loop.
```

<a id="sym-500468"></a>

## MeshLandmarks::SortCurveUsingMeshTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 102 · prototype

```
std::pair<Eigen::VectorXi,bool> MeshLandmarks::SortCurveUsingMeshTopology(const Mesh<T> & mesh,const Eigen::VectorXi & curve,const std::string & name,bool sortRightToLeft)
```

Комментарий исходника

```
! sort a @p curve of unordered points to be sorted based on the mesh edges and optionally sorting it right to left.
```

<a id="sym-500469"></a>

## MeshLandmarks::CalculateContourLines

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/MeshLandmarks.h, строка 111 · prototype

```
std::vector<std::vector<int>> MeshLandmarks::CalculateContourLines(const Eigen::VectorXi & region,const Eigen::VectorXi & curve,const Mesh<T> & mesh,const std::string & name)
```

[Разбор связанной реализации](symbols-0502.md#sym-501454)

Комментарий исходника

```
Calculates the contour lines by walking along the edge loops that are orthogonal to the @p curve line.
The resulting contour lines are sorted from front to back on the face.
```

<a id="sym-500470"></a>

## NeckSeamSnapConfig::NeckSeamSnapConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 19 · prototype

```
NeckSeamSnapConfig::NeckSeamSnapConfig()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500471"></a>

## NeckSeamSnapConfig::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 28 · prototype

```
bool NeckSeamSnapConfig::Init(const std::string neckSeamPath,const RigGeometry<T> & rigGeometry)
```

Комментарий исходника

```
initialise the neck seam snap config from neckSeamPath json file, for the supplied (head) rigGeometry.
This handles the case that there are 8 head lods and only 4 body lods; the neck seam vertices for the 'odd' head lods match exactly. Returns true if loaded successfully, false if not.
@param[in] neckSeamPath: filename of json file containing the neck seam vertex indices for the head rig at each lod
@param[in] rigGeometry: the rig geometry for the head rig
@returns true if successfully loaded, false otherwise
```

<a id="sym-500472"></a>

## NeckSeamSnapConfig::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 31 · prototype

```
bool NeckSeamSnapConfig::ReadJson(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0502.md#sym-501467)

Комментарий исходника

```
! Read data from json element
```

<a id="sym-500473"></a>

## NeckSeamSnapConfig::WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 34 · prototype

```
void NeckSeamSnapConfig::WriteJson(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501468)

Комментарий исходника

```
! Write the NeckSeamSnapConfig to Json
```

<a id="sym-500474"></a>

## NeckSeamSnapConfig::IsValidForCombinedBodyAndFaceRigs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 40 · prototype

```
bool NeckSeamSnapConfig::IsValidForCombinedBodyAndFaceRigs(const RigGeometry<T> & combinedBodyRigGeometry,const RigGeometry<T> & faceRigGeometry) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501466)

Комментарий исходника

```
Check if the neck seam snap config is valid for the supplied combined body and face rigs. Returns true if it is valid, false if not. Checks that the map
keys match the head mesh names for all lods, and that the vertex indices for the snap config are in range, and that all lods of the body are included
```

<a id="sym-500475"></a>

## NeckSeamSnapConfig::GetLodNeckSeamSnapConfigs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/NeckSeamSnapConfig.h, строка 47 · prototype

```
const std::map<std::string,std::pair<int,SnapConfig<T>>> & NeckSeamSnapConfig::GetLodNeckSeamSnapConfigs() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501469)

Комментарий исходника

```
Get the map of mesh seam snap configs for each head mesh from combined body mesh to  head mesh for each lod.
Returns a map of (head) mesh name at each lod to the corresponding SnapConfig which maps between src vertex indices 
(on the combined body) to target vertex indices (on the head). The int in each pair is the body lod which corresponds to the current head mesh name
```

<a id="sym-500476"></a>

## PCAFaceFitting::Cache::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 62 · function

```
void PCAFaceFitting::Cache::Clear()
```

AST · строки 62–75

```
64 Вызывает point2SurfaceVertexConstraints.Clear()
65 Вызывает point2PointVertexConstraints.Clear()
66 Вызывает landmarksVertexConstraints.Clear()
67 Вызывает curvesVertexConstraints.Clear()
68 Вызывает contourVertexConstraints.Clear()
69 Вызывает eyeLeftCurvesVertexConstraints.Clear()
70 Вызывает eyeRightCurvesVertexConstraints.Clear()
71 Вызывает teethVertexConstraints.Clear()
72 Вызывает flowVertexConstraints.Clear()
73 Вызывает imageVertexConstraints.Clear()
74 Вызывает lipClosureVertexConstraints.Clear()
```

<a id="sym-500477"></a>

## PCAFaceFitting::~PCAFaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 91 · prototype

```
PCAFaceFitting::~PCAFaceFitting()
```

[Разбор связанной реализации](symbols-0502.md#sym-501487)

<a id="sym-500478"></a>

## PCAFaceFitting::PCAFaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 92 · prototype

```
PCAFaceFitting::PCAFaceFitting()
```

[Разбор связанной реализации](symbols-0502.md#sym-501486)

<a id="sym-500479"></a>

## PCAFaceFitting::LoadPCARig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 98 · prototype

```
bool PCAFaceFitting::LoadPCARig(const std::string & pcaFilename)
```

[Разбор связанной реализации](symbols-0502.md#sym-501488)

Комментарий исходника

```
Load the PCA rig from (DNA) file pcaFilename
@pre must have loaded the tracking rig before loading the PCA rig
```

<a id="sym-500480"></a>

## PCAFaceFitting::LoadPCARig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 104 · prototype

```
bool PCAFaceFitting::LoadPCARig(dna::Reader * dnaStream)
```

[Разбор связанной реализации](symbols-0502.md#sym-501489)

Комментарий исходника

```
Load the PCA rig from (DNA) Reader dnaStream
@pre must have loaded the tracking rig before loading the PCA rig
```

<a id="sym-500481"></a>

## PCAFaceFitting::SavePCARig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 106 · prototype

```
bool PCAFaceFitting::SavePCARig(dna::Writer * dnaStream) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501490)

<a id="sym-500482"></a>

## PCAFaceFitting::SavePCARigAsNpy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 107 · prototype

```
void PCAFaceFitting::SavePCARigAsNpy(const std::string & filename) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501491)

<a id="sym-500483"></a>

## PCAFaceFitting::GetPCARig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 110 · function

```
const rt::PCARig & PCAFaceFitting::GetPCARig() const
```

Границы Ctags · строки 110–110

```
110 Возвращает m_pcaRig
```

<a id="sym-500484"></a>

## PCAFaceFitting::PCARigToMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 113 · function

```
Affine<float,3,3> PCAFaceFitting::PCARigToMesh() const
```

Возвращает результат m_pcaRig.ToOriginalPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает m_pcaRig.ToOriginalPosition()
```

<a id="sym-500485"></a>

## PCAFaceFitting::FitPCAData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 116 · prototype

```
void PCAFaceFitting::FitPCAData(const Mesh<float> & topology,std::vector<DepthmapConstraints> & vectorOfDepthmapConstraints,ICPConstraints<float> * icpConstraints,LandmarkConstraints2D<float> * landmarkConstraints,const std::vector<FlowConstraints<float> * > & vectorOfFlowConstraints,ImageConstraints<float> * imageConstraints,LipClosureConstraints<float> * lipClosureConstraints,Affine<float,3,3> & rigidMotion,Eigen::VectorX<float> & pcaCoeffs,const std::vector<Eigen::VectorX<float>> & pcaCoeffsPrevFrames,const Settings & settings,std::vector<State> & states) const
```

Комментарий исходника

```
! Fits the PCA model.
```

<a id="sym-500486"></a>

## PCAFaceFitting::FitPCADataNeck

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 130 · prototype

```
void PCAFaceFitting::FitPCADataNeck(const Mesh<float> & topology,std::vector<DepthmapConstraints> & vectorOfDepthmapConstraints,ICPConstraints<float> * icpConstraints,const std::vector<FlowConstraints<float> * > & vectorOfFlowConstraints,ImageConstraints<float> * imageConstraints,Affine<float,3,3> & rigidMotion,Eigen::Matrix3Xf faceVertices,Eigen::VectorX<float> & pcaCoeffsNeck,const std::vector<Eigen::VectorX<float>> & pcaCoeffsPrevFrames,const Settings & settings,std::vector<State> & states) const
```

Комментарий исходника

```
! Fits the PCA model for neck.
```

<a id="sym-500487"></a>

## PCAFaceFitting::LoadFaceMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 142 · prototype

```
void PCAFaceFitting::LoadFaceMeshLandmarks(const MeshLandmarks<float> & faceMeshLandmarks)
```

[Разбор связанной реализации](symbols-0502.md#sym-501495)

<a id="sym-500488"></a>

## PCAFaceFitting::LoadEyeLeftMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 143 · prototype

```
void PCAFaceFitting::LoadEyeLeftMeshLandmarks(const MeshLandmarks<float> & eyeLeftMeshLandmarks)
```

[Разбор связанной реализации](symbols-0502.md#sym-501496)

<a id="sym-500489"></a>

## PCAFaceFitting::LoadEyeRightMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 144 · prototype

```
void PCAFaceFitting::LoadEyeRightMeshLandmarks(const MeshLandmarks<float> & eyeRightMeshLandmarks)
```

[Разбор связанной реализации](symbols-0502.md#sym-501497)

<a id="sym-500490"></a>

## PCAFaceFitting::LoadTeethMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 145 · prototype

```
void PCAFaceFitting::LoadTeethMeshLandmarks(const MeshLandmarks<float> & teethMeshLandmarks)
```

[Разбор связанной реализации](symbols-0502.md#sym-501498)

<a id="sym-500491"></a>

## PCAFaceFitting::UpdateSubsampled

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PCAFaceFitting.h, строка 148 · prototype

```
void PCAFaceFitting::UpdateSubsampled()
```

[Разбор связанной реализации](symbols-0502.md#sym-501492)

<a id="sym-500492"></a>

## PatchBlendModel::PatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 31 · prototype

```
PatchBlendModel::PatchBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501549)

<a id="sym-500493"></a>

## PatchBlendModel::PatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 32 · prototype

```
PatchBlendModel::PatchBlendModel(const std::shared_ptr<TaskThreadPool> & threadPool)
```

[Разбор связанной реализации](symbols-0502.md#sym-501550)

<a id="sym-500494"></a>

## PatchBlendModel::~PatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 33 · prototype

```
PatchBlendModel::~PatchBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501551)

<a id="sym-500495"></a>

## PatchBlendModel::PatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 34 · prototype

```
PatchBlendModel::PatchBlendModel(PatchBlendModel &&)
```

[Разбор связанной реализации](symbols-0502.md#sym-501552)

<a id="sym-500496"></a>

## PatchBlendModel::PatchBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 35 · prototype

```
PatchBlendModel::PatchBlendModel(const PatchBlendModel &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500497"></a>

## PatchBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 36 · prototype

```
PatchBlendModel & PatchBlendModel::operator =(PatchBlendModel &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-500498"></a>

## PatchBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 37 · prototype

```
PatchBlendModel & PatchBlendModel::operator =(const PatchBlendModel &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500499"></a>

## PatchBlendModel::Reduce

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 39 · prototype

```
std::shared_ptr<PatchBlendModel> PatchBlendModel::Reduce(const std::vector<int> & vertexIds) const
```

Реализация для этой записи пока не установлена.

<a id="sym-500500"></a>

## PatchBlendModel::EvaluateVerticesAndConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 41 · prototype

```
std::pair<DiffDataMatrix<T,3,-1>,Cost<T>> PatchBlendModel::EvaluateVerticesAndConstraints(Context<T> * context,OptimizationState & state,T modelRegularization,T patchSmoothness) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501557)

<a id="sym-500501"></a>

## PatchBlendModel::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 44 · prototype

```
void PatchBlendModel::LoadModel(const std::string & identityModelFileOrData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501568)

Комментарий исходника

```
! Load the patch model from filename or data as Json string
```

<a id="sym-500502"></a>

## PatchBlendModel::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 47 · prototype

```
void PatchBlendModel::LoadModelBinary(const std::string & filename)
```

[Разбор связанной реализации](symbols-0502.md#sym-501567)

Комментарий исходника

```
! Load the patch model from binary file (by first loading an IdentityBlendModel)
```

<a id="sym-500503"></a>

## PatchBlendModel::LoadFromIdentityModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 50 · prototype

```
void PatchBlendModel::LoadFromIdentityModel(const std::shared_ptr<const IdentityBlendModel<T>> & identityModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501566)

Комментарий исходника

```
! Load the patch model from identity model
```

<a id="sym-500504"></a>

## PatchBlendModel::LoadFromIdentityModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 53 · prototype

```
void PatchBlendModel::LoadFromIdentityModel(const std::shared_ptr<const IdentityBlendModel<T,-1>> & identityModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501565)

Комментарий исходника

```
! Load the patch model from identity model
```

<a id="sym-500505"></a>

## PatchBlendModel::PatchCenterOfGravity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 56 · prototype

```
Eigen::Vector3<T> PatchBlendModel::PatchCenterOfGravity(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501572)

Комментарий исходника

```
! Get patch center of gravity for specified patch id
```

<a id="sym-500506"></a>

## PatchBlendModel::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 59 · prototype

```
int PatchBlendModel::NumVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501571)

Комментарий исходника

```
! @returns the number of vertices
```

<a id="sym-500507"></a>

## PatchBlendModel::NumPatches

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 62 · prototype

```
int PatchBlendModel::NumPatches() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501569)

Комментарий исходника

```
! @returns the number of patches
```

<a id="sym-500508"></a>

## PatchBlendModel::NumPcaModesForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 65 · prototype

```
int PatchBlendModel::NumPcaModesForPatch(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501562)

Комментарий исходника

```
! Get number of modes for patch at specified patch id
```

<a id="sym-500509"></a>

## PatchBlendModel::NumVerticesForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 68 · prototype

```
int PatchBlendModel::NumVerticesForPatch(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501570)

Комментарий исходника

```
! Get number of vertices for patch
```

<a id="sym-500510"></a>

## PatchBlendModel::PatchNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 71 · function

```
const std::vector<std::string> & PatchBlendModel::PatchNames() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_patchNames
```

<a id="sym-500511"></a>

## PatchBlendModel::PatchName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 74 · prototype

```
const std::string & PatchBlendModel::PatchName(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501554)

Комментарий исходника

```
! Get the name for patch @p id
```

<a id="sym-500512"></a>

## PatchBlendModel::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 77 · prototype

```
Eigen::Matrix<T,3,-1> PatchBlendModel::DeformedVertices(const State & state,const Eigen::VectorX<T> & vertexDeltaScale=Eigen::VectorX<T> (0)) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501578)

Комментарий исходника

```
! @returns the deformed vertex positions
```

<a id="sym-500513"></a>

## PatchBlendModel::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 80 · prototype

```
Eigen::Matrix<T,3,-1> PatchBlendModel::DeformedVertices(OptimizationState & state,bool updateModes=false) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501580)

Комментарий исходника

```
! @returns the deformed vertex positions
```

<a id="sym-500514"></a>

## PatchBlendModel::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 83 · prototype

```
State PatchBlendModel::CreateState() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501555)

Комментарий исходника

```
! Create a new state
```

<a id="sym-500515"></a>

## PatchBlendModel::CreateOptimizationState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 86 · prototype

```
OptimizationState PatchBlendModel::CreateOptimizationState() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501556)

Комментарий исходника

```
! Create a new optimization state
```

<a id="sym-500516"></a>

## PatchBlendModel::BlendMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 89 · prototype

```
const std::vector<std::vector<std::tuple<int,int,T>>> & PatchBlendModel::BlendMatrix() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501575)

Комментарий исходника

```
! @return the blend matrix
```

<a id="sym-500517"></a>

## PatchBlendModel::BaseVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 92 · prototype

```
const Eigen::Matrix<T,3,-1> & PatchBlendModel::BaseVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501573)

Комментарий исходника

```
! @returns the base vertex positions
```

<a id="sym-500518"></a>

## PatchBlendModel::PatchModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 95 · prototype

```
const std::vector<rt::LinearVertexModel<T>> & PatchBlendModel::PatchModels() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501576)

Комментарий исходника

```
! get the base region models
```

<a id="sym-500519"></a>

## PatchBlendModel::EstimateRotationAndScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 98 · prototype

```
std::pair<Eigen::Quaternion<T>,T> PatchBlendModel::EstimateRotationAndScale(int vertex,const State & state) const
```

Комментарий исходника

```
! estimate the approximation rotation and scale for vertex @p vID based on state @p state (estimates the transform as weighted sum)
```

<a id="sym-500520"></a>

## PatchBlendModel::UpdateBaseVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 101 · prototype

```
void PatchBlendModel::UpdateBaseVertices()
```

[Разбор связанной реализации](symbols-0502.md#sym-501574)

<a id="sym-500521"></a>

## PatchBlendModel::UpdateRegionModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 102 · prototype

```
void PatchBlendModel::UpdateRegionModels(OptimizationState & state,bool withModes) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501581)

<a id="sym-500522"></a>

## PatchBlendModel::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 104 · prototype

```
DiffDataMatrix<T,3,-1> PatchBlendModel::EvaluateVertices(OptimizationState & state,const DiffData<T> & values) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501561)

<a id="sym-500523"></a>

## PatchBlendModel::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 105 · prototype

```
DiffData<T> PatchBlendModel::EvaluateRegularization(OptimizationState & state,const DiffData<T> & values) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501563)

<a id="sym-500524"></a>

## PatchBlendModel::EvaluatePatchSmoothness

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 106 · prototype

```
DiffData<T> PatchBlendModel::EvaluatePatchSmoothness(OptimizationState & state,const DiffData<T> & values) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501564)

<a id="sym-500525"></a>

## PatchBlendModel::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 133 · prototype

```
PatchBlendModel::State::State()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500526"></a>

## PatchBlendModel::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 134 · prototype

```
PatchBlendModel::State::State(int numPatches)
```

Реализация для этой записи пока не установлена.

<a id="sym-500527"></a>

## PatchBlendModel::State::~State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 135 · prototype

```
PatchBlendModel::State::~State()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500528"></a>

## PatchBlendModel::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 136 · prototype

```
PatchBlendModel::State::State(const State &)
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500529"></a>

## PatchBlendModel::State::State

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 137 · prototype

```
PatchBlendModel::State::State(State &&)
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500530"></a>

## PatchBlendModel::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 138 · prototype

```
State & PatchBlendModel::State::operator =(const State &)
```

Явное объявление · строки 138–138

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500531"></a>

## PatchBlendModel::State::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 139 · prototype

```
State & PatchBlendModel::State::operator =(State &&)
```

Явное объявление · строки 139–139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500532"></a>

## PatchBlendModel::State::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 141 · prototype

```
void PatchBlendModel::State::Reset(const PatchBlendModel<T> & patchBlendModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501500)

<a id="sym-500533"></a>

## PatchBlendModel::State::NumPatches

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 142 · function

```
int PatchBlendModel::State::NumPatches() const
```

AST · строки 142–142

```
142 Возвращает (int)regionScales.size()
```

<a id="sym-500534"></a>

## PatchBlendModel::State::CopyTransforms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 144 · prototype

```
void PatchBlendModel::State::CopyTransforms(const State & other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501501)

<a id="sym-500535"></a>

## PatchBlendModel::State::CopyPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 145 · prototype

```
void PatchBlendModel::State::CopyPcaWeights(const State & other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501502)

<a id="sym-500536"></a>

## PatchBlendModel::State::SetPatchScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 147 · function

```
void PatchBlendModel::State::SetPatchScale(int id,T scale)
```

AST · строки 147–147

```
147 Записывает в regionScales[id] значение scale
```

<a id="sym-500537"></a>

## PatchBlendModel::State::PatchScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 148 · function

```
T PatchBlendModel::State::PatchScale(int id) const
```

Возвращает результат индексирования regionScales значением id. Проверка допустимости индекса внутри оператора [] зависит от типа regionScales.

AST · строки 148–148

```
148 Возвращает regionScales[id]
```

<a id="sym-500538"></a>

## PatchBlendModel::State::PatchScales

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 149 · function

```
const std::vector<T> & PatchBlendModel::State::PatchScales() const
```

Границы Ctags · строки 149–149

```
149 Возвращает regionScales
```

<a id="sym-500539"></a>

## PatchBlendModel::State::SetPatchTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 151 · function

```
void PatchBlendModel::State::SetPatchTranslation(int id,const Eigen::Vector3<T> & t)
```

AST · строки 151–151

```
151 Записывает в regionTranslations[id] значение t
```

<a id="sym-500540"></a>

## PatchBlendModel::State::PatchTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 152 · function

```
Eigen::Vector3<T> PatchBlendModel::State::PatchTranslation(int id) const
```

Возвращает результат индексирования regionTranslations значением id. Проверка допустимости индекса внутри оператора [] зависит от типа regionTranslations.

AST · строки 152–152

```
152 Возвращает regionTranslations[id]
```

<a id="sym-500541"></a>

## PatchBlendModel::State::SetPatchRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 154 · function

```
void PatchBlendModel::State::SetPatchRotation(int id,const Eigen::Quaternion<T> & q)
```

AST · строки 154–154

```
154 Записывает в regionRotations[id] значение q
```

<a id="sym-500542"></a>

## PatchBlendModel::State::PatchRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 155 · function

```
Eigen::Quaternion<T> PatchBlendModel::State::PatchRotation(int id) const
```

Возвращает результат индексирования regionRotations значением id. Проверка допустимости индекса внутри оператора [] зависит от типа regionRotations.

AST · строки 155–155

```
155 Возвращает regionRotations[id]
```

<a id="sym-500543"></a>

## PatchBlendModel::State::SetPatchRotationEulerDegrees

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 157 · function

```
void PatchBlendModel::State::SetPatchRotationEulerDegrees(int id,const Eigen::Vector<T,3> & eulerXYZ)
```

AST · строки 157–157

```
157 Записывает в regionRotations[id] значение Eigen::Quaternion<T>(EulerXYZ<T>(eulerXYZ * degree2radScale<T>())).normalized()
```

<a id="sym-500544"></a>

## PatchBlendModel::State::PatchRotationEulerDegrees

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 158 · function

```
Eigen::Vector<T,3> PatchBlendModel::State::PatchRotationEulerDegrees(int id) const
```

AST · строки 158–158

```
158 Возвращает RotationMatrixToEulerXYZ<T>(regionRotations[id].toRotationMatrix()) * rad2degreeScale<T>()
```

<a id="sym-500545"></a>

## PatchBlendModel::State::SetPatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 160 · function

```
void PatchBlendModel::State::SetPatchPcaWeights(int id,const Eigen::VectorX<T> & w)
```

AST · строки 160–160

```
160 Записывает в regionPcaWeights[id] значение w
```

<a id="sym-500546"></a>

## PatchBlendModel::State::PatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 161 · function

```
const Eigen::VectorX<T> & PatchBlendModel::State::PatchPcaWeights(int id) const
```

Возвращает результат индексирования regionPcaWeights значением id. Проверка допустимости индекса внутри оператора [] зависит от типа regionPcaWeights.

Границы Ctags · строки 161–161

```
161 Возвращает regionPcaWeights[id]
```

<a id="sym-500547"></a>

## PatchBlendModel::State::SetPatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 163 · function

```
void PatchBlendModel::State::SetPatchVertexDeltas(int id,const Eigen::Matrix<T,3,-1> & vertexDeltas)
```

AST · строки 163–163

```
163 Записывает в regionVertexDeltas[id] значение vertexDeltas
```

<a id="sym-500548"></a>

## PatchBlendModel::State::PatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 164 · function

```
const Eigen::Matrix<T,3,-1> & PatchBlendModel::State::PatchVertexDeltas(int id) const
```

Возвращает результат индексирования regionVertexDeltas значением id. Проверка допустимости индекса внутри оператора [] зависит от типа regionVertexDeltas.

Границы Ctags · строки 164–164

```
164 Возвращает regionVertexDeltas[id]
```

<a id="sym-500549"></a>

## PatchBlendModel::State::ResetPatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 165 · prototype

```
void PatchBlendModel::State::ResetPatchVertexDeltas()
```

[Разбор связанной реализации](symbols-0502.md#sym-501503)

<a id="sym-500550"></a>

## PatchBlendModel::State::ResetPatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 166 · prototype

```
void PatchBlendModel::State::ResetPatchVertexDeltas(int id)
```

[Разбор связанной реализации](symbols-0502.md#sym-501504)

<a id="sym-500551"></a>

## PatchBlendModel::State::HasPatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 167 · prototype

```
bool PatchBlendModel::State::HasPatchVertexDeltas() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501505)

<a id="sym-500552"></a>

## PatchBlendModel::State::HasPatchVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 168 · prototype

```
bool PatchBlendModel::State::HasPatchVertexDeltas(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501506)

<a id="sym-500553"></a>

## PatchBlendModel::State::BakeVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 170 · prototype

```
void PatchBlendModel::State::BakeVertexDeltas(const Eigen::Matrix<T,3,-1> & vertexDeltas,const PatchBlendModel<T> & patchBlendModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501507)

Комментарий исходника

```
! bake the global vertex deltas to each patch
```

<a id="sym-500554"></a>

## PatchBlendModel::State::EvaluateVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 172 · prototype

```
Eigen::Matrix<T,3,-1> PatchBlendModel::State::EvaluateVertexDeltas(const PatchBlendModel<T> & patchBlendModel) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501508)

Комментарий исходника

```
! evaluate the global vertex deltas
```

<a id="sym-500555"></a>

## PatchBlendModel::State::SymmetrizeRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 176 · prototype

```
void PatchBlendModel::State::SymmetrizeRegions(const std::vector<int> & patchSymmetries,bool symmetrizeTransform,bool symmetrizePca,const PatchBlendModel<T> & patchBlendModel,const std::vector<int> & vertexSymmetries)
```

[Разбор связанной реализации](symbols-0502.md#sym-501510)

Комментарий исходника

```
! symmetrize all regions as defined by @p patchSymmetries.
```

<a id="sym-500556"></a>

## PatchBlendModel::State::SymmetricRegionCopy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 179 · prototype

```
void PatchBlendModel::State::SymmetricRegionCopy(const std::vector<int> & patchSymmetries,int regionId,bool includingPcaWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501513)

Комментарий исходника

```
! copy rotation/translation/scale (and optionally pca weights) from @p regionId to its symmetric counterpart as defined by @p patchSymmetries
```

<a id="sym-500557"></a>

## PatchBlendModel::State::ConcatenatePatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 182 · prototype

```
Eigen::VectorX<T> PatchBlendModel::State::ConcatenatePatchPcaWeights() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501515)

Комментарий исходника

```
! concatenate all pca weights of all patches into vector.
```

<a id="sym-500558"></a>

## PatchBlendModel::State::SetConcatenatedPatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 185 · prototype

```
void PatchBlendModel::State::SetConcatenatedPatchPcaWeights(const Eigen::VectorX<T> & w)
```

[Разбор связанной реализации](symbols-0502.md#sym-501516)

Комментарий исходника

```
! set the concatenated pca weights.
```

<a id="sym-500559"></a>

## PatchBlendModel::State::ToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 188 · prototype

```
JsonElement PatchBlendModel::State::ToJson() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501517)

Комментарий исходника

```
! serialize to json
```

<a id="sym-500560"></a>

## PatchBlendModel::State::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 191 · prototype

```
void PatchBlendModel::State::FromJson(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0502.md#sym-501518)

Комментарий исходника

```
! deserialize from json
```

<a id="sym-500561"></a>

## PatchBlendModel::State::SerializeToVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 194 · prototype

```
Eigen::VectorX<T> PatchBlendModel::State::SerializeToVector() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501521)

Комментарий исходника

```
! number of regions, regionsScale, regionRotations, regionTranslation, numberOfModesPerRegion, regionPcaWeights
```

<a id="sym-500562"></a>

## PatchBlendModel::State::DeserializeFromVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 196 · prototype

```
void PatchBlendModel::State::DeserializeFromVector(const Eigen::VectorX<T> & vector)
```

[Разбор связанной реализации](symbols-0502.md#sym-501519)

<a id="sym-500563"></a>

## PatchBlendModel::OptimizationState::OptimizationState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 213 · prototype

```
PatchBlendModel::OptimizationState::OptimizationState()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500564"></a>

## PatchBlendModel::OptimizationState::~OptimizationState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 214 · prototype

```
PatchBlendModel::OptimizationState::~OptimizationState()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500565"></a>

## PatchBlendModel::OptimizationState::OptimizationState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 215 · prototype

```
PatchBlendModel::OptimizationState::OptimizationState(OptimizationState &&)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500566"></a>

## PatchBlendModel::OptimizationState::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 216 · prototype

```
OptimizationState & PatchBlendModel::OptimizationState::operator =(OptimizationState &&)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500567"></a>

## PatchBlendModel::OptimizationState::CopyFromState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 218 · prototype

```
void PatchBlendModel::OptimizationState::CopyFromState(const PatchBlendModel<T>::State & state)
```

[Разбор связанной реализации](symbols-0502.md#sym-501524)

<a id="sym-500568"></a>

## PatchBlendModel::OptimizationState::CopyToState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 219 · prototype

```
void PatchBlendModel::OptimizationState::CopyToState(PatchBlendModel<T>::State & state) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501523)

<a id="sym-500569"></a>

## PatchBlendModel::OptimizationState::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 221 · prototype

```
PatchBlendModel<T>::State PatchBlendModel::OptimizationState::CreateState() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501522)

<a id="sym-500570"></a>

## PatchBlendModel::OptimizationState::NumParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 223 · prototype

```
int PatchBlendModel::OptimizationState::NumParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501525)

<a id="sym-500571"></a>

## PatchBlendModel::OptimizationState::ResetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 224 · prototype

```
void PatchBlendModel::OptimizationState::ResetParameters(const PatchBlendModel<T> & patchBlendModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501526)

<a id="sym-500572"></a>

## PatchBlendModel::OptimizationState::NumPatches

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 226 · prototype

```
int PatchBlendModel::OptimizationState::NumPatches() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501532)

<a id="sym-500573"></a>

## PatchBlendModel::OptimizationState::SetModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 229 · prototype

```
void PatchBlendModel::OptimizationState::SetModelParameters(const Eigen::VectorX<T> & parameters)
```

[Разбор связанной реализации](symbols-0502.md#sym-501530)

Комментарий исходника

```
! Set current model parameters
```

<a id="sym-500574"></a>

## PatchBlendModel::OptimizationState::PatchScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 232 · prototype

```
T PatchBlendModel::OptimizationState::PatchScale(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501535)

Комментарий исходника

```
! Get patch scale for specified patch id
```

<a id="sym-500575"></a>

## PatchBlendModel::OptimizationState::PatchTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 235 · prototype

```
Eigen::Vector3<T> PatchBlendModel::OptimizationState::PatchTranslation(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501537)

Комментарий исходника

```
! Get patch translation for specified patch id
```

<a id="sym-500576"></a>

## PatchBlendModel::OptimizationState::PatchRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 238 · prototype

```
Eigen::Vector3<T> PatchBlendModel::OptimizationState::PatchRotation(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501539)

Комментарий исходника

```
! Get patch rotation for specified patch id
```

<a id="sym-500577"></a>

## PatchBlendModel::OptimizationState::PatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 241 · prototype

```
Eigen::VectorX<T> PatchBlendModel::OptimizationState::PatchPcaWeights(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501545)

Комментарий исходника

```
! Get patch pca weights for specified patch id
```

<a id="sym-500578"></a>

## PatchBlendModel::OptimizationState::GetModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 243 · prototype

```
const Eigen::VectorX<T> & PatchBlendModel::OptimizationState::GetModelParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501531)

<a id="sym-500579"></a>

## PatchBlendModel::OptimizationState::SetPatchScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 246 · prototype

```
void PatchBlendModel::OptimizationState::SetPatchScale(int id,T scale)
```

[Разбор связанной реализации](symbols-0502.md#sym-501536)

Комментарий исходника

```
! Set patch scale for specified patch id
```

<a id="sym-500580"></a>

## PatchBlendModel::OptimizationState::SetPatchTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 249 · prototype

```
void PatchBlendModel::OptimizationState::SetPatchTranslation(int id,const Eigen::Vector3<T> & translation)
```

[Разбор связанной реализации](symbols-0502.md#sym-501538)

Комментарий исходника

```
! Set patch translation for specified patch id
```

<a id="sym-500581"></a>

## PatchBlendModel::OptimizationState::SetPatchRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 252 · prototype

```
void PatchBlendModel::OptimizationState::SetPatchRotation(int id,const Eigen::Vector3<T> & rotation)
```

[Разбор связанной реализации](symbols-0502.md#sym-501540)

Комментарий исходника

```
! Set patch center of gravity for specified patch id
```

<a id="sym-500582"></a>

## PatchBlendModel::OptimizationState::NumPcaModesForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 255 · prototype

```
int PatchBlendModel::OptimizationState::NumPcaModesForPatch(int id) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501533)

Комментарий исходника

```
! Get number of modes for patch at specified patch id
```

<a id="sym-500583"></a>

## PatchBlendModel::OptimizationState::SetPatchPcaWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 258 · prototype

```
void PatchBlendModel::OptimizationState::SetPatchPcaWeights(int id,const Eigen::VectorX<T> & weights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501534)

Комментарий исходника

```
! Set patch pca weights for specified patch id
```

<a id="sym-500584"></a>

## PatchBlendModel::OptimizationState::ClearFixedPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 260 · prototype

```
void PatchBlendModel::OptimizationState::ClearFixedPatch()
```

[Разбор связанной реализации](symbols-0502.md#sym-501527)

<a id="sym-500585"></a>

## PatchBlendModel::OptimizationState::FixedPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 262 · prototype

```
int PatchBlendModel::OptimizationState::FixedPatch() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501528)

<a id="sym-500586"></a>

## PatchBlendModel::OptimizationState::SetFixedPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 264 · prototype

```
void PatchBlendModel::OptimizationState::SetFixedPatch(int patchId)
```

[Разбор связанной реализации](symbols-0502.md#sym-501529)

<a id="sym-500587"></a>

## PatchBlendModel::OptimizationState::OptimizeScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 266 · function

```
bool PatchBlendModel::OptimizationState::OptimizeScale() const
```

AST · строки 266–266

```
266 Возвращает optimizeScale
```

<a id="sym-500588"></a>

## PatchBlendModel::OptimizationState::SetOptimizeScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 267 · function

```
void PatchBlendModel::OptimizationState::SetOptimizeScale(bool _optimizeScale)
```

Выполняет присваивание optimizeScale из _optimizeScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–267

```
267 Записывает в optimizeScale значение _optimizeScale
```

<a id="sym-500589"></a>

## PatchBlendModel::OptimizationState::MakeRotationConstantForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 269 · prototype

```
void PatchBlendModel::OptimizationState::MakeRotationConstantForPatch(int patchId)
```

[Разбор связанной реализации](symbols-0502.md#sym-501541)

<a id="sym-500590"></a>

## PatchBlendModel::OptimizationState::MakeTranslationConstantForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 271 · prototype

```
void PatchBlendModel::OptimizationState::MakeTranslationConstantForPatch(int patchId)
```

[Разбор связанной реализации](symbols-0502.md#sym-501542)

<a id="sym-500591"></a>

## PatchBlendModel::OptimizationState::MakeScaleConstantForPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 273 · prototype

```
void PatchBlendModel::OptimizationState::MakeScaleConstantForPatch(int patchId)
```

[Разбор связанной реализации](symbols-0502.md#sym-501543)

<a id="sym-500592"></a>

## PatchBlendModel::OptimizationState::RemoveConstraintsOnVariables

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 275 · prototype

```
void PatchBlendModel::OptimizationState::RemoveConstraintsOnVariables()
```

[Разбор связанной реализации](symbols-0502.md#sym-501544)

<a id="sym-500593"></a>

## PatchBlendModel::OptimizationState::TransformPatches

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 278 · prototype

```
void PatchBlendModel::OptimizationState::TransformPatches(const Affine<T,3,3> & aff)
```

[Разбор связанной реализации](symbols-0502.md#sym-501548)

Комментарий исходника

```
! Transform all patches
```

<a id="sym-500594"></a>

## PatchBlendModel::OptimizationState::TransformPatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 281 · prototype

```
void PatchBlendModel::OptimizationState::TransformPatch(const Affine<T,3,3> & aff,int patchId)
```

[Разбор связанной реализации](symbols-0502.md#sym-501547)

Комментарий исходника

```
! Transform patch
```

<a id="sym-500595"></a>

## PatchBlendModel::OptimizationState::BakeRotationLinearization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 284 · prototype

```
void PatchBlendModel::OptimizationState::BakeRotationLinearization()
```

[Разбор связанной реализации](symbols-0502.md#sym-501546)

Комментарий исходника

```
! Bake the rotation linearization
```

<a id="sym-500596"></a>

## PatchBlendModel::OptimizationState::TransformedRegionModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 286 · function

```
const std::vector<rt::LinearVertexModel<T>> & PatchBlendModel::OptimizationState::TransformedRegionModels() const
```

Границы Ctags · строки 286–286

```
286 Возвращает transformedRegionModels
```

<a id="sym-500597"></a>

## PatchBlendModel::OptimizationState::PatchVariableOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 288 · function

```
int PatchBlendModel::OptimizationState::PatchVariableOffset(int patchId) const
```

Возвращает результат индексирования regionVariableOffsets значением patchId. Проверка допустимости индекса внутри оператора [] зависит от типа regionVariableOffsets.

AST · строки 288–288

```
288 Возвращает regionVariableOffsets[patchId]
```

<a id="sym-500598"></a>

## PatchBlendModelDataManipulator::PatchBlendModelDataManipulator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 330 · function

```
PatchBlendModelDataManipulator::PatchBlendModelDataManipulator(const dna::Reader * dnaReader)
```

AST · строки 330–346

```
335 Вызывает m_startingIndices.push_back((int)0)
336 Объявляет — int startingIndex = (int)dnaReader->getJointCount();
338 Цикл — for (int i = 0; i < (int)dnaReader->getMeshCount(); ++i)
340   Записывает в m_meshNameToIdxInRigGeometry[std::string(dnaReader->getMeshName((uint16_t)i))] значение i
341   Вызывает m_startingIndices.push_back(startingIndex)
342   Обновляет startingIndex операцией += с (int)dnaReader->getVertexPositionCount((uint16_t)i)
345 Вызывает m_startingIndices.push_back(startingIndex)
```

<a id="sym-500599"></a>

## PatchBlendModelDataManipulator::GetNumMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 349 · function

```
int PatchBlendModelDataManipulator::GetNumMeshes() const
```

AST · строки 349–349

```
349 Возвращает (int)m_startingIndices.size() - 2
```

<a id="sym-500600"></a>

## PatchBlendModelDataManipulator::GetJointDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 352 · function

```
Eigen::Matrix3X<T> PatchBlendModelDataManipulator::GetJointDeltas(const Eigen::Matrix3X<T> & patchModelData) const
```

AST · строки 352–355

```
354 Возвращает patchModelData(Eigen::all, Eigen::seqN(m_startingIndices[0], m_startingIndices[1] - m_startingIndices[0]))
```

<a id="sym-500601"></a>

## PatchBlendModelDataManipulator::GetMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 358 · function

```
Eigen::Matrix3X<T> PatchBlendModelDataManipulator::GetMeshVertices(const Eigen::Matrix3X<T> & patchModelData,int meshIndex) const
```

AST · строки 358–362

```
360 Объявляет — const int idx = meshIndex + 1;
361 Возвращает patchModelData(Eigen::all, Eigen::seqN(m_startingIndices[idx], m_startingIndices[idx + 1] - m_startingIndices[idx]))
```

<a id="sym-500602"></a>

## PatchBlendModelDataManipulator::GetMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 365 · function

```
Eigen::Matrix3X<T> PatchBlendModelDataManipulator::GetMeshVertices(const Eigen::Matrix3X<T> & patchModelData,const std::string & meshName) const
```

Возвращает результат GetMeshVertices с аргументами patchModelData, m_meshNameToIdxInRigGeometry[meshName]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает GetMeshVertices(patchModelData, m_meshNameToIdxInRigGeometry[meshName])
```

<a id="sym-500603"></a>

## PatchBlendModelDataManipulator::GetRangeForMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 370 · function

```
std::pair<int,int> PatchBlendModelDataManipulator::GetRangeForMeshIndex(int meshIndex) const
```

AST · строки 370–374

```
372 Объявляет — const int idx = meshIndex + 1;
373 Возвращает {m_startingIndices[idx], m_startingIndices[idx + 1]}
```

<a id="sym-500604"></a>

## PatchBlendModelDataManipulator::GetRangeForMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 376 · function

```
std::pair<int,int> PatchBlendModelDataManipulator::GetRangeForMesh(const std::string & meshName) const
```

Возвращает результат GetRangeForMeshIndex с аргументами m_meshNameToIdxInRigGeometry[meshName]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает GetRangeForMeshIndex(m_meshNameToIdxInRigGeometry[meshName])
```

<a id="sym-500605"></a>

## PatchBlendModelDataManipulator::GetMeshNameToIdxMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 381 · function

```
const std::map<std::string,int> & PatchBlendModelDataManipulator::GetMeshNameToIdxMapping() const
```

Границы Ctags · строки 381–384

```
383 Возвращает m_meshNameToIdxInRigGeometry
```

<a id="sym-500606"></a>

## PatchBlendModelDataManipulator::HasMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 386 · function

```
bool PatchBlendModelDataManipulator::HasMesh(const std::string & meshName) const
```

AST · строки 386–386

```
386 Возвращает m_meshNameToIdxInRigGeometry.find(meshName) != m_meshNameToIdxInRigGeometry.end()
```

<a id="sym-500607"></a>

## PatchBlendModelDataManipulator::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 389 · function

```
int PatchBlendModelDataManipulator::Size() const
```

Возвращает результат m_startingIndices.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает m_startingIndices.back()
```

<a id="sym-500608"></a>

## PatchBlendModelDataManipulator::NumJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/PatchBlendModel.h, строка 392 · function

```
int PatchBlendModelDataManipulator::NumJoints() const
```

Возвращает результат индексирования m_startingIndices значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа m_startingIndices.

AST · строки 392–392

```
392 Возвращает m_startingIndices[1]
```

<a id="sym-500609"></a>

## RegionBlendModel::RegionBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 26 · prototype

```
RegionBlendModel::RegionBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501584)

<a id="sym-500610"></a>

## RegionBlendModel::~RegionBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 27 · prototype

```
RegionBlendModel::~RegionBlendModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501585)

<a id="sym-500611"></a>

## RegionBlendModel::RegionBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 28 · prototype

```
RegionBlendModel::RegionBlendModel(RegionBlendModel && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501586)

<a id="sym-500612"></a>

## RegionBlendModel::RegionBlendModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 29 · prototype

```
RegionBlendModel::RegionBlendModel(const RegionBlendModel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500613"></a>

## RegionBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 30 · prototype

```
RegionBlendModel & RegionBlendModel::operator =(RegionBlendModel && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500614"></a>

## RegionBlendModel::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 31 · prototype

```
RegionBlendModel & RegionBlendModel::operator =(const RegionBlendModel & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500615"></a>

## RegionBlendModel::RegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 33 · prototype

```
const std::vector<std::string> & RegionBlendModel::RegionNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501590)

<a id="sym-500616"></a>

## RegionBlendModel::SetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 34 · prototype

```
void RegionBlendModel::SetRegionNames(const std::vector<std::string> & regionNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501591)

<a id="sym-500617"></a>

## RegionBlendModel::SetRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 35 · prototype

```
void RegionBlendModel::SetRegion(const std::string & regionName,const Vector<T> & regionData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501592)

<a id="sym-500618"></a>

## RegionBlendModel::SetRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 36 · prototype

```
void RegionBlendModel::SetRegions(const std::map<std::string,Vector<T>> & regions)
```

[Разбор связанной реализации](symbols-0502.md#sym-501593)

<a id="sym-500619"></a>

## RegionBlendModel::CharacterNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 38 · prototype

```
const std::vector<std::string> & RegionBlendModel::CharacterNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501594)

<a id="sym-500620"></a>

## RegionBlendModel::SetCharacterNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 39 · prototype

```
void RegionBlendModel::SetCharacterNames(const std::vector<std::string> & charNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501595)

<a id="sym-500621"></a>

## RegionBlendModel::SetCharacter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 40 · prototype

```
void RegionBlendModel::SetCharacter(const std::string & charName,const Eigen::Matrix<T,3,-1> & charData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501596)

<a id="sym-500622"></a>

## RegionBlendModel::SetCharacters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 41 · prototype

```
void RegionBlendModel::SetCharacters(const std::map<std::string,Eigen::Matrix<T,3,-1>> & characters)
```

[Разбор связанной реализации](symbols-0502.md#sym-501597)

<a id="sym-500623"></a>

## RegionBlendModel::SetArchetype

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 43 · prototype

```
void RegionBlendModel::SetArchetype(const Eigen::Matrix<T,3,-1> & archetype)
```

[Разбор связанной реализации](symbols-0502.md#sym-501598)

<a id="sym-500624"></a>

## RegionBlendModel::SetSymmetricRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 45 · prototype

```
void RegionBlendModel::SetSymmetricRegions(const std::vector<std::pair<std::string,std::string>> & symmetricRegions)
```

[Разбор связанной реализации](symbols-0502.md#sym-501599)

<a id="sym-500625"></a>

## RegionBlendModel::Generate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 47 · prototype

```
void RegionBlendModel::Generate()
```

[Разбор связанной реализации](symbols-0502.md#sym-501600)

<a id="sym-500626"></a>

## RegionBlendModel::NumParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 50 · prototype

```
int RegionBlendModel::NumParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501601)

Комментарий исходника

```
! @returns the number of parameters of the model
```

<a id="sym-500627"></a>

## RegionBlendModel::NumRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 53 · prototype

```
int RegionBlendModel::NumRegions() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501602)

Комментарий исходника

```
! @returns the number of regions in the model
```

<a id="sym-500628"></a>

## RegionBlendModel::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 56 · prototype

```
int RegionBlendModel::NumVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501603)

Комментарий исходника

```
! @returns the number of vertices in the model
```

<a id="sym-500629"></a>

## RegionBlendModel::NumCharacters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 59 · prototype

```
int RegionBlendModel::NumCharacters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501604)

Комментарий исходника

```
! @returns the number of characters in the model
```

<a id="sym-500630"></a>

## RegionBlendModel::DefaultParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 62 · prototype

```
Vector<T> RegionBlendModel::DefaultParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501605)

Комментарий исходника

```
! @returns default parameters resulting in the archetype
```

<a id="sym-500631"></a>

## RegionBlendModel::ModelMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 65 · prototype

```
SparseMatrixConstPtr<T> RegionBlendModel::ModelMatrix() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501606)

Комментарий исходника

```
! @returns the model matrix
```

<a id="sym-500632"></a>

## RegionBlendModel::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 68 · prototype

```
Eigen::Matrix<T,3,-1> RegionBlendModel::Evaluate(const Vector<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501607)

Комментарий исходника

```
! @returns the evaluated model for the parameters
```

<a id="sym-500633"></a>

## RegionBlendModel::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 71 · prototype

```
DiffDataMatrix<T,3,-1> RegionBlendModel::Evaluate(const DiffData<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501608)

Комментарий исходника

```
! @returns the evaluated model for the parameters
```

<a id="sym-500634"></a>

## RegionBlendModel::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 74 · prototype

```
DiffData<T> RegionBlendModel::EvaluateRegularization(const DiffData<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501609)

Комментарий исходника

```
! @returns evaluates the regularization on the parameters
```

<a id="sym-500635"></a>

## RegionBlendModel::PrintRegionSum

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 76 · prototype

```
void RegionBlendModel::PrintRegionSum(const DiffData<T> & parameters) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501610)

<a id="sym-500636"></a>

## RegionBlendModel::GetSymmetricRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RegionBlendModel.h, строка 77 · prototype

```
const std::vector<std::pair<int,int>> & RegionBlendModel::GetSymmetricRegions() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501611)

<a id="sym-500637"></a>

## RigAndControlsOptimization::RigAndControlsOptimization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 22 · prototype

```
RigAndControlsOptimization::RigAndControlsOptimization()
```

[Разбор связанной реализации](symbols-0502.md#sym-501612)

<a id="sym-500638"></a>

## RigAndControlsOptimization::~RigAndControlsOptimization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 23 · prototype

```
RigAndControlsOptimization::~RigAndControlsOptimization()
```

[Разбор связанной реализации](symbols-0502.md#sym-501613)

<a id="sym-500639"></a>

## RigAndControlsOptimization::RigAndControlsOptimization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 24 · prototype

```
RigAndControlsOptimization::RigAndControlsOptimization(RigAndControlsOptimization && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501614)

<a id="sym-500640"></a>

## RigAndControlsOptimization::RigAndControlsOptimization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 25 · prototype

```
RigAndControlsOptimization::RigAndControlsOptimization(const RigAndControlsOptimization & other)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500641"></a>

## RigAndControlsOptimization::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 26 · prototype

```
RigAndControlsOptimization & RigAndControlsOptimization::operator =(RigAndControlsOptimization && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500642"></a>

## RigAndControlsOptimization::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 27 · prototype

```
RigAndControlsOptimization & RigAndControlsOptimization::operator =(const RigAndControlsOptimization & other)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500643"></a>

## RigAndControlsOptimization::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 33 · prototype

```
void RigAndControlsOptimization::SetRig(dna::BinaryStreamReader * dnaStream)
```

[Разбор связанной реализации](symbols-0502.md#sym-501616)

Комментарий исходника

```
Set RigGeometry and RigLogic using a dna binary stream reader.
@param dnaStream  dna binary file stream
```

<a id="sym-500644"></a>

## RigAndControlsOptimization::SetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 39 · prototype

```
void RigAndControlsOptimization::SetMeshes(std::vector<std::string> meshNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501617)

Комментарий исходника

```
Set topology
@param mesh  map of expected mesh topologies
```

<a id="sym-500645"></a>

## RigAndControlsOptimization::SetActiveControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 45 · prototype

```
void RigAndControlsOptimization::SetActiveControls(std::vector<std::string> activeControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501618)

Комментарий исходника

```
Set active GUI controls
@param activeControls GUI names of active controls
```

<a id="sym-500646"></a>

## RigAndControlsOptimization::OptimizeRigAndControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 57 · prototype

```
void RigAndControlsOptimization::OptimizeRigAndControls(std::map<std::string,Eigen::Matrix<T,3,-1>> targetGeometry,Eigen::VectorX<T> guiControls,std::map<std::string,Vector<T>> vertexWeights,T strainWeight,T bendingWeight,int numIterations=20)
```

[Разбор связанной реализации](symbols-0502.md#sym-501619)

Комментарий исходника

```
Runtime joint rig optimization.
@param targetGeometry           The definition of the target geometry
@param vertexWeights              The weight of each vertex in the loss function
@param rotationRegularization     Regularization on the delta of the joint rotation relative to the rest rig state.
@param translationRegularization  Regularization of the delta of the joint translation relative to the rest rig state.
@param strainWeight               How much to regularize strain between the evaluated vertices and the target vertices
@param bendingWeight              How much to regularize bending between the evaluated vertices and the target vertices
@param numIterations              The number of iterations for the optimization
```

<a id="sym-500647"></a>

## RigAndControlsOptimization::GetControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 65 · prototype

```
Eigen::VectorX<T> RigAndControlsOptimization::GetControls()
```

[Разбор связанной реализации](symbols-0502.md#sym-501621)

Комментарий исходника

```
! Get the current controls
```

<a id="sym-500648"></a>

## RigAndControlsOptimization::GetJointMatrixNonzeros

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 68 · prototype

```
Eigen::VectorX<T> RigAndControlsOptimization::GetJointMatrixNonzeros()
```

[Разбор связанной реализации](symbols-0502.md#sym-501622)

Комментарий исходника

```
! Get the current joint matrix parameters
```

<a id="sym-500649"></a>

## RigAndControlsOptimization::GetJointState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 71 · prototype

```
Eigen::VectorX<T> RigAndControlsOptimization::GetJointState()
```

[Разбор связанной реализации](symbols-0502.md#sym-501623)

Комментарий исходника

```
! Get the joint deltas from the current state
```

<a id="sym-500650"></a>

## RigAndControlsOptimization::GetJointMatrixState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 74 · prototype

```
SparseMatrix<T> RigAndControlsOptimization::GetJointMatrixState()
```

[Разбор связанной реализации](symbols-0502.md#sym-501624)

Комментарий исходника

```
! Get the joint deltas from the current state
```

<a id="sym-500651"></a>

## RigAndControlsOptimization::SetDegreesOfFreedom

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 80 · prototype

```
void RigAndControlsOptimization::SetDegreesOfFreedom(bool jointMatrix,bool controls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501625)

Комментарий исходника

```
! Sets the degrees of freedom: either optimize controls, joint matrix nonzeros, or both
```

<a id="sym-500652"></a>

## RigAndControlsFitting::RigAndControlsFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 119 · prototype

```
RigAndControlsFitting::RigAndControlsFitting()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500653"></a>

## RigAndControlsFitting::~RigAndControlsFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 120 · prototype

```
RigAndControlsFitting::~RigAndControlsFitting()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500654"></a>

## RigAndControlsFitting::RigAndControlsFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 122 · prototype

```
RigAndControlsFitting::RigAndControlsFitting(RigAndControlsFitting &&)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500655"></a>

## RigAndControlsFitting::RigAndControlsFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 123 · prototype

```
RigAndControlsFitting::RigAndControlsFitting(RigAndControlsFitting &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500656"></a>

## RigAndControlsFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 124 · prototype

```
RigAndControlsFitting & RigAndControlsFitting::operator =(RigAndControlsFitting &&)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500657"></a>

## RigAndControlsFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 125 · prototype

```
RigAndControlsFitting & RigAndControlsFitting::operator =(const RigAndControlsFitting &)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500658"></a>

## RigAndControlsFitting::Setup

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 134 · prototype

```
void RigAndControlsFitting::Setup(dna::BinaryStreamReader * dnaResource,std::vector<std::string> activeControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501626)

Комментарий исходника

```
@brief Setup the joint rig optimization model

@param[in] dnaResource        - DNA resource that is used to setup the joint optimization
@param[in] rigGeometry        - Rig geometry model that is used to setup the joint optimization
@param[in] currentRigState    - Rig state used to get the
```

<a id="sym-500659"></a>

## RigAndControlsFitting::Optimize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigAndControlsOptimization.h, строка 147 · prototype

```
SparseMatrix<T> RigAndControlsFitting::Optimize(const Eigen::Matrix<T,3,-1> & targetGeometry,const VertexWeights<T> & fittingMask,const Eigen::VectorX<T> guiControls,const RigAndControlsFittingParams & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501627)

Комментарий исходника

```
@brief Optimize the joint matrix and/or PSD controls so that the resulting mesh is the closes (w.r.t. given constraints) to the target geometry

@param[in] targetGeometry    - Target geometry to fit to
@param[in] fittingMask       - Mask that selects the vertices that can be moved by the optimization
@param[in] guiControls       - GUI controls to initialize the optimization with
@param[in] params            - Joints optimization parameters

@return Updated joint matrix
```

<a id="sym-500660"></a>

## NeutralPoseFittingParams::SetFromConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 45 · prototype

```
void NeutralPoseFittingParams::SetFromConfiguration(const Configuration & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-500661"></a>

## NeutralPoseFittingParams::ToConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 47 · prototype

```
Configuration NeutralPoseFittingParams::ToConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501629)

<a id="sym-500662"></a>

## NeutralPoseFittingOptimization::RegisterPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 55 · prototype

```
Affine<T,3,3> NeutralPoseFittingOptimization::RegisterPose(const Eigen::Matrix<T,3,-1> & targetData,const Eigen::VectorXi & targetToModelDataMapping,const Affine<T,3,3> toTargetTransform,const std::shared_ptr<PatchBlendModel<T>> & model,typename PatchBlendModel<T>::OptimizationState & modelState,const NeutralPoseFittingParams<T> & params,const Eigen::VectorX<T> & mask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501632)

Комментарий исходника

```
! @solve to target vertices
```

<a id="sym-500663"></a>

## NeutralPoseFittingOptimization::RegisterPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 63 · prototype

```
std::pair<T,Affine<T,3,3>> NeutralPoseFittingOptimization::RegisterPose(const Eigen::Matrix<T,3,-1> & targetData,const std::shared_ptr<IdentityBlendModel<T>> & model,const NeutralPoseFittingParams<T> & params,const Eigen::VectorX<T> & mask,Eigen::VectorX<T> & result)
```

[Разбор связанной реализации](symbols-0502.md#sym-501630)

<a id="sym-500664"></a>

## FastPatchModelFitting::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 83 · prototype

```
void FastPatchModelFitting::Init(const std::shared_ptr<const PatchBlendModel<T>> & patchModel,const std::shared_ptr<TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0502.md#sym-501637)

<a id="sym-500665"></a>

## FastPatchModelFitting::UpdateMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 85 · prototype

```
void FastPatchModelFitting::UpdateMask(const VertexWeights<T> & mask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501638)

<a id="sym-500666"></a>

## FastPatchModelFitting::UpdateRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 87 · prototype

```
void FastPatchModelFitting::UpdateRegularization(T regularization)
```

[Разбор связанной реализации](symbols-0502.md#sym-501639)

<a id="sym-500667"></a>

## FastPatchModelFitting::Fit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 89 · prototype

```
void FastPatchModelFitting::Fit(typename PatchBlendModel<T>::State & state,const Eigen::Matrix3X<T> & vertices,const Settings & settings)
```

[Разбор связанной реализации](symbols-0502.md#sym-501642)

<a id="sym-500668"></a>

## FastPatchModelFitting::FitRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 91 · prototype

```
Eigen::VectorX<T> FastPatchModelFitting::FitRegion(int regionIndex,const Eigen::Matrix3X<T> & vertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501644)

<a id="sym-500669"></a>

## FastPatchModelFitting::UpdateSolveData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/RigFitting.h, строка 94 · prototype

```
void FastPatchModelFitting::UpdateSolveData()
```

[Разбор связанной реализации](symbols-0502.md#sym-501640)

<a id="sym-500670"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 19 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::mps) const
```

Текст тела в диапазоне Ctags · строки 19–27

```
21 Строка реализации — std::tuple<float, float>(0.8f, 0.2f),
22 Строка реализации — std::tuple<float, float>(0.4f, 0.1f),
23 Строка реализации — std::tuple<float, float>(0.2f, 0.05f),
24 Строка реализации — std::tuple<float, float>(0.1f, 0.025f),
25 Строка реализации — std::tuple<float, float>(0.05f, 0.0125f),
26 Строка реализации — std::tuple<float, float>(0.025f, 0.00625f),
27 Строка реализации — std::tuple<float, float>(0.015f, 0.00375f)
```

<a id="sym-500671"></a>

## sgn

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 30 · function

```
int sgn(T val)
```

AST · строки 30–30

```
30 Возвращает (T(0) < val) - (val < T(0))
```

<a id="sym-500672"></a>

## PolyPenalty

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 33 · function

```
T PolyPenalty(const T & x)
```

AST · строки 33–45

```
35 Объявляет — const T absX = std::abs(x);
36 Если (absX <= T(0.5))
38   Возвращает std::sqrt(T(2)) * absX
40 Иначе
40   Если (absX <= T(1))
42     Возвращает std::sqrt(-T(2) * x * x + T(4) * absX - T(1))
44 Возвращает T(1)
```

<a id="sym-500673"></a>

## PolyPenaltyDerivative

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 48 · function

```
T PolyPenaltyDerivative(const T & x)
```

AST · строки 48–60

```
50 Объявляет — const T absX = std::abs(x);
51 Если (absX <= T(0.5))
53   Возвращает std::sqrt(T(2)) * sgn<T>(x)
55 Иначе
55   Если (absX < T(1))
57     Возвращает T(2) * (sgn<T>(x) - x) / PolyPenalty<T>(x)
59 Возвращает T(0)
```

<a id="sym-500674"></a>

## Sigmoid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 63 · function

```
T Sigmoid(const T & x)
```

AST · строки 63–63

```
63 Возвращает T(1) / (T(1) + std::exp(-x))
```

<a id="sym-500675"></a>

## SigmoidDerivative

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 66 · function

```
T SigmoidDerivative(const T & x)
```

AST · строки 66–66

```
66 Возвращает std::exp(-x) * Sigmoid(x) * Sigmoid(x)
```

<a id="sym-500676"></a>

## SigmoidPenalty

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 71 · function

```
T SigmoidPenalty(const T & x)
```

AST · строки 71–71

```
71 Возвращает Sigmoid(T(s) * x - 1) + Sigmoid(-T(s) * x - 1)
```

<a id="sym-500677"></a>

## SigmoidPenaltyDerivative

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 74 · function

```
T SigmoidPenaltyDerivative(const T & x)
```

AST · строки 74–74

```
74 Возвращает T(s) * SigmoidDerivative(T(s) * x - T(1)) - T(s) * (SigmoidDerivative(-T(s) * x - T(1)))
```

<a id="sym-500678"></a>

## PenaltyFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 77 · function

```
T PenaltyFunction(const T & x)
```

Возвращает результат PolyPenalty с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–81

```
79 Возвращает PolyPenalty(x)
```

<a id="sym-500679"></a>

## PenaltyFunctionDerivative

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 84 · function

```
T PenaltyFunctionDerivative(const T & x)
```

Возвращает результат PolyPenaltyDerivative с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–88

```
86 Возвращает PolyPenaltyDerivative(x)
```

<a id="sym-500680"></a>

## ModePursuitPenalty

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 91 · function

```
DiffDataMatrix<T,3,-1> ModePursuitPenalty(const DiffDataMatrix<T,3,-1> & x,const T alpha)
```

AST · строки 91–126

```
93 Объявляет — const int nVertices = x.Cols();
94 Объявляет — const int nTerms = 3 * nVertices;
95 Объявляет — const T oneOverAlpha = T(1) / alpha;
96 Объявляет — const Vector<T>& xv = x.Value();
98 Объявляет — Vector<T> value(nTerms);
99 Цикл — for (int i = 0; i < nTerms; ++i)
101   Записывает в value(i) значение PenaltyFunction<T>(xv(i) * oneOverAlpha)
104 Объявляет — static Timer timer;
107 Объявляет — JacobianConstPtr<T> jacobian;
108 Если (x.HasJacobian() && (x.Jacobian().NonZeros() > 0))
110   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
111   Вызывает triplets.reserve(nTerms)
112   Цикл — for (int i = 0; i < nTerms; ++i)
114     Объявляет — const T jElement = PenaltyFunctionDerivative<T>(xv(i) * oneOverAlpha) * oneOverAlpha;
115     Вызывает triplets.push_back(Eigen::Triplet(i, i, jElement))
118   Объявляет — SparseMatrix<T> lossJacobian(nTerms, nTerms);
119   Вызывает lossJacobian.setFromTriplets(triplets.begin(), triplets.end())
121   Вызывает timer.Restart()
122   Записывает в jacobian значение x.Jacobian().Premultiply(lossJacobian)
125 Возвращает DiffDataMatrix<T, 3, -1>(3, nVertices, DiffData<T>(value, jacobian))
```

<a id="sym-500681"></a>

## CubicCatmullRomSegment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 129 · function

```
std::vector<DiffData<T>> CubicCatmullRomSegment(const DiffData<T> & a,const DiffData<T> & b,const DiffData<T> & c,const DiffData<T> & d,const int nInterval)
```

AST · строки 129–150

```
131 Объявляет — std::vector<T> tt(nInterval);
132 Объявляет — const T oneOverNInterval = T(1) / T(nInterval);
133 Цикл — for (int i = 0; i < nInterval; ++i)
135   Записывает в tt[i] значение T(i) * oneOverNInterval
138 Объявляет — std::vector<DiffData<T>> splineSegment;
139 Цикл — for (int i = 0; i < nInterval; ++i)
141   Объявляет — const T t = tt[i];
142   Объявляет — const T wA = T(0.5) * ((T(2) - t) * t - T(1)) * t;
143   Объявляет — const T wB = T(0.5) * ((T(3) * t - T(5)) * t * t + T(2));
144   Объявляет — const T wC = T(0.5) * (((T(4) - T(3) * t) * t + T(1)) * t);
145   Объявляет — const T wD = T(0.5) * (t - T(1)) * t * t;
146   Вызывает splineSegment.push_back(wA * a + wB * b + wC * c + wD * d)
149 Возвращает splineSegment
```

<a id="sym-500682"></a>

## CubicCatmullRom

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 154 · function

```
std::vector<DiffData<T>> CubicCatmullRom(std::vector<DiffData<T>> && controlPoints,const int nInterval)
```

AST · строки 154–188

```
156 Если (nInterval == 1)
158   Возвращает std::move(controlPoints)
161 Объявляет — const int nControlPoints = static_cast<int>(controlPoints.size());
163 Вызывает CARBON_ASSERT(nInterval > 1, "At least two points per segment required to calculate CubicCatmulRom")
164 Вызывает CARBON_ASSERT(nControlPoints >= 2, "Need at least 2 control points for spline")
165 Вызывает CARBON_ASSERT(nInterval > 0, "Spline nInterval must be positive")
167 Объявляет — DiffData<T> p0 = controlPoints[0] + controlPoints[0] - controlPoints[1];
168 Объявляет — DiffData<T> pF = controlPoints[nControlPoints - 1] + controlPoints[nControlPoints - 1] - controlPoints[nControlPoints - 2];
170 Объявляет — std::vector<DiffData<T>> controlPointsExtended;
171 Вызывает controlPointsExtended.emplace_back(std::move(p0))
172 Вызывает controlPointsExtended.insert(controlPointsExtended.end(), std::make_move_iterator(controlPoints.begin()), std::make_move_iterator(controlPoints.end()))
173 Вызывает controlPointsExtended.emplace_back(std::move(pF))
175 Объявляет — std::vector<DiffData<T>> spline;
176 Цикл — for (int i = 0; i < int(controlPointsExtended.size()) - 3; ++i)
178   Объявляет — std::vector<DiffData<T>> splineSegment = CubicCatmullRomSegment(controlPointsExtended[i], controlPointsExtended[i + 1], controlPointsExtended[i + 2], controlPointsExtended[i + 3], nInterval);
183   Вызывает spline.insert(spline.end(), std::make_move_iterator(splineSegment.begin()), std::make_move_iterator(splineSegment.end()))
185 Вызывает spline.emplace_back(std::move(controlPointsExtended[controlPointsExtended.size() - 2]))
187 Возвращает spline
```

<a id="sym-500683"></a>

## CreateDDMVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 191 · function

```
std::vector<DiffDataMatrix<T,3,-1>> CreateDDMVector(const int size)
```

AST · строки 191–199

```
193 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> result;
194 Цикл — for (int i = 0; i < size; ++i)
196   Вызывает result.push_back(DiffDataMatrix<T, 3, -1>(3, 1, DiffData<T>(Vector<T>(3))))
198 Возвращает result
```

<a id="sym-500684"></a>

## Stabilize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 202 · function

```
std::vector<Vector<T>> Stabilize(const Eigen::Matrix<T,3,-1> & neutral,const std::vector<Eigen::Matrix<T,3,-1>> & scene,std::vector<Vector<T>> dqs_neutralToScene,const int nCycles,const int nInterval,const int nIterations)
```

AST · строки 202–351

```
209 Объявляет — const int cappedNCycles = std::min(nCycles, (int)stabilizationCyclesAlphas.size());
210 Объявляет — const std::vector<std::tuple<float, float>> alphas(stabilizationCyclesAlphas.cbegin(), stabilizationCyclesAlphas.cbegin() + cappedNCycles);
211 Объявляет — const int nFrames = static_cast<int>(scene.size());
212 Объявляет — const int nVertices = static_cast<int>(neutral.cols());
213 Вызывает CARBON_ASSERT(int(dqs_neutralToScene.size()) == nFrames, "Number of initial dqs must match scene size")
216 Объявляет — const Eigen::Vector3<T> centerOfNeutral = neutral.rowwise().mean();
217 Объявляет — const Vector<T> dq_neutralToNeutralCentered = TranslationVectorToDualQuaternion<T>(-centerOfNeutral);
218 Объявляет — const Vector<T> dq_neutralCenteredToNeutral = TranslationVectorToDualQuaternion<T>(centerOfNeutral);
219 Объявляет — const Eigen::Matrix<T, 3, -1> neutralCentered = DualQuaternionShapeTransform<T>(neutral, dq_neutralToNeutralCentered);
222 Объявляет — Vector<T> neutralCentered_V = Eigen::Map<const Vector<T>>((const T*)neutralCentered.data(), neutralCentered.size());
223 Объявляет — DiffDataMatrix<T, 3, -1> neutralCentered_DDM(3, nVertices, DiffData<T>(neutralCentered_V));
225 Объявляет — std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> taskThreadPool = TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true);
227 Объявляет — Timer timer;
230 Цикл — for (int c = 0; c < nCycles; ++c)
232   Объявляет — const T alphaPos = std::get<0>(alphas[c]);
233   Объявляет — const T alphaVel = std::get<1>(alphas[c]);
235   Вызывает LOG_INFO("Stabilization cycle {}/{}", c + 1, nCycles)
237   Объявляет — const int nControlDqs = int(std::ceil(T(nFrames - 1) / nInterval)) + 1;
240   Объявляет — const int nFramesExtended = (nControlDqs - 1) * nInterval + 1;
241   Объявляет — const int nExtraFrames = nFramesExtended - nFrames;
242   Объявляет — std::vector<Eigen::Matrix<T, 3, -1>> scene_ext = scene;
243   Объявляет — std::vector<Vector<T>> dqs_neutralToScene_ext = dqs_neutralToScene;
244   Цикл — for (int i = 0; i < nExtraFrames; ++i)
246     Вызывает scene_ext.push_back(scene.back())
247     Вызывает dqs_neutralToScene_ext.push_back(dqs_neutralToScene.back())
251   Объявляет — std::vector<DualQuaternionVariable<T>> controlDqsVar_neutralCenteredToScene;
252   Цикл — for (int i = 0; i < nControlDqs; ++i)
254     Объявляет — const int frame = i * nInterval;
255     Объявляет — const Vector<T> controlDq_neutralCenteredToScene = DualQuaternionMultiplication<T, false>(dqs_neutralToScene_ext[frame], dq_neutralCenteredToNeutral);
257     Вызывает controlDqsVar_neutralCenteredToScene.push_back(DualQuaternionVariable<T>(controlDq_neutralCenteredToScene))
260   Объявляет — auto EvaluateSpline = [&](Context<T>* context) { std::vector<DiffData<T>> dqsDD_neutralCenteredToScene_ext; // Create DiffDatas for control dqs std::vector<DiffData<T>> controlDqsDD_neutralCenteredToScene; for (auto& var : controlDqsVar_neutralCenteredToScene) { controlDqsDD_neutralCenteredToScene.push_back(var.Evaluate(context)); } // Calculate spline of DiffData dqs dqsDD_neutralCenteredToScene_ext = CubicCatmullRom<T>(std::move(controlDqsDD_neutralCenteredToScene), nInterval); CARBON_ASSERT(int(dqsDD_neutralCenteredToScene_ext.size()) == nFramesExtended, "Spline has the wrong size"); return dqsDD_neutralCenteredToScene_ext; };
277   Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { const std::vector<DiffData<T>> dqsDD_neutralCenteredToScene_ext = EvaluateSpline(context); // Align shapes to neutral using current dqs std::vector<DiffDataMatrix<T, 3, -1>> sceneStabilizedDDM_ext = CreateDDMVector<T>(nFramesExtended); taskThreadPool->AddTaskRangeAndWait(nFramesExtended, [&](int start, int end) { for (int i = start; i < end; ++i) { const DiffData<T> dqDD_sceneToNeutralCentered = DualQuaternionQuatConjugateDiff<T>(dqsDD_neutralCenteredToScene_ext[i]); sceneStabilizedDDM_ext[i] = DualQuaternionShapeTransformDiff(dqDD_sceneToNeutralCentered, scene_ext[i]); } }); Cost<T> cost; std::vector<DiffDataMatrix<T, 3, -1>> posLosses = CreateDDMVector<T>(nFramesExtended); std::vector<DiffDataMatrix<T, 3, -1>> velLosses = CreateDDMVector<T>(nFramesExtended - 1); // Position loss taskThreadPool->AddTaskRangeAndWait(nFramesExtended, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> posDiff = sceneStabilizedDDM_ext[i] - neutralCentered_DDM; posLosses[i] = ModePursuitPenalty<T>(posDiff, alphaPos); } }); // Velocity loss taskThreadPool->AddTaskRangeAndWait(nFramesExtended - 1, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> pointVel = sceneStabilizedDDM_ext[i + 1] - sceneStabilizedDDM_ext[i]; velLosses[i] = ModePursuitPenalty<T>(pointVel, alphaVel); } }); for (auto&& ddm : posLosses) { cost.Add(std::move(ddm), T(1)); } for (auto&& ddm : velLosses) { cost.Add(std::move(ddm), T(1)); } return cost.CostToDiffData(); };
327   Объявляет — const T startEnergy = T(0.5) * evaluationFunction(nullptr).Value().squaredNorm();
328   Объявляет — GaussNewtonSolver<T> solver;
329   Если (!solver.Solve(evaluationFunction, nIterations))
331     Вызывает LOG_WARNING("could not solve optimization problem")
332     Выходит из ближайшего цикла или switch — break;
334   Объявляет — const T finalEnergy = T(0.5) * evaluationFunction(nullptr).Value().squaredNorm();
335   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
338   Объявляет — const std::vector<DiffData<T>> dqsDD_neutralCenteredToScene_ext = EvaluateSpline(nullptr);
340   Цикл — for (int i = 0; i < nFrames; ++i)
342     Объявляет — const Vector<T> dq_neutralCenteredToScene = dqsDD_neutralCenteredToScene_ext[i].Value();
343     Записывает в dqs_neutralToScene[i] значение DualQuaternionMultiplication<T, false>(dq_neutralCenteredToScene, dq_neutralToNeutralCentered)
347 Вызывает LOG_INFO("Stabilization time: {} seconds", std::ceil(timer.Current() / 1000.0))
350 Возвращает dqs_neutralToScene
```

<a id="sym-500685"></a>

## Stabilize::__anonf30e86dd0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 260 · function

```
Stabilize::__anonf30e86dd0102(Context<T>* context)
```

Лямбда AST · строки 260–275

```
260 Захват лямбды — [&]
261 Объявляет — std::vector<DiffData<T>> dqsDD_neutralCenteredToScene_ext;
264 Объявляет — std::vector<DiffData<T>> controlDqsDD_neutralCenteredToScene;
265 Перебор — for (auto& var : controlDqsVar_neutralCenteredToScene)
267   Вызывает controlDqsDD_neutralCenteredToScene.push_back(var.Evaluate(context))
271 Записывает в dqsDD_neutralCenteredToScene_ext значение CubicCatmullRom<T>(std::move(controlDqsDD_neutralCenteredToScene), nInterval)
272 Вызывает CARBON_ASSERT(int(dqsDD_neutralCenteredToScene_ext.size()) == nFramesExtended, "Spline has the wrong size")
274 Возвращает dqsDD_neutralCenteredToScene_ext
```

<a id="sym-500686"></a>

## Stabilize::__anonf30e86dd0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 277 · function

```
Stabilize::__anonf30e86dd0202(Context<T>* context)
```

Лямбда AST · строки 277–324

```
277 Захват лямбды — [&]
278 Объявляет — const std::vector<DiffData<T>> dqsDD_neutralCenteredToScene_ext = EvaluateSpline(context);
281 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> sceneStabilizedDDM_ext = CreateDDMVector<T>(nFramesExtended);
283 Вызывает taskThreadPool->AddTaskRangeAndWait(nFramesExtended, [&](int start, int end) { for (int i = start; i < end; ++i) { const DiffData<T> dqDD_sceneToNeutralCentered = DualQuaternionQuatConjugateDiff<T>(dqsDD_neutralCenteredToScene_ext[i]); sceneStabilizedDDM_ext[i] = DualQuaternionShapeTransformDiff(dqDD_sceneToNeutralCentered, scene_ext[i]); } })
291 Объявляет — Cost<T> cost;
293 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> posLosses = CreateDDMVector<T>(nFramesExtended);
294 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> velLosses = CreateDDMVector<T>(nFramesExtended - 1);
297 Вызывает taskThreadPool->AddTaskRangeAndWait(nFramesExtended, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> posDiff = sceneStabilizedDDM_ext[i] - neutralCentered_DDM; posLosses[i] = ModePursuitPenalty<T>(posDiff, alphaPos); } })
306 Вызывает taskThreadPool->AddTaskRangeAndWait(nFramesExtended - 1, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> pointVel = sceneStabilizedDDM_ext[i + 1] - sceneStabilizedDDM_ext[i]; velLosses[i] = ModePursuitPenalty<T>(pointVel, alphaVel); } })
314 Перебор — for (auto&& ddm : posLosses)
316   Вызывает cost.Add(std::move(ddm), T(1))
318 Перебор — for (auto&& ddm : velLosses)
320   Вызывает cost.Add(std::move(ddm), T(1))
323 Возвращает cost.CostToDiffData()
```

<a id="sym-500687"></a>

## Stabilize::__anonf30e86dd0202::__anonf30e86dd0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 283 · function

```
Stabilize::__anonf30e86dd0202::__anonf30e86dd0302(int start, int end)
```

Лямбда AST · строки 283–289

```
283 Захват лямбды — [&]
284 Цикл — for (int i = start; i < end; ++i)
286   Объявляет — const DiffData<T> dqDD_sceneToNeutralCentered = DualQuaternionQuatConjugateDiff<T>(dqsDD_neutralCenteredToScene_ext[i]);
287   Записывает в sceneStabilizedDDM_ext[i] значение DualQuaternionShapeTransformDiff(dqDD_sceneToNeutralCentered, scene_ext[i])
```

<a id="sym-500688"></a>

## Stabilize::__anonf30e86dd0202::__anonf30e86dd0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 297 · function

```
Stabilize::__anonf30e86dd0202::__anonf30e86dd0402(int start, int end)
```

Лямбда AST · строки 297–303

```
297 Захват лямбды — [&]
298 Цикл — for (int i = start; i < end; ++i)
300   Объявляет — DiffDataMatrix<T, 3, -1> posDiff = sceneStabilizedDDM_ext[i] - neutralCentered_DDM;
301   Записывает в posLosses[i] значение ModePursuitPenalty<T>(posDiff, alphaPos)
```

<a id="sym-500689"></a>

## Stabilize::__anonf30e86dd0202::__anonf30e86dd0502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 306 · function

```
Stabilize::__anonf30e86dd0202::__anonf30e86dd0502(int start, int end)
```

Лямбда AST · строки 306–312

```
306 Захват лямбды — [&]
307 Цикл — for (int i = start; i < end; ++i)
309   Объявляет — DiffDataMatrix<T, 3, -1> pointVel = sceneStabilizedDDM_ext[i + 1] - sceneStabilizedDDM_ext[i];
310   Записывает в velLosses[i] значение ModePursuitPenalty<T>(pointVel, alphaVel)
```

<a id="sym-500690"></a>

## GenerateLossMapsData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 354 · function

```
GenerateLossMapsData(const Eigen::Matrix<T,3,-1> & model,const Eigen::Matrix<T,3,-1> & neutral,const std::vector<Eigen::Matrix<T,3,-1>> & scene,const std::vector<Vector<T>> & dqs_sceneToNeutral,const int nCycles,const int resU,const int resV)
```

AST · строки 354–475

```
364 Объявляет — const float colorMin = 30.0;
365 Объявляет — const float colorMax = 255.0;
366 Объявляет — const float xMin = -10.0f;
367 Объявляет — const float xMax = 10.0f;
368 Объявляет — const float yMin = -12.5f;
369 Объявляет — const float yMax = 12.5f;
371 Объявляет — const int cappedNCycles = std::min(nCycles, (int)stabilizationCyclesAlphas.size());
372 Объявляет — const std::tuple<float, float> alphasLastCycle = stabilizationCyclesAlphas[cappedNCycles - 1];
373 Объявляет — const T alphaPos = std::get<0>(alphasLastCycle);
374 Объявляет — const T alphaVel = std::get<1>(alphasLastCycle);
376 Вызывает CARBON_ASSERT(scene.size() == dqs_sceneToNeutral.size(), "There must be one transform per frame")
377 Объявляет — const int nFrames = scene.size();
378 Объявляет — const int nVertices = static_cast<int>(neutral.cols());
381 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> sceneStabilizedDDM;
382 Цикл — for (int i = 0; i < nFrames; ++i)
384   Объявляет — const Eigen::Matrix<T, 3, -1> stabilizedFrame = DualQuaternionShapeTransform(scene[i], dqs_sceneToNeutral[i]);
385   Объявляет — const Vector<T> vectorData = Eigen::Map<const Vector<T>>((const T*)stabilizedFrame.data(), stabilizedFrame.size());
386   Вызывает sceneStabilizedDDM.push_back(DiffDataMatrix<T, 3, -1>(3, nVertices, DiffData<T>(vectorData)))
390 Объявляет — const Vector<T> neutralVectorData = Eigen::Map<const Vector<T>>((const T*)neutral.data(), neutral.size());
391 Объявляет — const DiffDataMatrix<T, 3, -1> neutralDDM(3, nVertices, DiffData<T>(neutralVectorData));
394 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> posLosses = CreateDDMVector<T>(nFrames);
395 Объявляет — std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> taskThreadPool = TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true);
396 Вызывает taskThreadPool->AddTaskRangeAndWait(nFrames, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> posDiff = sceneStabilizedDDM[i] - neutralDDM; posLosses[i] = ModePursuitPenalty<T>(posDiff, alphaPos); } })
405 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> velLosses = CreateDDMVector<T>(nFrames - 1);
406 Вызывает taskThreadPool->AddTaskRangeAndWait(nFrames - 1, [&](int start, int end) { for (int i = start; i < end; ++i) { DiffDataMatrix<T, 3, -1> pointVel = sceneStabilizedDDM[i + 1] - sceneStabilizedDDM[i]; velLosses[i] = ModePursuitPenalty<T>(pointVel, alphaVel); } })
415 Объявляет — const Eigen::Vector3<T> centerOfModel = model.rowwise().mean();
416 Объявляет — const Vector<T> dq_modelToModelCentered = TranslationVectorToDualQuaternion<T>(-centerOfModel);
417 Объявляет — const Eigen::Matrix<T, 3, -1> modelCentered = DualQuaternionShapeTransform<T>(model, dq_modelToModelCentered);
420 Объявляет — std::vector<Eigen::Matrix<float, 5, -1>> posLossMapsData(nFrames);
421 Вызывает taskThreadPool->AddTaskRangeAndWait(nFrames, [&](int start, int end) { for (int frame = start; frame < end; ++frame) { Eigen::Matrix<float, 5, -1>& mapData = posLossMapsData[frame]; mapData = Eigen::Matrix<float, 5, -1>(5, nVertices); const Vector<T>& posLossVec = posLosses[frame].Value(); for (int vertex = 0; vertex < nVertices; ++vertex) { const float x = modelCentered(0, vertex); const float y = modelCentered(1, vertex); mapData(0, vertex) = (x - xMin) / (xMax - xMin) * resU; // u mapData(1, vertex) = (yMax - y) / (yMax - yMin) * resV; // v const float valueB = posLossVec(3 * vertex + 2); const float valueG = posLossVec(3 * vertex + 1); const float valueR = posLossVec(3 * vertex); mapData(2, vertex) = colorMin + (1.0 - valueB) * (colorMax - colorMin); // B mapData(3, vertex) = colorMin + (1.0 - valueG) * (colorMax - colorMin); // G mapData(4, vertex) = colorMin + (1.0 - valueR) * (colorMax - colorMin); // R } } })
447 Объявляет — std::vector<Eigen::Matrix<float, 5, -1>> velLossMapsData(nFrames);
448 Записывает в velLossMapsData[0] значение Eigen::Matrix<float, 5, -1>(5, 0)
449 Вызывает taskThreadPool->AddTaskRangeAndWait(nFrames - 1, [&](int start, int end) { for (int frame = start; frame < end; ++frame) { Eigen::Matrix<float, 5, -1>& mapData = velLossMapsData[frame]; mapData = Eigen::Matrix<float, 5, -1>(5, nVertices); const Vector<T>& velLossVec = velLosses[frame].Value(); for (int vertex = 0; vertex < nVertices; ++vertex) { const float x = modelCentered(0, vertex); const float y = modelCentered(1, vertex); mapData(0, vertex) = (x - xMin) / (xMax - xMin) * resU; // u mapData(1, vertex) = (yMax - y) / (yMax - yMin) * resV; // v const float valueB = velLossVec(3 * vertex + 2); const float valueG = velLossVec(3 * vertex + 1); const float valueR = velLossVec(3 * vertex); mapData(2, vertex) = colorMin + (1.0 - valueB) * (colorMax - colorMin); // B mapData(3, vertex) = colorMin + (1.0 - valueG) * (colorMax - colorMin); // G mapData(4, vertex) = colorMin + (1.0 - valueR) * (colorMax - colorMin); // R } } })
474 Возвращает std::make_tuple(posLossMapsData, velLossMapsData)
```

<a id="sym-500691"></a>

## GenerateLossMapsData::__anonf30e86dd0602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 396 · function

```
GenerateLossMapsData::__anonf30e86dd0602(int start, int end)
```

Лямбда AST · строки 396–402

```
396 Захват лямбды — [&]
397 Цикл — for (int i = start; i < end; ++i)
399   Объявляет — DiffDataMatrix<T, 3, -1> posDiff = sceneStabilizedDDM[i] - neutralDDM;
400   Записывает в posLosses[i] значение ModePursuitPenalty<T>(posDiff, alphaPos)
```

<a id="sym-500692"></a>

## GenerateLossMapsData::__anonf30e86dd0702

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 406 · function

```
GenerateLossMapsData::__anonf30e86dd0702(int start, int end)
```

Лямбда AST · строки 406–412

```
406 Захват лямбды — [&]
407 Цикл — for (int i = start; i < end; ++i)
409   Объявляет — DiffDataMatrix<T, 3, -1> pointVel = sceneStabilizedDDM[i + 1] - sceneStabilizedDDM[i];
410   Записывает в velLosses[i] значение ModePursuitPenalty<T>(pointVel, alphaVel)
```

<a id="sym-500693"></a>

## GenerateLossMapsData::__anonf30e86dd0802

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 421 · function

```
GenerateLossMapsData::__anonf30e86dd0802(int start, int end)
```

Лямбда AST · строки 421–444

```
421 Захват лямбды — [&]
422 Цикл — for (int frame = start; frame < end; ++frame)
424   Объявляет — Eigen::Matrix<float, 5, -1>& mapData = posLossMapsData[frame];
425   Записывает в mapData значение Eigen::Matrix<float, 5, -1>(5, nVertices)
426   Объявляет — const Vector<T>& posLossVec = posLosses[frame].Value();
427   Цикл — for (int vertex = 0; vertex < nVertices; ++vertex)
429     Объявляет — const float x = modelCentered(0, vertex);
430     Объявляет — const float y = modelCentered(1, vertex);
432     Записывает в mapData(0, vertex) значение (x - xMin) / (xMax - xMin) * resU
433     Записывает в mapData(1, vertex) значение (yMax - y) / (yMax - yMin) * resV
435     Объявляет — const float valueB = posLossVec(3 * vertex + 2);
436     Объявляет — const float valueG = posLossVec(3 * vertex + 1);
437     Объявляет — const float valueR = posLossVec(3 * vertex);
439     Записывает в mapData(2, vertex) значение colorMin + (1.0 - valueB) * (colorMax - colorMin)
440     Записывает в mapData(3, vertex) значение colorMin + (1.0 - valueG) * (colorMax - colorMin)
441     Записывает в mapData(4, vertex) значение colorMin + (1.0 - valueR) * (colorMax - colorMin)
```

<a id="sym-500694"></a>

## GenerateLossMapsData::__anonf30e86dd0902

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/Stabilization.h, строка 449 · function

```
GenerateLossMapsData::__anonf30e86dd0902(int start, int end)
```

Лямбда AST · строки 449–472

```
449 Захват лямбды — [&]
450 Цикл — for (int frame = start; frame < end; ++frame)
452   Объявляет — Eigen::Matrix<float, 5, -1>& mapData = velLossMapsData[frame];
453   Записывает в mapData значение Eigen::Matrix<float, 5, -1>(5, nVertices)
454   Объявляет — const Vector<T>& velLossVec = velLosses[frame].Value();
455   Цикл — for (int vertex = 0; vertex < nVertices; ++vertex)
457     Объявляет — const float x = modelCentered(0, vertex);
458     Объявляет — const float y = modelCentered(1, vertex);
460     Записывает в mapData(0, vertex) значение (x - xMin) / (xMax - xMin) * resU
461     Записывает в mapData(1, vertex) значение (yMax - y) / (yMax - yMin) * resV
463     Объявляет — const float valueB = velLossVec(3 * vertex + 2);
464     Объявляет — const float valueG = velLossVec(3 * vertex + 1);
465     Объявляет — const float valueR = velLossVec(3 * vertex);
467     Записывает в mapData(2, vertex) значение colorMin + (1.0 - valueB) * (colorMax - colorMin)
468     Записывает в mapData(3, vertex) значение colorMin + (1.0 - valueG) * (colorMax - colorMin)
469     Записывает в mapData(4, vertex) значение colorMin + (1.0 - valueR) * (colorMax - colorMin)
```

<a id="sym-500695"></a>

## SymmetryMapping::SymmetryMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 21 · prototype

```
SymmetryMapping::SymmetryMapping()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500696"></a>

## SymmetryMapping::SymmetryMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 22 · function

```
SymmetryMapping::SymmetryMapping(const Eigen::VectorXi & symmetries)
```

AST · строки 22–28

```
22 Инициализирует — : m_symmetries(symmetries)
24 Если (!CheckSymmetries(symmetries))
26   Вызывает CARBON_CRITICAL("invalid symmetry information")
```

<a id="sym-500697"></a>

## SymmetryMapping::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 30 · function

```
bool SymmetryMapping::Load(const std::string & filename)
```

AST · строки 30–35

```
32 Объявляет — const std::string symmetryData = ReadFile(filename);
33 Объявляет — const JsonElement jSymmetry = ReadJson(symmetryData);
34 Возвращает Load(jSymmetry)
```

<a id="sym-500698"></a>

## SymmetryMapping::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 37 · function

```
bool SymmetryMapping::Load(const JsonElement & jSymmetry)
```

AST · строки 37–57

```
39 Объявляет — Eigen::VectorXi symmetries;
40 Если (jSymmetry.Contains("symmetry"))
42   Вызывает io::FromJson(jSymmetry["symmetry"], symmetries)
44 Иначе
46   Вызывает CARBON_CRITICAL("no symmetry data")
49 Если (!CheckSymmetries(symmetries))
51   Вызывает CARBON_CRITICAL("invalid symmetry information")
54 Записывает в m_symmetries значение symmetries
56 Возвращает true
```

<a id="sym-500699"></a>

## SymmetryMapping::NumSymmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 59 · function

```
int SymmetryMapping::NumSymmetries() const
```

AST · строки 59–59

```
59 Возвращает int(m_symmetries.size())
```

<a id="sym-500700"></a>

## SymmetryMapping::Map

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 61 · function

```
int SymmetryMapping::Map(int vID) const
```

Возвращает результат индексирования m_symmetries значением vID. Проверка допустимости индекса внутри оператора [] зависит от типа m_symmetries.

AST · строки 61–61

```
61 Возвращает m_symmetries[vID]
```

<a id="sym-500701"></a>

## SymmetryMapping::IsSelfSymmetric

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 63 · function

```
bool SymmetryMapping::IsSelfSymmetric(int vID) const
```

AST · строки 63–63

```
63 Возвращает m_symmetries[vID] == vID
```

<a id="sym-500702"></a>

## SymmetryMapping::Symmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 65 · function

```
const Eigen::VectorXi & SymmetryMapping::Symmetries() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_symmetries
```

<a id="sym-500703"></a>

## SymmetryMapping::CheckSymmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/SymmetryMapping.h, строка 67 · function

```
bool SymmetryMapping::CheckSymmetries(const Eigen::VectorXi & symmetries)
```

AST · строки 67–78

```
69 Цикл — for (int i = 0; i < int(symmetries.size()); ++i)
71   Объявляет — int other = symmetries[i];
72   Если ((other < 0) || (other >= int(symmetries.size())) || (symmetries[other] != i))
74     Возвращает false
77 Возвращает true
```

<a id="sym-500704"></a>

## TemplateConstraints::Data::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 25 · function

```
void TemplateConstraints::Data::Clear()
```

AST · строки 25–29

```
27 Вызывает srcIDs.clear()
28 Вызывает targetTemplateBCs.clear()
```

<a id="sym-500705"></a>

## TemplateConstraints::Data::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 32 · prototype

```
DiffData<T> TemplateConstraints::Data::Evaluate(const DiffDataMatrix<T,3,-1> & srcVertices,const DiffDataMatrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501649)

Комментарий исходника

```
! Evaluate template constraints
```

<a id="sym-500706"></a>

## TemplateConstraints::TemplateConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 37 · prototype

```
TemplateConstraints::TemplateConstraints()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500707"></a>

## TemplateConstraints::~TemplateConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 38 · prototype

```
TemplateConstraints::~TemplateConstraints()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500708"></a>

## TemplateConstraints::TemplateConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 39 · prototype

```
TemplateConstraints::TemplateConstraints(TemplateConstraints &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500709"></a>

## TemplateConstraints::TemplateConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 40 · prototype

```
TemplateConstraints::TemplateConstraints(TemplateConstraints &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500710"></a>

## TemplateConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 41 · prototype

```
TemplateConstraints & TemplateConstraints::operator =(TemplateConstraints &&)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500711"></a>

## TemplateConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 42 · prototype

```
TemplateConstraints & TemplateConstraints::operator =(const TemplateConstraints &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500712"></a>

## TemplateConstraints::SetSourceTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 44 · prototype

```
void TemplateConstraints::SetSourceTopology(const Mesh<T> & mesh,const std::vector<int> & srcMask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501646)

<a id="sym-500713"></a>

## TemplateConstraints::SetTargetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 46 · prototype

```
void TemplateConstraints::SetTargetTopology(const Mesh<T> & mesh,const std::vector<int> & targetMask)
```

[Разбор связанной реализации](symbols-0502.md#sym-501647)

<a id="sym-500714"></a>

## TemplateConstraints::SetupCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateConstraints.h, строка 48 · prototype

```
std::shared_ptr<const Data> TemplateConstraints::SetupCorrespondences(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-500715"></a>

## TemplateDescription::TemplateDescription

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 27 · prototype

```
TemplateDescription::TemplateDescription()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500716"></a>

## TemplateDescription::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 30 · prototype

```
bool TemplateDescription::Load(const std::string & filenameOrData)
```

Комментарий исходника

```
! Load data from either file or the data directly.
```

<a id="sym-500717"></a>

## TemplateDescription::Topology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 32 · function

```
const Mesh<float> & TemplateDescription::Topology() const
```

Границы Ctags · строки 32–32

```
32 Возвращает m_topology
```

<a id="sym-500718"></a>

## TemplateDescription::TriangulatedTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 34 · function

```
const Mesh<float> & TemplateDescription::TriangulatedTopology() const
```

Границы Ctags · строки 34–34

```
34 Возвращает m_triangulatedTopology
```

<a id="sym-500719"></a>

## TemplateDescription::GetSymmetryMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 36 · function

```
const SymmetryMapping & TemplateDescription::GetSymmetryMapping() const
```

Границы Ctags · строки 36–36

```
36 Возвращает m_symmetryMapping
```

<a id="sym-500720"></a>

## TemplateDescription::HasVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 38 · function

```
bool TemplateDescription::HasVertexWeights(const std::string & maskName) const
```

AST · строки 38–38

```
38 Возвращает m_vertexWeights.find(maskName) != m_vertexWeights.end()
```

<a id="sym-500721"></a>

## TemplateDescription::GetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 39 · prototype

```
const VertexWeights<float> & TemplateDescription::GetVertexWeights(const std::string & maskName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501661)

<a id="sym-500722"></a>

## TemplateDescription::GetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 40 · function

```
const std::map<std::string,VertexWeights<float>> & TemplateDescription::GetVertexWeights() const
```

Границы Ctags · строки 40–40

```
40 Возвращает m_vertexWeights
```

<a id="sym-500723"></a>

## TemplateDescription::GetExpressionsFittingMasks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 41 · function

```
const std::map<std::string,VertexWeights<float>> & TemplateDescription::GetExpressionsFittingMasks() const
```

Границы Ctags · строки 41–41

```
41 Возвращает m_rigCalibExpressionsFittingMasks
```

<a id="sym-500724"></a>

## TemplateDescription::GetAssetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 42 · prototype

```
const VertexWeights<float> & TemplateDescription::GetAssetVertexWeights(const std::string & assetName,const std::string maskName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501665)

<a id="sym-500725"></a>

## TemplateDescription::GetAssetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 43 · prototype

```
const std::map<std::string,VertexWeights<float>> & TemplateDescription::GetAssetVertexWeights(const std::string & assetName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501662)

<a id="sym-500726"></a>

## TemplateDescription::HasEdgeWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 45 · function

```
bool TemplateDescription::HasEdgeWeights(const std::string & edgeMapName) const
```

AST · строки 45–45

```
45 Возвращает m_edgeWeights.find(edgeMapName) != m_edgeWeights.end()
```

<a id="sym-500727"></a>

## TemplateDescription::GetEdgeWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 46 · prototype

```
const std::vector<std::tuple<int,int,float>> & TemplateDescription::GetEdgeWeights(const std::string & edgeMapName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501663)

<a id="sym-500728"></a>

## TemplateDescription::GetAssetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 48 · prototype

```
const Mesh<float> & TemplateDescription::GetAssetTopology(const std::string & assetName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501666)

<a id="sym-500729"></a>

## TemplateDescription::HasAssetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 49 · function

```
bool TemplateDescription::HasAssetTopology(const std::string & assetName) const
```

AST · строки 49–49

```
49 Возвращает m_assetTopologies.find(assetName) != m_assetTopologies.end()
```

<a id="sym-500730"></a>

## TemplateDescription::HasAssetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 50 · function

```
bool TemplateDescription::HasAssetVertexWeights(const std::string & assetName) const
```

AST · строки 50–50

```
50 Возвращает m_assetVertexWeights.find(assetName) != m_assetVertexWeights.end()
```

<a id="sym-500731"></a>

## TemplateDescription::HasAssetVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 51 · prototype

```
bool TemplateDescription::HasAssetVertexWeights(const std::string & assetName,const std::string & maskName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501664)

<a id="sym-500732"></a>

## TemplateDescription::HasAssetSymmetries

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 53 · function

```
bool TemplateDescription::HasAssetSymmetries(const std::string & assetName) const
```

AST · строки 53–53

```
53 Возвращает m_assetSymmetryMappings.find(assetName) != m_assetSymmetryMappings.end()
```

<a id="sym-500733"></a>

## TemplateDescription::GetAssetSymmetryMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 54 · function

```
const SymmetryMapping & TemplateDescription::GetAssetSymmetryMapping(const std::string & assetName) const
```

Границы Ctags · строки 54–54

```
54 Возвращает m_assetSymmetryMappings.find(assetName)->second
```

<a id="sym-500734"></a>

## TemplateDescription::GetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 56 · function

```
const MeshLandmarks<float> & TemplateDescription::GetMeshLandmarks() const
```

Границы Ctags · строки 56–56

```
56 Возвращает m_meshLandmarks
```

<a id="sym-500735"></a>

## TemplateDescription::GetEyeLeftMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 57 · function

```
const MeshLandmarks<float> & TemplateDescription::GetEyeLeftMeshLandmarks() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_eyeLeftMeshLandmarks
```

<a id="sym-500736"></a>

## TemplateDescription::GetEyeRightMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 58 · function

```
const MeshLandmarks<float> & TemplateDescription::GetEyeRightMeshLandmarks() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_eyeRightMeshLandmarks
```

<a id="sym-500737"></a>

## TemplateDescription::GetTeethMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 59 · function

```
const MeshLandmarks<float> & TemplateDescription::GetTeethMeshLandmarks() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_teethMeshLandmarks
```

<a id="sym-500738"></a>

## TemplateDescription::GetAssetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 61 · prototype

```
const MeshLandmarks<float> & TemplateDescription::GetAssetMeshLandmarks(const std::string & assetName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501668)

<a id="sym-500739"></a>

## TemplateDescription::HasAssetTexture

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 63 · function

```
bool TemplateDescription::HasAssetTexture(const std::string & assetName) const
```

AST · строки 63–63

```
63 Возвращает m_assetTextureFilename.find(assetName) != m_assetTextureFilename.end()
```

<a id="sym-500740"></a>

## TemplateDescription::GetAssetTextureFilename

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 64 · prototype

```
const std::string & TemplateDescription::GetAssetTextureFilename(const std::string & assetName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501667)

<a id="sym-500741"></a>

## TemplateDescription::TextureFilename

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 66 · function

```
const std::string & TemplateDescription::TextureFilename() const
```

Границы Ctags · строки 66–66

```
66 Возвращает m_textureFilename
```

<a id="sym-500742"></a>

## TemplateDescription::HasSubdivMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 68 · function

```
bool TemplateDescription::HasSubdivMesh() const
```

AST · строки 68–68

```
68 Возвращает (m_subdivMesh.NumVertices() > 0)
```

<a id="sym-500743"></a>

## TemplateDescription::SubdivMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 69 · function

```
const Mesh<float> & TemplateDescription::SubdivMesh() const
```

Границы Ctags · строки 69–69

```
69 Возвращает m_subdivMesh
```

<a id="sym-500744"></a>

## TemplateDescription::SubdivStencilWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 70 · function

```
const std::vector<std::tuple<int,int,float>> & TemplateDescription::SubdivStencilWeights() const
```

Границы Ctags · строки 70–70

```
70 Возвращает m_subdivStencilWeights
```

<a id="sym-500745"></a>

## TemplateDescription::VolumetricModelDirname

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 72 · function

```
const std::string & TemplateDescription::VolumetricModelDirname() const
```

Границы Ctags · строки 72–72

```
72 Возвращает m_volumetricModelDirname
```

<a id="sym-500746"></a>

## TemplateDescription::GetPredefinedInfluencesUpstream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 74 · function

```
std::map<std::string,std::vector<std::string>> TemplateDescription::GetPredefinedInfluencesUpstream() const
```

AST · строки 74–77

```
76 Возвращает m_predefinedInfluencedExpressionsUpstream
```

<a id="sym-500747"></a>

## TemplateDescription::GetPredefinedInfluencesDownstream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 79 · function

```
std::map<std::string,std::vector<std::string>> TemplateDescription::GetPredefinedInfluencesDownstream() const
```

AST · строки 79–82

```
81 Возвращает m_predefinedInfluencedExpressionsDownstream
```

<a id="sym-500748"></a>

## TemplateDescription::LoadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/TemplateDescription.h, строка 85 · prototype

```
bool TemplateDescription::LoadJson(const std::string & jsonString,const std::string & baseDir,bool isFileBased)
```

[Разбор связанной реализации](symbols-0502.md#sym-501651)

<a id="sym-500749"></a>

## ThinPlateSplineWarper::ThinPlateSplineWarper

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ThinPlateSplineWarper.h, строка 23 · prototype

```
ThinPlateSplineWarper::ThinPlateSplineWarper(const Eigen::Matrix<T,D,-1> & sourcePoints,const Eigen::Matrix<T,D,-1> & targetPoints)
```

Комментарий исходника

```
Construct the warper from source points (D x n) and target points (D x n)
```

<a id="sym-500750"></a>

## ThinPlateSplineWarper::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ThinPlateSplineWarper.h, строка 26 · prototype

```
Eigen::Matrix<T,D,-1> ThinPlateSplineWarper::Apply(const Eigen::Matrix<T,D,-1> & points) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501670)

Комментарий исходника

```
! Warp a set of points
```

<a id="sym-500751"></a>

## ThinPlateSplineWarper::ComputeWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ThinPlateSplineWarper.h, строка 33 · prototype

```
void ThinPlateSplineWarper::ComputeWeights()
```

[Разбор связанной реализации](symbols-0502.md#sym-501671)

<a id="sym-500752"></a>

## ThinPlateSplineWarper::ComputeKernel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/ThinPlateSplineWarper.h, строка 34 · prototype

```
Eigen::Matrix<T,-1,-1> ThinPlateSplineWarper::ComputeKernel(const Eigen::Matrix<T,D,-1> & A,const Eigen::Matrix<T,D,-1> & B) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501672)

<a id="sym-500753"></a>

## UpdateHeadMeshSkinningWeightsFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/UpdateHeadMeshSkinningWeightsFromBody.h, строка 49 · prototype

```
void UpdateHeadMeshSkinningWeightsFromBody(const SparseMatrix<T> & skinningWeightsHead,const SparseMatrix<T> & skinningWeightsCombinedBody,const SkinningWeightUpdateParams<T> & skinningWeightUpdateParams,Eigen::Matrix<T,-1,-1> & updatedHeadSkinningWeightsDense,std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (true))
```

Комментарий исходника

```
Take the supplied skinning weights for head and body rigs, and update the head from the body for the specified mesh name to give updatedHeadSkinningWeightsDense as the output.
This gives the results for a single mesh / lod.
A neck blend mask is used to blend skinning weights from the neck (on the body) with those on the head, and the neck seam is snapped to exactly match the skinning weights on the 
body. Output weights are in a dense matrix. We assume that the first n rows of the combined body skinning weights correspond to identical vertices in the head mesh; for 
even head lods this will be the case, but for odd head lods this will not be the case, and special handling is needed to prepare the data for this function. Only the skinning weights
corresponding to head vertices are used from skinningWeightsCombinedBody.
@param[in] skinningWeightsHead: a sparse matrix of n head mesh vertices rows x n head mesh joints columns containing the original skinning weights for the head mesh
@param[in] skinningWeightsCombinedBody: a sparse matrix of n combined body vertices rows x n combined body joints containing the skinning weights for the combined body
@param[in] skinningWeightUpdateParams: a struct containing the parameters used to perform the calculation (see above)
@param[out] updatedHeadSkinningWeightsDense: on completion contains a dense matrix containing the updated skinning weights for the head mesh for each vertex for each joint. Weights are normalized such that 
they sum to 1 for each vertex and no more than the original non-zero skinning weights should have non-zero values
```

<a id="sym-500754"></a>

## UpdateHeadMeshSkinningWeightsFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/UpdateHeadMeshSkinningWeightsFromBody.h, строка 69 · prototype

```
void UpdateHeadMeshSkinningWeightsFromBody(const RigGeometry<T> & headRigGeometry,const std::vector<SparseMatrix<T>> & combinedBodySkinningWeights,const std::map<std::string,std::pair<int,SnapConfig<T>>> & neckBodySnapConfig,const std::vector<std::shared_ptr<VertexWeights<T>>> & headVertexSkinningWeightsMasks,const std::vector<std::pair<int,bool>> & bodyFaceJointMapping,const std::vector<std::pair<int,bool>> & faceBodyJointMapping,const std::map<int,std::vector<std::pair<bool,BarycentricCoordinates<T>>>> & barycentricCoordinatesForOddLods,std::vector<Eigen::Matrix<T,-1,-1>> & updatedHeadSkinningWeights,std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (true))
```

[Разбор связанной реализации](symbols-0502.md#sym-501675)

Комментарий исходника

```
Take the supplied head and combined body rigs, and update the head from the body to give updatedHeadSkinningWeightsMap as the output. Results are provided for the head mesh at each lod.
A set of neck blend masks is used to blend skinning weights from the neck (on the body) with those on the head, and in each case the neck seam is snapped to exactly match the skinning weights on the 
body. Output weights are in a dense matrix for each lod. 
@param[in] headRigGeometry: the rig geometry of the head rig which we want the updated skinning weights for
@param[in] combinedBodySkinningWeights: a vector of combined body skinning weights at each lod
@param[in] neckBodySnapConfig: a set of snap configs defining the mapping between body and head for the neck seam at each lod
@param[in] bodyFaceJointMapping: a vector for each combined body rig joint which gives the corresponding face rig joint index (or -1 if not present), and a flag set to true if there is a correspondence or false if not
@param[in] faceBodyJointMapping: a vector for each face rig joint which gives the corresponding combined body rig joint index (or if no direct correspondence, contains the face rig parent joint id which maps directly to the body), 
and a flag set to true if there is a direct correspondence or false if not
@params[in] barycentricCoordinatesForOddLods: a map of (face) lod number to a vector which must contain, for each ODD numbered lod, for each vertex in the previous face lod, i) a flag saying whether the barycentric
coordinates are valid and ii) barycentric coordinates for how to map the vertex from the previous lod onto the mesh for the current lod. 
@param[out] updatedHeadSkinningWeights: on completion contains a vector of skinning weight matrices at each lod. Each skinning matrix is represented as a dense matrix containing the updated skinning weights for the 
head mesh for each vertex for each joint. Weights are normalized such that they sum to 1 for each vertex and no more than the original non-zero skinning weights should have non-zero values
@param[in] taskThreadPool: a thread pool which operations will be parallelized over
```

<a id="sym-500755"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 22 · prototype

```
VertexWeights::VertexWeights()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500756"></a>

## VertexWeights::~VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 23 · prototype

```
VertexWeights::~VertexWeights()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500757"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 24 · prototype

```
VertexWeights::VertexWeights(VertexWeights &&)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500758"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 25 · prototype

```
VertexWeights::VertexWeights(const VertexWeights &)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500759"></a>

## VertexWeights::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 26 · prototype

```
VertexWeights & VertexWeights::operator =(VertexWeights &&)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500760"></a>

## VertexWeights::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 27 · prototype

```
VertexWeights & VertexWeights::operator =(const VertexWeights &)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-500761"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 30 · prototype

```
VertexWeights::VertexWeights(int numVertices,T weightForAll)
```

Комментарий исходника

```
! constructor of weights of size @p numVertices and weights @p weightForAll
```

<a id="sym-500762"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 33 · prototype

```
VertexWeights::VertexWeights(const JsonElement & json,const std::string & weightsName,int numVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501677)

Комментарий исходника

```
! constructor loading weights @p weightsName from json @p json targeting a mask of size @p numVertices
```

<a id="sym-500763"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 36 · prototype

```
VertexWeights::VertexWeights(const std::string & filename,const std::string & weightsName,int numVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501678)

Комментарий исходника

```
! constructor loading weights @p weightsName from file @p filename (either .json or .csv file) targeting a mask of size @p numVertices
```

<a id="sym-500764"></a>

## VertexWeights::VertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 39 · prototype

```
VertexWeights::VertexWeights(const Eigen::VectorX<T> & weights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501679)

Комментарий исходника

```
! constructor using weight @p weights
```

<a id="sym-500765"></a>

## VertexWeights::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 41 · function

```
int VertexWeights::NumVertices() const
```

AST · строки 41–41

```
41 Возвращает int(m_weights.size())
```

<a id="sym-500766"></a>

## VertexWeights::Weights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 43 · function

```
const Eigen::VectorX<T> & VertexWeights::Weights() const
```

Границы Ctags · строки 43–43

```
43 Возвращает m_weights
```

<a id="sym-500767"></a>

## VertexWeights::NonzeroVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 45 · function

```
const std::vector<int> & VertexWeights::NonzeroVertices() const
```

Границы Ctags · строки 45–45

```
45 Возвращает m_nonzeroVertices
```

<a id="sym-500768"></a>

## VertexWeights::NonzeroVerticesAndWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 47 · function

```
const std::vector<std::pair<int,T>> & VertexWeights::NonzeroVerticesAndWeights() const
```

Границы Ctags · строки 47–47

```
47 Возвращает m_nonzeroVerticesAndWeights
```

<a id="sym-500769"></a>

## VertexWeights::Save

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 50 · prototype

```
void VertexWeights::Save(JsonElement & json,const std::string & weightsName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501680)

Комментарий исходника

```
! Saves the vertex weights to a json structure using name @p weightsName
```

<a id="sym-500770"></a>

## VertexWeights::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 53 · prototype

```
void VertexWeights::Load(const JsonElement & json,const std::string & weightsName,int numVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501681)

Комментарий исходника

```
! Loads the vertex weights from a json dictionary with key @p weightsName targeting a mask of size @p numVertices
```

<a id="sym-500771"></a>

## VertexWeights::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 56 · prototype

```
void VertexWeights::Load(const std::string & filename,const std::string & weightsName,int numVertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501683)

Комментарий исходника

```
! Loads the vertex weights @p weightsName from a file @p filename (either .json or .csv file) targeting a mask of size @p numVertices
```

<a id="sym-500772"></a>

## VertexWeights::LoadAllVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 59 · prototype

```
std::map<std::string,VertexWeights> VertexWeights::LoadAllVertexWeights(const JsonElement & json,int numVertices)
```

Комментарий исходника

```
! Loads all vertex weights from json file @p json targeting a mask of size @p numVertices
```

<a id="sym-500773"></a>

## VertexWeights::LoadAllVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 62 · prototype

```
std::map<std::string,VertexWeights> VertexWeights::LoadAllVertexWeights(const std::string & fileOrDirectory,int numVertices)
```

Комментарий исходника

```
! Loads all vertex weights from file or directory @p fileOrDirectory (either .json or directory of .csv files) targeting a mask of size @p numVertices
```

<a id="sym-500774"></a>

## VertexWeights::SaveToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 65 · prototype

```
void VertexWeights::SaveToJson(const std::string & filename,const std::map<std::string,VertexWeights<T>> & vertexWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501686)

Комментарий исходника

```
! Saves all vertex weights @p vertexWeights to json file @p filename
```

<a id="sym-500775"></a>

## VertexWeights::SaveToDirectory

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 68 · prototype

```
void VertexWeights::SaveToDirectory(const std::string & dirname,const std::map<std::string,VertexWeights<T>> & vertexWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501687)

Комментарий исходника

```
! Saves all vertex weights @p vertexWeights to directory @p dirname as CSV files
```

<a id="sym-500776"></a>

## VertexWeights::Invert

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 71 · prototype

```
void VertexWeights::Invert()
```

[Разбор связанной реализации](symbols-0502.md#sym-501689)

Комментарий исходника

```
! Inverts the vertex weights i.e. weight = 1 - weight
```

<a id="sym-500777"></a>

## VertexWeights::Inverted

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 74 · prototype

```
VertexWeights VertexWeights::Inverted() const
```

Комментарий исходника

```
! @return vertex weights that are inverted i.e. weight = 1- weight
```

<a id="sym-500778"></a>

## VertexWeights::Cast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 77 · function

```
VertexWeights<S> VertexWeights::Cast() const
```

AST · строки 77–80

```
79 Возвращает VertexWeights<S>(Weights().template cast<S>())
```

<a id="sym-500779"></a>

## VertexWeights::CalculateNonzeroData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/VertexWeights.h, строка 83 · prototype

```
void VertexWeights::CalculateNonzeroData()
```

[Разбор связанной реализации](symbols-0502.md#sym-501688)

<a id="sym-500780"></a>

## DeformationModel::DeformationModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 17 · prototype

```
DeformationModel::DeformationModel()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500781"></a>

## DeformationModel::~DeformationModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 18 · function

```
DeformationModel::~DeformationModel()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-500782"></a>

## DeformationModel::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 21 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModel::EvaluateVertices(Context<T> * context)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500783"></a>

## DeformationModel::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 24 · prototype

```
Cost<T> DeformationModel::EvaluateModelConstraints(Context<T> * context)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500784"></a>

## DeformationModel::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 27 · prototype

```
const Configuration & DeformationModel::GetConfiguration() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500785"></a>

## DeformationModel::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModel.h, строка 30 · prototype

```
void DeformationModel::SetConfiguration(const Configuration & config)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500786"></a>

## DeformationModelIdentity::DeformationModelIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 16 · prototype

```
DeformationModelIdentity::DeformationModelIdentity()
```

[Разбор связанной реализации](symbols-0502.md#sym-501691)

<a id="sym-500787"></a>

## DeformationModelIdentity::DeformationModelIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 18 · prototype

```
DeformationModelIdentity::DeformationModelIdentity(DeformationModelIdentity && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501693)

<a id="sym-500788"></a>

## DeformationModelIdentity::DeformationModelIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 19 · prototype

```
DeformationModelIdentity::DeformationModelIdentity(const DeformationModelIdentity & other)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500789"></a>

## DeformationModelIdentity::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 20 · prototype

```
DeformationModelIdentity & DeformationModelIdentity::operator =(DeformationModelIdentity && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500790"></a>

## DeformationModelIdentity::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 21 · prototype

```
DeformationModelIdentity & DeformationModelIdentity::operator =(const DeformationModelIdentity & other)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500791"></a>

## DeformationModelIdentity::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 24 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelIdentity::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501695)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500792"></a>

## DeformationModelIdentity::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 25 · prototype

```
Cost<T> DeformationModelIdentity::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501696)

<a id="sym-500793"></a>

## DeformationModelIdentity::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 26 · prototype

```
const Configuration & DeformationModelIdentity::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501697)

<a id="sym-500794"></a>

## DeformationModelIdentity::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 27 · prototype

```
void DeformationModelIdentity::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501698)

<a id="sym-500795"></a>

## DeformationModelIdentity::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 30 · prototype

```
void DeformationModelIdentity::LoadModel(const std::string & identityModelFileOrJsonString)
```

[Разбор связанной реализации](symbols-0502.md#sym-501699)

Комментарий исходника

```
! Load the identity model
```

<a id="sym-500796"></a>

## DeformationModelIdentity::NumParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 33 · prototype

```
int DeformationModelIdentity::NumParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501700)

Комментарий исходника

```
! @returns the number of parameters
```

<a id="sym-500797"></a>

## DeformationModelIdentity::ResetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 36 · prototype

```
void DeformationModelIdentity::ResetParameters()
```

[Разбор связанной реализации](symbols-0502.md#sym-501701)

Комментарий исходника

```
! Resets the model parameters to default.
```

<a id="sym-500798"></a>

## DeformationModelIdentity::ModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 39 · prototype

```
const Vector<T> & DeformationModelIdentity::ModelParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501702)

Комментарий исходника

```
! @returns the current model parameters
```

<a id="sym-500799"></a>

## DeformationModelIdentity::SetModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 42 · prototype

```
void DeformationModelIdentity::SetModelParameters(const Vector<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501703)

Комментарий исходника

```
! @returns sets the current model parameters
```

<a id="sym-500800"></a>

## DeformationModelIdentity::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 45 · prototype

```
Eigen::Matrix<T,3,-1> DeformationModelIdentity::DeformedVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501704)

Комментарий исходника

```
! Returns the deformed vertex positions without any rigid transformation
```

<a id="sym-500801"></a>

## DeformationModelIdentity::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 48 · prototype

```
void DeformationModelIdentity::SetRigidTransformation(const Affine<T,3,3> & affine)
```

[Разбор связанной реализации](symbols-0502.md#sym-501705)

Комментарий исходника

```
! Set the current rigid transformation
```

<a id="sym-500802"></a>

## DeformationModelIdentity::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelIdentity.h, строка 51 · prototype

```
Affine<T,3,3> DeformationModelIdentity::RigidTransformation() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501706)

Комментарий исходника

```
! Returns the current rigid transformation
```

<a id="sym-500803"></a>

## DeformationModelRegionBlend::DeformationModelRegionBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 19 · prototype

```
DeformationModelRegionBlend::DeformationModelRegionBlend()
```

[Разбор связанной реализации](symbols-0502.md#sym-501707)

<a id="sym-500804"></a>

## DeformationModelRegionBlend::DeformationModelRegionBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 21 · prototype

```
DeformationModelRegionBlend::DeformationModelRegionBlend(DeformationModelRegionBlend && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501709)

<a id="sym-500805"></a>

## DeformationModelRegionBlend::DeformationModelRegionBlend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 22 · prototype

```
DeformationModelRegionBlend::DeformationModelRegionBlend(const DeformationModelRegionBlend & other)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500806"></a>

## DeformationModelRegionBlend::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 23 · prototype

```
DeformationModelRegionBlend & DeformationModelRegionBlend::operator =(DeformationModelRegionBlend && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500807"></a>

## DeformationModelRegionBlend::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 24 · prototype

```
DeformationModelRegionBlend & DeformationModelRegionBlend::operator =(const DeformationModelRegionBlend & other)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500808"></a>

## DeformationModelRegionBlend::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 27 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRegionBlend::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501711)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500809"></a>

## DeformationModelRegionBlend::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 28 · prototype

```
Cost<T> DeformationModelRegionBlend::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501712)

<a id="sym-500810"></a>

## DeformationModelRegionBlend::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 29 · prototype

```
const Configuration & DeformationModelRegionBlend::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501713)

<a id="sym-500811"></a>

## DeformationModelRegionBlend::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 30 · prototype

```
void DeformationModelRegionBlend::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501714)

<a id="sym-500812"></a>

## DeformationModelRegionBlend::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 33 · prototype

```
void DeformationModelRegionBlend::LoadModel(const std::string & regionBlendModelFile)
```

[Разбор связанной реализации](symbols-0502.md#sym-501715)

Комментарий исходника

```
! Load the region blend model
```

<a id="sym-500813"></a>

## DeformationModelRegionBlend::NumParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 36 · prototype

```
int DeformationModelRegionBlend::NumParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501717)

Комментарий исходника

```
! @returns the number of parameters
```

<a id="sym-500814"></a>

## DeformationModelRegionBlend::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 39 · prototype

```
int DeformationModelRegionBlend::NumVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501718)

Комментарий исходника

```
! @returns number of vertices.
```

<a id="sym-500815"></a>

## DeformationModelRegionBlend::ResetParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 42 · prototype

```
void DeformationModelRegionBlend::ResetParameters()
```

[Разбор связанной реализации](symbols-0502.md#sym-501719)

Комментарий исходника

```
! Resets the model parameters to default.
```

<a id="sym-500816"></a>

## DeformationModelRegionBlend::ModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 45 · prototype

```
const Vector<T> & DeformationModelRegionBlend::ModelParameters() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501720)

Комментарий исходника

```
! @returns the current model parameters
```

<a id="sym-500817"></a>

## DeformationModelRegionBlend::SetModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 48 · prototype

```
void DeformationModelRegionBlend::SetModelParameters(const Vector<T> & params)
```

[Разбор связанной реализации](symbols-0502.md#sym-501721)

Комментарий исходника

```
! @returns sets the current model parameters
```

<a id="sym-500818"></a>

## DeformationModelRegionBlend::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 51 · prototype

```
Eigen::Matrix<T,3,-1> DeformationModelRegionBlend::DeformedVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501722)

Комментарий исходника

```
! @returns the deformed vertex positions without any rigid transformation
```

<a id="sym-500819"></a>

## DeformationModelRegionBlend::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 54 · prototype

```
void DeformationModelRegionBlend::SetRigidTransformation(const Affine<T,3,3> & affine)
```

[Разбор связанной реализации](symbols-0502.md#sym-501723)

Комментарий исходника

```
! Set the current rigid transformation
```

<a id="sym-500820"></a>

## DeformationModelRegionBlend::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 57 · prototype

```
Affine<T,3,3> DeformationModelRegionBlend::RigidTransformation() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501724)

Комментарий исходника

```
! @returns the current rigid transformation
```

<a id="sym-500821"></a>

## DeformationModelRegionBlend::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 60 · prototype

```
BoundedVectorVariable<T> * DeformationModelRegionBlend::Variable()
```

[Разбор связанной реализации](symbols-0502.md#sym-501725)

Комментарий исходника

```
! @returns the variable representing the parameters
```

<a id="sym-500822"></a>

## DeformationModelRegionBlend::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 63 · prototype

```
T DeformationModelRegionBlend::Scale() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501726)

Комментарий исходника

```
! @returns the scale of the model
```

<a id="sym-500823"></a>

## DeformationModelRegionBlend::ScalingPivot

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 66 · prototype

```
Eigen::Vector3<T> DeformationModelRegionBlend::ScalingPivot() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501727)

Комментарий исходника

```
! @returns the pivot which is used for scaling i.e. scaled_model = scale (model - scaling_pivot) + scaling_pivot
```

<a id="sym-500824"></a>

## DeformationModelRegionBlend::SetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 69 · prototype

```
void DeformationModelRegionBlend::SetModel(const std::shared_ptr<const RegionBlendModel<T>> & regionBlendModel)
```

[Разбор связанной реализации](symbols-0502.md#sym-501716)

Комментарий исходника

```
! Set the region blend model (copy)
```

<a id="sym-500825"></a>

## DeformationModelRegionBlend::RegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 71 · prototype

```
const std::vector<std::string> & DeformationModelRegionBlend::RegionNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501728)

<a id="sym-500826"></a>

## DeformationModelRegionBlend::SetRegionNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 72 · prototype

```
void DeformationModelRegionBlend::SetRegionNames(const std::vector<std::string> & regionNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501729)

<a id="sym-500827"></a>

## DeformationModelRegionBlend::SetRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 73 · prototype

```
void DeformationModelRegionBlend::SetRegion(const std::string & regionName,const Vector<T> & regionData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501730)

<a id="sym-500828"></a>

## DeformationModelRegionBlend::SetRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 74 · prototype

```
void DeformationModelRegionBlend::SetRegions(const std::map<std::string,Vector<T>> & regions)
```

[Разбор связанной реализации](symbols-0502.md#sym-501731)

<a id="sym-500829"></a>

## DeformationModelRegionBlend::CharacterNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 76 · prototype

```
const std::vector<std::string> & DeformationModelRegionBlend::CharacterNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501732)

<a id="sym-500830"></a>

## DeformationModelRegionBlend::SetCharacterNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 77 · prototype

```
void DeformationModelRegionBlend::SetCharacterNames(const std::vector<std::string> & charNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501733)

<a id="sym-500831"></a>

## DeformationModelRegionBlend::SetCharacter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 78 · prototype

```
void DeformationModelRegionBlend::SetCharacter(const std::string & charName,const Eigen::Matrix<T,3,-1> & charData)
```

[Разбор связанной реализации](symbols-0502.md#sym-501734)

<a id="sym-500832"></a>

## DeformationModelRegionBlend::SetCharacters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 79 · prototype

```
void DeformationModelRegionBlend::SetCharacters(const std::map<std::string,Eigen::Matrix<T,3,-1>> & characters)
```

[Разбор связанной реализации](symbols-0502.md#sym-501735)

<a id="sym-500833"></a>

## DeformationModelRegionBlend::SetArchetype

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 81 · prototype

```
void DeformationModelRegionBlend::SetArchetype(const Eigen::Matrix<T,3,-1> & archetype)
```

[Разбор связанной реализации](symbols-0502.md#sym-501736)

<a id="sym-500834"></a>

## DeformationModelRegionBlend::SetSymmetricRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 83 · prototype

```
void DeformationModelRegionBlend::SetSymmetricRegions(const std::vector<std::pair<std::string,std::string>> & symmetricRegions)
```

[Разбор связанной реализации](symbols-0502.md#sym-501737)

<a id="sym-500835"></a>

## DeformationModelRegionBlend::GenerateModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRegionBlend.h, строка 85 · prototype

```
void DeformationModelRegionBlend::GenerateModel()
```

[Разбор связанной реализации](symbols-0502.md#sym-501738)

<a id="sym-500836"></a>

## DeformationModelRigLogic::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 22 · function

```
const char * DeformationModelRigLogic::ConfigName()
```

AST · строки 22–22

```
22 Возвращает "RigLogic Deformation Model Configuration"
```

<a id="sym-500837"></a>

## DeformationModelRigLogic::DeformationModelRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 24 · prototype

```
DeformationModelRigLogic::DeformationModelRigLogic()
```

[Разбор связанной реализации](symbols-0502.md#sym-501739)

<a id="sym-500838"></a>

## DeformationModelRigLogic::DeformationModelRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 26 · prototype

```
DeformationModelRigLogic::DeformationModelRigLogic(DeformationModelRigLogic && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501741)

<a id="sym-500839"></a>

## DeformationModelRigLogic::DeformationModelRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 27 · prototype

```
DeformationModelRigLogic::DeformationModelRigLogic(const DeformationModelRigLogic & other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501743)

<a id="sym-500840"></a>

## DeformationModelRigLogic::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 28 · prototype

```
DeformationModelRigLogic & DeformationModelRigLogic::operator =(DeformationModelRigLogic && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500841"></a>

## DeformationModelRigLogic::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 29 · prototype

```
DeformationModelRigLogic & DeformationModelRigLogic::operator =(const DeformationModelRigLogic & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500842"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 32 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRigLogic::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501745)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500843"></a>

## DeformationModelRigLogic::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 33 · prototype

```
Cost<T> DeformationModelRigLogic::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501759)

<a id="sym-500844"></a>

## DeformationModelRigLogic::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 34 · prototype

```
const Configuration & DeformationModelRigLogic::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501760)

<a id="sym-500845"></a>

## DeformationModelRigLogic::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 35 · prototype

```
void DeformationModelRigLogic::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501761)

<a id="sym-500846"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 38 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRigLogic::EvaluateVertices(Context<T> * context,int lod,int meshIndex,bool withRigid)
```

[Разбор связанной реализации](symbols-0502.md#sym-501747)

Комментарий исходника

```
! Evaluates the vertices of the mesh at index @p meshIndex
```

<a id="sym-500847"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 41 · prototype

```
std::vector<DiffDataMatrix<T,3,-1>> DeformationModelRigLogic::EvaluateVertices(Context<T> * context,int lod,const std::vector<int> & meshIndices,bool withRigid)
```

[Разбор связанной реализации](symbols-0502.md#sym-501751)

Комментарий исходника

```
! Evaluates the vertices of multiple meshes
```

<a id="sym-500848"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 44 · prototype

```
void DeformationModelRigLogic::EvaluateVertices(Context<T> * context,int lod,const std::vector<int> & meshIndices,bool withRigid,typename RigGeometry<T>::State & state)
```

[Разбор связанной реализации](symbols-0502.md#sym-501750)

Комментарий исходника

```
! Evaluates the vertices of multiple meshes
```

<a id="sym-500849"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 47 · prototype

```
void DeformationModelRigLogic::EvaluateVertices(const DiffDataAffine<T,3,3> & rigid,const DiffData<T> & guiControls,int lod,const std::vector<int> & meshIndices,typename RigGeometry<T>::State & state) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501749)

Комментарий исходника

```
! Evaluates the vertices of multiple meshes
```

<a id="sym-500850"></a>

## DeformationModelRigLogic::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 54 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRigLogic::EvaluateVertices(Context<T> * context,int lod,const char * meshName,bool withRigid)
```

[Разбор связанной реализации](symbols-0502.md#sym-501746)

Комментарий исходника

```
! Evaluates the vertices of the mesh with name @p meshName
```

<a id="sym-500851"></a>

## DeformationModelRigLogic::EvaluateGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 57 · prototype

```
DiffData<T> DeformationModelRigLogic::EvaluateGuiControls(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501748)

Комментарий исходника

```
! Evaluates the gui controls
```

<a id="sym-500852"></a>

## DeformationModelRigLogic::EvaluateSymmetryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 60 · prototype

```
Cost<T> DeformationModelRigLogic::EvaluateSymmetryConstraints(const DiffData<T> & guiControls) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501758)

Комментарий исходника

```
! Evaluates the symmetry model constraint
```

<a id="sym-500853"></a>

## DeformationModelRigLogic::EvaluateMutuallyExclusivePairConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 63 · prototype

```
Cost<T> DeformationModelRigLogic::EvaluateMutuallyExclusivePairConstraints(const DiffData<T> & guiControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501754)

Комментарий исходника

```
! Evaluate the constraint for mutually exclusive pairs of GUI control activations
```

<a id="sym-500854"></a>

## DeformationModelRigLogic::EvaluateMutuallyExclusiveTripleConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 66 · prototype

```
Cost<T> DeformationModelRigLogic::EvaluateMutuallyExclusiveTripleConstraints(const DiffData<T> & guiControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501755)

Комментарий исходника

```
! Evaluate the constraint for mutually exclusive triples of GUI control activations ie not all three controls can be activated at the same time
```

<a id="sym-500855"></a>

## DeformationModelRigLogic::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 69 · prototype

```
void DeformationModelRigLogic::SetRig(const std::shared_ptr<const Rig<T>> & rig)
```

[Разбор связанной реализации](symbols-0502.md#sym-501762)

Комментарий исходника

```
! Set the RigLogic and geometry (required)
```

<a id="sym-500856"></a>

## DeformationModelRigLogic::GetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 72 · prototype

```
const std::shared_ptr<const Rig<T>> & DeformationModelRigLogic::GetRig() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501763)

Комментарий исходника

```
! Get the current rig
```

<a id="sym-500857"></a>

## DeformationModelRigLogic::SetRigLogicSolveControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 75 · prototype

```
void DeformationModelRigLogic::SetRigLogicSolveControls(std::shared_ptr<const RigLogicSolveControls<T>> rigLogicSolveControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501764)

Комментарий исходника

```
! Set the RigLogicSolveControls (optional - set to nullptr to use full riglogic)
```

<a id="sym-500858"></a>

## DeformationModelRigLogic::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 78 · prototype

```
void DeformationModelRigLogic::SetRigidTransformation(const Affine<T,3,3> & affine)
```

[Разбор связанной реализации](symbols-0502.md#sym-501767)

Комментарий исходника

```
! Set the current rigid transformation
```

<a id="sym-500859"></a>

## DeformationModelRigLogic::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 81 · prototype

```
Affine<T,3,3> DeformationModelRigLogic::RigidTransformation() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501768)

Комментарий исходника

```
! Returns the current rigid transformation
```

<a id="sym-500860"></a>

## DeformationModelRigLogic::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 84 · prototype

```
Eigen::Matrix<T,3,-1> DeformationModelRigLogic::DeformedVertices(int meshIndex)
```

[Разбор связанной реализации](symbols-0502.md#sym-501769)

Комментарий исходника

```
! Returns the deformed vertex positions for mesh @p meshIndex
```

<a id="sym-500861"></a>

## DeformationModelRigLogic::GuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 87 · prototype

```
Eigen::VectorX<T> DeformationModelRigLogic::GuiControls() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501770)

Комментарий исходника

```
! @returns the current Gui controls
```

<a id="sym-500862"></a>

## DeformationModelRigLogic::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 90 · prototype

```
void DeformationModelRigLogic::SetGuiControls(const Eigen::VectorX<T> & guiControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501771)

Комментарий исходника

```
! Sets the Gui controls
```

<a id="sym-500863"></a>

## DeformationModelRigLogic::SolveControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 93 · prototype

```
const Eigen::VectorX<T> & DeformationModelRigLogic::SolveControls() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501772)

Комментарий исходника

```
! @returns the current solve control values
```

<a id="sym-500864"></a>

## DeformationModelRigLogic::SetSolveControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 96 · prototype

```
void DeformationModelRigLogic::SetSolveControls(const Eigen::VectorX<T> & controls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501773)

Комментарий исходника

```
! Set the solve control values
```

<a id="sym-500865"></a>

## DeformationModelRigLogic::SolveControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 99 · prototype

```
const std::vector<std::string> & DeformationModelRigLogic::SolveControlNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501774)

Комментарий исходника

```
! @returns the names of the solve controls
```

<a id="sym-500866"></a>

## DeformationModelRigLogic::SolveControlRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 102 · prototype

```
const Eigen::Matrix<T,2,-1> & DeformationModelRigLogic::SolveControlRanges() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501775)

Комментарий исходника

```
! @returns the ranges for eadch solve control
```

<a id="sym-500867"></a>

## DeformationModelRigLogic::SolveControlsToOptimize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 105 · prototype

```
const std::vector<bool> & DeformationModelRigLogic::SolveControlsToOptimize() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501776)

Комментарий исходника

```
! @returns which controls are optimized
```

<a id="sym-500868"></a>

## DeformationModelRigLogic::SetSolveControlsToOptimize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 108 · prototype

```
void DeformationModelRigLogic::SetSolveControlsToOptimize(const std::vector<bool> & controlsToOptimize)
```

[Разбор связанной реализации](symbols-0502.md#sym-501777)

Комментарий исходника

```
! Sets which controls are optimized
```

<a id="sym-500869"></a>

## DeformationModelRigLogic::SolveControlRegularizationScaling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 111 · prototype

```
const Eigen::VectorX<T> & DeformationModelRigLogic::SolveControlRegularizationScaling() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501765)

Комментарий исходника

```
! @returns the regularization scaling per control
```

<a id="sym-500870"></a>

## DeformationModelRigLogic::SetSolveControlRegularizationScaling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 114 · prototype

```
void DeformationModelRigLogic::SetSolveControlRegularizationScaling(const Eigen::VectorX<T> & regularizationScaling)
```

[Разбор связанной реализации](symbols-0502.md#sym-501766)

Комментарий исходника

```
! Sets the regularization scaling per control
```

<a id="sym-500871"></a>

## DeformationModelRigLogic::SolveControlVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 117 · prototype

```
BoundedVectorVariable<T> * DeformationModelRigLogic::SolveControlVariable()
```

[Разбор связанной реализации](symbols-0502.md#sym-501778)

Комментарий исходника

```
! @returns a pointer to the underlying solve control variable
```

<a id="sym-500872"></a>

## DeformationModelRigLogic::MeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 120 · prototype

```
int DeformationModelRigLogic::MeshIndex(const char * meshName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501779)

Комментарий исходника

```
! @returns the mesh index for the mesh with name @p name
```

<a id="sym-500873"></a>

## DeformationModelRigLogic::LeftEyeMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 123 · prototype

```
int DeformationModelRigLogic::LeftEyeMeshIndex() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501780)

Комментарий исходника

```
! @returns the mesh index of the left eye mesh
```

<a id="sym-500874"></a>

## DeformationModelRigLogic::RightEyeMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 126 · prototype

```
int DeformationModelRigLogic::RightEyeMeshIndex() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501781)

Комментарий исходника

```
! @returns the mesh index of the right eye mesh
```

<a id="sym-500875"></a>

## DeformationModelRigLogic::TeethMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 129 · prototype

```
int DeformationModelRigLogic::TeethMeshIndex() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501782)

Комментарий исходника

```
! @return the mesh index of the teeth mesh
```

<a id="sym-500876"></a>

## DeformationModelRigLogic::SymmetricControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 136 · prototype

```
const std::vector<std::tuple<std::string,std::string,T>> & DeformationModelRigLogic::SymmetricControls() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501783)

Комментарий исходника

```
@returns the symmetric controls that are be enforced as model constraints e.g. CTRL_L_mouth_funnelU.ty and CTRL_R_mouth_funnelU.ty should be activated in
the same way.
         This represents a L2 constraints of the form w * || rigControl[id1] - rigControl[id2] ||_2^2
```

<a id="sym-500877"></a>

## DeformationModelRigLogic::SetSymmetricControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 139 · prototype

```
void DeformationModelRigLogic::SetSymmetricControls(const std::vector<std::tuple<std::string,std::string,T>> & symmetricControls)
```

[Разбор связанной реализации](symbols-0502.md#sym-501784)

Комментарий исходника

```
! Sets symmetric controls. @see SymmetricControls().
```

<a id="sym-500878"></a>

## DeformationModelRigLogic::SetMutuallyExclusiveControlPairs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 142 · prototype

```
void DeformationModelRigLogic::SetMutuallyExclusiveControlPairs(const std::vector<std::tuple<std::string,std::string,T>> & controlNamesAndWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501752)

Комментарий исходника

```
! Sets mutual exclusivity pairs of controls.
```

<a id="sym-500879"></a>

## DeformationModelRigLogic::SetMutuallyExclusiveControlTriples

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigLogic.h, строка 145 · prototype

```
void DeformationModelRigLogic::SetMutuallyExclusiveControlTriples(const std::vector<std::tuple<std::string,std::string,std::string,T,T,T>> & controlNamesAndWeights)
```

[Разбор связанной реализации](symbols-0502.md#sym-501753)

Комментарий исходника

```
! Sets mutual exclusivity triples of controls. The three weights are i) weighting for the constraint, ii) sharpness: how fast the control is activated, and iii) startVal: the starting value for the activation
```

<a id="sym-500880"></a>

## DeformationModelRigid::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 16 · function

```
const char * DeformationModelRigid::ConfigName()
```

AST · строки 16–16

```
16 Возвращает "Rigid Deformation Model Configuration"
```

<a id="sym-500881"></a>

## DeformationModelRigid::DeformationModelRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 18 · prototype

```
DeformationModelRigid::DeformationModelRigid()
```

[Разбор связанной реализации](symbols-0502.md#sym-501785)

<a id="sym-500882"></a>

## DeformationModelRigid::DeformationModelRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 20 · prototype

```
DeformationModelRigid::DeformationModelRigid(DeformationModelRigid && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501787)

<a id="sym-500883"></a>

## DeformationModelRigid::DeformationModelRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 21 · prototype

```
DeformationModelRigid::DeformationModelRigid(const DeformationModelRigid & other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501789)

<a id="sym-500884"></a>

## DeformationModelRigid::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 22 · prototype

```
DeformationModelRigid & DeformationModelRigid::operator =(DeformationModelRigid && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500885"></a>

## DeformationModelRigid::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 23 · prototype

```
DeformationModelRigid & DeformationModelRigid::operator =(const DeformationModelRigid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500886"></a>

## DeformationModelRigid::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 26 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRigid::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501792)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500887"></a>

## DeformationModelRigid::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 27 · prototype

```
Cost<T> DeformationModelRigid::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501793)

<a id="sym-500888"></a>

## DeformationModelRigid::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 28 · prototype

```
const Configuration & DeformationModelRigid::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501794)

<a id="sym-500889"></a>

## DeformationModelRigid::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 29 · prototype

```
void DeformationModelRigid::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501795)

<a id="sym-500890"></a>

## DeformationModelRigid::EvaluateAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 32 · prototype

```
DiffDataAffine<T,3,3> DeformationModelRigid::EvaluateAffine(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501791)

Комментарий исходника

```
! Evaluate the affine transformation
```

<a id="sym-500891"></a>

## DeformationModelRigid::SetVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 35 · prototype

```
void DeformationModelRigid::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501796)

Комментарий исходника

```
! Set the current mesh (required)
```

<a id="sym-500892"></a>

## DeformationModelRigid::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 38 · prototype

```
void DeformationModelRigid::SetRigidTransformation(const Affine<T,3,3> & affine)
```

[Разбор связанной реализации](symbols-0502.md#sym-501797)

Комментарий исходника

```
! Set the current rigid transformation
```

<a id="sym-500893"></a>

## DeformationModelRigid::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigid.h, строка 41 · prototype

```
Affine<T,3,3> DeformationModelRigid::RigidTransformation() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501798)

Комментарий исходника

```
! Returns the current rigid transformation
```

<a id="sym-500894"></a>

## DeformationModelRigidScale::DeformationModelRigidScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 16 · prototype

```
DeformationModelRigidScale::DeformationModelRigidScale()
```

[Разбор связанной реализации](symbols-0502.md#sym-501799)

<a id="sym-500895"></a>

## DeformationModelRigidScale::DeformationModelRigidScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 18 · prototype

```
DeformationModelRigidScale::DeformationModelRigidScale(DeformationModelRigidScale && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501801)

<a id="sym-500896"></a>

## DeformationModelRigidScale::DeformationModelRigidScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 19 · prototype

```
DeformationModelRigidScale::DeformationModelRigidScale(const DeformationModelRigidScale & other)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500897"></a>

## DeformationModelRigidScale::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 20 · prototype

```
DeformationModelRigidScale & DeformationModelRigidScale::operator =(DeformationModelRigidScale && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500898"></a>

## DeformationModelRigidScale::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 21 · prototype

```
DeformationModelRigidScale & DeformationModelRigidScale::operator =(const DeformationModelRigidScale & other)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500899"></a>

## DeformationModelRigidScale::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 24 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelRigidScale::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501803)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500900"></a>

## DeformationModelRigidScale::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 25 · prototype

```
Cost<T> DeformationModelRigidScale::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501804)

<a id="sym-500901"></a>

## DeformationModelRigidScale::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 26 · prototype

```
const Configuration & DeformationModelRigidScale::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501805)

<a id="sym-500902"></a>

## DeformationModelRigidScale::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 27 · prototype

```
void DeformationModelRigidScale::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501806)

<a id="sym-500903"></a>

## DeformationModelRigidScale::SetVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 30 · prototype

```
void DeformationModelRigidScale::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501807)

Комментарий исходника

```
! Set the current mesh (required)
```

<a id="sym-500904"></a>

## DeformationModelRigidScale::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 39 · prototype

```
Affine<T,3,3> DeformationModelRigidScale::RigidTransformation(bool preScale) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501808)

Комментарий исходника

```
@returns the current rigid transformation either assuming the vertices are first scaled and then transformed, or alternatively first transformed and then
scaled.
Note that the deformation model first moves the vertices to the center of gravity before scaling and rotating the vertices. However, when retrieving the
transformation and scale, the customer needs to determine whether first to transform and then scale (preScale=false) or scale and then transform
(preScale=true)
```

<a id="sym-500905"></a>

## DeformationModelRigidScale::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 45 · prototype

```
void DeformationModelRigidScale::SetRigidTransformation(const Affine<T,3,3> & affine,bool preScale)
```

[Разбор связанной реализации](symbols-0502.md#sym-501809)

Комментарий исходника

```
Set the current rigid transformation either assuming the vertices are first scaled and then transformed, or alternatively first transformed and then
scaled.
```

<a id="sym-500906"></a>

## DeformationModelRigidScale::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelRigidScale.h, строка 48 · prototype

```
T DeformationModelRigidScale::Scale() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501810)

Комментарий исходника

```
! @returns the estimate scale
```

<a id="sym-500907"></a>

## DeformationModelVertex::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 16 · function

```
const char * DeformationModelVertex::ConfigName()
```

AST · строки 16–16

```
16 Возвращает "Per-vertex Deformation Model Configuration"
```

<a id="sym-500908"></a>

## DeformationModelVertex::DeformationModelVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 18 · prototype

```
DeformationModelVertex::DeformationModelVertex()
```

[Разбор связанной реализации](symbols-0502.md#sym-501811)

<a id="sym-500909"></a>

## DeformationModelVertex::DeformationModelVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 20 · prototype

```
DeformationModelVertex::DeformationModelVertex(DeformationModelVertex && other)
```

[Разбор связанной реализации](symbols-0502.md#sym-501813)

<a id="sym-500910"></a>

## DeformationModelVertex::DeformationModelVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 21 · prototype

```
DeformationModelVertex::DeformationModelVertex(const DeformationModelVertex & other)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-500911"></a>

## DeformationModelVertex::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 22 · prototype

```
DeformationModelVertex & DeformationModelVertex::operator =(DeformationModelVertex && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-500912"></a>

## DeformationModelVertex::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 23 · prototype

```
DeformationModelVertex & DeformationModelVertex::operator =(const DeformationModelVertex & other)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-500913"></a>

## DeformationModelVertex::EvaluateVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 26 · prototype

```
DiffDataMatrix<T,3,-1> DeformationModelVertex::EvaluateVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501816)

Комментарий исходника

```
! inherited from DeformationModel
```

<a id="sym-500914"></a>

## DeformationModelVertex::EvaluateModelConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 27 · prototype

```
Cost<T> DeformationModelVertex::EvaluateModelConstraints(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501817)

<a id="sym-500915"></a>

## DeformationModelVertex::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 28 · prototype

```
const Configuration & DeformationModelVertex::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501818)

<a id="sym-500916"></a>

## DeformationModelVertex::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 29 · prototype

```
void DeformationModelVertex::SetConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0502.md#sym-501819)

<a id="sym-500917"></a>

## DeformationModelVertex::EvaluateBothStabilizedAndTransformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 31 · prototype

```
std::pair<DiffDataMatrix<T,3,-1>,DiffDataMatrix<T,3,-1>> DeformationModelVertex::EvaluateBothStabilizedAndTransformedVertices(Context<T> * context)
```

[Разбор связанной реализации](symbols-0502.md#sym-501815)

<a id="sym-500918"></a>

## DeformationModelVertex::SetMeshTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 34 · prototype

```
void DeformationModelVertex::SetMeshTopology(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0502.md#sym-501820)

Комментарий исходника

```
! Set the mesh topolgy (required for model constraints)
```

<a id="sym-500919"></a>

## DeformationModelVertex::SetRestVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 37 · prototype

```
void DeformationModelVertex::SetRestVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501821)

Комментарий исходника

```
! Set the rest vertex positions (required)
```

<a id="sym-500920"></a>

## DeformationModelVertex::SetVertexOffsets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 40 · prototype

```
void DeformationModelVertex::SetVertexOffsets(const Eigen::Matrix<T,3,-1> & offsets)
```

[Разбор связанной реализации](symbols-0502.md#sym-501822)

Комментарий исходника

```
! Sets the vertex offsets (optional)
```

<a id="sym-500921"></a>

## DeformationModelVertex::VertexOffsets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 43 · prototype

```
Eigen::Matrix<T,3,-1> DeformationModelVertex::VertexOffsets() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501823)

Комментарий исходника

```
! Returns the vertex offsets
```

<a id="sym-500922"></a>

## DeformationModelVertex::DeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 46 · prototype

```
Eigen::Matrix<T,3,-1> DeformationModelVertex::DeformedVertices() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501824)

Комментарий исходника

```
! Returns the deformed vertex positions (RestVertices() + VertexOffsets())
```

<a id="sym-500923"></a>

## DeformationModelVertex::SetRigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 49 · prototype

```
void DeformationModelVertex::SetRigidTransformation(const Affine<T,3,3> & affine)
```

[Разбор связанной реализации](symbols-0502.md#sym-501825)

Комментарий исходника

```
! Set the current rigid transformation
```

<a id="sym-500924"></a>

## DeformationModelVertex::RigidTransformation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 52 · prototype

```
Affine<T,3,3> DeformationModelVertex::RigidTransformation() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501826)

Комментарий исходника

```
! Returns the current rigid transformation
```

<a id="sym-500925"></a>

## DeformationModelVertex::MakeVerticesConstant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 55 · prototype

```
void DeformationModelVertex::MakeVerticesConstant(const std::vector<int> & constantIndices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501827)

Комментарий исходника

```
! Make vertices with specified IDs constant.
```

<a id="sym-500926"></a>

## DeformationModelVertex::MakeVerticesMutable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/deformation_models/DeformationModelVertex.h, строка 58 · prototype

```
void DeformationModelVertex::MakeVerticesMutable()
```

[Разбор связанной реализации](symbols-0502.md#sym-501828)

Комментарий исходника

```
! Make all vertices mutable.
```

<a id="sym-500927"></a>

## LandmarkConfiguration::LandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 16 · prototype

```
LandmarkConfiguration::LandmarkConfiguration()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500928"></a>

## LandmarkConfiguration::LandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 17 · function

```
LandmarkConfiguration::LandmarkConfiguration(int numPoints,const std::map<std::string,int> & landmarkMapping,const std::map<std::string,std::vector<int>> & curvesMapping)
```

AST · строки 17–23

```
18 Инициализирует — : m_numPoints(numPoints) , m_landmarkMapping(landmarkMapping) , m_curvesMapping(curvesMapping)
21 Пустое тело функции.
```

<a id="sym-500929"></a>

## LandmarkConfiguration::LandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 25 · function

```
LandmarkConfiguration::LandmarkConfiguration(int numPoints,std::map<std::string,int> && landmarkMapping,std::map<std::string,std::vector<int>> && curvesMapping)
```

AST · строки 25–31

```
26 Инициализирует — : m_numPoints(numPoints) , m_landmarkMapping(landmarkMapping) , m_curvesMapping(curvesMapping)
29 Пустое тело функции.
```

<a id="sym-500930"></a>

## LandmarkConfiguration::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 33 · prototype

```
std::shared_ptr<LandmarkConfiguration> LandmarkConfiguration::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-500931"></a>

## LandmarkConfiguration::LoadConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 35 · prototype

```
bool LandmarkConfiguration::LoadConfiguration(const TITAN_NAMESPACE::JsonElement & j)
```

Реализация для этой записи пока не установлена.

<a id="sym-500932"></a>

## LandmarkConfiguration::ImportIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 36 · prototype

```
void LandmarkConfiguration::ImportIndices(const std::map<std::string,int> & lmIndices,const std::map<std::string,std::vector<int>> & curveIndices)
```

[Разбор связанной реализации](symbols-0502.md#sym-501831)

<a id="sym-500933"></a>

## LandmarkConfiguration::AddLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 38 · prototype

```
void LandmarkConfiguration::AddLandmark(const std::string & landmarkName)
```

[Разбор связанной реализации](symbols-0502.md#sym-501832)

<a id="sym-500934"></a>

## LandmarkConfiguration::SetLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 39 · prototype

```
void LandmarkConfiguration::SetLandmark(const std::string & landmarkName,int idx)
```

[Разбор связанной реализации](symbols-0502.md#sym-501833)

<a id="sym-500935"></a>

## LandmarkConfiguration::AddCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 40 · prototype

```
void LandmarkConfiguration::AddCurve(const std::string & curveName,int numPoints)
```

[Разбор связанной реализации](symbols-0502.md#sym-501834)

<a id="sym-500936"></a>

## LandmarkConfiguration::AddCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 41 · prototype

```
void LandmarkConfiguration::AddCurve(const std::string & curveName,const std::string & startLandmark,const std::string & endLandmark,int numInbetweenPoints)
```

[Разбор связанной реализации](symbols-0502.md#sym-501835)

<a id="sym-500937"></a>

## LandmarkConfiguration::RemoveLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 42 · prototype

```
void LandmarkConfiguration::RemoveLandmark(const std::string & landmarkName)
```

[Разбор связанной реализации](symbols-0502.md#sym-501836)

<a id="sym-500938"></a>

## LandmarkConfiguration::RemoveCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 43 · prototype

```
void LandmarkConfiguration::RemoveCurve(const std::string & curveName)
```

[Разбор связанной реализации](symbols-0502.md#sym-501837)

<a id="sym-500939"></a>

## LandmarkConfiguration::RemoveUnwantedCurvesAndLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 45 · prototype

```
void LandmarkConfiguration::RemoveUnwantedCurvesAndLandmarks(const std::vector<std::string> & validLandmarks,const std::vector<std::string> & validCurves)
```

[Разбор связанной реализации](symbols-0502.md#sym-501838)

<a id="sym-500940"></a>

## LandmarkConfiguration::NumPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 47 · function

```
int LandmarkConfiguration::NumPoints() const
```

AST · строки 47–47

```
47 Возвращает m_numPoints
```

<a id="sym-500941"></a>

## LandmarkConfiguration::HasLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 49 · function

```
bool LandmarkConfiguration::HasLandmark(const std::string & landmarkName) const
```

AST · строки 49–49

```
49 Возвращает m_landmarkMapping.find(landmarkName) != m_landmarkMapping.end()
```

<a id="sym-500942"></a>

## LandmarkConfiguration::IndexForLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 52 · prototype

```
int LandmarkConfiguration::IndexForLandmark(const std::string & landmarkName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501839)

Комментарий исходника

```
! @return the global index of the landmark
```

<a id="sym-500943"></a>

## LandmarkConfiguration::HasCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 54 · function

```
bool LandmarkConfiguration::HasCurve(const std::string & curveName) const
```

AST · строки 54–54

```
54 Возвращает m_curvesMapping.find(curveName) != m_curvesMapping.end()
```

<a id="sym-500944"></a>

## LandmarkConfiguration::IndicesForCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 60 · prototype

```
const std::vector<int> & LandmarkConfiguration::IndicesForCurve(const std::string & curveName) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501840)

Комментарий исходника

```
@return the indices for the curve @p curveName.
@pre the curve needs to exists. See HasCurve()
```

<a id="sym-500945"></a>

## LandmarkConfiguration::LandmarkMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 62 · function

```
const std::map<std::string,int> & LandmarkConfiguration::LandmarkMapping() const
```

Границы Ctags · строки 62–62

```
62 Возвращает m_landmarkMapping
```

<a id="sym-500946"></a>

## LandmarkConfiguration::CurvesMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 63 · function

```
const std::map<std::string,std::vector<int>> & LandmarkConfiguration::CurvesMapping() const
```

Границы Ctags · строки 63–63

```
63 Возвращает m_curvesMapping
```

<a id="sym-500947"></a>

## LandmarkConfiguration::CurveNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 64 · prototype

```
std::vector<std::string> LandmarkConfiguration::CurveNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501844)

<a id="sym-500948"></a>

## LandmarkConfiguration::LandmarkNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 65 · prototype

```
std::vector<std::string> LandmarkConfiguration::LandmarkNames() const
```

[Разбор связанной реализации](symbols-0502.md#sym-501845)

<a id="sym-500949"></a>

## LandmarkConfiguration::MergeCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 79 · prototype

```
bool LandmarkConfiguration::MergeCurves(const std::vector<std::string> & curveNames,const std::string & newCurveName,const Eigen::Matrix<T,D,-1> & pts,bool ignoreMissingCurves,bool removeMergedCurves=false)
```

[Разбор связанной реализации](symbols-0502.md#sym-501843)

Комментарий исходника

```
Merges curves @p curveNames into a single @p newCurveName concatenating points along matching indices.
Landmarks and curves have potentially duplicates, so the caller needs to pass in a set of landmarks @p pts and duplicated landmarks are found
using the landmark positions (@see FindDuplicatesAndCreateMap). This way the curves can be merged.
If @p ignoreMissingCurves is True, then all curves that are not part of the landmark configuration are ignored.
@return True if the new curve was generated, False if nothing could be merged.

Ideally we can replace it in the future if we can guarantee that the loaded landmarks never have duplicates, and instead curves are stored as vector of
indices
in the json files.
```

<a id="sym-500950"></a>

## LandmarkConfiguration::MergeConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 86 · prototype

```
void LandmarkConfiguration::MergeConfiguration(const LandmarkConfiguration & otherConfiguration)
```

[Разбор связанной реализации](symbols-0502.md#sym-501846)

Комментарий исходника

```
! Combine two landmark configurations
```

<a id="sym-500951"></a>

## LandmarkConfiguration::FindDuplicatesAndCreateMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 90 · prototype

```
std::map<int,int> LandmarkConfiguration::FindDuplicatesAndCreateMap(const Eigen::Matrix<T,D,-1> & pts) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501841)

Комментарий исходника

```
! Finds duplicated landmarks and returns a map to a single unique landmark
```

<a id="sym-500952"></a>

## LandmarkConfiguration::RemapLandmarksAndCurvesAndCompress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 98 · prototype

```
std::vector<int> LandmarkConfiguration::RemapLandmarksAndCurvesAndCompress(const std::map<int,int> & map)
```

[Разбор связанной реализации](symbols-0502.md#sym-501848)

Комментарий исходника

```
Remap landmarks and curves based on the input @p map, removing all unused points, and moving all points into one continuous chunk.
@param[in] map  The map specifying which landmarks/curve indices map to what unique landmark index (e.g. as created
                by FindDuplicatesAndCreateMap)
@return A vector the size of the new number of landmarks, where each entry maps to the unique landmark before compression.
```

<a id="sym-500953"></a>

## LandmarkConfiguration::LandmarkNameForPointIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 101 · prototype

```
std::string LandmarkConfiguration::LandmarkNameForPointIndex(int index) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501850)

Комментарий исходника

```
! returns the Landmark name associated with the specified index
```

<a id="sym-500954"></a>

## LandmarkConfiguration::DoesConfigMatch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 106 · prototype

```
bool LandmarkConfiguration::DoesConfigMatch(const LandmarkConfiguration & other) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501851)

Комментарий исходника

```
*
Comparison check agains an external Landmark Configuration instance
```

<a id="sym-500955"></a>

## LandmarkConfiguration::IsLandmarkInAnyCurve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConfiguration.h, строка 118 · prototype

```
bool LandmarkConfiguration::IsLandmarkInAnyCurve(const std::string & landmarkName,const std::vector<std::string> & validCurveNames)
```

[Разбор связанной реализации](symbols-0502.md#sym-501849)

<a id="sym-500956"></a>

## LandmarkConstraints2D::~LandmarkConstraints2D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 15 · prototype

```
LandmarkConstraints2D::~LandmarkConstraints2D()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-500957"></a>

## LandmarkConstraints2D::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 18 · function

```
void LandmarkConstraints2D::Clear()
```

Передаёт управление m_targetLandmarks.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает m_targetLandmarks.clear()
```

<a id="sym-500958"></a>

## LandmarkConstraints2D::SetTargetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 21 · function

```
void LandmarkConstraints2D::SetTargetLandmarks(const std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>> & landmarks)
```

Выполняет присваивание m_targetLandmarks из landmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в m_targetLandmarks значение landmarks
```

<a id="sym-500959"></a>

## LandmarkConstraints2D::GetTargetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 22 · function

```
const std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>> & LandmarkConstraints2D::GetTargetLandmarks() const
```

Границы Ctags · строки 22–22

```
22 Возвращает m_targetLandmarks
```

<a id="sym-500960"></a>

## LandmarkConstraints2D::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 27 · prototype

```
Cost<T> LandmarkConstraints2D::Evaluate(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,bool enforceConsistentSparsityPattern=true) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501383)

Комментарий исходника

```
Evaluates landmarks, curves, and inner lips according to the configuration parameters.
```

<a id="sym-500961"></a>

## LandmarkConstraints2D::EvaluateEyeConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 31 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateEyeConstraints(const DiffDataMatrix<T,3,-1> & eyeLeftVertices,const DiffDataMatrix<T,3,-1> & eyeRightVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501384)

Комментарий исходника

```
! evaluates the eye curves according to the configuration parameters
```

<a id="sym-500962"></a>

## LandmarkConstraints2D::EvaluateTeethConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 34 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateTeethConstraints(const DiffDataMatrix<T,3,-1> & teethVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501385)

Комментарий исходника

```
! evaluates the teeth landmarks according to the configuration parameters
```

<a id="sym-500963"></a>

## LandmarkConstraints2D::SetupLandmarkConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 37 · prototype

```
void LandmarkConstraints2D::SetupLandmarkConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,VertexConstraints<T,2,3> & landmarkVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501390)

Комментарий исходника

```
! Creates the landmark constraints as vertex constraints into @p landmarkVertexConstraints
```

<a id="sym-500964"></a>

## LandmarkConstraints2D::SetupCurveConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 44 · prototype

```
void LandmarkConstraints2D::SetupCurveConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,VertexConstraints<T,1,3> & curveVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501392)

Комментарий исходника

```
! Creates the curves constraints as vertex constraints into @p curveVertexConstraints
```

<a id="sym-500965"></a>

## LandmarkConstraints2D::SetupContourConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 51 · prototype

```
void LandmarkConstraints2D::SetupContourConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,VertexConstraints<T,1,2> & contourVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501394)

Комментарий исходника

```
! Creates the contour constraints as vertex constraints into @p contourVertexConstraints
```

<a id="sym-500966"></a>

## LandmarkConstraints2D::SetupInnerLipConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 60 · prototype

```
void LandmarkConstraints2D::SetupInnerLipConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,const MeshLandmarks<T> * meshLandmarks,VertexConstraints<T,1,2> & innerLipVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501396)

Комментарий исходника

```
! Creates the inner lips constraints as vertex constraints into @p innerLipVertexConstraints
```

<a id="sym-500967"></a>

## LandmarkConstraints2D::SetupLandmarkConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 70 · prototype

```
void LandmarkConstraints2D::SetupLandmarkConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,const std::vector<std::pair<const LandmarkInstance<T,2> *,Camera<T>>> & targetLandmarks,VertexConstraints<T,2,3> & landmarkVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501391)

Комментарий исходника

```
! Creates the landmark constraints as vertex constraints into @p landmarkVertexConstraints
```

<a id="sym-500968"></a>

## LandmarkConstraints2D::SetupCurveConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 78 · prototype

```
void LandmarkConstraints2D::SetupCurveConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,const std::vector<std::pair<const LandmarkInstance<T,2> *,Camera<T>>> & targetLandmarks,VertexConstraints<T,1,3> & curveVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501393)

Комментарий исходника

```
! Creates the curves constraints as vertex constraints into @p curveVertexConstraints
```

<a id="sym-500969"></a>

## LandmarkConstraints2D::SetupContourConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 86 · prototype

```
void LandmarkConstraints2D::SetupContourConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,const std::vector<std::pair<const LandmarkInstance<T,2> *,Camera<T>>> & targetLandmarks,VertexConstraints<T,1,2> & contourVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501395)

Комментарий исходника

```
! Creates the contour constraints as vertex constraints into @p contourVertexConstraints
```

<a id="sym-500970"></a>

## LandmarkConstraints2D::SetupInnerLipConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 96 · prototype

```
void LandmarkConstraints2D::SetupInnerLipConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,const MeshLandmarks<T> * meshLandmarks,const std::vector<std::pair<const LandmarkInstance<T,2> *,Camera<T>>> & targetLandmarks,VertexConstraints<T,1,2> & innerLipVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501397)

Комментарий исходника

```
! Creates the inner lips constraints as vertex constraints into @p innerLipVertexConstraints
```

<a id="sym-500971"></a>

## LandmarkConstraints2D::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 110 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateLandmarks(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501386)

Комментарий исходника

```
Evaluates the landmark point2point constraint for all current camera/landmark pairs (does *not* scale it by the configuration weight, use Evaluate()
instead)
```

<a id="sym-500972"></a>

## LandmarkConstraints2D::EvaluateCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 117 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateCurves(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501387)

Комментарий исходника

```
Evaluates the curve point2surface constraint for all current camera/curve pairs (does *not* scale it by the configuration weight, use Evaluate() instead)
```

<a id="sym-500973"></a>

## LandmarkConstraints2D::EvaluateContours

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 126 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateContours(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501388)

Комментарий исходника

```
Evaluates the contour point2surface constraint for all current camera/curve pairs (does *not* scale it by the configuration weight, use Evaluate()
instead)
For this, for each contour line it finds first the position on the contour line where the normal switches from front facing to back facing
in the camera, and then evaluates a point2surface constraint to the 2D landmark contour.
```

<a id="sym-500974"></a>

## LandmarkConstraints2D::EvaluateInnerLips

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 137 · prototype

```
Cost<T> LandmarkConstraints2D::EvaluateInnerLips(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,LandmarkConstraintsData<T> * debugInfoUpper=nullptr,LandmarkConstraintsData<T> * debugInfoLower=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501389)

Комментарий исходника

```
Evaluates the inner lip point2surface constraint for all current camera/inner lip contour curve pairs (does *not* scale it by the configuration weight,
use Evaluate() instead)
For this, for each contour line it finds first the position on the contour line where the normal switches from front facing to back facing
in the camera, and then evaluates a point2surface constraint to the 2D landmark contour.
```

<a id="sym-500975"></a>

## LandmarkConstraints2D::EvaluateMeshActivity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints2D.h, строка 143 · prototype

```
bool LandmarkConstraints2D::EvaluateMeshActivity(const MeshLandmarks<T> * meshLandmarksPtr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-500976"></a>

## LandmarkConstraints3D::~LandmarkConstraints3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 15 · function

```
LandmarkConstraints3D::~LandmarkConstraints3D()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-500977"></a>

## LandmarkConstraints3D::SetTargetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 18 · function

```
void LandmarkConstraints3D::SetTargetLandmarks(const LandmarkInstance<T,3> & landmarks)
```

Выполняет присваивание m_targetLandmarks из landmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–18

```
18 Записывает в m_targetLandmarks значение landmarks
```

<a id="sym-500978"></a>

## LandmarkConstraints3D::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 23 · prototype

```
Cost<T> LandmarkConstraints3D::Evaluate(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,bool enforceConsistentSparsityPattern=true) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501400)

Комментарий исходника

```
Evaluates landmarks and curves according to the configuration parameters.
```

<a id="sym-500979"></a>

## LandmarkConstraints3D::EvaluateEyeConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 27 · prototype

```
Cost<T> LandmarkConstraints3D::EvaluateEyeConstraints(const DiffDataMatrix<T,3,-1> & eyeLeftVertices,const DiffDataMatrix<T,3,-1> & eyeRightVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501401)

Комментарий исходника

```
! evaluates the eye curves according to the configuration parameters
```

<a id="sym-500980"></a>

## LandmarkConstraints3D::EvaluateTeethConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 30 · prototype

```
Cost<T> LandmarkConstraints3D::EvaluateTeethConstraints(const DiffDataMatrix<T,3,-1> & teethVertices) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501402)

Комментарий исходника

```
! evaluates the teeth landmarks according to the configuration parameters
```

<a id="sym-500981"></a>

## LandmarkConstraints3D::SetupLandmarkConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 33 · prototype

```
void LandmarkConstraints3D::SetupLandmarkConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,VertexConstraints<T,3,3> & landmarkVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501404)

Комментарий исходника

```
! Creates the landmark constraints as vertex constraints into @p landmarkVertexConstraints
```

<a id="sym-500982"></a>

## LandmarkConstraints3D::SetupCurveConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 40 · prototype

```
void LandmarkConstraints3D::SetupCurveConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const MeshLandmarks<T> * meshLandmarks,const MeshType meshType,VertexConstraints<T,2,3> & curveVertexConstraints) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501405)

Комментарий исходника

```
! Creates the curves constraints as vertex constraints into @p curveVertexConstraints
```

<a id="sym-500983"></a>

## LandmarkConstraints3D::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 51 · prototype

```
Cost<T> LandmarkConstraints3D::EvaluateLandmarks(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501399)

Комментарий исходника

```
Evaluates the landmark point2point constraint for all current camera/landmark pairs (does *not* scale it by the configuration weight, use Evaluate()
instead)
```

<a id="sym-500984"></a>

## LandmarkConstraints3D::EvaluateCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 58 · prototype

```
Cost<T> LandmarkConstraints3D::EvaluateCurves(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501403)

Комментарий исходника

```
Evaluates the curve point2surface constraint for all current camera/curve pairs (does *not* scale it by the configuration weight, use Evaluate() instead)
```

<a id="sym-500985"></a>

## LandmarkConstraints3D::EvaluateMeshActivity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraints3D.h, строка 63 · prototype

```
bool LandmarkConstraints3D::EvaluateMeshActivity(const MeshLandmarks<T> * meshLandmarksPtr) const
```

Комментарий исходника

```
! @returns true if submesh {EyeLeft,EyeRight,Teeth} is provided with tracked landmarks or curves.
```

<a id="sym-500986"></a>

## LandmarkConstraintsBase::ConfigName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 49 · function

```
const char * LandmarkConstraintsBase::ConfigName()
```

AST · строки 49–49

```
49 Возвращает "Landmark Constraints Configuration"
```

<a id="sym-500987"></a>

## LandmarkConstraintsBase::~LandmarkConstraintsBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 52 · function

```
LandmarkConstraintsBase::~LandmarkConstraintsBase()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-500988"></a>

## LandmarkConstraintsBase::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 57 · prototype

```
Cost<T> LandmarkConstraintsBase::Evaluate(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,bool enforceConsistentSparsityPattern=true) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500989"></a>

## LandmarkConstraintsBase::EvaluateEyeConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 61 · prototype

```
Cost<T> LandmarkConstraintsBase::EvaluateEyeConstraints(const DiffDataMatrix<T,3,-1> & eyeLeftVertices,const DiffDataMatrix<T,3,-1> & eyeRightVertices) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500990"></a>

## LandmarkConstraintsBase::EvaluateTeethConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 64 · prototype

```
Cost<T> LandmarkConstraintsBase::EvaluateTeethConstraints(const DiffDataMatrix<T,3,-1> & teethVertices) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500991"></a>

## LandmarkConstraintsBase::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 71 · prototype

```
Cost<T> LandmarkConstraintsBase::EvaluateLandmarks(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500992"></a>

## LandmarkConstraintsBase::EvaluateCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 78 · prototype

```
Cost<T> LandmarkConstraintsBase::EvaluateCurves(const DiffDataMatrix<T,3,-1> & vertices,MeshType meshType=MeshType::Face,LandmarkConstraintsData<T> * debugInfo=nullptr) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-500993"></a>

## LandmarkConstraintsBase::ExcludeInactiveMeshIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 83 · prototype

```
const std::vector<int> LandmarkConstraintsBase::ExcludeInactiveMeshIndices(std::vector<int>) const
```

[Разбор связанной реализации](symbols-0502.md#sym-501407)

Комментарий исходника

```
! @returns vector of ints for each submesh {EyeLeft,EyeRight,Teeth}, where the meshIndex is replaced with -1 if not tracked.
```

<a id="sym-500994"></a>

## LandmarkConstraintsBase::MeshTypeToName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 86 · prototype

```
std::string LandmarkConstraintsBase::MeshTypeToName(MeshType meshType)
```

[Разбор связанной реализации](symbols-0502.md#sym-501411)

Комментарий исходника

```
! @returns mesh name string for given MeshType
```

<a id="sym-500995"></a>

## LandmarkConstraintsBase::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 89 · function

```
void LandmarkConstraintsBase::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

AST · строки 89–89

```
89 Записывает в m_meshLandmarks значение meshLandmarks
89 Вызывает m_zeroWeightAuxillaryMatrix.reset()
```

<a id="sym-500996"></a>

## LandmarkConstraintsBase::GetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 92 · function

```
const MeshLandmarks<T> & LandmarkConstraintsBase::GetMeshLandmarks() const
```

Границы Ctags · строки 92–92

```
92 Возвращает m_meshLandmarks
```

<a id="sym-500997"></a>

## LandmarkConstraintsBase::SetEyeMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 95 · function

```
void LandmarkConstraintsBase::SetEyeMeshLandmarks(const MeshLandmarks<T> & eyeLeftMeshLandmarks,const MeshLandmarks<T> & eyeRightMeshLandmarks)
```

AST · строки 95–99

```
97 Записывает в m_eyeLeftMeshLandmarks значение eyeLeftMeshLandmarks
98 Записывает в m_eyeRightMeshLandmarks значение eyeRightMeshLandmarks
```

<a id="sym-500998"></a>

## LandmarkConstraintsBase::SetTeethMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 102 · function

```
void LandmarkConstraintsBase::SetTeethMeshLandmarks(const MeshLandmarks<T> & teethMeshLandmarks)
```

Выполняет присваивание m_teethMeshLandmarks из teethMeshLandmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в m_teethMeshLandmarks значение teethMeshLandmarks
```

<a id="sym-500999"></a>

## LandmarkConstraintsBase::SetUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 105 · function

```
void LandmarkConstraintsBase::SetUserDefinedLandmarkAndCurveWeights(const std::map<std::string,T> & userDefinedLandmarkAndCurveWeights)
```

Выполняет присваивание m_userDefinedLandmarkAndCurveWeights из userDefinedLandmarkAndCurveWeights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в m_userDefinedLandmarkAndCurveWeights значение userDefinedLandmarkAndCurveWeights
```

<a id="sym-501000"></a>

## LandmarkConstraintsBase::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nrr/include/nrr/landmarks/LandmarkConstraintsBase.h, строка 111 · prototype

```
const Configuration & LandmarkConstraintsBase::GetConfiguration() const
```

Комментарий исходника

```
! Get parameters configuration
```

