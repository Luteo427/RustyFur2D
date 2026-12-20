# Записи 503001–504000

[По модулям](README.md) · [Предыдущий том](symbols-0503.md) · [Следующий том](symbols-0505.md)

<a id="sym-503001"></a>

## __anonf77ae9ff0111::coeff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 93 · function

```
const T & __anonf77ae9ff0111::coeff(const tdm::quat<T> & q,int i)
```

Границы Ctags · строки 93–108

```
95 Выбор ветви — switch (i)
97   Ветка 0
98     Возвращает q.x
99   Ветка 1
100     Возвращает q.y
101   Ветка 2
102     Возвращает q.z
103   Ветка 3
104     Возвращает q.w
105   Ветка default
106     Выбрасывает исключение — throw std::out_of_range("tdm::quat coeff index out of range");
```

<a id="sym-503002"></a>

## __anonf77ae9ff0111::getTwist

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 112 · function

```
void __anonf77ae9ff0111::getTwist(tdm::quat<T> & q,TwistAxis twistAxis)
```

AST · строки 112–135

```
114 Объявляет — const auto twistIndex = static_cast<std::uint16_t>(twistAxis);
115 Объявляет — const auto notTwistIndex0 = (twistIndex + 1u) % 3u;
116 Объявляет — const auto notTwistIndex1 = (twistIndex + 2u) % 3u;
118 Записывает в coeff(q, notTwistIndex0) значение T(0)
119 Записывает в coeff(q, notTwistIndex1) значение T(0)
121 Объявляет — const T v = coeff(q, twistIndex);
122 Объявляет — const T mag = std::sqrt(v * v + q.w * q.w);
124 Если (mag > T(0))
126   Обновляет coeff(q, twistIndex) операцией /= с mag
127   Обновляет q.w операцией /= с mag
129 Иначе
132   Записывает в coeff(q, twistIndex) значение T(0)
133   Записывает в q.w значение T(1)
```

<a id="sym-503003"></a>

## __anonf77ae9ff0111::getTwistJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 139 · function

```
Eigen::Matrix<T,4,4> __anonf77ae9ff0111::getTwistJacobian(const tdm::quat<T> & q_in,TwistAxis twistAxis)
```

AST · строки 139–174

```
141 Объявляет — Eigen::Matrix<T, 4, 4> J = Eigen::Matrix<T, 4, 4>::Zero();
143 Объявляет — const int i = static_cast<int>(twistAxis);
145 Объявляет — const T v = (i == 0 ? q_in.x : i == 1 ? q_in.y : q_in.z);
147 Объявляет — const T w = q_in.w;
148 Объявляет — const T mag = std::sqrt(v * v + w * w);
149 Если (mag > T(0))
151   Объявляет — const T inv = T(1) / mag;
152   Объявляет — const T inv3 = inv * inv * inv;
155   Объявляет — const T dv_v = (w * w) * inv3;
156   Объявляет — const T dv_w = -(v * w) * inv3;
159   Объявляет — const T dw_v = -(v * w) * inv3;
160   Объявляет — const T dw_w = (v * v) * inv3;
163   Вызывает J.setZero()
165   Записывает в J(i, i) значение dv_v
166   Записывает в J(i, 3) значение dv_w
169   Записывает в J(3, i) значение dw_v
170   Записывает в J(3, 3) значение dw_w
173 Возвращает J
```

<a id="sym-503004"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 191 · function

```
TwistSwingLogic::TwistSwingLogic()
```

AST · строки 191–194

```
192 Инициализирует — : m { new Private() }
193 Пустое тело функции.
```

<a id="sym-503005"></a>

## TwistSwingLogic::~TwistSwingLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 196 · prototype

```
TwistSwingLogic::~TwistSwingLogic()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503006"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 199 · prototype

```
TwistSwingLogic::TwistSwingLogic(TwistSwingLogic &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503007"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 202 · prototype

```
TwistSwingLogic<T> & TwistSwingLogic::operator =(TwistSwingLogic &&)
```

Явное объявление · строки 202–202

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-503008"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 205 · function

```
TwistSwingLogic::TwistSwingLogic(const TwistSwingLogic & other)
```

AST · строки 205–208

```
206 Инициализирует — : m { new Private { *other.m } }
207 Пустое тело функции.
```

<a id="sym-503009"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 211 · function

```
TwistSwingLogic<T> & TwistSwingLogic::operator =(const TwistSwingLogic & other)
```

Границы Ctags · строки 211–216

```
213 Объявляет — TwistSwingLogic<T> temp { other };
214 Вызывает std::swap(*this, temp)
215 Возвращает *this
```

<a id="sym-503010"></a>

## TwistSwingLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 219 · function

```
void TwistSwingLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

AST · строки 219–269

```
221 Объявляет — std::map<int, TwistSwingSetup> newSetups;
223 Объявляет — const auto oldToNew = [&](int oldJointIndex) { for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx) { if (newToOldJointMapping[newIdx] == oldJointIndex) { return newIdx; } } return -1; };
235 Перебор — for (const auto& [jointIndex, setup] : m->setups)
237   Объявляет — const int newJointIndex = oldToNew(jointIndex);
238   Если (newJointIndex == -1)
240     Переходит к следующей итерации — continue;
242   Объявляет — TwistSwingSetup newSetup;
243   Записывает в newSetup.twistAxis значение setup.twistAxis
245   Цикл — for (std::uint16_t i = 0u; i < setup.twistOutputJointIndices.size(); ++i)
247     Если (oldToNew(setup.twistOutputJointIndices[i]) != -1)
249       Вызывает newSetup.twistOutputJointIndices.push_back((std::uint16_t)oldToNew(int(setup.twistOutputJointIndices[i])))
250       Вызывает newSetup.twistWeights.push_back(setup.twistWeights[i])
253   Цикл — for (std::uint16_t i = 0u; i < setup.swingOutputJointIndices.size(); ++i)
255     Если (oldToNew(setup.swingOutputJointIndices[i]) != -1)
257       Вызывает newSetup.swingOutputJointIndices.push_back((std::uint16_t)oldToNew(int(setup.swingOutputJointIndices[i])))
258       Вызывает newSetup.swingWeights.push_back(setup.swingWeights[i])
262   Если (!newSetup.twistOutputJointIndices.empty() || !newSetup.swingOutputJointIndices.empty())
264     Записывает в newSetups[newJointIndex] значение std::move(newSetup)
267 Записывает в m->jointCount значение static_cast<int>(newToOldJointMapping.size())
268 Вызывает m->driverJointControls.RemoveJoints(newToOldJointMapping)
```

<a id="sym-503011"></a>

## TwistSwingLogic::RemoveJoints::__anonf77ae9ff0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 224 · function

```
TwistSwingLogic::RemoveJoints::__anonf77ae9ff0202(int oldJointIndex)
```

Лямбда AST · строки 224–233

```
223 Захват лямбды — [&]
225 Цикл — for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx)
227   Если (newToOldJointMapping[newIdx] == oldJointIndex)
229     Возвращает newIdx
232 Возвращает -1
```

<a id="sym-503012"></a>

## TwistSwingLogic::EvaluateJointsFromJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 272 · function

```
DiffData<T> TwistSwingLogic::EvaluateJointsFromJoints(const DiffData<T> & jointDiff) const
```

AST · строки 272–403

```
274 Объявляет — Vector<T> output(jointDiff.Value());
275 Объявляет — auto getJointQuaternion = [&](int index) -> tdm::quat<T> { const tdm::rad<T> x(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 3u]); const tdm::rad<T> y(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 4u]); const tdm::rad<T> z(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 5u]); return tdm::quat<T>(tdm::rad3<T> { x, y, z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive}); };
282 Объявляет — const auto identity = Eigen::Quaternion<T>::Identity();
283 Перебор — for (const auto& [jointIndex, setup] : m->setups)
285   Объявляет — tdm::quat<T> q = getJointQuaternion(jointIndex);
287   Если (setup.twistOutputJointIndices.size() > 0)
289     Вызывает getTwist<T>(q, setup.twistAxis)
290     Цикл — for (std::size_t i = 0; i < setup.twistOutputJointIndices.size(); ++i)
292       Объявляет — const auto outputJointIndex = setup.twistOutputJointIndices[i];
293       Объявляет — auto euler = tdm::slerp(q, tdm::quat<T> {}, static_cast<T>(setup.twistWeights[i])).euler(tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
294       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 3u] значение euler[0].value
295       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 4u] значение euler[1].value
296       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 5u] значение euler[2].value
300   Если (setup.swingOutputJointIndices.size() > 0)
303     Объявляет — const tdm::rad<T> swing_x(jointDiff.Value()[jointIndex * (m->withJointScaling ? 9 : 6) + 3u]);
304     Объявляет — const tdm::rad<T> swing_y(jointDiff.Value()[jointIndex * (m->withJointScaling ? 9 : 6) + 4u]);
305     Объявляет — const tdm::rad<T> swing_z(jointDiff.Value()[jointIndex * (m->withJointScaling ? 9 : 6) + 5u]);
306     Объявляет — tdm::quat<T> swing_tdm(tdm::rad3<T> { swing_x, swing_y, swing_z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
309     Объявляет — Eigen::Quaternion<T> swing(swing_tdm.w, swing_tdm.x, swing_tdm.y, swing_tdm.z);
310     Вызывает getSwing<T>(swing, setup.twistAxis)
312     Цикл — for (std::uint16_t i = 0u; i < setup.swingOutputJointIndices.size(); i++)
314       Объявляет — const auto outputJointIndex = setup.swingOutputJointIndices[i];
317       Объявляет — Eigen::Quaternion<T> result_quat = swing.inverse().slerp(setup.swingWeights[i], identity);
320       Объявляет — tdm::quat<T> result_tdm(result_quat.x(), result_quat.y(), result_quat.z(), result_quat.w());
321       Объявляет — auto euler = result_tdm.euler(tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
323       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 3u] значение euler[0].value
324       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 4u] значение euler[1].value
325       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 5u] значение euler[2].value
329 Объявляет — JacobianConstPtr<T> Jacobian;
330 Если (jointDiff.HasJacobian())
332   Операция — using Triplet = Eigen::Triplet<T>;
334   Объявляет — const auto& inVals = jointDiff.Value();
335   Объявляет — const int N = static_cast<int>(inVals.size());
336   Объявляет — const int stride = m->withJointScaling ? 9 : 6;
338   Объявляет — auto readEuler = [&](int jointIdx) -> tdm::rad3<T> { const int base = jointIdx * stride + 3; return tdm::rad3<T> { tdm::rad<T>(inVals[base + 0]), tdm::rad<T>(inVals[base + 1]), tdm::rad<T>(inVals[base + 2]) }; };
348   Объявляет — const tdm::quat<T> qId { T(0), T(0), T(0), T(1) };
350   Объявляет — std::vector<Triplet> triplets;
351   Вызывает triplets.reserve(N + static_cast<int>(m->setups.size()) * 9)
354   Цикл — for (int i = 0; i < N; ++i)
356     Вызывает triplets.emplace_back(i, i, T(1))
359   Перебор — for (const auto& [jointIndex, setup] : m->setups)
361     Объявляет — const tdm::rad3<T> eIn = readEuler(jointIndex);
362     Объявляет — const Eigen::Matrix<T, 4, 3> J_q_e = EulerXYZToQuaternionJacobian<T>(eIn);
364     Если (setup.twistOutputJointIndices.empty())
365       Переходит к следующей итерации — continue;
368     Объявляет — const tdm::quat<T> qSrc(eIn, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
370     Объявляет — const Eigen::Matrix<T, 4, 4>& J_qt_q = getTwistJacobian<T>(qSrc, setup.twistAxis);
371     Объявляет — tdm::quat<T> qT = qSrc;
372     Вызывает getTwist(qT, setup.twistAxis)
374     Цикл — for (std::size_t i = 0; i < setup.twistOutputJointIndices.size(); ++i)
376       Объявляет — const int outJoint = static_cast<int>(setup.twistOutputJointIndices[i]);
377       Объявляет — const T w = static_cast<T>(setup.twistWeights[i]);
379       Объявляет — const auto sl = SlerpJacobianAll<T>(qT, qId, w);
380       Объявляет — const Eigen::Matrix<T, 4, 4>& J_qs_qt = sl.dqdq1;
381       Объявляет — const tdm::quat<T>& qOut = sl.q;
383       Объявляет — const Eigen::Matrix<T, 3, 4> J_e_q = QuaternionToEulerXYZJacobian<T>(qOut);
385       Объявляет — const Eigen::Matrix<T, 3, 3> J_local = J_e_q * J_qs_qt * J_qt_q * J_q_e;
387       Объявляет — const int inBase = jointIndex * stride + 3;
388       Объявляет — const int outBase = outJoint * stride + 3;
390       Цикл — for (int r = 0; r < 3; ++r)
391         Цикл — for (int c = 0; c < 3; ++c)
392           Вызывает triplets.emplace_back(outBase + r, inBase + c, J_local(r, c))
396   Объявляет — SparseMatrix<T> J_map (N, N);
397   Вызывает J_map.setFromTriplets(triplets.begin(), triplets.end())
398   Вызывает J_map.makeCompressed()
399   Записывает в Jacobian значение jointDiff.Jacobian().Premultiply(J_map)
402 Возвращает { std::move(output), std::move(Jacobian) }
```

<a id="sym-503013"></a>

## TwistSwingLogic::EvaluateJointsFromJoints::__anonf77ae9ff0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 276 · function

```
tdm::quat<T> TwistSwingLogic::EvaluateJointsFromJoints::__anonf77ae9ff0302(int index)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — [&]
277 Объявляет — const tdm::rad<T> x(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 3u]);
278 Объявляет — const tdm::rad<T> y(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 4u]);
279 Объявляет — const tdm::rad<T> z(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 5u]);
280 Возвращает tdm::quat<T>(tdm::rad3<T> { x, y, z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive})
```

<a id="sym-503014"></a>

## TwistSwingLogic::EvaluateJointsFromJoints::__anonf77ae9ff0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 339 · function

```
tdm::rad3<T> TwistSwingLogic::EvaluateJointsFromJoints::__anonf77ae9ff0402(int jointIdx)
```

Лямбда AST · строки 339–346

```
338 Захват лямбды — [&]
340 Объявляет — const int base = jointIdx * stride + 3;
341 Возвращает tdm::rad3<T> { tdm::rad<T>(inVals[base + 0]), tdm::rad<T>(inVals[base + 1]), tdm::rad<T>(inVals[base + 2]) }
```

<a id="sym-503015"></a>

## TwistSwingLogic::EvaluateJointsFromRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 406 · function

```
DiffData<T> TwistSwingLogic::EvaluateJointsFromRawControls(const DiffData<T> & rawControls) const
```

AST · строки 406–462

```
408 Объявляет — Vector<T> output(m->jointCount);
410 Объявляет — const auto identity = Eigen::Quaternion<T>::Identity();
411 Перебор — for (const auto& [jointIndex, setup] : m->setups)
413   Объявляет — const auto& mapping = m->driverJointControls.Mappings().at(jointIndex);
414   Объявляет — Eigen::Quaternion<T> q = { rawControls.Value()[mapping.rawX], rawControls.Value()[mapping.rawY], rawControls.Value()[mapping.rawZ], rawControls.Value()[mapping.rawW] };
419   Если (setup.swingOutputJointIndices.size() > 0)
421     Объявляет — Eigen::Quaternion<T> swing = q;
422     Вызывает getSwing<T>(swing, setup.twistAxis)
424     Цикл — for (std::uint16_t i = 0u; i < setup.swingOutputJointIndices.size(); i++)
426       Объявляет — const auto outputJointIndex = setup.swingOutputJointIndices[i];
429       Объявляет — Eigen::Quaternion<T> result_quat = identity.slerp(setup.swingWeights[i], swing);
432       Объявляет — tdm::quat<T> result_tdm(result_quat.x(), result_quat.y(), result_quat.z(), result_quat.w());
433       Объявляет — auto euler = result_tdm.euler(tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
435       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 3u] значение euler[0].value
436       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 4u] значение euler[1].value
437       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 5u] значение euler[2].value
441   Если (setup.twistOutputJointIndices.size() > 0)
443     Объявляет — tdm::quat<T> twist { q.x(), q.y(), q.z(), q.w() };
444     Вызывает getTwist<T>(twist, setup.twistAxis)
445     Цикл — for (std::size_t i = 0; i < setup.twistOutputJointIndices.size(); ++i)
447       Объявляет — const auto outputJointIndex = setup.twistOutputJointIndices[i];
448       Объявляет — auto euler = tdm::slerp(twist, tdm::quat<T> {}, static_cast<T>(setup.twistWeights[i])).euler(tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
449       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 3u] значение euler[0].value
450       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 4u] значение euler[1].value
451       Записывает в output[outputJointIndex * (m->withJointScaling ? 9 : 6) + 5u] значение euler[2].value
455 Объявляет — JacobianConstPtr<T> Jacobian;
456 Если (rawControls.HasJacobian())
459   Записывает в Jacobian значение rawControls.JacobianPtr()
461 Возвращает { std::move(output), std::move(Jacobian) }
```

<a id="sym-503016"></a>

## TwistSwingLogic::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 465 · function

```
bool TwistSwingLogic::Init(const dna::Reader * reader,bool withJointScaling)
```

AST · строки 465–509

```
467 Записывает в m->withJointScaling значение withJointScaling
468 Объявляет — const std::uint16_t swingCount = reader->getSwingCount();
469 Объявляет — const std::uint16_t twistCount = reader->getTwistCount();
470 Записывает в m->jointCount значение reader->getJointCount()
472 Вызывает m->driverJointControls.Init(reader)
474 Цикл — for (std::uint16_t i = 0; i < swingCount; ++i)
476   Объявляет — ConstArrayView<std::uint16_t> swingInputJointControls = reader->getSwingInputControlIndices(i);
477   Объявляет — int ji = m->driverJointControls.JointIndexFromRawControl(swingInputJointControls[0]);
478   Если (ji == -1)
480     Вызывает CARBON_CRITICAL("Missing joint control mapping for raw control {} ", swingInputJointControls[0])
482   Объявляет — auto& setup = m->setups[ji];
483   Объявляет — ConstArrayView<std::uint16_t> swingOutputJointIndices = reader->getSwingOutputJointIndices(i);
484   Записывает в setup.swingOutputJointIndices значение { swingOutputJointIndices.begin(), swingOutputJointIndices.end() }
485   Записывает в setup.twistAxis значение reader->getSwingSetupTwistAxis(i)
486   Объявляет — ConstArrayView<float> swingBlendWeights = reader->getSwingBlendWeights(i);
487   Записывает в setup.swingWeights значение { swingBlendWeights.begin(), swingBlendWeights.end() }
490 Цикл — for (std::uint16_t i = 0; i < twistCount; ++i)
492   Объявляет — ConstArrayView<std::uint16_t> twistInputJointControls = reader->getTwistInputControlIndices(i);
493   Объявляет — int ji = m->driverJointControls.JointIndexFromRawControl(twistInputJointControls[0]);
494   Если (ji == -1)
496     Вызывает CARBON_CRITICAL("Missing joint control mapping for raw control {} ", twistInputJointControls[0])
499   Объявляет — auto& setup = m->setups[ji];
500   Объявляет — ConstArrayView<std::uint16_t> twistOutputJointIndices = reader->getTwistOutputJointIndices(i);
501   Записывает в setup.twistOutputJointIndices значение { twistOutputJointIndices.begin(), twistOutputJointIndices.end() }
502   Объявляет — dna::TwistAxis twistAxis = reader->getTwistSetupTwistAxis(i);
503   Записывает в setup.twistAxis значение twistAxis
504   Объявляет — ConstArrayView<float> twistBlendWeights = reader->getTwistBlendWeights(i);
505   Записывает в setup.twistWeights значение { twistBlendWeights.begin(), twistBlendWeights.end() }
508 Возвращает true
```

<a id="sym-503017"></a>

## TwistSwingLogic::Write

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/TwistSwingLogic.cpp, строка 512 · function

```
void TwistSwingLogic::Write(dna::Writer * writer)
```

AST · строки 512–543

```
514 Объявляет — std::uint16_t si = 0u;
515 Объявляет — std::uint16_t ti = 0u;
516 Объявляет — std::vector<std::uint16_t> rawControlBuffer(4u);
518 Перебор — for (const auto& [jointIndex, setup] : m->setups)
520   Объявляет — const auto& mapping = m->driverJointControls.Mappings().at(jointIndex);
521   Записывает в rawControlBuffer[0] значение mapping.rawX
522   Записывает в rawControlBuffer[1] значение mapping.rawY
523   Записывает в rawControlBuffer[2] значение mapping.rawZ
524   Записывает в rawControlBuffer[3] значение mapping.rawW
526   Если (setup.swingOutputJointIndices.size() > 0)
528     Вызывает writer->setSwingOutputJointIndices(si, setup.swingOutputJointIndices.data(), static_cast<std::uint16_t>(setup.swingOutputJointIndices.size()))
529     Вызывает writer->setSwingBlendWeights(si, setup.swingWeights.data(), static_cast<std::uint16_t>(setup.swingWeights.size()))
530     Вызывает writer->setSwingSetupTwistAxis(si, setup.twistAxis)
531     Вызывает writer->setSwingInputControlIndices(si, rawControlBuffer.data(), static_cast<uint16_t>(rawControlBuffer.size()))
532     Операция — si++
534   Если (setup.twistOutputJointIndices.size() > 0)
536     Вызывает writer->setTwistInputControlIndices(ti, rawControlBuffer.data(), static_cast<std::uint16_t>(rawControlBuffer.size()))
537     Вызывает writer->setTwistOutputJointIndices(ti, setup.twistOutputJointIndices.data(), static_cast<std::uint16_t>(setup.twistOutputJointIndices.size()))
538     Вызывает writer->setTwistBlendWeights(ti, setup.twistWeights.data(), static_cast<std::uint16_t>(setup.twistWeights.size()))
539     Вызывает writer->setTwistSetupTwistAxis(ti, setup.twistAxis)
540     Операция — ti++
```

<a id="sym-503018"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rbfs)
```

Границы Ctags · строки 6–9

```
8 Пустое тело функции.
```

<a id="sym-503019"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 11 · function

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

AST · строки 11–12

```
11 Инициализирует — : RBFSolverBase(recipe, memRes)
11 Пустое тело функции.
```

<a id="sym-503020"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 14 · function

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverBase * other)
```

AST · строки 14–17

```
14 Инициализирует — : RBFSolverBase(*other)
15 Пустое тело функции.
```

<a id="sym-503021"></a>

## AdditiveRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 19 · function

```
RBFSolverType AdditiveRBFSolver::getSolverType() const
```

AST · строки 19–21

```
20 Возвращает RBFSolverType::Additive
```

<a id="sym-503022"></a>

## AdditiveRBFSolver::solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 23 · function

```
void AdditiveRBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float>,dna::ArrayView<float> outputWeights) const
```

AST · строки 23–28

```
24 Вызывает convertInput(input)
25 Вызывает getDistanceWeight(targets, input, outputWeights, radius)
27 Вызывает normalizeAndCutOff(outputWeights)
```

<a id="sym-503023"></a>

## __anon568651250111::decompose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 16 · function

```
bool __anon568651250111::decompose(Matrix<float> & a,pma::Vector<std::size_t> & permute)
```

AST · строки 16–80

```
17 Объявляет — constexpr float absmin = 1.0e-20f;
19 Объявляет — pma::Vector<float> scale{a.size(), {}, permute.get_allocator()};
21 Цикл — for (std::size_t i = {}; i < a.size(); ++i)
22   Объявляет — float rowMax = {};
23   Цикл — for (std::size_t j = {}; j < a.size(); ++j)
24     Записывает в rowMax значение std::max(rowMax, std::abs(a[i][j]))
27   Если (rowMax == 0.0f)
28     Возвращает false
30   Записывает в scale[i] значение 1.0f / rowMax
33 Цикл — for (std::size_t j = {}; j < a.size(); ++j)
34   Цикл — for (std::size_t i = {}; i < j; ++i)
35     Объявляет — float sum = a[i][j];
36     Цикл — for (std::size_t k = {}; k < i; ++k)
37       Обновляет sum операцией -= с a[i][k] * a[k][j]
39     Записывает в a[i][j] значение sum
42   Объявляет — std::size_t iMax = {};
43   Объявляет — float colMax = {};
44   Цикл — for (std::size_t i = j; i < a.size(); ++i)
45     Объявляет — float sum = a[i][j];
46     Цикл — for (std::size_t k = {}; k < j; ++k)
47       Обновляет sum операцией -= с a[i][k] * a[k][j]
49     Записывает в a[i][j] значение sum
51     Объявляет — const float temp = scale[i] * std::abs(sum);
52     Если (temp >= colMax)
53       Записывает в colMax значение temp
54       Записывает в iMax значение i
58   Если (j != iMax)
59     Цикл — for (std::size_t k = {}; k < a.size(); ++k)
60       Вызывает std::swap(a[iMax][k], a[j][k])
62     Записывает в scale[iMax] значение scale[j]
65   Записывает в permute[j] значение iMax
67   Если (a[j][j] == 0.0f)
68     Записывает в a[j][j] значение absmin
71   Если (j != (a.size() - 1))
72     Объявляет — const float temp = 1.0f / a[j][j];
73     Цикл — for (std::size_t i = j + 1; i < a.size(); ++i)
74       Обновляет a[i][j] операцией *= с temp
79 Возвращает true
```

<a id="sym-503024"></a>

## __anon568651250111::substitute

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 82 · function

```
void __anon568651250111::substitute(const Matrix<float> & a,const pma::Vector<std::size_t> & permute,pma::Vector<float> & b)
```

AST · строки 82–106

```
83 Объявляет — std::size_t ii = {};
84 Цикл — for (std::size_t i = {}; i < a.size(); ++i)
85   Объявляет — const std::size_t ip = permute[i];
86   Объявляет — float sum = b[ip];
87   Записывает в b[ip] значение b[i]
88   Если (ii)
89     Цикл — for (std::size_t j = (ii - 1); j < i; ++j)
90       Обновляет sum операцией -= с a[i][j] * b[j]
92   Иначе
92     Если (sum != 0.0f)
93       Записывает в ii значение i + 1
95   Записывает в b[i] значение sum
98 Цикл — for (std::size_t ipo = a.size(); ipo > 0; --ipo)
99   Объявляет — const std::size_t i = ipo - 1;
100   Объявляет — float sum = b[i];
101   Цикл — for (std::size_t j = i + 1; j < a.size(); ++j)
102     Обновляет sum операцией -= с a[i][j] * b[j]
104   Записывает в b[i] значение sum / a[i][i]
```

<a id="sym-503025"></a>

## __anon568651250111::invert

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 108 · function

```
void __anon568651250111::invert(Matrix<float> & m)
```

AST · строки 108–124

```
109 Объявляет — pma::Vector<std::size_t> permute{m.size(), {}, m.get_allocator()};
110 Если (!decompose(m, permute))
111   Завершает вызов без значения
114 Объявляет — Matrix<float> inv{m.size(), pma::Vector<float>{m.size(), {}, m.get_allocator()}, m.get_allocator()};
115 Цикл — for (std::size_t j = {}; j < m.size(); ++j)
116   Объявляет — pma::Vector<float> col{m.size(), {}, m.get_allocator()};
117   Записывает в col[j] значение 1.0f
118   Вызывает substitute(m, permute, col)
119   Цикл — for (std::size_t i = {}; i < m.size(); ++i)
120     Записывает в inv[i][j] значение col[i]
123 Записывает в m значение std::move(inv)
```

<a id="sym-503026"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 128 · function

```
InterpolativeRBFSolver::InterpolativeRBFSolver(pma::MemoryResource * memRes)
```

AST · строки 128–130

```
128 Инициализирует — : RBFSolverBase(memRes), coefficients{memRes}
129 Пустое тело функции.
```

<a id="sym-503027"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 132 · function

```
InterpolativeRBFSolver::InterpolativeRBFSolver(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

AST · строки 132–159

```
133 Инициализирует — : RBFSolverBase(recipe, memRes) , coefficients{memRes}
136 Объявляет — const auto targetCount = targets.size();
137 Записывает в coefficients значение Matrix<float>{targetCount, pma::Vector<float>{targetCount, 0.0f, memRes}, memRes}
142 Цикл — for (std::size_t i = {}; i < targetCount; ++i)
144   Объявляет — dna::ArrayView<float> outputWeights{coefficients[i].data() + i, coefficients[i].size() - i};
145   Объявляет — const auto& curTarget = targets[i];
146   Объявляет — dna::ConstArrayView<AlignedVector<float> > targetView{targets.data() + i, targets.size() - i};
147   Если (targetView.size() > 0ul)
148     Вызывает getDistanceWeight(targetView, curTarget, outputWeights, radius)
151   Цикл — for (std::size_t j = i + 1ul; j < targetCount; ++j)
152     Записывает в coefficients[j][i] значение coefficients[i][j]
158 Вызывает invert(coefficients)
```

<a id="sym-503028"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 161 · function

```
InterpolativeRBFSolver::InterpolativeRBFSolver(InterpolativeRBFSolver * other)
```

AST · строки 161–165

```
161 Инициализирует — : RBFSolverBase{*other}, coefficients{other->coefficients}
163 Пустое тело функции.
```

<a id="sym-503029"></a>

## InterpolativeRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 167 · function

```
RBFSolverType InterpolativeRBFSolver::getSolverType() const
```

AST · строки 167–169

```
168 Возвращает RBFSolverType::Interpolative
```

<a id="sym-503030"></a>

## InterpolativeRBFSolver::solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 171 · function

```
void InterpolativeRBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float> intermediateWeights,dna::ArrayView<float> outputWeights) const
```

AST · строки 171–190

```
173 Вызывает convertInput(input)
174 Объявляет — const std::size_t targetSize = targets.size();
175 Вызывает getDistanceWeight(targets, input, intermediateWeights, radius)
177 Объявляет — auto clamp = [](float value, float low, float high) { return std::min(std::max(value, low), high); };
181 Цикл — for (std::size_t i = {}; i < targetSize; ++i)
182   Объявляет — float weight = 0.0f;
183   Объявляет — const auto& targetCoeff = coefficients[i];
184   Цикл — for (std::size_t j = {}; j < targetSize; ++j)
185     Обновляет weight операцией += с targetCoeff[j] * intermediateWeights[j]
187   Записывает в outputWeights[i] значение clamp(weight, 0.0f, 1.0f)
189 Вызывает normalizeAndCutOff(outputWeights)
```

<a id="sym-503031"></a>

## InterpolativeRBFSolver::solve::__anon568651250202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 177 · function

```
InterpolativeRBFSolver::solve::__anon568651250202(float value, float low, float high)
```

Лямбда AST · строки 177–179

```
177 Захват лямбды — []
178 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-503032"></a>

## InterpolativeRBFSolver::getCoefficients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 192 · function

```
const Matrix<float> & InterpolativeRBFSolver::getCoefficients() const
```

Границы Ctags · строки 192–194

```
193 Возвращает coefficients
```

<a id="sym-503033"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rbfs)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-503034"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 16 · function

```
RBFSolver * RBFSolver::create(RBFSolverRecipe recipe,pma::MemoryResource * memRes)
```

AST · строки 16–25

```
17 Объявляет — const auto solverType = recipe.solverType;
19 Если (solverType == RBFSolverType::Interpolative)
20   Объявляет — pma::PolyAllocator<InterpolativeRBFSolver> alloc{memRes};
21   Возвращает alloc.newObject(recipe, memRes)
23 Объявляет — pma::PolyAllocator<AdditiveRBFSolver> alloc{memRes};
24 Возвращает alloc.newObject(recipe, memRes)
```

<a id="sym-503035"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 27 · function

```
RBFSolver * RBFSolver::create(pma::MemoryResource * memRes)
```

AST · строки 27–30

```
28 Объявляет — pma::PolyAllocator<InterpolativeRBFSolver> alloc{memRes};
29 Возвращает alloc.newObject(memRes)
```

<a id="sym-503036"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 32 · function

```
RBFSolver * RBFSolver::create(RBFSolver * other)
```

AST · строки 32–41

```
33 Объявляет — const auto solverType = other->getSolverType();
34 Объявляет — auto memRes = static_cast<RBFSolverBase*>(other)->getMemoryResource();
35 Если (solverType == RBFSolverType::Interpolative)
36   Объявляет — pma::PolyAllocator<InterpolativeRBFSolver> alloc{memRes};
37   Возвращает alloc.newObject(static_cast<InterpolativeRBFSolver*>(other))
39 Объявляет — pma::PolyAllocator<AdditiveRBFSolver> alloc{memRes};
40 Возвращает alloc.newObject(static_cast<AdditiveRBFSolver*>(other))
```

<a id="sym-503037"></a>

## RBFSolver::destroy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 43 · function

```
void RBFSolver::destroy(RBFSolver * solverInstance)
```

AST · строки 43–53

```
44 Объявляет — auto instance = static_cast<RBFSolverBase*>(solverInstance);
45 Если (instance->getSolverType() == RBFSolverType::Interpolative)
46   Объявляет — pma::PolyAllocator<InterpolativeRBFSolver> alloc{instance->getMemoryResource()};
47   Вызывает alloc.deleteObject(static_cast<InterpolativeRBFSolver*>(instance))
48 Иначе
48   Если (instance->getSolverType() == RBFSolverType::Additive)
49     Объявляет — pma::PolyAllocator<AdditiveRBFSolver> alloc{instance->getMemoryResource()};
50     Вызывает alloc.deleteObject(static_cast<AdditiveRBFSolver*>(instance))
```

<a id="sym-503038"></a>

## __anondfd72f9a0111::pow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 25 · prototype

```
float __anondfd72f9a0111::pow(float base)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0504.md#sym-503039) · [вариант 2](symbols-0504.md#sym-503040)

<a id="sym-503039"></a>

## __anondfd72f9a0111::pow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 28 · function

```
float __anondfd72f9a0111::pow(float base)
```

AST · строки 28–30

```
29 Возвращает base
```

<a id="sym-503040"></a>

## __anondfd72f9a0111::pow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 33 · function

```
float __anondfd72f9a0111::pow(float base)
```

AST · строки 33–35

```
34 Возвращает base * pow<Exponent - 1u>(base)
```

<a id="sym-503041"></a>

## __anondfd72f9a0111::dotProduct

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 37 · function

```
float __anondfd72f9a0111::dotProduct(dna::ConstArrayView<float> qA,dna::ConstArrayView<float> qB)
```

AST · строки 37–39

```
38 Возвращает qA[0] * qB[0] + qA[1] * qB[1] + qA[2] * qB[2] + qA[3] * qB[3]
```

<a id="sym-503042"></a>

## __anondfd72f9a0111::getArcLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 41 · function

```
float __anondfd72f9a0111::getArcLength(dna::ConstArrayView<float> qA,dna::ConstArrayView<float> qB)
```

AST · строки 41–48

```
42 Вызывает assert(qA.size() == qB.size() && qB.size() == 4u)
43 Объявляет — float dotSqr = pow<2>(dotProduct(qA, qB));
44 Если (dotSqr > 1.0f)
45   Возвращает 0.0f
47 Возвращает std::acos((2 * dotSqr) - 1.0f)
```

<a id="sym-503043"></a>

## __anondfd72f9a0111::getSwing

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 51 · prototype

```
void __anondfd72f9a0111::getSwing(dna::ArrayView<float> q)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0504.md#sym-503044) · [вариант 2](symbols-0504.md#sym-503045) · [вариант 3](symbols-0504.md#sym-503046)

<a id="sym-503044"></a>

## __anondfd72f9a0111::getSwing

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 54 · function

```
void __anondfd72f9a0111::getSwing(dna::ArrayView<float> q)
```

AST · строки 54–63

```
55 Объявляет — const float x = q[0];
56 Объявляет — const float y = q[1];
57 Объявляет — const float z = q[2];
58 Объявляет — const float w = q[3];
59 Записывает в q[3] значение -std::sqrt(x * x + w * w)
60 Записывает в q[2] значение (w * z + x * y) / q[3]
61 Записывает в q[1] значение (w * y - x * z) / q[3]
62 Записывает в q[0] значение 0.0f
```

<a id="sym-503045"></a>

## __anondfd72f9a0111::getSwing

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 66 · function

```
void __anondfd72f9a0111::getSwing(dna::ArrayView<float> q)
```

AST · строки 66–75

```
67 Объявляет — const float x = q[0];
68 Объявляет — const float y = q[1];
69 Объявляет — const float z = q[2];
70 Объявляет — const float w = q[3];
71 Записывает в q[3] значение -std::sqrt(y * y + w * w)
72 Записывает в q[2] значение (w * z - y * x) / q[3]
73 Записывает в q[1] значение 0.0f
74 Записывает в q[0] значение (w * x + y * z) / q[3]
```

<a id="sym-503046"></a>

## __anondfd72f9a0111::getSwing

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 78 · function

```
void __anondfd72f9a0111::getSwing(dna::ArrayView<float> q)
```

AST · строки 78–87

```
79 Объявляет — const float x = q[0];
80 Объявляет — const float y = q[1];
81 Объявляет — const float z = q[2];
82 Объявляет — const float w = q[3];
83 Записывает в q[3] значение -std::sqrt(z * z + w * w)
84 Записывает в q[2] значение 0.0f
85 Записывает в q[1] значение (w * y + z * x) / q[3]
86 Записывает в q[0] значение (w * x - z * y) / q[3]
```

<a id="sym-503047"></a>

## __anondfd72f9a0111::getTwist

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 90 · function

```
void __anondfd72f9a0111::getTwist(dna::ArrayView<float> q)
```

AST · строки 90–100

```
91 Объявляет — constexpr auto twistIndex = static_cast<std::uint16_t>(TTwistAxis);
92 Объявляет — constexpr auto notTwistIndex0 = (twistIndex + 1u) % 3u;
93 Объявляет — constexpr auto notTwistIndex1 = (twistIndex + 2u) % 3u;
94 Записывает в q[notTwistIndex0] значение 0.0f
95 Записывает в q[notTwistIndex1] значение 0.0f
97 Объявляет — float magnitude = std::sqrt(q[twistIndex] * q[twistIndex] + q[3] * q[3]);
98 Обновляет q[twistIndex] операцией /= с magnitude
99 Обновляет q[3] операцией /= с magnitude
```

<a id="sym-503048"></a>

## __anondfd72f9a0111::DistanceMethodFunctor::getDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 107 · function

```
void __anondfd72f9a0111::DistanceMethodFunctor::getDistance(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> rawControlValues,dna::ArrayView<float> intermediateWeights)
```

AST · строки 107–118

```
110 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
111   Объявляет — auto target = dna::ConstArrayView<float>{targets[ti]};
112   Объявляет — float sumSquaredDiff = 0.0f;
113   Цикл — for (std::size_t i = 0u; i < rawControlValues.size(); ++i)
114     Обновляет sumSquaredDiff операцией += с pow<2u>(target[i] - rawControlValues[i])
116   Записывает в intermediateWeights[ti] значение std::sqrt(sumSquaredDiff)
```

<a id="sym-503049"></a>

## __anondfd72f9a0111::DistanceMethodFunctor::getDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 124 · function

```
void __anondfd72f9a0111::DistanceMethodFunctor::getDistance(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> rawControlValues,dna::ArrayView<float> intermediateWeights)
```

AST · строки 124–142

```
128 Объявляет — auto quaternionCount = static_cast<std::uint16_t>(rawControlValues.size() / 4u);
129 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
130   Объявляет — auto target = dna::ConstArrayView<float>{targets[ti]};
131   Вызывает assert(target.size() % 4u == 0)
132   Объявляет — float distance = 0.0f;
134   Цикл — for (std::size_t i = 0u; i < quaternionCount; ++i)
135     Объявляет — auto aQ = target.subview(i * 4u, 4u);
136     Объявляет — auto bQ = rawControlValues.subview(i * 4u, 4u);
138     Обновляет distance операцией += с pow<2u>(getArcLength(aQ, bQ))
140   Записывает в intermediateWeights[ti] значение std::sqrt(distance)
```

<a id="sym-503050"></a>

## __anondfd72f9a0111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 151 · function

```
float __anondfd72f9a0111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 151–154

```
152 Записывает в value значение 1.0f - (value / kernelWidth)
153 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-503051"></a>

## __anondfd72f9a0111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 160 · function

```
float __anondfd72f9a0111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 160–163

```
161 Записывает в value значение 1.0f - pow<3>(value / kernelWidth)
162 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-503052"></a>

## __anondfd72f9a0111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 169 · function

```
float __anondfd72f9a0111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 169–172

```
170 Записывает в value значение 1.0f - pow<5>(value / kernelWidth)
171 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-503053"></a>

## __anondfd72f9a0111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 178 · function

```
float __anondfd72f9a0111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 178–180

```
179 Возвращает std::exp(-value / pow<2>(kernelWidth))
```

<a id="sym-503054"></a>

## __anondfd72f9a0111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 186 · function

```
float __anondfd72f9a0111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

Возвращает результат std::exp с аргументами -2.0f * value / kernelWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает std::exp(-2.0f * value / kernelWidth)
```

<a id="sym-503055"></a>

## __anondfd72f9a0111::getDistanceFun

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 202 · function

```
DistanceFun __anondfd72f9a0111::getDistanceFun(RBFDistanceMethod distanceMethod)
```

AST · строки 202–207

```
203 Если (distanceMethod == RBFDistanceMethod::Euclidean)
204   Возвращает D<RBFDistanceMethod::Euclidean>::getDistance
206 Возвращает D<RBFDistanceMethod::Quaternion>::getDistance
```

<a id="sym-503056"></a>

## __anondfd72f9a0111::DistanceWeightFunctor::operator ()

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 211 · function

```
void __anondfd72f9a0111::DistanceWeightFunctor::operator ()(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> input,dna::ArrayView<float> intermediateWeights,float kernelWidth)
```

AST · строки 211–219

```
215 Вызывает TDistanceFunctionProvider::getDistance(targets, input, intermediateWeights)
216 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
217   Записывает в intermediateWeights[ti] значение TWeightFunctionProvider::getWeight(intermediateWeights[ti], kernelWidth)
```

<a id="sym-503057"></a>

## __anondfd72f9a0111::getDistanceWeightFun

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 223 · function

```
DistanceWeightFun __anondfd72f9a0111::getDistanceWeightFun(RBFFunctionType weightMethod,RBFDistanceMethod distanceMethod)
```

AST · строки 223–263

```
224 Объявляет — constexpr auto Gaussian = RBFFunctionType::Gaussian;
225 Объявляет — constexpr auto Cubic = RBFFunctionType::Cubic;
226 Объявляет — constexpr auto Exponential = RBFFunctionType::Exponential;
227 Объявляет — constexpr auto Linear = RBFFunctionType::Linear;
228 Объявляет — constexpr auto Quintic = RBFFunctionType::Quintic;
230 Объявляет — constexpr auto Euclidean = RBFDistanceMethod::Euclidean;
231 Объявляет — constexpr auto Quaternion = RBFDistanceMethod::Quaternion;
233 Если (distanceMethod == Euclidean)
234   Выбор ветви — switch (weightMethod)
235     Ветка Gaussian
236       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Gaussian> >()
237     Ветка Cubic
238       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Cubic> >()
239     Ветка Exponential
240       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Exponential> >()
241     Ветка Linear
242       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Linear> >()
243     Ветка Quintic
244       Возвращает DistanceWeightFunctor<D<Euclidean>, W<Quintic> >()
248 Выбор ветви — switch (weightMethod)
249   Ветка Gaussian
250     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Gaussian> >()
251   Ветка Cubic
252     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Cubic> >()
253   Ветка Exponential
254     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Exponential> >()
255   Ветка Linear
256     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Linear> >()
257   Ветка Quintic
258     Возвращает DistanceWeightFunctor<D<Quaternion>, W<Quintic> >()
261 Вызывает assert(false)
262 Возвращает nullptr
```

<a id="sym-503058"></a>

## __anondfd72f9a0111::getInputConvertFun

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 266 · function

```
InputConvertFun __anondfd72f9a0111::getInputConvertFun(RBFDistanceMethod distanceMethod)
```

AST · строки 266–290

```
267 Выбор ветви — switch (distanceMethod)
268   Ветка RBFDistanceMethod::Quaternion
269   Ветка RBFDistanceMethod::Euclidean
270     Возвращает [](dna::ArrayView<float> input) { return input; }
273   Ветка RBFDistanceMethod::TwistAngle
274     Возвращает [](dna::ArrayView<float> input) { assert(input.size() % 4 == 0); for (std::size_t qi = {}; qi < input.size(); qi += 4ul) { getTwist<TTwistAxis>(input.subview(qi, 4ul)); } }
281   Ветка default
282   Ветка RBFDistanceMethod::SwingAngle
283     Возвращает [](dna::ArrayView<float> input) { assert(input.size() % 4 == 0); for (std::size_t qi = {}; qi < input.size(); qi += 4ul) { getSwing<TTwistAxis>(input.subview(qi, 4ul)); } }
```

<a id="sym-503059"></a>

## __anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 270 · function

```
__anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0202(dna::ArrayView<float> input)
```

Лямбда AST · строки 270–272

```
270 Захват лямбды — []
271 Возвращает input
```

<a id="sym-503060"></a>

## __anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 274 · function

```
__anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0302(dna::ArrayView<float> input)
```

Лямбда AST · строки 274–280

```
274 Захват лямбды — []
275 Вызывает assert(input.size() % 4 == 0)
276 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
277   Вызывает getTwist<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-503061"></a>

## __anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 283 · function

```
__anondfd72f9a0111::getInputConvertFun::__anondfd72f9a0402(dna::ArrayView<float> input)
```

Лямбда AST · строки 283–288

```
283 Захват лямбды — []
284 Вызывает assert(input.size() % 4 == 0)
285 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
286   Вызывает getSwing<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-503062"></a>

## __anondfd72f9a0111::getInputConvertFun

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 292 · function

```
InputConvertFun __anondfd72f9a0111::getInputConvertFun(RBFDistanceMethod distanceMethod,TwistAxis axis)
```

AST · строки 292–302

```
293 Выбор ветви — switch (axis)
294   Ветка default
295   Ветка TwistAxis::X
296     Возвращает getInputConvertFun<TwistAxis::X>(distanceMethod)
297   Ветка TwistAxis::Y
298     Возвращает getInputConvertFun<TwistAxis::Y>(distanceMethod)
299   Ветка TwistAxis::Z
300     Возвращает getInputConvertFun<TwistAxis::Z>(distanceMethod)
```

<a id="sym-503063"></a>

## RBFSolverBase::~RBFSolverBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 307 · prototype

```
RBFSolverBase::~RBFSolverBase()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503064"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 309 · function

```
RBFSolverBase::RBFSolverBase(pma::MemoryResource * memRes)
```

AST · строки 309–320

```
309 Инициализирует — : targets{memRes}, targetScale{memRes}, getDistanceWeight{}, convertInput{}, radius{}, weightThreshold{}, distanceMethod{}, weightFunction{}, normalizeMethod{}, twistAxis{}
319 Пустое тело функции.
```

<a id="sym-503065"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 322 · function

```
RBFSolverBase::RBFSolverBase(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

AST · строки 322–361

```
322 Инициализирует — : targets{memRes}, targetScale{recipe.targetScales.begin(), recipe.targetScales.end(), memRes}, getDistanceWeight{getDistanceWeightFun(recipe.weightFunction, recipe.distanceMethod)}, convertInput{getInputConvertFun(recipe.distanceMethod, recipe.twistAxis)}, radius{recipe.radius}, weightThreshold{recipe.weightThreshold}, distanceMethod{recipe.distanceMethod}, weightFunction{recipe.weightFunction}, normalizeMethod{recipe.normalizeMethod}, twistAxis{recipe.twistAxis}
334 Вызывает assert(recipe.targetValues.size() % recipe.rawControlCount == 0u)
335 Объявляет — const auto targetCount = static_cast<std::uint16_t>(recipe.targetValues.size() / recipe.rawControlCount);
336 Вызывает targets.resize(targetCount)
338 Цикл — for (std::uint16_t ti = 0u; ti < targetCount; ti++)
339   Объявляет — const auto offset = static_cast<std::size_t>(ti) * static_cast<std::size_t>(recipe.rawControlCount);
340   Объявляет — const auto targetValues = recipe.targetValues.subview(offset, recipe.rawControlCount);
341   Вызывает targets[ti].assign(targetValues.begin(), targetValues.end())
342   Вызывает convertInput(targets[ti])
345 Если (recipe.isAutomaticRadius)
346   Объявляет — auto getDistance = getDistanceFun(recipe.distanceMethod);
347   Объявляет — dna::ConstArrayView<AlignedVector<float> > targetsView{targets};
348   Объявляет — pma::Vector<float> bufferVec {targets.size(), 0.0f, memRes};
350   Объявляет — float sumDistance = 0.0f;
351   Цикл — for (std::size_t i = {}; i < targetCount; ++i)
352     Объявляет — const std::size_t offset = i + 1ul;
353     Объявляет — const std::size_t count = targetCount - offset;
354     Объявляет — dna::ArrayView<float> buffer{bufferVec.data() + offset, count};
355     Вызывает getDistance(targetsView.subview(offset, count), targets[i], buffer)
356     Записывает в sumDistance значение std::accumulate(buffer.begin(), buffer.end(), sumDistance)
358   Объявляет — const float distancesCount = static_cast<float>(targetCount) * static_cast<float>(targetCount - 1ul) / 2.0f;
359   Записывает в radius значение sumDistance / distancesCount
```

<a id="sym-503066"></a>

## RBFSolverBase::getMemoryResource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 363 · function

```
pma::MemoryResource * RBFSolverBase::getMemoryResource() const
```

AST · строки 363–365

```
364 Возвращает targets.get_allocator().getMemoryResource()
```

<a id="sym-503067"></a>

## RBFSolverBase::normalizeAndCutOff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 367 · function

```
void RBFSolverBase::normalizeAndCutOff(dna::ArrayView<float> outputWeights) const
```

AST · строки 367–385

```
368 Объявляет — float sumWeight = 0.0f;
369 Перебор — for (float weight : outputWeights)
370   Обновляет sumWeight операцией += с weight
372 Объявляет — float normalizationRatio = 1.0f;
373 Если ((sumWeight > 1.0f) || (normalizeMethod == RBFNormalizeMethod::AlwaysNormalize))
374   Записывает в normalizationRatio значение 1.0f / sumWeight
377 Цикл — for (std::uint16_t i = 0u; i < outputWeights.size(); i++)
378   Объявляет — float weight = outputWeights[i] * normalizationRatio * targetScale[i];
379   Если (weight > weightThreshold)
380     Записывает в outputWeights[i] значение weight
381   Иначе
382     Записывает в outputWeights[i] значение 0.0f
```

<a id="sym-503068"></a>

## RBFSolverBase::getTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 387 · function

```
dna::ConstArrayView<float> RBFSolverBase::getTarget(std::uint16_t targetIndex) const
```

AST · строки 387–392

```
388 Если (targetIndex < targets.size())
389   Возвращает targets[targetIndex]
391 Возвращает {}
```

<a id="sym-503069"></a>

## RBFSolverBase::getTargetCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 394 · function

```
std::uint16_t RBFSolverBase::getTargetCount() const
```

AST · строки 394–396

```
395 Возвращает static_cast<std::uint16_t>(targets.size())
```

<a id="sym-503070"></a>

## RBFSolverBase::getTargetScales

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 398 · function

```
dna::ConstArrayView<float> RBFSolverBase::getTargetScales() const
```

AST · строки 398–400

```
399 Возвращает targetScale
```

<a id="sym-503071"></a>

## RBFSolverBase::getRadius

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 402 · function

```
float RBFSolverBase::getRadius() const
```

AST · строки 402–404

```
403 Возвращает radius
```

<a id="sym-503072"></a>

## RBFSolverBase::getWeightThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 406 · function

```
float RBFSolverBase::getWeightThreshold() const
```

AST · строки 406–408

```
407 Возвращает weightThreshold
```

<a id="sym-503073"></a>

## RBFSolverBase::getDistanceMethod

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 410 · function

```
RBFDistanceMethod RBFSolverBase::getDistanceMethod() const
```

AST · строки 410–412

```
411 Возвращает distanceMethod
```

<a id="sym-503074"></a>

## RBFSolverBase::getWeightFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 414 · function

```
RBFFunctionType RBFSolverBase::getWeightFunction() const
```

AST · строки 414–416

```
415 Возвращает weightFunction
```

<a id="sym-503075"></a>

## RBFSolverBase::getNormalizeMethod

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 418 · function

```
RBFNormalizeMethod RBFSolverBase::getNormalizeMethod() const
```

AST · строки 418–420

```
419 Возвращает normalizeMethod
```

<a id="sym-503076"></a>

## RBFSolverBase::getTwistAxis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 422 · function

```
TwistAxis RBFSolverBase::getTwistAxis() const
```

AST · строки 422–424

```
423 Возвращает twistAxis
```

<a id="sym-503077"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 18 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 18–57

```
24 Если (filename.substr(filename.size() - 4) == ".obj")
26   Вызывает LOG_INFO("path: {}", filename)
27   Объявляет — Mesh<T> mesh;
28   Если (!ObjFileReader<T>().readObj(filename, mesh))
30     Вызывает CARBON_CRITICAL("failed to read mesh {}", filename)
32   Возвращает { mesh }
34 Иначе
34   Если (filename.substr(filename.size() - 4) == ".dna")
36     Вызывает LOG_INFO("path: {}", filename)
38     Объявляет — std::shared_ptr<const RigLogicDNAResource> dnaResource = RigLogicDNAResource::LoadDNA(filename, /*retain=*/false);
39     Если (!dnaResource)
41       Вызывает CARBON_CRITICAL("failed to open dnafile {}", filename)
43     Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>();
44     Если (!rigGeometry->Init(dnaResource->Stream()))
46       Вызывает CARBON_CRITICAL("failed to load riggeometry from dnafile {}", filename)
48     Объявляет — std::vector<Mesh<T>> meshes;
49     Перебор — for (const int meshId : meshIds)
51       Вызывает meshes.push_back(rigGeometry->GetMesh(meshId))
53     Возвращает meshes
56 Вызывает CARBON_CRITICAL("file {} is not a valid obj or dna file", filename)
```

<a id="sym-503078"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 59 · prototype

```
std::vector ReadMeshFromObjOrDNA(const std::string & filename,const std::vector<int> & meshIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-503079"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 60 · prototype

```
std::vector ReadMeshFromObjOrDNA(const std::string & filename,const std::vector<int> & meshIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-503080"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 63 · function

```
Mesh<T> ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

AST · строки 63–64

```
63 Возвращает ReadMeshFromObjOrDNA<T>(filename, std::vector<int>{ meshId }).front()
```

<a id="sym-503081"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 66 · prototype

```
Mesh ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

Реализация для этой записи пока не установлена.

<a id="sym-503082"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 67 · prototype

```
Mesh ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

Реализация для этой записи пока не установлена.

<a id="sym-503083"></a>

## GetObjsOrDNAsFromDirectory

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 69 · function

```
std::vector<std::string> GetObjsOrDNAsFromDirectory(const std::string & dir,bool objOnly)
```

AST · строки 69–87

```
71 Объявляет — std::vector<std::string> filenames;
72 Объявляет — std::filesystem::directory_iterator directoryIterator(dir);
73 Перебор — for (const auto& path : directoryIterator)
75   Объявляет — const std::string& filename = path.path().string();
76   Если (filename.substr(filename.size() - 4) == ".obj")
78     Вызывает filenames.push_back(filename)
80   Иначе
80     Если ((filename.substr(filename.size() - 4) == ".dna") && !objOnly)
82       Вызывает filenames.push_back(filename)
85 Вызывает std::sort(filenames.begin(), filenames.end())
86 Возвращает filenames
```

<a id="sym-503084"></a>

## ModelData::ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 30 · prototype

```
ModelData::ModelData()
```

[Разбор связанной реализации](symbols-0504.md#sym-503133)

<a id="sym-503085"></a>

## ModelData::~ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 31 · prototype

```
ModelData::~ModelData()
```

[Разбор связанной реализации](symbols-0504.md#sym-503134)

<a id="sym-503086"></a>

## ModelData::ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 32 · prototype

```
ModelData::ModelData(ModelData && other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-503087"></a>

## ModelData::ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 33 · prototype

```
ModelData::ModelData(const ModelData & other)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-503088"></a>

## ModelData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 34 · prototype

```
ModelData & ModelData::operator =(ModelData && other)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-503089"></a>

## ModelData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 35 · prototype

```
ModelData & ModelData::operator =(const ModelData & other)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-503090"></a>

## ModelData::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 37 · prototype

```
bool ModelData::Load(const RigCalibrationDatabaseDescription & modelHandler,bool loadBlendshapes=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503136)

<a id="sym-503091"></a>

## ModelData::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 39 · prototype

```
void ModelData::Set(const std::map<std::string,std::shared_ptr<IdentityBlendModel<float,-1>>> & models,const std::string & neutralName,const std::string & skinningName,const std::map<std::string,std::pair<Eigen::VectorXf,Eigen::MatrixXf>> & geneCode,const std::map<std::string,std::map<std::string,std::pair<int,int>>> & geneCodeExprRange,const std::map<std::string,SkinningRegionData> & skinningModel,const std::shared_ptr<IdentityBlendModel<float>> & stabilizationModel)
```

[Разбор связанной реализации](symbols-0504.md#sym-503135)

<a id="sym-503092"></a>

## ModelData::NumModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 47 · prototype

```
int ModelData::NumModels() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503139)

<a id="sym-503093"></a>

## ModelData::GetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 49 · prototype

```
const std::shared_ptr<IdentityBlendModel<float,-1>> ModelData::GetModel(const std::string & modelName) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503140)

<a id="sym-503094"></a>

## ModelData::GetNeutralName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 51 · prototype

```
const std::string & ModelData::GetNeutralName() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503141)

<a id="sym-503095"></a>

## ModelData::GetSkinningName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 52 · prototype

```
const std::string & ModelData::GetSkinningName() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503142)

<a id="sym-503096"></a>

## ModelData::GetModelNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 53 · prototype

```
const std::vector<std::string> & ModelData::GetModelNames() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503144)

<a id="sym-503097"></a>

## ModelData::GetModelVersionIdentifier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 54 · prototype

```
const std::string & ModelData::GetModelVersionIdentifier() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503143)

<a id="sym-503098"></a>

## ModelData::GetRegionGeneCodeMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 56 · prototype

```
const std::map<std::string,std::pair<Eigen::VectorXf,Eigen::MatrixXf>> & ModelData::GetRegionGeneCodeMatrices() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503145)

<a id="sym-503099"></a>

## ModelData::GetRegionGeneCodeExprRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 57 · prototype

```
const std::map<std::string,std::map<std::string,std::pair<int,int>>> & ModelData::GetRegionGeneCodeExprRanges() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503146)

<a id="sym-503100"></a>

## ModelData::GetSkinningModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 58 · prototype

```
const std::map<std::string,SkinningRegionData> & ModelData::GetSkinningModel() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503147)

<a id="sym-503101"></a>

## ModelData::GetRegionSkinningModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 59 · prototype

```
SkinningRegionData ModelData::GetRegionSkinningModel(const std::string & region) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503148)

<a id="sym-503102"></a>

## ModelData::GetSkinningModelRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 60 · prototype

```
const std::vector<std::string> & ModelData::GetSkinningModelRegions() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503149)

<a id="sym-503103"></a>

## ModelData::GetStabilizationModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 62 · prototype

```
const std::shared_ptr<IdentityBlendModel<float>> & ModelData::GetStabilizationModel() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503150)

<a id="sym-503104"></a>

## ModelData::GetExpressionGeneCodeModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/ModelData.h, строка 65 · prototype

```
std::vector<std::pair<Eigen::VectorXf,Eigen::MatrixXf>> ModelData::GetExpressionGeneCodeModes(const std::string expressionName) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503151)

Комментарий исходника

```
per region, gene code modes for given expressions
```

<a id="sym-503105"></a>

## RigCalibrationConfigurationData::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationConfigurationData.h, строка 16 · prototype

```
const std::shared_ptr<RigCalibrationParams> RigCalibrationConfigurationData::Load(const RigCalibrationDatabaseDescription & modelHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-503106"></a>

## RigCalibrationCore::CalibrateExpressionsAndSkinning

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationCore.h, строка 13 · prototype

```
std::map<std::string,Eigen::VectorXf> RigCalibrationCore::CalibrateExpressionsAndSkinning(const std::shared_ptr<ModelData> & data,const std::map<std::string,Eigen::VectorXf> & currentParams,RigCalibrationParams params,bool linearize=false)
```

[Разбор связанной реализации](symbols-0504.md#sym-503155)

<a id="sym-503107"></a>

## RigCalibrationDatabaseDescription::RigCalibrationDatabaseDescription

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 16 · prototype

```
RigCalibrationDatabaseDescription::RigCalibrationDatabaseDescription()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503108"></a>

## RigCalibrationDatabaseDescription::~RigCalibrationDatabaseDescription

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 17 · prototype

```
RigCalibrationDatabaseDescription::~RigCalibrationDatabaseDescription()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503109"></a>

## RigCalibrationDatabaseDescription::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 19 · prototype

```
bool RigCalibrationDatabaseDescription::Load(const std::string & file,bool jointsAndBlends=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503160)

<a id="sym-503110"></a>

## RigCalibrationDatabaseDescription::GetExpressionModelPaths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 21 · function

```
const std::vector<std::string> & RigCalibrationDatabaseDescription::GetExpressionModelPaths() const
```

Границы Ctags · строки 21–21

```
21 Возвращает m_loadedModelPaths
```

<a id="sym-503111"></a>

## RigCalibrationDatabaseDescription::GetIdentityModelName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 23 · function

```
const std::string & RigCalibrationDatabaseDescription::GetIdentityModelName() const
```

Границы Ctags · строки 23–23

```
23 Возвращает m_loadedIdentityModelName
```

<a id="sym-503112"></a>

## RigCalibrationDatabaseDescription::GetExpressionModelNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 25 · function

```
const std::vector<std::string> & RigCalibrationDatabaseDescription::GetExpressionModelNames() const
```

Границы Ctags · строки 25–25

```
25 Возвращает m_loadedModelNames
```

<a id="sym-503113"></a>

## RigCalibrationDatabaseDescription::GetExpressionModelPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 27 · prototype

```
const std::string & RigCalibrationDatabaseDescription::GetExpressionModelPath(const int it) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503158)

<a id="sym-503114"></a>

## RigCalibrationDatabaseDescription::GetExpressionBlendshapeModelPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 29 · prototype

```
const std::string & RigCalibrationDatabaseDescription::GetExpressionBlendshapeModelPath(const int it) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503159)

<a id="sym-503115"></a>

## RigCalibrationDatabaseDescription::GetGeneCodeMatrixFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 31 · function

```
const std::string & RigCalibrationDatabaseDescription::GetGeneCodeMatrixFilePath() const
```

Границы Ctags · строки 31–31

```
31 Возвращает m_geneCodeMatrixPath
```

<a id="sym-503116"></a>

## RigCalibrationDatabaseDescription::GetModelVersionIdentifer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 33 · function

```
const std::string & RigCalibrationDatabaseDescription::GetModelVersionIdentifer() const
```

Границы Ctags · строки 33–33

```
33 Возвращает m_modelVersionIdentifier
```

<a id="sym-503117"></a>

## RigCalibrationDatabaseDescription::GetRigDefinitionFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 35 · prototype

```
const std::string & RigCalibrationDatabaseDescription::GetRigDefinitionFilePath(bool withoutRbf) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503161)

<a id="sym-503118"></a>

## RigCalibrationDatabaseDescription::GetArchetypeDnaFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 37 · prototype

```
const std::string & RigCalibrationDatabaseDescription::GetArchetypeDnaFilePath(bool withoutRbf) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503162)

<a id="sym-503119"></a>

## RigCalibrationDatabaseDescription::GetCalibrationConfigurationFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 39 · function

```
const std::string & RigCalibrationDatabaseDescription::GetCalibrationConfigurationFile() const
```

Границы Ctags · строки 39–39

```
39 Возвращает m_calibrationConfigurationFile
```

<a id="sym-503120"></a>

## RigCalibrationDatabaseDescription::GetNeutralFittingConfigurationFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 41 · function

```
const std::string & RigCalibrationDatabaseDescription::GetNeutralFittingConfigurationFile() const
```

Границы Ctags · строки 41–41

```
41 Возвращает m_neutralFittingConfigurationFile
```

<a id="sym-503121"></a>

## RigCalibrationDatabaseDescription::GetBlendshapeModelSuffix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 43 · function

```
const std::string & RigCalibrationDatabaseDescription::GetBlendshapeModelSuffix() const
```

Границы Ctags · строки 43–43

```
43 Возвращает m_blendshapeModelSuffix
```

<a id="sym-503122"></a>

## RigCalibrationDatabaseDescription::GetModelMeshIds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 45 · function

```
const std::vector<int> & RigCalibrationDatabaseDescription::GetModelMeshIds() const
```

Границы Ctags · строки 45–45

```
45 Возвращает m_modelMeshIds
```

<a id="sym-503123"></a>

## RigCalibrationDatabaseDescription::GetSkinningMeshIds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 47 · function

```
const std::vector<int> & RigCalibrationDatabaseDescription::GetSkinningMeshIds() const
```

Границы Ctags · строки 47–47

```
47 Возвращает m_skinningMeshIds
```

<a id="sym-503124"></a>

## RigCalibrationDatabaseDescription::GetSkinningModelFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 49 · function

```
const std::string & RigCalibrationDatabaseDescription::GetSkinningModelFilePath() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_skinningModelPath
```

<a id="sym-503125"></a>

## RigCalibrationDatabaseDescription::GetSkinningModelName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 51 · function

```
const std::string & RigCalibrationDatabaseDescription::GetSkinningModelName() const
```

Границы Ctags · строки 51–51

```
51 Возвращает m_skinningModelName
```

<a id="sym-503126"></a>

## RigCalibrationDatabaseDescription::GetStabilizationModelFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationDatabaseDescription.h, строка 53 · function

```
const std::string & RigCalibrationDatabaseDescription::GetStabilizationModelFilePath() const
```

Границы Ctags · строки 53–53

```
53 Возвращает m_stabModelPath
```

<a id="sym-503127"></a>

## RigCalibrationParams::SetFromConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationParams.h, строка 14 · prototype

```
void RigCalibrationParams::SetFromConfiguration(const Configuration & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-503128"></a>

## RigCalibrationParams::ToConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/include/rigcalibration/RigCalibrationParams.h, строка 16 · prototype

```
Configuration RigCalibrationParams::ToConfiguration() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503154)

<a id="sym-503129"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 22 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 22–61

```
26 Объявляет — const int newModelDim = a->NumVertices() + b->NumVertices();
27 Объявляет — const int numRegions = a->NumRegions();
29 Объявляет — Eigen::Matrix<float, -1, -1> newMean = Eigen::Matrix<float, -1, -1>::Zero(a->Base().rows(), newModelDim);
30 Объявляет — std::vector<typename IdentityBlendModel<float, -1>::RegionData> newRegionData(numRegions);
32 Записывает в newMean.leftCols(a->NumVertices()) значение a->Base()
33 Записывает в newMean.rightCols(b->NumVertices()) значение b->Base()
35 Цикл — for (int r = 0; r < numRegions; ++r)
37   Объявляет — Eigen::Matrix<float, -1, -1> concatenatedModes = Eigen::Matrix<float, -1, -1>::Zero(a->RegionModes(r).rows() + b->RegionModes(r).rows(), a->RegionModes(r).cols());
38   Записывает в concatenatedModes.topRows(a->RegionModes(r).rows()) значение a->RegionModes(r)
39   Записывает в concatenatedModes.bottomRows(b->RegionModes(r).rows()) значение b->RegionModes(r)
41   Объявляет — auto fixedVtxIds = a->RegionVertexIds(r);
42   Объявляет — auto updatedVtxIds = b->RegionVertexIds(r).array() + a->NumVertices();
44   Объявляет — Eigen::VectorXi concatenatedIds(fixedVtxIds.size() + updatedVtxIds.size());
45   Операция — concatenatedIds << fixedVtxIds, updatedVtxIds
47   Объявляет — Eigen::VectorXf concatenatedWeights(a->RegionWeights(r).size() + b->RegionWeights(r).size());
48   Операция — concatenatedWeights << a->RegionWeights(r), b->RegionWeights(r)
50   Объявляет — typename IdentityBlendModel<float, -1>::RegionData concatenatedRegion;
51   Записывает в concatenatedRegion.modeNames значение a->ModeNames(r)
52   Записывает в concatenatedRegion.regionName значение a->RegionName(r)
53   Записывает в concatenatedRegion.modes значение std::move(concatenatedModes)
54   Записывает в concatenatedRegion.vertexIDs значение std::move(concatenatedIds)
55   Записывает в concatenatedRegion.weights значение std::move(concatenatedWeights)
56   Записывает в newRegionData[r] значение std::move(concatenatedRegion)
58 Объявляет — auto outputModel = std::make_shared<IdentityBlendModel<float, -1>>();
59 Вызывает outputModel->SetModel(std::move(newMean), std::move(newRegionData))
60 Возвращает outputModel
```

<a id="sym-503130"></a>

## LoadSkinningModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 63 · function

```
bool LoadSkinningModelBinary(const std::string & filename,std::map<std::string,SkinningRegionData> & skinningModel,std::vector<std::string> & regionsIncluded)
```

AST · строки 63–108

```
67 Если (filename.empty())
69   Вызывает CARBON_CRITICAL("Missing file {}. Check your database.", filename)
72 Вызывает skinningModel.clear()
73 Вызывает regionsIncluded.clear()
75 Объявляет — auto ModelData = FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(filename);
77 Если (!ModelData)
79   Возвращает false
82 Вызывает ModelData->open()
84 Объявляет — int readNumOfRegions = 0;
85 Если (!io::FromBinaryFile(ModelData.get(), readNumOfRegions))
87   Возвращает false
90 Объявляет — bool success = true;
91 Цикл — for (int r = 0; r < readNumOfRegions; r++)
93   Объявляет — SkinningRegionData regionData;
94   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.name)
95   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.mean)
96   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.modes)
97   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.weights)
98   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.combinedVertexMapping)
99   Обновляет success операцией &= с io::FromBinaryFile(ModelData.get(), regionData.jointsMapping)
101   Записывает в skinningModel[regionData.name] значение regionData
102   Вызывает regionsIncluded.push_back(regionData.name)
105 Вызывает ModelData.release()
107 Возвращает success
```

<a id="sym-503131"></a>

## LoadGeneCodeBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 110 · function

```
bool LoadGeneCodeBinary(const std::string & filename,std::map<std::string,std::pair<Eigen::VectorXf,Eigen::MatrixXf>> & geneCodeMatrix,std::map<std::string,std::map<std::string,std::pair<int,int>>> & expressionRanges)
```

AST · строки 110–163

```
117 Вызывает expressionRanges.clear()
118 Если (filename.empty())
120   Вызывает CARBON_CRITICAL("Missing file {}. Check your database.", filename)
123 Объявляет — auto pFile = OpenUtf8File(filename, "rb");
124 Если (pFile)
126   Объявляет — int readNumOfRegions = 0;
127   Объявляет — size_t itemsRead = fread(&readNumOfRegions, sizeof(readNumOfRegions), 1, pFile);
128   Если (itemsRead == 0)
130     Вызывает CARBON_CRITICAL("Failed to read binary file {}", filename)
133   Объявляет — bool fileRead = true;
135   Цикл — for (int r = 0; r < readNumOfRegions; r++)
137     Объявляет — int readNumOfExpressions = 0;
138     Записывает в itemsRead значение fread(&readNumOfExpressions, sizeof(readNumOfExpressions), 1, pFile)
139     Если (itemsRead == 0)
141       Вызывает CARBON_CRITICAL("Failed to read binary file {}", filename)
143     Объявляет — std::string regionName;
144     Обновляет fileRead операцией &= с io::FromBinaryFile(pFile, regionName)
145     Обновляет fileRead операцией &= с io::FromBinaryFile(pFile, geneCodeMatrix[regionName].first)
146     Обновляет fileRead операцией &= с io::FromBinaryFile(pFile, geneCodeMatrix[regionName].second)
147     Цикл — for (int e = 0; e < readNumOfExpressions; e++)
149       Объявляет — std::string expressionName;
150       Обновляет fileRead операцией &= с io::FromBinaryFile(pFile, expressionName)
151       Объявляет — Eigen::Vector2i range;
152       Обновляет fileRead операцией &= с io::FromBinaryFile(pFile, range)
153       Записывает в expressionRanges[regionName][expressionName] значение std::pair<int, int>(range[0], range[1])
157   Возвращает fileRead
159 Иначе
161   Возвращает false
```

<a id="sym-503132"></a>

## ModelData::Private::WaitForInitialization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 191 · function

```
void ModelData::Private::WaitForInitialization() const
```

AST · строки 191–195

```
193 Объявляет — std::lock_guard<std::mutex> lock(mutex);
194 Вызывает initializationFutures.Wait()
```

<a id="sym-503133"></a>

## ModelData::ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 198 · function

```
ModelData::ModelData()
```

AST · строки 198–201

```
199 Инициализирует — : m(new Private)
200 Пустое тело функции.
```

<a id="sym-503134"></a>

## ModelData::~ModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 203 · function

```
ModelData::~ModelData()
```

AST · строки 203–207

```
205 Записывает в m->cancelInitialization значение true
206 Вызывает m->WaitForInitialization()
```

<a id="sym-503135"></a>

## ModelData::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 209 · function

```
void ModelData::Set(const std::map<std::string,std::shared_ptr<IdentityBlendModel<float,-1>>> & models,const std::string & neutralName,const std::string & skinningName,const std::map<std::string,std::pair<Eigen::VectorXf,Eigen::MatrixXf>> & geneCode,const std::map<std::string,std::map<std::string,std::pair<int,int>>> & geneCodeExprRange,const std::map<std::string,SkinningRegionData> & skinningModel,const std::shared_ptr<IdentityBlendModel<float>> & stabilizationModel)
```

AST · строки 209–236

```
217 Записывает в m->models значение models
218 Записывает в m->neutralName значение neutralName
219 Записывает в m->skinningName значение skinningName
221 Если (stabilizationModel)
223   Записывает в m->stabilizationModel значение stabilizationModel
226 Перебор — for (const auto& [name, model] : models)
228   Вызывает m->expressionNames.push_back(name)
231 Записывает в m->geneCodeExprRanges значение geneCodeExprRange
232 Записывает в m->geneCodeMatrix значение geneCode
233 Записывает в m->skinningModel значение skinningModel
235 Записывает в m->initializationFirstPhaseCompleted значение true
```

<a id="sym-503136"></a>

## ModelData::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 238 · function

```
bool ModelData::Load(const RigCalibrationDatabaseDescription & pcaDatabaseModelHandler,bool loadBlendshapes)
```

AST · строки 238–380

```
240 Объявляет — std::vector<std::string> expressionNames = pcaDatabaseModelHandler.GetExpressionModelNames();
242 Записывает в m->modelVersionIdentifier значение pcaDatabaseModelHandler.GetModelVersionIdentifer()
244 Объявляет — std::lock_guard<std::mutex> lock(m->mutex);
245 Записывает в m->cancelInitialization значение true
246 Вызывает m->initializationFutures.Wait()
248 Если (pcaDatabaseModelHandler.GetIdentityModelName().empty())
250   Вызывает CARBON_CRITICAL("Model Handler not initialized.")
252 Вызывает LOG_INFO("RigCalibrationData::Load() started.")
254 Если (!pcaDatabaseModelHandler.GetGeneCodeMatrixFilePath().empty())
256   Объявляет — std::map<std::string, std::pair<Eigen::VectorXf, Eigen::MatrixXf>> geneCodeMatrix;
257   Объявляет — std::map<std::string, std::map<std::string, std::pair<int, int>>> geneCodeRanges;
258   Объявляет — bool genecodeLoaded = LoadGeneCodeBinary(pcaDatabaseModelHandler.GetGeneCodeMatrixFilePath(), geneCodeMatrix, geneCodeRanges);
259   Если (genecodeLoaded)
261     Записывает в m->geneCodeMatrix значение geneCodeMatrix
262     Записывает в m->geneCodeExprRanges значение geneCodeRanges
264   Иначе
266     Вызывает LOG_ERROR("GeneCode model {} failed to load", pcaDatabaseModelHandler.GetGeneCodeMatrixFilePath())
270 Записывает в m->neutralName значение pcaDatabaseModelHandler.GetIdentityModelName()
272 Если (!pcaDatabaseModelHandler.GetSkinningModelName().empty())
274   Объявляет — std::map<std::string, SkinningRegionData> skinningModel;
275   Объявляет — std::vector<std::string> skinningRegions;
277   Объявляет — bool skinningLoaded = LoadSkinningModelBinary(pcaDatabaseModelHandler.GetSkinningModelFilePath(), skinningModel, skinningRegions);
278   Если (skinningLoaded)
280     Записывает в m->skinningName значение pcaDatabaseModelHandler.GetSkinningModelName()
281     Записывает в m->skinningModel значение skinningModel
282     Записывает в m->skinningRegions значение skinningRegions
284   Иначе
286     Вызывает LOG_ERROR("Skinning model {} failed to load", pcaDatabaseModelHandler.GetSkinningModelFilePath())
290 Если (!pcaDatabaseModelHandler.GetStabilizationModelFilePath().empty())
292   Записывает в m->stabilizationModel значение std::make_shared<IdentityBlendModel<float>>()
293   Вызывает m->stabilizationModel->LoadModelBinary(pcaDatabaseModelHandler.GetStabilizationModelFilePath())
296 Объявляет — const int expressionModelsCount = (int)expressionNames.size();
297 Вызывает m->expressionNames.resize(expressionModelsCount)
299 Цикл — for (int i = 0; i < expressionModelsCount; ++i)
301   Объявляет — const std::string modelName = expressionNames[i];
302   Записывает в m->expressionNames[i] значение modelName
303   Записывает в m->models[modelName] значение std::make_shared<IdentityBlendModel<float, -1>>()
306 Записывает в m->initializationFirstPhaseCompleted значение true
307 Записывает в m->cancelInitialization значение false
310 Цикл — for (int i = 0; i < expressionModelsCount; ++i)
312   Объявляет — const std::string modelPath = pcaDatabaseModelHandler.GetExpressionModelPath(i);
313   Объявляет — const std::string modelName = m->expressionNames[i];
315   Если (m->models[modelName] == nullptr)
317     Вызывает CARBON_CRITICAL("Allocation failed for model {}", modelName)
320   Вызывает m->initializationFutures.Add(m->taskThreadPool->AddTask( [&, modelName, modelPath]() { if (m->cancelInitialization) return; if (m->models[modelName] == nullptr) { CARBON_CRITICAL("Allocation failed for model {}", modelName); } if (!m->models[modelName]->LoadModelBinary(modelPath)) { CARBON_CRITICAL("Failed to load file {}", modelPath); } }))
337 Вызывает m->initializationFutures.Wait()
339 Если (loadBlendshapes)
341   Цикл — for (int i = 0; i < expressionModelsCount; ++i)
343     Объявляет — const std::string modelName = m->expressionNames[i];
344     Объявляет — const std::string modelPath = pcaDatabaseModelHandler.GetExpressionBlendshapeModelPath(i);
345     Если (!modelPath.empty())
347       Вызывает m->initializationFutures.Add(m->taskThreadPool->AddTask( [&, modelName, modelPath]() { if (m->cancelInitialization) return; auto blendshapeModel = std::make_shared<IdentityBlendModel<float, -1>>(); if (!blendshapeModel->LoadModelBinary(modelPath)) { CARBON_CRITICAL("Failed to load file {}", modelPath); } m->models[modelName] = ConcatenateModels(m->models[modelName], blendshapeModel); }))
364 Вызывает m->initializationFutures.Wait()
367 Цикл — for (int i = 1; i < expressionModelsCount; ++i)
369   Если (m->models[m->expressionNames[i]]->NumRegions() != m->models[m->expressionNames[0]]->NumRegions())
371     Вызывает CARBON_CRITICAL("Expression \"{}\" has different number of regions: {} vs {}", m->expressionNames[i], m->models[m->expressionNames[i]]->NumRegions(), m->models[m->expressionNames[0]]->NumRegions())
378 Вызывает LOG_INFO("RigCalibrationData::Load() finished.")
379 Возвращает true
```

<a id="sym-503137"></a>

## ModelData::Load::__anon44d528490102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 322 · function

```
ModelData::Load::__anon44d528490102()
```

Лямбда AST · строки 322–334

```
321 Захват лямбды — [&, modelName, modelPath]
323 Если (m->cancelInitialization)
324   Завершает вызов без значения
326 Если (m->models[modelName] == nullptr)
328   Вызывает CARBON_CRITICAL("Allocation failed for model {}", modelName)
330 Если (!m->models[modelName]->LoadModelBinary(modelPath))
332   Вызывает CARBON_CRITICAL("Failed to load file {}", modelPath)
```

<a id="sym-503138"></a>

## ModelData::Load::__anon44d528490202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 349 · function

```
ModelData::Load::__anon44d528490202()
```

Лямбда AST · строки 349–359

```
348 Захват лямбды — [&, modelName, modelPath]
350 Если (m->cancelInitialization)
351   Завершает вызов без значения
352 Объявляет — auto blendshapeModel = std::make_shared<IdentityBlendModel<float, -1>>();
354 Если (!blendshapeModel->LoadModelBinary(modelPath))
356   Вызывает CARBON_CRITICAL("Failed to load file {}", modelPath)
358 Записывает в m->models[modelName] значение ConcatenateModels(m->models[modelName], blendshapeModel)
```

<a id="sym-503139"></a>

## ModelData::NumModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 382 · function

```
int ModelData::NumModels() const
```

AST · строки 382–389

```
384 Если (!m->initializationFirstPhaseCompleted)
386   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
388 Возвращает (int)m->models.size()
```

<a id="sym-503140"></a>

## ModelData::GetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 391 · function

```
const std::shared_ptr<IdentityBlendModel<float,-1>> ModelData::GetModel(const std::string & modelName) const
```

AST · строки 391–412

```
393 Если (!m->initializationFirstPhaseCompleted)
395   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
398 Если (modelName != m->neutralName)
400   Вызывает m->WaitForInitialization()
403 Объявляет — auto result = m->models.find(modelName);
404 Если (result != m->models.end())
406   Возвращает result->second
408 Иначе
410   Возвращает nullptr
```

<a id="sym-503141"></a>

## ModelData::GetNeutralName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 414 · function

```
const std::string & ModelData::GetNeutralName() const
```

Границы Ctags · строки 414–421

```
416 Если (!m->initializationFirstPhaseCompleted)
418   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
420 Возвращает m->neutralName
```

<a id="sym-503142"></a>

## ModelData::GetSkinningName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 423 · function

```
const std::string & ModelData::GetSkinningName() const
```

Границы Ctags · строки 423–430

```
425 Если (!m->initializationFirstPhaseCompleted)
427   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
429 Возвращает m->skinningName
```

<a id="sym-503143"></a>

## ModelData::GetModelVersionIdentifier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 432 · function

```
const std::string & ModelData::GetModelVersionIdentifier() const
```

Границы Ctags · строки 432–439

```
434 Если (!m->initializationFirstPhaseCompleted)
436   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
438 Возвращает m->modelVersionIdentifier
```

<a id="sym-503144"></a>

## ModelData::GetModelNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 441 · function

```
const std::vector<std::string> & ModelData::GetModelNames() const
```

Границы Ctags · строки 441–448

```
443 Если (!m->initializationFirstPhaseCompleted)
445   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
447 Возвращает m->expressionNames
```

<a id="sym-503145"></a>

## ModelData::GetRegionGeneCodeMatrices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 450 · function

```
const std::map<std::string,std::pair<Eigen::VectorXf,Eigen::MatrixXf>> & ModelData::GetRegionGeneCodeMatrices() const
```

Границы Ctags · строки 450–457

```
452 Если (!m->initializationFirstPhaseCompleted)
454   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
456 Возвращает m->geneCodeMatrix
```

<a id="sym-503146"></a>

## ModelData::GetRegionGeneCodeExprRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 459 · function

```
const std::map<std::string,std::map<std::string,std::pair<int,int>>> & ModelData::GetRegionGeneCodeExprRanges() const
```

Границы Ctags · строки 459–466

```
461 Если (!m->initializationFirstPhaseCompleted)
463   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
465 Возвращает m->geneCodeExprRanges
```

<a id="sym-503147"></a>

## ModelData::GetSkinningModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 468 · function

```
const std::map<std::string,SkinningRegionData> & ModelData::GetSkinningModel() const
```

Границы Ctags · строки 468–475

```
470 Если (!m->initializationFirstPhaseCompleted)
472   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
474 Возвращает m->skinningModel
```

<a id="sym-503148"></a>

## ModelData::GetRegionSkinningModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 477 · function

```
SkinningRegionData ModelData::GetRegionSkinningModel(const std::string & region) const
```

AST · строки 477–491

```
479 Если (!m->initializationFirstPhaseCompleted)
481   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
484 Объявляет — auto it = m->skinningModel.find(region);
485 Если (it != m->skinningModel.end())
487   Возвращает it->second
490 Возвращает {}
```

<a id="sym-503149"></a>

## ModelData::GetSkinningModelRegions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 493 · function

```
const std::vector<std::string> & ModelData::GetSkinningModelRegions() const
```

Границы Ctags · строки 493–500

```
495 Если (!m->initializationFirstPhaseCompleted)
497   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
499 Возвращает m->skinningRegions
```

<a id="sym-503150"></a>

## ModelData::GetStabilizationModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 502 · function

```
const std::shared_ptr<IdentityBlendModel<float>> & ModelData::GetStabilizationModel() const
```

Границы Ctags · строки 502–510

```
504 Если (!m->initializationFirstPhaseCompleted)
506   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
509 Возвращает m->stabilizationModel
```

<a id="sym-503151"></a>

## ModelData::GetExpressionGeneCodeModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/ModelData.cpp, строка 512 · function

```
std::vector<std::pair<Eigen::VectorXf,Eigen::MatrixXf>> ModelData::GetExpressionGeneCodeModes(const std::string expressionName) const
```

AST · строки 512–568

```
514 Если (!m->initializationFirstPhaseCompleted)
516   Вызывает CARBON_CRITICAL("RigCalibrationData not initialized")
518 Объявляет — auto geneCodeMatrices = GetRegionGeneCodeMatrices();
519 Объявляет — auto geneCodeRanges = GetRegionGeneCodeExprRanges();
521 Объявляет — const auto& neutralModel = m->models.at(m->neutralName);
523 Объявляет — int numRegions = (int)geneCodeMatrices.size();
525 Объявляет — std::vector<std::pair<Eigen::VectorXf, Eigen::MatrixXf>> perRegionMeansAndModes;
527 Цикл — for (int r = 0; r < numRegions; ++r)
529   Объявляет — const auto& regionName = neutralModel->RegionName(r);
530   Объявляет — const auto regionGeneCodeMatrixIt = geneCodeMatrices.find(regionName);
531   Если (regionGeneCodeMatrixIt == geneCodeMatrices.end())
533     Вызывает CARBON_CRITICAL("No region {} in the character code matrix.", regionName)
536   Объявляет — const auto expressionRegionRangeIt = geneCodeRanges.find(regionName);
537   Если (expressionRegionRangeIt == geneCodeRanges.end())
539     Вызывает CARBON_CRITICAL("No region {} in the character code matrix.", regionName)
542   Объявляет — const auto& expressionRangesForRegion = expressionRegionRangeIt->second;
543   Объявляет — const auto expressionRangeForRegionIt = expressionRangesForRegion.find(expressionName);
544   Если (expressionRangeForRegionIt == expressionRangesForRegion.end())
546     Вызывает CARBON_CRITICAL("No model {} for region.", expressionName)
549   Объявляет — const auto [start, end] = expressionRangeForRegionIt->second;
550   Объявляет — const auto& [regionMean, regionModes] = regionGeneCodeMatrixIt->second;
553   Объявляет — const int numRows = end - start;
554   Объявляет — const int numCols = (int)regionModes.rows();
555   Объявляет — Eigen::MatrixXf expressionModes = Eigen::MatrixXf::Zero(numRows, numCols);
556   Объявляет — Eigen::VectorXf expressionMean = Eigen::VectorXf::Zero(numRows);
558   Цикл — for (int j = start, rowIter = 0; j < end; ++j, ++rowIter)
560     Записывает в expressionModes.row(rowIter) значение regionModes.col(j)
561     Записывает в expressionMean[rowIter] значение regionMean[j]
564   Вызывает perRegionMeansAndModes.push_back({ expressionMean, expressionModes })
567 Возвращает perRegionMeansAndModes
```

<a id="sym-503152"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationConfigurationData.cpp, строка 17 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

Границы Ctags · строки 17–31

```
21 Объявляет — auto rigCalibrationParams = std::make_shared<RigCalibrationParams>();
23 Если (!pcaDatabaseModelHandler.GetCalibrationConfigurationFile().empty())
25   Объявляет — auto currentConfig = rigCalibrationParams->ToConfiguration();
26   Вызывает LoadConfiguration(pcaDatabaseModelHandler.GetCalibrationConfigurationFile(), std::string {}, currentConfig)
27   Вызывает rigCalibrationParams->SetFromConfiguration(currentConfig)
30 Возвращает rigCalibrationParams
```

<a id="sym-503153"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationCore.cpp, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–27

```
19 Если (config.HasParameter("regularization"))
21   Записывает в regularization значение config["regularization"].template Value<float>()
23 Иначе
25   Вызывает LOG_WARNING("No regularization parameter in config {}", config.Name())
```

<a id="sym-503154"></a>

## RigCalibrationParams::ToConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationCore.cpp, строка 29 · function

```
Configuration RigCalibrationParams::ToConfiguration() const
```

AST · строки 29–34

```
31 Объявляет — Configuration config = { std::string("Rig Calibration Configuration"), { { "regularization", ConfigurationParameter(regularization) } } };
33 Возвращает config
```

<a id="sym-503155"></a>

## RigCalibrationCore::CalibrateExpressionsAndSkinning

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationCore.cpp, строка 36 · function

```
std::map<std::string,Eigen::VectorXf> RigCalibrationCore::CalibrateExpressionsAndSkinning(const std::shared_ptr<ModelData> & data,const std::map<std::string,Eigen::VectorXf> & currentParams,RigCalibrationParams rigCalibParams,bool linearize)
```

AST · строки 36–230

```
42 Если (currentParams.empty())
44   Вызывает CARBON_CRITICAL("No marked expressions to use.")
47 Объявляет — std::map<std::string, Eigen::VectorXf> outputParams;
50 Объявляет — std::vector<std::string> allExpressionNames = data->GetModelNames();
52 Объявляет — const auto &neutralModel = data->GetModel(data->GetNeutralName());
53 Объявляет — const auto &skinningModel = data->GetSkinningModel();
55 Объявляет — bool dataContainsSkinningModel = !skinningModel.empty() ? true : false;
56 Объявляет — int expectedNumOutput = (int)allExpressionNames.size();
57 Объявляет — std::map<std::string, std::pair<int, int>> skinningParamsRange;
58 Если (dataContainsSkinningModel)
60   Объявляет — int currentStart = 0;
61   Перебор — for (const auto &[regionName, model] : skinningModel)
63     Объявляет — int currentEnd = currentStart + (int)model.modes.cols();
64     Записывает в skinningParamsRange[regionName] значение std::make_pair(currentStart, currentEnd)
65     Записывает в currentStart значение currentEnd
68   Записывает в outputParams[data->GetSkinningName()] значение Eigen::VectorXf::Zero(currentStart)
69   Операция — expectedNumOutput++
73 Цикл — for (auto i = 0; i < (int)allExpressionNames.size(); i++)
75   Объявляет — const std::string &expressionName = allExpressionNames[i];
76   Объявляет — auto currParamsIt = currentParams.find(expressionName);
77   Если (currParamsIt == currentParams.end())
79     Записывает в outputParams[expressionName] значение data->GetModel(expressionName)->DefaultParameters()
81   Иначе
83     Записывает в outputParams[expressionName] значение currParamsIt->second
87 Объявляет — const auto &geneCodeMatrices = data->GetRegionGeneCodeMatrices();
88 Объявляет — const auto &geneCodeRanges = data->GetRegionGeneCodeExprRanges();
90 Объявляет — auto calibrateRegion = [&](int startRegionIt, int endRegionIt) { for (int r = startRegionIt; r < endRegionIt; ++r) { std::vector<Eigen::VectorXf> extractedRows; std::vector<Eigen::VectorXf> extractedParams; std::vector<float> extractedMean; const auto &regionName = neutralModel->RegionName(r); const auto regionGeneCodeMatrixIt = geneCodeMatrices.find(regionName); if (regionGeneCodeMatrixIt == geneCodeMatrices.end()) { CARBON_CRITICAL("No region {} in the character code matrix.", regionName); } const auto expressionRegionRangeIt = geneCodeRanges.find(regionName); if (expressionRegionRangeIt == geneCodeRanges.end()) { CARBON_CRITICAL("No region {} in the character code matrix.", regionName); } const auto &[regionMean, regionModes] = regionGeneCodeMatrixIt->second; const auto &expressionRangesForRegion = expressionRegionRangeIt->second; // for fitted expression, extract their parameters for the current region and the corresponding modes and mean from gene code mat for (auto i = 0; i < (int)allExpressionNames.size(); i++) { auto modelName = allExpressionNames[i]; auto exprIt = currentParams.find(modelName); if (exprIt != currentParams.end()) { const auto params = exprIt->second; const auto &[regionStart, regionEnd] = data->GetModel(modelName)->RegionRanges()[r]; const auto regionParams = params.segment(regionStart, regionEnd - regionStart); const auto expressionRangeForRegionIt = expressionRangesForRegion.find(modelName); if (expressionRangeForRegionIt == expressionRangesForRegion.end()) { CARBON_CRITICAL("No model {} for region.", modelName); } const auto [start, end] = expressionRangeForRegionIt->second; extractedParams.push_back(regionParams); for (int j = start; j < end; j++) { extractedRows.push_back(regionModes.col(j)); extractedMean.push_back(regionMean[j]); } } } const int numRows = (int)extractedRows.size(); const int numCols = (int)extractedRows[0].size(); Eigen::MatrixXf A = Eigen::MatrixXf::Zero(numRows, numCols); Eigen::VectorXf b = Eigen::VectorXf::Zero(numRows); Eigen::VectorXf regMean = Eigen::VectorXf::Zero(numRows); for (int i = 0; i < numRows; ++i) { A.row(i) = extractedRows[i]; regMean[i] = extractedMean[i]; } int currentStart = 0; for (int i = 0; i < (int)extractedParams.size(); ++i) { int currentParamsSize = (int)extractedParams[i].size(); b.segment(currentStart, currentParamsSize) = extractedParams[i]; currentStart += currentParamsSize; } b -= regMean; Eigen::Matrix<float, -1, -1> E = Eigen::Matrix<float, -1, -1>::Identity(A.cols(), A.cols()); const Eigen::VectorXf x = (A.transpose() * A + rigCalibParams.regularization * E).inverse() * (A.transpose() * b); const Eigen::VectorXf reconstruction = regionModes.transpose() * x; const Eigen::VectorXf allWeights = regionMean + reconstruction; // skinning auto skinningIt = std::find(data->GetSkinningModelRegions().begin(), data->GetSkinningModelRegions().end(), regionName); if (skinningIt != data->GetSkinningModelRegions().end()) { auto outputParamsIt = outputParams.find(data->GetSkinningName()); const auto &[start, end] = skinningParamsRange.at(regionName); const auto expressionRangeForRegionIt = expressionRangesForRegion.find(data->GetSkinningName()); if (expressionRangeForRegionIt == expressionRangesForRegion.end()) { CARBON_CRITICAL("No expression {} for region.", data->GetSkinningName()); } const auto [skinningStart, skinningEnd] = expressionRangeForRegionIt->second; Eigen::VectorXf regionParams = allWeights.segment(skinningStart, skinningEnd - skinningStart); outputParamsIt->second.segment(start, end - start) = regionParams; } // expressions including neutral for (int i = 0; i < (int)allExpressionNames.size(); ++i) { const std::string &expressionName = allExpressionNames[i]; auto exprIt = currentParams.find(expressionName); bool expressionNotFitted = exprIt == currentParams.end() ? true : false; if (expressionNotFitted || linearize) { const auto &[regionStart, regionEnd] = data->GetModel(expressionName)->RegionRanges()[r]; const auto expressionRangeForRegionIt = expressionRangesForRegion.find(expressionName); if (expressionRangeForRegionIt == expressionRangesForRegion.end()) { CARBON_CRITICAL("No expression {} for region.", expressionName); } const auto [start, end] = expressionRangeForRegionIt->second; Eigen::VectorXf regionParams = allWeights.segment(start, end - start); auto outputParamsIt = outputParams.find(expressionName); if (outputParamsIt == outputParams.end()) { CARBON_CRITICAL("Parameters for expression {} not initialized.", expressionName); } outputParamsIt->second.segment(regionStart, regionEnd - regionStart) = regionParams; } } } };
222 Вызывает TITAN_NAMESPACE::TaskThreadPoolUtils::RunTaskRangeAndWait(neutralModel->NumRegions(), calibrateRegion)
224 Если ((int)outputParams.size() != expectedNumOutput)
226   Вызывает CARBON_CRITICAL("Output parameter map does not contain all expressions.")
229 Возвращает outputParams
```

<a id="sym-503156"></a>

## RigCalibrationCore::CalibrateExpressionsAndSkinning::__anond88b1a310102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationCore.cpp, строка 91 · function

```
RigCalibrationCore::CalibrateExpressionsAndSkinning::__anond88b1a310102(int startRegionIt, int endRegionIt)
```

Лямбда AST · строки 91–220

```
90 Захват лямбды — [&]
92 Цикл — for (int r = startRegionIt; r < endRegionIt; ++r)
94   Объявляет — std::vector<Eigen::VectorXf> extractedRows;
95   Объявляет — std::vector<Eigen::VectorXf> extractedParams;
96   Объявляет — std::vector<float> extractedMean;
98   Объявляет — const auto &regionName = neutralModel->RegionName(r);
99   Объявляет — const auto regionGeneCodeMatrixIt = geneCodeMatrices.find(regionName);
100   Если (regionGeneCodeMatrixIt == geneCodeMatrices.end())
102     Вызывает CARBON_CRITICAL("No region {} in the character code matrix.", regionName)
105   Объявляет — const auto expressionRegionRangeIt = geneCodeRanges.find(regionName);
106   Если (expressionRegionRangeIt == geneCodeRanges.end())
108     Вызывает CARBON_CRITICAL("No region {} in the character code matrix.", regionName)
111   Объявляет — const auto &[regionMean, regionModes] = regionGeneCodeMatrixIt->second;
112   Объявляет — const auto &expressionRangesForRegion = expressionRegionRangeIt->second;
115   Цикл — for (auto i = 0; i < (int)allExpressionNames.size(); i++)
117     Объявляет — auto modelName = allExpressionNames[i];
119     Объявляет — auto exprIt = currentParams.find(modelName);
120     Если (exprIt != currentParams.end())
122       Объявляет — const auto params = exprIt->second;
124       Объявляет — const auto &[regionStart, regionEnd] = data->GetModel(modelName)->RegionRanges()[r];
125       Объявляет — const auto regionParams = params.segment(regionStart, regionEnd - regionStart);
127       Объявляет — const auto expressionRangeForRegionIt = expressionRangesForRegion.find(modelName);
128       Если (expressionRangeForRegionIt == expressionRangesForRegion.end())
130         Вызывает CARBON_CRITICAL("No model {} for region.", modelName)
133       Объявляет — const auto [start, end] = expressionRangeForRegionIt->second;
134       Вызывает extractedParams.push_back(regionParams)
135       Цикл — for (int j = start; j < end; j++)
137         Вызывает extractedRows.push_back(regionModes.col(j))
138         Вызывает extractedMean.push_back(regionMean[j])
143   Объявляет — const int numRows = (int)extractedRows.size();
144   Объявляет — const int numCols = (int)extractedRows[0].size();
145   Объявляет — Eigen::MatrixXf A = Eigen::MatrixXf::Zero(numRows, numCols);
146   Объявляет — Eigen::VectorXf b = Eigen::VectorXf::Zero(numRows);
147   Объявляет — Eigen::VectorXf regMean = Eigen::VectorXf::Zero(numRows);
148   Цикл — for (int i = 0; i < numRows; ++i)
150     Записывает в A.row(i) значение extractedRows[i]
151     Записывает в regMean[i] значение extractedMean[i]
154   Объявляет — int currentStart = 0;
155   Цикл — for (int i = 0; i < (int)extractedParams.size(); ++i)
157     Объявляет — int currentParamsSize = (int)extractedParams[i].size();
159     Записывает в b.segment(currentStart, currentParamsSize) значение extractedParams[i]
160     Обновляет currentStart операцией += с currentParamsSize
163   Обновляет b операцией -= с regMean
165   Объявляет — Eigen::Matrix<float, -1, -1> E = Eigen::Matrix<float, -1, -1>::Identity(A.cols(), A.cols());
166   Объявляет — const Eigen::VectorXf x = (A.transpose() * A + rigCalibParams.regularization * E).inverse() * (A.transpose() * b);
168   Объявляет — const Eigen::VectorXf reconstruction = regionModes.transpose() * x;
169   Объявляет — const Eigen::VectorXf allWeights = regionMean + reconstruction;
172   Объявляет — auto skinningIt = std::find(data->GetSkinningModelRegions().begin(), data->GetSkinningModelRegions().end(), regionName);
173   Если (skinningIt != data->GetSkinningModelRegions().end())
175     Объявляет — auto outputParamsIt = outputParams.find(data->GetSkinningName());
176     Объявляет — const auto &[start, end] = skinningParamsRange.at(regionName);
178     Объявляет — const auto expressionRangeForRegionIt = expressionRangesForRegion.find(data->GetSkinningName());
179     Если (expressionRangeForRegionIt == expressionRangesForRegion.end())
181       Вызывает CARBON_CRITICAL("No expression {} for region.", data->GetSkinningName())
184     Объявляет — const auto [skinningStart, skinningEnd] = expressionRangeForRegionIt->second;
185     Объявляет — Eigen::VectorXf regionParams = allWeights.segment(skinningStart, skinningEnd - skinningStart);
187     Записывает в outputParamsIt->second.segment(start, end - start) значение regionParams
191   Цикл — for (int i = 0; i < (int)allExpressionNames.size(); ++i)
193     Объявляет — const std::string &expressionName = allExpressionNames[i];
195     Объявляет — auto exprIt = currentParams.find(expressionName);
196     Объявляет — bool expressionNotFitted = exprIt == currentParams.end() ? true : false;
198     Если (expressionNotFitted || linearize)
200       Объявляет — const auto &[regionStart, regionEnd] = data->GetModel(expressionName)->RegionRanges()[r];
201       Объявляет — const auto expressionRangeForRegionIt = expressionRangesForRegion.find(expressionName);
202       Если (expressionRangeForRegionIt == expressionRangesForRegion.end())
204         Вызывает CARBON_CRITICAL("No expression {} for region.", expressionName)
207       Объявляет — const auto [start, end] = expressionRangeForRegionIt->second;
208       Объявляет — Eigen::VectorXf regionParams = allWeights.segment(start, end - start);
210       Объявляет — auto outputParamsIt = outputParams.find(expressionName);
211       Если (outputParamsIt == outputParams.end())
213         Вызывает CARBON_CRITICAL("Parameters for expression {} not initialized.", expressionName)
216       Записывает в outputParamsIt->second.segment(regionStart, regionEnd - regionStart) значение regionParams
```

<a id="sym-503157"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

Границы Ctags · строки 11–20

```
15 Объявляет — size_t dotPosition = filename.find_last_of('.');
16 Если (dotPosition == std::string::npos)
17   Возвращает filename + suffix
19 Возвращает filename.substr(0, dotPosition) + suffix + filename.substr(dotPosition)
```

<a id="sym-503158"></a>

## RigCalibrationDatabaseDescription::GetExpressionModelPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 22 · function

```
const std::string & RigCalibrationDatabaseDescription::GetExpressionModelPath(const int it) const
```

Возвращает результат индексирования m_loadedModelPaths значением it. Проверка допустимости индекса внутри оператора [] зависит от типа m_loadedModelPaths.

Границы Ctags · строки 22–25

```
24 Возвращает m_loadedModelPaths[it]
```

<a id="sym-503159"></a>

## RigCalibrationDatabaseDescription::GetExpressionBlendshapeModelPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 27 · function

```
const std::string & RigCalibrationDatabaseDescription::GetExpressionBlendshapeModelPath(const int it) const
```

Возвращает результат индексирования m_loadedBlendshapeModelPaths значением it. Проверка допустимости индекса внутри оператора [] зависит от типа m_loadedBlendshapeModelPaths.

Границы Ctags · строки 27–30

```
29 Возвращает m_loadedBlendshapeModelPaths[it]
```

<a id="sym-503160"></a>

## RigCalibrationDatabaseDescription::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 32 · function

```
bool RigCalibrationDatabaseDescription::Load(const std::string & inputFile,bool jointsAndBlends)
```

AST · строки 32–269

```
34 Объявляет — const std::string dataDescriptionDirectory = std::filesystem::path(inputFile).parent_path().string();
36 Объявляет — JsonElement json = FMetaHumanFileResourceLoader::GetJsonElementForFile(inputFile);
38 Если (json.Contains("identity_model_name"))
40   Записывает в m_loadedIdentityModelName значение json["identity_model_name"].String()
42 Иначе
44   Вызывает LOG_ERROR("Pca model database description does not contain identity_model_name.")
45   Возвращает false
48 Если (json.Contains("version_identifier"))
50   Записывает в m_modelVersionIdentifier значение json["version_identifier"].String()
52 Иначе
54   Вызывает LOG_ERROR("Pca model database description does not contain version_identifier. Please switch to the newer database.")
55   Возвращает false
58 Если (json.Contains("blendshape_model_suffix"))
60   Записывает в m_blendshapeModelSuffix значение json["blendshape_model_suffix"].String()
63 Если (json.Contains("skinning_model_name"))
65   Записывает в m_skinningModelName значение json["skinning_model_name"].String()
66   Если (json.Contains("skinning_model_path"))
68     Записывает в m_skinningModelPath значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["skinning_model_path"].String())
70   Иначе
72     Вызывает LOG_INFO("Pca model database description does not contain skinning_model_name.")
75 Иначе
77   Вызывает LOG_INFO("Pca model database description does not contain skinning_model_name.")
80 Если (json.Contains("expression_models"))
82   Объявляет — const JsonElement &jExpressions = json["expression_models"];
83   Объявляет — auto neutralExpressionIt = jExpressions.Map().find(m_loadedIdentityModelName);
84   Если (neutralExpressionIt != jExpressions.Map().end())
86     Объявляет — const std::string NeutralExpression = neutralExpressionIt->second.String();
87     Вызывает FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, NeutralExpression)
88     Вызывает m_loadedModelNames.push_back(neutralExpressionIt->first)
89     Вызывает m_loadedModelPaths.push_back(FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, NeutralExpression))
90     Вызывает m_loadedBlendshapeModelPaths.push_back({})
92   Иначе
94     Вызывает LOG_ERROR("Pca model database description does not contain model for \"{}\".", m_loadedIdentityModelName)
95     Возвращает false
97   Перебор — for (auto &&[expressionName, expressionPath] : jExpressions.Map())
99     Если (expressionName == m_loadedIdentityModelName)
99       Переходит к следующей итерации — continue;
100     Объявляет — const auto path = FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, expressionPath.String());
101     Вызывает m_loadedModelNames.push_back(expressionName)
102     Вызывает m_loadedModelPaths.push_back(path)
103     Если (expressionName == m_loadedIdentityModelName)
105       Вызывает m_loadedBlendshapeModelPaths.push_back({})
107     Иначе
109       Вызывает m_loadedBlendshapeModelPaths.push_back(InsertSuffix(path, m_blendshapeModelSuffix))
113 Иначе
115   Вызывает LOG_ERROR("Pca model database description does not contain expression_models.")
116   Возвращает false
119 Объявляет — const auto neutralNameIt = std::find(m_loadedModelNames.begin(), m_loadedModelNames.end(), m_loadedIdentityModelName);
120 Если (neutralNameIt == m_loadedModelNames.end())
122   Вызывает LOG_ERROR("expression_models do not contain {}", m_loadedIdentityModelName)
123   Возвращает false
126 Если (json.Contains("stabilization"))
128   Записывает в m_stabModelPath значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["stabilization"].String())
131 Если (json.Contains("genecode"))
133   Записывает в m_geneCodeMatrixPath значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["genecode"].String())
135 Иначе
137   Вызывает LOG_ERROR("Pca model database description does not contain genecode.")
138   Возвращает false
141 Если (json.Contains("archetype"))
143   Если (json["archetype"].IsObject())
145     Если (json["archetype"].Contains("joints_only") && json["archetype"].Contains("joints_and_blends"))
147       Если (jointsAndBlends)
149         Если (json["archetype"]["joints_and_blends"].IsObject())
151           Объявляет — const std::string jointsWithRBF = json["archetype"]["joints_and_blends"]["with_rbf"].String();
152           Записывает в m_archetypeDnaPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsWithRBF)
153           Объявляет — const std::string jointsNoRBF = json["archetype"]["joints_and_blends"]["without_rbf"].String();
154           Записывает в m_archetypeDnaPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsNoRBF)
156         Иначе
158           Объявляет — const std::string jointsAndBlendsjson = json["archetype"]["joints_and_blends"].String();
159           Записывает в m_archetypeDnaPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsAndBlendsjson)
160           Записывает в m_archetypeDnaPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsAndBlendsjson)
163       Иначе
165         Если (json["archetype"]["joints_only"].IsObject())
167           Объявляет — const std::string jointsOnlyRBF = json["archetype"]["joints_only"]["with_rbf"].String();
168           Объявляет — const std::string jointsOnlyNoRBF = json["archetype"]["joints_only"]["without_rbf"].String();
170           Записывает в m_archetypeDnaPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsOnlyRBF)
171           Записывает в m_archetypeDnaPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsOnlyNoRBF)
173         Иначе
175           Объявляет — const std::string jointsOnly = json["archetype"]["joints_only"].String();
176           Записывает в m_archetypeDnaPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsOnly)
177           Записывает в m_archetypeDnaPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, jointsOnly)
182   Иначе
184     Объявляет — const std::string archetypeJson = json["archetype"].String();
185     Записывает в m_archetypeDnaPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, archetypeJson)
186     Записывает в m_archetypeDnaPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, archetypeJson)
189 Иначе
191   Вызывает LOG_ERROR("Pca model database description does not contain archetype.")
195 Если (json.Contains("mesh_ids"))
197   Записывает в m_modelMeshIds значение json["mesh_ids"].Get<std::vector<int>>()
199 Если (json.Contains("skinning_mesh_ids"))
201   Записывает в m_skinningMeshIds значение json["skinning_mesh_ids"].Get<std::vector<int>>()
204 Если (json.Contains("rdf"))
206   Если (json["rdf"].IsObject())
208     Если (json["rdf"].Contains("joints_only") && json["rdf"].Contains("joints_and_blends"))
210       Если (jointsAndBlends)
212         Если (json["rdf"]["joints_and_blends"].IsObject())
214           Записывает в m_rigDefinitionPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_and_blends"]["with_rbf"].String())
215           Записывает в m_rigDefinitionPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_and_blends"]["without_rbf"].String())
217         Иначе
219           Записывает в m_rigDefinitionPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_and_blends"].String())
220           Записывает в m_rigDefinitionPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_and_blends"].String())
223       Иначе
225         Если (json["rdf"]["joints_only"].IsObject())
227           Записывает в m_rigDefinitionPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_only"]["with_rbf"].String())
228           Записывает в m_rigDefinitionPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_only"]["without_rbf"].String())
230         Иначе
232           Записывает в m_rigDefinitionPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_only"].String())
233           Записывает в m_rigDefinitionPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"]["joints_only"].String())
238   Иначе
240     Записывает в m_rigDefinitionPath[0] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"].String())
241     Записывает в m_rigDefinitionPath[1] значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["rdf"].String())
244 Иначе
246   Вызывает LOG_ERROR("Pca model database description does not contain rdf.")
250 Если (json.Contains("calibration_configuration"))
252   Записывает в m_calibrationConfigurationFile значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["calibration_configuration"].String())
254 Иначе
256   Вызывает LOG_INFO("Pca model database description does not contain calibration_configuration.")
259 Если (json.Contains("neutral_fitting_configuration"))
261   Записывает в m_neutralFittingConfigurationFile значение FMetaHumanFileResourceLoader::GetResolvedPathForFile(dataDescriptionDirectory, json["neutral_fitting_configuration"].String())
263 Иначе
265   Вызывает LOG_INFO("Pca model database description does not contain neutral_fitting_configuration.")
268 Возвращает true
```

<a id="sym-503161"></a>

## RigCalibrationDatabaseDescription::GetRigDefinitionFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 271 · function

```
const std::string & RigCalibrationDatabaseDescription::GetRigDefinitionFilePath(bool withoutRbf) const
```

Границы Ctags · строки 271–274

```
273 Возвращает withoutRbf ? m_rigDefinitionPath[1] : m_rigDefinitionPath[0]
```

<a id="sym-503162"></a>

## RigCalibrationDatabaseDescription::GetArchetypeDnaFilePath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationDatabaseDescription.cpp, строка 276 · function

```
const std::string & RigCalibrationDatabaseDescription::GetArchetypeDnaFilePath(bool withoutRbf) const
```

Границы Ctags · строки 276–279

```
278 Возвращает withoutRbf ? m_archetypeDnaPath[1] : m_archetypeDnaPath[0]
```

<a id="sym-503163"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationUtils.h, строка 12 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 12–34

```
25 Объявляет — std::pair<std::vector<int>, std::vector<DiffDataMatrix<float, 3, -1>>> output;
27 Перебор — for (const auto& [name, deltas] : input)
29   Вызывает output.second.push_back(DiffDataMatrix<float, 3, -1>(deltas))
30   Вызывает output.first.push_back(rigGeometry->GetMeshIndex(name))
33 Возвращает output
```

<a id="sym-503164"></a>

## LoadConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigcalibration_core/src/RigCalibrationUtils.h, строка 36 · function

```
void LoadConfiguration(const std::string & filename,const std::string & configurationNameSuffix,Configuration & configuration)
```

AST · строки 36–55

```
38 Объявляет — const std::string configData = ReadFile(filename);
39 Объявляет — JsonElement jsonConfig = ReadJson(configData);
40 Если (jsonConfig.Contains(configuration.Name() + configurationNameSuffix))
42   Объявляет — std::vector<std::string> unspecifiedKeys;
43   Объявляет — std::vector<std::string> unknownKeys;
45   Вызывает configuration.FromJson(jsonConfig[configuration.Name() + configurationNameSuffix], unspecifiedKeys, unknownKeys)
46   Перебор — for (const std::string& key : unspecifiedKeys)
48     Вызывает LOG_WARNING("config is not specifying {}", key)
50   Перебор — for (const std::string& key : unknownKeys)
52     Вызывает LOG_WARNING("config contains unknown key {}", key)
```

<a id="sym-503165"></a>

## MeshMorphModule::Morph

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 20 · prototype

```
Eigen::Matrix<T,3,-1> MeshMorphModule::Morph(const Eigen::Matrix<T,3,-1> & sourceMeshVerticesStart,const Eigen::Matrix<T,3,-1> & sourceMeshVerticesEnd,const Eigen::Matrix<T,3,-1> & targetMeshVerticesStart,const VertexWeights<T> & targetVerticesMask,int gridSize=128)
```

[Разбор связанной реализации](symbols-0504.md#sym-503196)

<a id="sym-503166"></a>

## RigMorphModule::Morph

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 32 · prototype

```
bool RigMorphModule::Morph(dna::Reader * reader,dna::Writer * writer,const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::vector<std::string> & drivingMeshNames,const std::vector<std::string> & inactiveJointNames,const std::map<std::string,std::vector<std::string>> & drivenJointNames,const std::map<std::string,std::vector<std::string>> & dependentJointNames,const std::vector<std::string> & jointsToOptimize,const std::map<std::string,std::vector<std::string>> & deltaTransferMeshNames,const std::map<std::string,std::vector<std::string>> & rigidTransformMeshNames,const std::map<std::string,std::vector<std::string>> & uvProjectionMeshNames,const VertexWeights<T> & mainMeshGridDeformMask,int gridSize=128,bool inParallel=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503201)

Комментарий исходника

```
perform the volumetric morph assuming that input target meshes are in "rig" space
```

<a id="sym-503167"></a>

## RigMorphModule::UpdateTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 50 · prototype

```
void RigMorphModule::UpdateTeeth(dna::Reader * reader,dna::Writer * writer,const Eigen::Matrix<T,3,-1> & teethMeshVertices,const std::string & teethMeshName,const std::string & headMeshName,const std::vector<std::string> & drivenJointNames,const std::vector<std::string> & deltaTransferMeshNames,const std::vector<std::string> & rigidTransformMeshNames,const std::vector<std::string> & uvProjectionMeshNames,const VertexWeights<T> & mouthSocketVertices,int gridSize=128,bool inParallel=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503200)

Комментарий исходника

```
update teeth in dna
@ teethMesh is assumed to be in original space
```

<a id="sym-503168"></a>

## RigMorphModule::CollectDeltaTransferCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 64 · prototype

```
RigMorphModule::CollectDeltaTransferCorrespondences(dna::Reader * reader,const std::map<std::string,std::vector<std::string>> & deltaTransferMeshNames)
```

[Разбор связанной реализации](symbols-0504.md#sym-503197)

<a id="sym-503169"></a>

## RigMorphModule::ApplyRigidTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 69 · prototype

```
void RigMorphModule::ApplyRigidTransform(dna::Reader * reader,dna::Writer * writer,const Affine<T,3,3> & rigidTransform,bool inParallel=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503198)

Комментарий исходника

```
apply rigid transform to the internal rig
```

<a id="sym-503170"></a>

## RigMorphModule::ApplyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/include/rigmorpher/RigMorphModule.h, строка 72 · prototype

```
void RigMorphModule::ApplyScale(dna::Reader * reader,dna::Writer * writer,const T scale,const Eigen::Vector3<T> & scalingPivot,bool inParallel=true)
```

[Разбор связанной реализации](symbols-0504.md#sym-503199)

Комментарий исходника

```
apply scale to the internal rig
```

<a id="sym-503171"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 16 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 16–66

```
22 Объявляет — int lod0UvCount = static_cast<int>(lod0Asset.Texcoords().cols());
23 Объявляет — int assetVtxCount = asset.NumVertices();
25 Объявляет — Eigen::Matrix<T, 3, -1> outputDeltas = Eigen::Matrix<T, 3, -1>::Zero(3, assetVtxCount);
26 Объявляет — Eigen::Matrix<T, 3, -1> texcoords3d = Eigen::Matrix<T, 3, -1>::Zero(3, lod0UvCount);
27 Цикл — for (int i = 0; i < lod0UvCount; ++i)
29   Записывает в texcoords3d(0, i) значение lod0Asset.Texcoords()(0, i)
30   Записывает в texcoords3d(1, i) значение lod0Asset.Texcoords()(1, i)
33 Объявляет — TITAN_NAMESPACE::AABBTree<T> aabbTree(texcoords3d.transpose(), lod0Asset.TexTriangles().transpose());
36 Цикл — for (int face = 0; face < asset.NumTriangles(); ++face)
38   Цикл — for (int vtx = 0; vtx < 3; ++vtx)
40     Объявляет — const Eigen::Vector2f uv = asset.Texcoords().col(asset.TexTriangles()(vtx, face));
41     Объявляет — const Eigen::Vector3<T> query = Eigen::Vector3<T>(uv[0], uv[1], 0.0f);
43     Объявляет — const auto [triangleIndex, barycentric, _] = aabbTree.getClosestPoint(query.transpose(), 1e3f);
44     Если (triangleIndex == -1)
46       Записывает в outputDeltas.col(asset.Triangles()(vtx, face)) значение Eigen::Vector3<T> (0.0f, 0.0f, 0.0f)
47       Переходит к следующей итерации — continue;
50     Объявляет — Eigen::Matrix<T, 3, -1> vertices = Eigen::Matrix<T, 3, -1>(3, 3);
51     Объявляет — const BarycentricCoordinates<T> bcOut(Eigen::Vector3i(0, 1, 2), barycentric.transpose());
54     Записывает в vertices.col(0) значение lod0Asset.Vertices().col(lod0Asset.Triangles()(0, triangleIndex))
55     Записывает в vertices.col(1) значение lod0Asset.Vertices().col(lod0Asset.Triangles()(1, triangleIndex))
56     Записывает в vertices.col(2) значение lod0Asset.Vertices().col( lod0Asset.Triangles()(2, triangleIndex))
59     Объявляет — const Eigen::Vector3<T> newVertexPosition = bcOut.template Evaluate<3>(vertices);
61     Записывает в outputDeltas.col(asset.Triangles()(vtx, face)) значение newVertexPosition - asset.Vertices().col(asset.Triangles()(vtx, face))
65 Возвращает outputDeltas
```

<a id="sym-503172"></a>

## UpdateLowerLODVerticesRaycasting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 69 · prototype

```
Eigen::Matrix UpdateLowerLODVerticesRaycasting(const Mesh<float> & lod0Asset,const Mesh<float> & asset)
```

Комментарий исходника

```
explicitly instanciate
```

<a id="sym-503173"></a>

## SetVertexPositionsToAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 74 · function

```
void SetVertexPositionsToAsset(int assetId,Eigen::Matrix<T,3,-1> vertices,dna::Writer * dna)
```

AST · строки 74–78

```
76 Объявляет — size_t numMeshVertices = vertices.cols();
77 Вызывает dna->setVertexPositions(uint16_t(assetId), (dna::Position*)vertices.data(), uint32_t(numMeshVertices))
```

<a id="sym-503174"></a>

## ApplyMeshesToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 85 · function

```
void ApplyMeshesToDna(const std::map<int,Mesh<T>> & meshes,dna::Writer * writer)
```

AST · строки 85–91

```
87 Перебор — for (const auto& [id, mesh] : meshes)
89   Вызывает SetVertexPositionsToAsset(id, mesh.Vertices(), writer)
```

<a id="sym-503175"></a>

## FindByValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 97 · function

```
std::string FindByValue(const std::string & searchedValue,const std::map<std::string,std::vector<std::string>> & map)
```

AST · строки 97–111

```
99 Перебор — for (const auto& [key, value] : map)
101   Перебор — for (const auto& subValue : value)
103     Если (searchedValue == subValue)
105       Возвращает key
110 Возвращает std::string {}
```

<a id="sym-503176"></a>

## ApplyMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 114 · function

```
Eigen::Matrix<T,3,-1> ApplyMask(const Eigen::Matrix<T,3,-1> & deltas,const VertexWeights<T> & weights)
```

AST · строки 114–122

```
116 Объявляет — Eigen::Matrix<T, 3, -1> output = deltas;
117 Цикл — for (int i = 0; i < output.cols(); ++i)
119   Записывает в output.col(i) значение weights.Weights()[i] * deltas.col(i)
121 Возвращает output
```

<a id="sym-503177"></a>

## ApplyMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 124 · prototype

```
Eigen::Matrix ApplyMask(const Eigen::Matrix<float,3,-1> & deltas,const VertexWeights<float> & weights)
```

Реализация для этой записи пока не установлена.

<a id="sym-503178"></a>

## UpdateLowerLODVerticesRasterizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 129 · function

```
Eigen::Matrix<T,3,-1> UpdateLowerLODVerticesRasterizer(const Mesh<T> & lod0Asset,const Mesh<T> & asset)
```

AST · строки 129–212

```
131 Объявляет — int width = 2048;
132 Объявляет — int height = 2048;
134 Объявляет — Eigen::Matrix<T, 3, -1> outputDeltas = Eigen::Matrix<T, 3, -1>::Zero(3, asset.Vertices().cols());
137 Объявляет — Eigen::MatrixXi lod0TriIndex = Eigen::MatrixXi::Zero(width, height);
138 Объявляет — Eigen::MatrixX<T> lod0BcX = Eigen::MatrixX<T>::Zero(width, height);
139 Объявляет — Eigen::MatrixX<T> lod0BcY = Eigen::MatrixX<T>::Zero(width, height);
140 Объявляет — Eigen::MatrixX<T> lod0BcZ = Eigen::MatrixX<T>::Zero(width, height);
142 Объявляет — Eigen::Matrix<T, 4, 3> bcs = Eigen::Matrix<T, 4, 3>::Zero();
143 Записывает в bcs.col(0) значение Eigen::Vector4f(1., 0., 0., 1.)
144 Записывает в bcs.col(1) значение Eigen::Vector4f(0., 1., 0., 1.)
145 Записывает в bcs.col(2) значение Eigen::Vector4f(0., 0., 1., 1.)
148 Цикл — for (int tri = 0; tri < lod0Asset.TexTriangles().cols(); tri++)
150   Объявляет — std::function<void(int x, int y, T depth, const Eigen::Vector3<T>& bc)> uvFunction = [&](int x, int y, T /*depth*/, const Eigen::Vector3<T>& bc) { lod0TriIndex(x, y) = tri; lod0BcX(x, y) = bc[0]; lod0BcY(x, y) = bc[1]; lod0BcZ(x, y) = bc[2]; };
158   Объявляет — Eigen::Matrix<T, 3, -1> projectedVertices = Eigen::Matrix<T, 3, -1>(3, 3);
159   Записывает в projectedVertices.col(2) значение Eigen::Vector3<T>(width * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(0, tri))[0], height * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(0, tri))[1], 0.5f)
162   Записывает в projectedVertices.col(1) значение Eigen::Vector3<T>(width * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(1, tri))[0], height * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(1, tri))[1], 0.5f)
167   Записывает в projectedVertices.col(0) значение Eigen::Vector3<T>( width * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(2, tri))[0], height * lod0Asset.Texcoords().col(lod0Asset.TexTriangles()(2, tri))[1], 0.5f )
174   Вызывает RasterizeTriangleInsideOut<T>( projectedVertices, bcs, width, height, uvFunction)
179 Цикл — for (int face = 0; face < asset.NumTriangles(); ++face)
181   Цикл — for (int vtx = 0; vtx < 3; ++vtx)
184     Объявляет — int u = int(width * asset.Texcoords().col(asset.TexTriangles()(vtx, face))[0]);
185     Объявляет — int v = int(height * asset.Texcoords().col(asset.TexTriangles()(vtx, face))[1]);
186     Объявляет — int tIndex = lod0TriIndex(u, v);
188     Если (tIndex == 0)
190       Записывает в outputDeltas.col(asset.Triangles()(vtx, face)) значение Eigen::Vector3<T> (0.0f, 0.0f, 0.0f)
191       Переходит к следующей итерации — continue;
194     Объявляет — Eigen::Matrix<T, 3, -1> vertices = Eigen::Matrix<T, 3, -1>(3, 3);
195     Записывает в vertices.col(0) значение lod0Asset.Vertices().col(lod0Asset.Triangles()(2, tIndex))
196     Записывает в vertices.col(1) значение lod0Asset.Vertices().col(lod0Asset.Triangles()(1, tIndex))
197     Записывает в vertices.col(2) значение lod0Asset.Vertices().col( lod0Asset.Triangles()(0, tIndex))
199     Объявляет — Eigen::Vector3<T> barycentricCoords = Eigen::Vector3<T>(lod0BcX(u, v), lod0BcY(u, v), lod0BcZ(u, v));
202     Объявляет — BarycentricCoordinates<T> bcOut(Eigen::Vector3i(0, 1, 2), barycentricCoords);
204     Объявляет — Eigen::Vector3<T> newVertexPosition = bcOut.template Evaluate<3>(vertices);
206     Записывает в outputDeltas.col(asset.Triangles()(vtx, face)) значение newVertexPosition - asset.Vertices().col(asset.Triangles()(vtx, face))
211 Возвращает outputDeltas
```

<a id="sym-503179"></a>

## UpdateLowerLODVerticesRasterizer::__anon799c6c590102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 152 · function

```
UpdateLowerLODVerticesRasterizer::__anon799c6c590102(int x, int y, T , const Eigen::Vector3<T>& bc)
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — [&]
153 Записывает в lod0TriIndex(x, y) значение tri
154 Записывает в lod0BcX(x, y) значение bc[0]
155 Записывает в lod0BcY(x, y) значение bc[1]
156 Записывает в lod0BcZ(x, y) значение bc[2]
```

<a id="sym-503180"></a>

## UpdateLowerLODVerticesRasterizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 214 · prototype

```
Eigen::Matrix UpdateLowerLODVerticesRasterizer(const Mesh<float> & lod0Asset,const Mesh<float> & asset)
```

Реализация для этой записи пока не установлена.

<a id="sym-503181"></a>

## UpdateVerticesWithDeformationGrid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 219 · function

```
Eigen::Matrix<T,3,-1> UpdateVerticesWithDeformationGrid(GridDeformation<T> & gridDeformation,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Vector3<T> & offset=Eigen::Vector3<T>::Zero (),const T scale=T (1.0))
```

AST · строки 219–233

```
224 Объявляет — const int vertexCount = static_cast<int>(vertices.cols());
225 Объявляет — Eigen::Matrix<T, 3, -1> output = Eigen::Matrix<T, 3, -1>(3, vertexCount);
227 Цикл — for (int i = 0; i < vertexCount; ++i)
229   Записывает в output.col(i) значение scale * gridDeformation.EvaluateGridPosition(Eigen::Vector3<T>(vertices.col(i))) + offset
232 Возвращает output
```

<a id="sym-503182"></a>

## UpdateVerticesWithDeformationGrid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 235 · prototype

```
Eigen::Matrix UpdateVerticesWithDeformationGrid(GridDeformation<float> & gridDeformation,const Eigen::Matrix<float,3,-1> & vertices,const Eigen::Vector3<float> & offset,const float scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-503183"></a>

## ScaleJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 246 · function

```
void ScaleJoints(const T scale,Eigen::Vector3<T> pivot,dna::Writer * dna,const std::shared_ptr<RigGeometry<T>> & rigGeometry)
```

AST · строки 246–280

```
249 Объявляет — const JointRig2<T>& jointRig = rigGeometry->GetJointRig();
250 Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms;
252 Объявляет — const std::uint16_t numJoints = std::uint16_t(rigGeometry->GetJointRig().NumJoints());
253 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
256   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
257   Вызывает jointWorldTransform.SetTranslation(scale * (jointWorldTransform.Translation() - pivot) + pivot)
258   Вызывает jointWorldTransforms.push_back(jointWorldTransform)
261 Объявляет — Eigen::Matrix<T, 3, -1> jointTranslations(3, numJoints);
262 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
264   Объявляет — Affine<T, 3, 3> localTransform;
265   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
266   Если (parentJointIndex >= 0)
268     Объявляет — auto parentTransform = jointWorldTransforms[parentJointIndex];
269     Записывает в localTransform значение parentTransform.Inverse() * jointWorldTransforms[jointIndex]
271   Иначе
273     Записывает в localTransform значение jointWorldTransforms[jointIndex]
275   Записывает в jointTranslations.col(jointIndex) значение localTransform.Translation().template cast<T>()
279 Вызывает dna->setNeutralJointTranslations((dna::Vector3*)jointTranslations.data(), numJoints)
```

<a id="sym-503184"></a>

## TransformJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 290 · function

```
void TransformJoints(const std::vector<Affine<T,3,3>> & transforms,dna::Writer * dna,const std::shared_ptr<RigGeometry<T>> & rigGeometry)
```

AST · строки 290–324

```
293 Объявляет — const JointRig2<T>& jointRig = rigGeometry->GetJointRig();
294 Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms;
296 Объявляет — const std::uint16_t numJoints = std::uint16_t(rigGeometry->GetJointRig().NumJoints());
297 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
299   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
300   Вызывает jointWorldTransform.SetTranslation(transforms[jointIndex].Linear() * jointWorldTransform.Translation() + transforms[jointIndex].Translation())
301   Вызывает jointWorldTransforms.push_back(jointWorldTransform)
304 Объявляет — Eigen::Matrix<T, 3, -1> jointTranslations(3, numJoints);
305 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
307   Объявляет — Affine<T, 3, 3> localTransform;
308   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
309   Если (parentJointIndex >= 0)
311     Объявляет — auto parentTransform = jointWorldTransforms[parentJointIndex];
312     Записывает в localTransform значение parentTransform.Inverse() * jointWorldTransforms[jointIndex]
314   Иначе
316     Записывает в localTransform значение jointWorldTransforms[jointIndex]
319   Записывает в jointTranslations.col(jointIndex) значение localTransform.Translation().template cast<T>()
323 Вызывает dna->setNeutralJointTranslations((dna::Vector3*)jointTranslations.data(), numJoints)
```

<a id="sym-503185"></a>

## TransformDnaBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 333 · function

```
void TransformDnaBindPose(const Affine<T,3,3> & transform,dna::Writer * dna,const std::shared_ptr<RigGeometry<T>> & rigGeometry,int numLODs)
```

AST · строки 333–355

```
335 Объявляет — const std::uint16_t numJoints = std::uint16_t(rigGeometry->GetJointRig().NumJoints());
337 Объявляет — std::vector<Affine<T, 3, 3>> jointTransforms(numJoints);
339 Вызывает std::fill(jointTransforms.begin(), jointTransforms.end(), transform)
340 Вызывает TransformJoints<T>(jointTransforms, dna, rigGeometry)
342 Цикл — for (int lod = 0; lod < numLODs; ++lod)
344   Объявляет — std::vector<int> meshIds = rigGeometry->GetMeshIndicesForLOD(lod);
346   Цикл — for (int i = 0; i < int(meshIds.size()); ++i)
348     Объявляет — int meshId = meshIds[i];
349     Объявляет — Mesh<T> asset = rigGeometry->GetMesh(meshId);
350     Объявляет — Eigen::Matrix<T, 3, -1> vertices;
351     Записывает в vertices значение transform.Transform(asset.Vertices())
352     Вызывает SetVertexPositionsToAsset(meshId, vertices, dna)
```

<a id="sym-503186"></a>

## ScaleDnaJointBehavior

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 365 · function

```
void ScaleDnaJointBehavior(const T scale,dna::Writer * outDna,dna::Reader * templateDna)
```

AST · строки 365–391

```
367 Объявляет — constexpr std::uint16_t jointAttributeCount = 9u;
368 Объявляет — constexpr std::uint16_t rotationOffset = 3u;
370 Цикл — for (std::uint16_t jointGroupIndex = 0u; jointGroupIndex < templateDna->getJointGroupCount(); ++jointGroupIndex)
372   Объявляет — const auto values = templateDna->getJointGroupValues(jointGroupIndex);
373   Объявляет — const auto outputIndices = templateDna->getJointGroupOutputIndices(jointGroupIndex);
374   Объявляет — const auto inputIndices = templateDna->getJointGroupInputIndices(jointGroupIndex);
375   Объявляет — const auto columnCount = inputIndices.size();
376   Объявляет — std::vector<T> newValues { values.begin(), values.end() };
377   Цикл — for (std::size_t row = 0ul; row < outputIndices.size(); ++row)
380     Объявляет — const auto relAttributeIndex = (outputIndices[row] % jointAttributeCount);
381     Если (relAttributeIndex < rotationOffset)
383       Цикл — for (std::size_t column = 0ul; column < columnCount; ++column)
385         Обновляет newValues[row * columnCount + column] операцией *= с scale
389   Вызывает outDna->setJointGroupValues(jointGroupIndex, (const T*)newValues.data(), (uint32_t)newValues.size())
```

<a id="sym-503187"></a>

## ScaleDnaBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 398 · function

```
void ScaleDnaBindPose(const T scale,const Eigen::Vector3<T> & pivot,dna::Writer * dna,const std::shared_ptr<RigGeometry<T>> & rigGeometry,int numLODs)
```

AST · строки 398–421

```
400 Объявляет — Affine<T, 3, 3> scaleMatrix;
401 Вызывает scaleMatrix.SetLinear(scaleMatrix.Linear() * scale)
402 Объявляет — Affine<T, 3, 3> negativePivot = Affine<T, 3, 3>::FromTranslation(-pivot);
403 Объявляет — Affine<T, 3, 3> positivePivot = Affine<T, 3, 3>::FromTranslation(pivot);
405 Объявляет — const Affine<T, 3, 3> transform = positivePivot * scaleMatrix * negativePivot;
406 Вызывает ScaleJoints(scale, pivot, dna, rigGeometry)
408 Цикл — for (int lod = 0; lod < numLODs; ++lod)
410   Объявляет — std::vector<int> meshIds = rigGeometry->GetMeshIndicesForLOD(lod);
412   Цикл — for (int i = 0; i < int(meshIds.size()); ++i)
414     Объявляет — int meshId = meshIds[i];
415     Объявляет — Mesh<T> asset = rigGeometry->GetMesh(meshId);
416     Объявляет — Eigen::Matrix<T, 3, -1> vertices;
417     Записывает в vertices значение transform.Transform(asset.Vertices())
418     Вызывает SetVertexPositionsToAsset(meshId, vertices, dna)
```

<a id="sym-503188"></a>

## CalculateDeltasUsingBaseMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 443 · function

```
DeltaTransferCalcData<T> CalculateDeltasUsingBaseMesh(const Mesh<T> & baseMesh,const Mesh<T> & assetMesh,const Eigen::Matrix<T,3,-1> & baseDeltas)
```

AST · строки 443–490

```
445 Если (baseMesh.NumTriangles() == 0)
447   Вызывает CARBON_CRITICAL("Delta transfer failed. Base is no triangle mesh.")
449 Если (assetMesh.NumTriangles() == 0)
451   Вызывает CARBON_CRITICAL("Delta transfer failed. Target is no triangle mesh.")
454 Объявляет — Eigen::Matrix<T, 3, -1> outputDeltas = Eigen::Matrix<T, 3, -1>::Zero(3, assetMesh.Vertices().cols());
455 Объявляет — TITAN_NAMESPACE::AABBTree<T> aabbTree(baseMesh.Vertices().transpose(), baseMesh.Triangles().transpose());
458 Объявляет — std::vector<int> triangleIndices;
459 Объявляет — std::vector<std::vector<T>> barycentric;
462 Цикл — for (int vtx = 0; vtx < assetMesh.NumVertices(); vtx++)
464   Объявляет — const Eigen::Vector3<T> vtxPos = assetMesh.Vertices().col(vtx);
466   Объявляет — const auto [triangleIndex, closestBarycentric, squaredDistance] = aabbTree.getClosestPoint(vtxPos.transpose(), T(1e9));
469   Вызывает triangleIndices.push_back((int)triangleIndex)
470   Объявляет — auto baryT = Eigen::Vector3<T>(closestBarycentric.transpose());
471   Вызывает barycentric.push_back(std::vector<T> { baryT[0], baryT[1], baryT[2] })
473   Объявляет — Eigen::Matrix<T, 3, -1> vertices = Eigen::Matrix<T, 3, -1>(3, 3);
474   Объявляет — BarycentricCoordinates<T> bcOut(Eigen::Vector3i(0, 1, 2), closestBarycentric.transpose());
476   Записывает в vertices.col(0) значение baseDeltas.col(baseMesh.Triangles()(0, triangleIndex))
477   Записывает в vertices.col(1) значение baseDeltas.col(baseMesh.Triangles()(1, triangleIndex))
478   Записывает в vertices.col(2) значение baseDeltas.col(baseMesh.Triangles()(2, triangleIndex))
480   Записывает в outputDeltas.col(vtx) значение bcOut.template Evaluate<3>( vertices)
484 Объявляет — DeltaTransferCalcData<T> output;
485 Записывает в output.resultDelta значение outputDeltas
486 Записывает в output.barycentric значение barycentric
487 Записывает в output.triangleIndices значение triangleIndices
489 Возвращает output
```

<a id="sym-503189"></a>

## CalculateDeltasUsingBaseMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 492 · prototype

```
DeltaTransferCalcData CalculateDeltasUsingBaseMesh(const Mesh<float> & baseMesh,const Mesh<float> & assetMesh,const Eigen::Matrix<float,3,-1> & baseDeltas)
```

Реализация для этой записи пока не установлена.

<a id="sym-503190"></a>

## CalcMedian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 500 · function

```
T CalcMedian(const std::vector<T> & input)
```

AST · строки 500–509

```
502 Объявляет — auto inputLocal = input;
504 Вызывает std::sort(inputLocal.begin(), inputLocal.end(), std::less<T>())
506 Объявляет — int mid = (int)((float)input.size() / 2.0f);
508 Возвращает inputLocal[mid]
```

<a id="sym-503191"></a>

## JointTranslationDeltaFromTargetShape

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 512 · function

```
Eigen::Vector3<T> JointTranslationDeltaFromTargetShape(const Eigen::Matrix<T,3,-1> & target,const std::shared_ptr<RigGeometry<T>> & rigGeometry,const int jointIndex,const int meshIndex,bool doFitSphere=true)
```

AST · строки 512–612

```
518 Объявляет — auto currentJointPosition = Affine<T, 3, 3>(rigGeometry->GetBindMatrix(jointIndex)).Translation();
519 Объявляет — Mesh<T> mesh = rigGeometry->GetMesh(meshIndex);
520 Вызывает mesh.Triangulate()
521 Объявляет — TITAN_NAMESPACE::AABBTree<T> aabbTree(target.transpose(), mesh.Triangles().transpose());
523 Объявляет — int numSamples = 1500;
525 Объявляет — std::vector<Eigen::Vector3<T>> sampledPoints, sampledPointsFiltered;
526 Объявляет — std::vector<T> distances;
528 Цикл — for (int i = 0; i < numSamples; ++i)
530   Объявляет — Eigen::Vector3<T> direction = Eigen::Vector3<T>::Random();
531   Объявляет — const auto [triangleIndex, barycentric, distance] = aabbTree.intersectRay(currentJointPosition.transpose(), direction.transpose());
532   Если (triangleIndex == -1)
534     Переходит к следующей итерации — continue;
537   Объявляет — Eigen::Matrix<T, 3, -1> vertices = Eigen::Matrix<T, 3, -1>(3, 3);
538   Объявляет — const BarycentricCoordinates<T> bcOut(Eigen::Vector3i(0, 1, 2), barycentric.transpose());
541   Записывает в vertices.col(0) значение target.col(mesh.Triangles()(0, triangleIndex))
542   Записывает в vertices.col(1) значение target.col(mesh.Triangles()(1, triangleIndex))
543   Записывает в vertices.col(2) значение target.col(mesh.Triangles()(2, triangleIndex))
545   Объявляет — const Eigen::Vector3<T> newVertexPosition = bcOut.template Evaluate<3>(vertices);
546   Вызывает sampledPoints.push_back(newVertexPosition)
547   Вызывает distances.push_back(distance)
550 Объявляет — T median = CalcMedian<T>(distances);
551 Цикл — for (int i = 0; i < (int)sampledPoints.size(); ++i)
553   Если (distances[i] < T(1.4) * median)
555     Вызывает sampledPointsFiltered.push_back(sampledPoints[i])
560 Объявляет — auto fitSphere = [&](const std::vector<Eigen::Vector3<T>>& samples) { int numPoints = (int)samples.size(); Eigen::MatrixX<T> A(numPoints, 4); Eigen::VectorX<T> b(numPoints); for (int i = 0; i < numPoints; ++i) { T x = samples[i](0); T y = samples[i](1); T z = samples[i](2); A(i, 0) = x; A(i, 1) = y; A(i, 2) = z; A(i, 3) = 1.0; b(i) = x * x + y * y + z * z; } Eigen::Vector4<T> x = A.colPivHouseholderQr().solve(b); T a = x(0) / (T)2.0; T b_center = x(1) / (T)2.0; T c = x(2) / (T)2.0; T radius = std::sqrt(a * a + b_center * b_center + c * c + x(3)); return Eigen::Vector4<T>(a, b_center, c, radius); };
591 Объявляет — Eigen::Vector3<T> output;
593 Если (doFitSphere)
595   Объявляет — Eigen::Vector4<T> sphereParams = fitSphere(sampledPointsFiltered);
596   Объявляет — Eigen::Vector3<T> sphereCenter = sphereParams.head(3);
598   Записывает в output значение sphereCenter - currentJointPosition
600 Иначе
602   Объявляет — Eigen::Matrix<float, 3, -1> points = Eigen::Matrix<float, 3, -1>::Zero(3, sampledPointsFiltered.size());
603   Цикл — for (int i = 0; i < (int)sampledPointsFiltered.size(); ++i)
605     Записывает в points.col(i) значение sampledPointsFiltered[i]
608   Записывает в output значение points.rowwise().mean() - currentJointPosition
611 Возвращает output
```

<a id="sym-503192"></a>

## JointTranslationDeltaFromTargetShape::__anon799c6c590202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 561 · function

```
JointTranslationDeltaFromTargetShape::__anon799c6c590202(const std::vector<Eigen::Vector3<T>>& samples)
```

Лямбда AST · строки 561–589

```
560 Захват лямбды — [&]
562 Объявляет — int numPoints = (int)samples.size();
564 Объявляет — Eigen::MatrixX<T> A(numPoints, 4);
565 Объявляет — Eigen::VectorX<T> b(numPoints);
567 Цикл — for (int i = 0; i < numPoints; ++i)
569   Объявляет — T x = samples[i](0);
570   Объявляет — T y = samples[i](1);
571   Объявляет — T z = samples[i](2);
573   Записывает в A(i, 0) значение x
574   Записывает в A(i, 1) значение y
575   Записывает в A(i, 2) значение z
576   Записывает в A(i, 3) значение 1.0
578   Записывает в b(i) значение x * x + y * y + z * z
581 Объявляет — Eigen::Vector4<T> x = A.colPivHouseholderQr().solve(b);
583 Объявляет — T a = x(0) / (T)2.0;
584 Объявляет — T b_center = x(1) / (T)2.0;
585 Объявляет — T c = x(2) / (T)2.0;
586 Объявляет — T radius = std::sqrt(a * a + b_center * b_center + c * c + x(3));
588 Возвращает Eigen::Vector4<T>(a, b_center, c, radius)
```

<a id="sym-503193"></a>

## JointTranslationDeltaFromTargetShape

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 614 · prototype

```
Eigen::Vector3 JointTranslationDeltaFromTargetShape(const Eigen::Matrix<float,3,-1> & target,const std::shared_ptr<RigGeometry<float>> & rigGeometry,const int jointIndex,const int meshIndex,bool fitSphere)
```

Реализация для этой записи пока не установлена.

<a id="sym-503194"></a>

## JointTranslationDeltaFromMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 621 · function

```
Eigen::Vector3<T> JointTranslationDeltaFromMeshes(const Eigen::Matrix<T,3,-1> & source,const Eigen::Matrix<T,3,-1> & target,const std::shared_ptr<RigGeometry<T>> & rigGeometry,int jointIndex)
```

AST · строки 621–635

```
630 Объявляет — const auto [scale, transform] = Procrustes<T, 3>::AlignRigidAndScale(source, target);
631 Объявляет — Eigen::Vector3<T> output = transform.Transform(Affine<T, 3, 3>(scale * rigGeometry->GetBindMatrix(jointIndex)).Translation()) - Affine<T, 3, 3>(rigGeometry->GetBindMatrix(jointIndex)).Translation();
634 Возвращает output
```

<a id="sym-503195"></a>

## JointTranslationDeltaFromMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 637 · prototype

```
Eigen::Vector3 JointTranslationDeltaFromMeshes(const Eigen::Matrix<float,3,-1> & source,const Eigen::Matrix<float,3,-1> & target,const std::shared_ptr<RigGeometry<float>> & rigGeometry,int jointIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-503196"></a>

## MeshMorphModule::Morph

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 647 · function

```
Eigen::Matrix<T,3,-1> MeshMorphModule::Morph(const Eigen::Matrix<T,3,-1> & sourceMeshVerticesStart,const Eigen::Matrix<T,3,-1> & sourceMeshVerticesEnd,const Eigen::Matrix<T,3,-1> & targetMeshVerticesStart,const VertexWeights<T> & targetVerticesMask,int gridSize)
```

AST · строки 647–671

```
653 Объявляет — const int gridPtsX = gridSize;
654 Объявляет — const int gridPtsY = gridSize;
655 Объявляет — const int gridPtsZ = gridSize;
657 Объявляет — GridDeformation<T> gridDeformation(gridPtsX, gridPtsY, gridPtsZ);
658 Вызывает gridDeformation.Init(sourceMeshVerticesStart)
659 Вызывает gridDeformation.Solve(sourceMeshVerticesStart, sourceMeshVerticesEnd, 10.0)
661 Объявляет — const int vertexCount = static_cast<int>(targetMeshVerticesStart.cols());
662 Объявляет — Eigen::Matrix<T, 3, -1> outputTargetVertices = targetMeshVerticesStart;
664 Цикл — for (int i = 0; i < vertexCount; ++i)
666   Обновляет outputTargetVertices.col(i) операцией += с gridDeformation.EvaluateGridPosition(Eigen::Vector3<T>(targetMeshVerticesStart.col(i)))
669 Объявляет — Eigen::Matrix<T, 3, -1> deltas = ApplyMask<T>(outputTargetVertices - targetMeshVerticesStart, targetVerticesMask);
670 Возвращает Eigen::Matrix<T, 3, -1>(targetMeshVerticesStart + deltas)
```

<a id="sym-503197"></a>

## RigMorphModule::CollectDeltaTransferCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 679 · function

```
RigMorphModule::CollectDeltaTransferCorrespondences(dna::Reader * reader,const std::map<std::string,std::vector<std::string>> & deltaTransferMeshNames)
```

AST · строки 679–713

```
683 Объявляет — std::map<std::string, std::tuple<std::string, std::vector<int>, std::vector<std::vector<T>>>> output;
684 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>();
685 Вызывает rigGeometry->Init(reader)
686 Объявляет — int lodCount = (int)reader->getLODCount();
688 Цикл — for (int lod = 0; lod < lodCount; ++lod)
690   Объявляет — std::vector<int> meshIds = rigGeometry->GetMeshIndicesForLOD(lod);
691   Цикл — for (int i = 0; i < int(meshIds.size()); ++i)
693     Объявляет — int meshId = meshIds[i];
694     Объявляет — const std::string meshName = rigGeometry->GetMeshName(meshId);
695     Объявляет — Mesh<T> mesh = rigGeometry->GetMesh(meshId);
696     Вызывает mesh.Triangulate()
697     Объявляет — const auto deltaTransferBaseMeshName = FindByValue(meshName, deltaTransferMeshNames);
700     Если (!deltaTransferBaseMeshName.empty())
702       Объявляет — auto baseMesh = rigGeometry->GetMesh(rigGeometry->GetMeshIndex(deltaTransferBaseMeshName));
703       Вызывает baseMesh.Triangulate()
704       Объявляет — const Eigen::Matrix<T, 3, -1> baseDelta = rigGeometry->GetMesh(deltaTransferBaseMeshName).Vertices() - baseMesh.Vertices();
705       Объявляет — DeltaTransferCalcData<T> deltaTransfCalcData = CalculateDeltasUsingBaseMesh<T>(baseMesh, mesh, baseDelta);
706       Записывает в output[meshName] значение std::tuple<std::string, std::vector<int>, std::vector<std::vector<T>>>(deltaTransferBaseMeshName, deltaTransfCalcData.triangleIndices, deltaTransfCalcData.barycentric)
712 Возвращает output
```

<a id="sym-503198"></a>

## RigMorphModule::ApplyRigidTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 716 · function

```
void RigMorphModule::ApplyRigidTransform(dna::Reader * reader,dna::Writer * writer,const Affine<T,3,3> & rigidTransform,bool inParallel)
```

AST · строки 716–722

```
718 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>(inParallel);
719 Вызывает rigGeometry->Init(reader)
720 Объявляет — int lodCount = (int)reader->getLODCount();
721 Вызывает TransformDnaBindPose(rigidTransform, writer, rigGeometry, lodCount)
```

<a id="sym-503199"></a>

## RigMorphModule::ApplyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 725 · function

```
void RigMorphModule::ApplyScale(dna::Reader * reader,dna::Writer * writer,const T scale,const Eigen::Vector3<T> & scalingPivot,bool inParallel)
```

AST · строки 725–732

```
727 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>(inParallel);
728 Вызывает rigGeometry->Init(reader)
729 Объявляет — int lodCount = (int)reader->getLODCount();
730 Вызывает ScaleDnaBindPose(scale, scalingPivot, writer, rigGeometry, lodCount)
731 Вызывает ScaleDnaJointBehavior(scale, writer, reader)
```

<a id="sym-503200"></a>

## RigMorphModule::UpdateTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 735 · function

```
void RigMorphModule::UpdateTeeth(dna::Reader * reader,dna::Writer * writer,const Eigen::Matrix<T,3,-1> & teethMeshVertices,const std::string & teethMeshName,const std::string & headMeshName,const std::vector<std::string> & drivenJointNames,const std::vector<std::string> & deltaTransferMeshNames,const std::vector<std::string> & rigidTransformMeshNames,const std::vector<std::string> & uvProjectionMeshNames,const VertexWeights<T> & mouthSocketVertices,int gridSize,bool inParallel)
```

AST · строки 735–903

```
749 Если (teethMeshName.empty())
751   Вызывает CARBON_CRITICAL("Input data does not contain driving meshes.")
753 Если (teethMeshName.find("teeth") == std::string::npos)
755   Вызывает CARBON_CRITICAL("Input data does not contain mesh labeled as teeth.")
758 Объявляет — const std::uint16_t numJoints = std::uint16_t(reader->getJointCount());
760 Объявляет — Affine<T, 3, 3> identity;
761 Вызывает identity.SetIdentity()
763 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>(inParallel);
764 Вызывает rigGeometry->Init(reader)
766 Объявляет — std::map<std::string, int> jointNameToIndex;
767 Объявляет — const JointRig2<T>& jointRig = rigGeometry->GetJointRig();
768 Перебор — for (const std::string& jointName : jointRig.GetJointNames())
770   Записывает в jointNameToIndex[jointName] значение jointRig.GetJointIndex(jointName)
773 Объявляет — const int teethMeshId = rigGeometry->GetMeshIndex(teethMeshName);
774 Объявляет — const int headMeshId = rigGeometry->GetMeshIndex(headMeshName);
776 Объявляет — Mesh<T> targetTeethMesh = rigGeometry->GetMesh(teethMeshId);
777 Вызывает targetTeethMesh.SetVertices(teethMeshVertices)
778 Вызывает targetTeethMesh.Triangulate()
779 Вызывает targetTeethMesh.CalculateVertexNormals()
781 Объявляет — Mesh<T> sourceMesh = rigGeometry->GetMesh(teethMeshId);
782 Объявляет — Mesh<T> headMesh = rigGeometry->GetMesh(headMeshId);
784 Объявляет — const auto tgtPos = teethMeshVertices.rowwise().mean();
785 Объявляет — const auto srcPos = sourceMesh.Vertices().rowwise().mean();
786 Объявляет — const auto translation = tgtPos - srcPos;
788 Объявляет — const Affine<T, 3, 3> rigid = Affine<T, 3, 3>::FromTranslation(translation);
790 Объявляет — const int gridPtsX = gridSize;
791 Объявляет — const int gridPtsY = gridSize;
792 Объявляет — const int gridPtsZ = gridSize;
794 Объявляет — GridDeformation<T> gridDeformation(gridPtsX, gridPtsY, gridPtsZ);
795 Вызывает gridDeformation.Init(sourceMesh.Vertices())
796 Вызывает gridDeformation.Solve(sourceMesh.Vertices(), targetTeethMesh.Vertices(), 10.0)
798 Объявляет — const int vertexCount = static_cast<int>(headMesh.NumVertices());
799 Объявляет — Eigen::Matrix<T, 3, -1> outputHeadVertices = headMesh.Vertices();
801 Цикл — for (int i = 0; i < vertexCount; ++i)
803   Обновляет outputHeadVertices.col(i) операцией += с gridDeformation.EvaluateGridPosition(Eigen::Vector3<T>(headMesh.Vertices().col(i)))
806 Объявляет — Eigen::Matrix<T, 3, -1> headMeshDeltas = ApplyMask<T>(outputHeadVertices - headMesh.Vertices(), mouthSocketVertices);
807 Вызывает headMesh.SetVertices(headMesh.Vertices() + headMeshDeltas)
809 Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms;
810 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
812   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
813   Вызывает jointWorldTransforms.push_back(jointWorldTransform)
816 Перебор — for (const auto& jointName : drivenJointNames)
818   Если (jointNameToIndex.find(jointName) == jointNameToIndex.end())
820     Вызывает CARBON_CRITICAL("{} does not exist in the input DNA file.", jointName)
822   Объявляет — const int jointIndex = jointNameToIndex[jointName];
823   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
824   Объявляет — Eigen::Vector3<T> jointTranslation = JointTranslationDeltaFromMeshes(rigGeometry->GetMesh(teethMeshId).Vertices(), teethMeshVertices, rigGeometry, jointIndex);
828   Вызывает jointWorldTransform.SetTranslation(jointTranslation + jointWorldTransform.Translation())
829   Записывает в jointWorldTransforms[jointIndex] значение jointWorldTransform
833 Объявляет — Eigen::Matrix<T, 3, -1> jointTranslations(3, numJoints);
834 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
836   Объявляет — Affine<T, 3, 3> localTransform;
837   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
838   Если (parentJointIndex >= 0)
840     Объявляет — auto parentTransform = jointWorldTransforms[parentJointIndex];
841     Записывает в localTransform значение parentTransform.Inverse() * jointWorldTransforms[jointIndex]
843   Иначе
845     Записывает в localTransform значение jointWorldTransforms[jointIndex]
847   Записывает в jointTranslations.col(jointIndex) значение localTransform.Translation().template cast<T>()
851 Вызывает writer->setNeutralJointTranslations((dna::Vector3*)jointTranslations.data(), numJoints)
853 Объявляет — std::map<int, Mesh<T>> updatedMeshes;
854 Объявляет — const int lodCount = (int)reader->getLODCount();
855 Цикл — for (int lod = 0; lod < lodCount; ++lod)
857   Объявляет — std::vector<int> meshIds = rigGeometry->GetMeshIndicesForLOD(lod);
859   Цикл — for (int i = 0; i < int(meshIds.size()); ++i)
861     Объявляет — int meshId = meshIds[i];
862     Объявляет — std::string meshName = rigGeometry->GetMeshName(meshId);
863     Объявляет — Mesh<T> asset = rigGeometry->GetMesh(meshId);
864     Вызывает asset.Triangulate()
865     Объявляет — Eigen::Matrix<T, 3, -1> vertices;
867     Если (teethMeshName == meshName)
869       Записывает в vertices значение targetTeethMesh.Vertices()
871     Иначе
871       Если (headMeshName == meshName)
873         Записывает в vertices значение headMesh.Vertices()
875       Иначе
875         Если (std::count(deltaTransferMeshNames.begin(), deltaTransferMeshNames.end(), meshName))
877           Объявляет — const auto& baseMesh = rigGeometry->GetMesh(rigGeometry->GetMeshIndex(teethMeshName));
878           Объявляет — const auto baseDelta = updatedMeshes[rigGeometry->GetMeshIndex(teethMeshName)].Vertices() - baseMesh.Vertices();
880           Объявляет — auto deltaTransferData = CalculateDeltasUsingBaseMesh<T>(baseMesh, asset, baseDelta);
882           Записывает в vertices значение asset.Vertices() + deltaTransferData.resultDelta
884         Иначе
884           Если (std::count(rigidTransformMeshNames.begin(), rigidTransformMeshNames.end(), meshName))
886             Записывает в vertices значение rigid.Transform(asset.Vertices())
888           Иначе
888             Если (std::count(uvProjectionMeshNames.begin(), uvProjectionMeshNames.end(), meshName))
890               Записывает в vertices значение asset.Vertices() + UpdateLowerLODVerticesRaycasting<T>(targetTeethMesh, asset)
893     Если (vertices.cols() > 0)
895       Вызывает asset.SetVertices(vertices)
896       Вызывает asset.CalculateVertexNormals()
897       Записывает в updatedMeshes[meshId] значение asset
901 Вызывает ApplyMeshesToDna(updatedMeshes, writer)
```

<a id="sym-503201"></a>

## RigMorphModule::Morph

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/rigmorpher/src/RigMorphModule.cpp, строка 906 · function

```
bool RigMorphModule::Morph(dna::Reader * reader,dna::Writer * writer,const std::map<std::string,Eigen::Matrix<T,3,-1>> & targetVertices,const std::vector<std::string> & drivingMeshNames,const std::vector<std::string> & inactiveJointNames,const std::map<std::string,std::vector<std::string>> & drivenJointNames,const std::map<std::string,std::vector<std::string>> & dependentJointNames,const std::vector<std::string> & jointsToOptimize,const std::map<std::string,std::vector<std::string>> & deltaTransferMeshNames,const std::map<std::string,std::vector<std::string>> & rigidTransformMeshNames,const std::map<std::string,std::vector<std::string>> & uvProjectionMeshNames,const VertexWeights<T> & mainMeshGridDeformMask,int gridSize,bool inParallel)
```

AST · строки 906–1204

```
923 Если (drivingMeshNames.empty())
925   Вызывает LOG_ERROR("Input data does not contain driving meshes.")
926   Возвращает false
929 Если (drivingMeshNames[0].find("head") == std::string::npos)
931   Вызывает LOG_ERROR("Input data does not contain mesh labeled as head.")
932   Возвращает false
935 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::make_shared<RigGeometry<T>>(inParallel);
936 Вызывает rigGeometry->Init(reader)
938 Объявляет — const std::string mainMeshName = drivingMeshNames[0];
939 Объявляет — const int mainMeshIndex = rigGeometry->GetMeshIndex(mainMeshName);
941 Объявляет — auto it = targetVertices.find(mainMeshName);
942 Если (it == targetVertices.end())
944   Вызывает LOG_ERROR("Target vertices input does not contain head mesh key.")
945   Возвращает false
949 Объявляет — const Mesh<T>& currentMainMesh = rigGeometry->GetMesh(mainMeshIndex);
952 Объявляет — Mesh<T> targetMainMesh = currentMainMesh;
953 Вызывает targetMainMesh.SetVertices(it->second)
956 Объявляет — const Eigen::Matrix<T, 3, -1> mainMeshDeltas = ApplyMask<T>(targetMainMesh.Vertices() - currentMainMesh.Vertices(), mainMeshGridDeformMask);
959 Вызывает targetMainMesh.SetVertices(currentMainMesh.Vertices() + mainMeshDeltas)
960 Вызывает targetMainMesh.Triangulate()
961 Вызывает targetMainMesh.CalculateVertexNormals()
963 Объявляет — std::map<std::string, Mesh<T>> drivingMeshes;
965 Объявляет — const int gridPtsX = gridSize;
966 Объявляет — const int gridPtsY = gridSize;
967 Объявляет — const int gridPtsZ = gridSize;
970 Объявляет — const size_t numOfGridDefVertices = mainMeshGridDeformMask.NonzeroVertices().size();
971 Объявляет — Eigen::Matrix<T, 3, -1> sourceGridDefVertices = Eigen::Matrix<T, 3, -1>(3, numOfGridDefVertices);
972 Объявляет — Eigen::Matrix<T, 3, -1> targetGridDefVertices = Eigen::Matrix<T, 3, -1>(3, numOfGridDefVertices);
974 Цикл — for (size_t i = 0; i < numOfGridDefVertices; ++i)
976   Записывает в sourceGridDefVertices.col(i) значение currentMainMesh.Vertices().col(mainMeshGridDeformMask.NonzeroVertices()[i])
977   Записывает в targetGridDefVertices.col(i) значение targetMainMesh.Vertices().col(mainMeshGridDeformMask.NonzeroVertices()[i])
980 Объявляет — GridDeformation<T> gridDeformation(gridPtsX, gridPtsY, gridPtsZ);
981 Вызывает gridDeformation.Init(sourceGridDefVertices)
982 Вызывает gridDeformation.Solve(sourceGridDefVertices, targetGridDefVertices, 10.0)
984 Объявляет — std::map<std::string, int> jointNameToIndex;
985 Объявляет — const JointRig2<T>& jointRig = rigGeometry->GetJointRig();
986 Перебор — for (const std::string& jointName : jointRig.GetJointNames())
988   Записывает в jointNameToIndex[jointName] значение jointRig.GetJointIndex(jointName)
991 Объявляет — std::map<std::string, Affine<T, 3, 3>> drivingMeshesDeltaTransform;
992 Цикл — for (size_t i = 0; i < drivingMeshNames.size(); ++i)
994   Объявляет — const auto meshName = drivingMeshNames[i];
995   Объявляет — Mesh<T> currentMesh = rigGeometry->GetMesh(rigGeometry->GetMeshIndex(meshName));
997   Объявляет — Eigen::Matrix<T, 3, -1> drivingMeshVertices;
998   Объявляет — const auto driverMeshVerticesIt = targetVertices.find(meshName);
1000   Если (driverMeshVerticesIt != targetVertices.end())
1002     Если (meshName == mainMeshName)
1004       Записывает в drivingMeshVertices значение targetMainMesh.Vertices()
1006     Иначе
1008       Записывает в drivingMeshVertices значение driverMeshVerticesIt->second
1011     Объявляет — const auto tgtPos = drivingMeshVertices.rowwise().mean();
1012     Объявляет — const auto srcPos = currentMesh.Vertices().rowwise().mean();
1013     Объявляет — const auto translation = tgtPos - srcPos;
1014     Записывает в drivingMeshesDeltaTransform[meshName] значение Affine<T, 3, 3>::FromTranslation(translation)
1017   Иначе
1019     Объявляет — const auto centerOfGravity = currentMesh.Vertices().rowwise().mean();
1020     Объявляет — const Affine<T, 3, 3> rigToTargetTransform = Affine<T, 3, 3>::FromTranslation(gridDeformation.EvaluateGridPosition(centerOfGravity));
1021     Записывает в drivingMeshesDeltaTransform[meshName] значение rigToTargetTransform
1022     Записывает в drivingMeshVertices значение rigToTargetTransform.Transform(currentMesh.Vertices())
1024   Вызывает currentMesh.SetVertices(drivingMeshVertices)
1025   Вызывает currentMesh.Triangulate()
1026   Вызывает currentMesh.CalculateVertexNormals()
1028   Записывает в drivingMeshes[meshName] значение currentMesh
1031 Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms;
1032 Объявляет — const std::uint16_t numJoints = std::uint16_t(reader->getJointCount());
1034 Объявляет — std::vector<int> inactiveJointIds;
1035 Цикл — for (size_t i = 0; i < inactiveJointNames.size(); i++)
1037   Объявляет — const auto idx = jointNameToIndex.find(inactiveJointNames[i])->second;
1038   Вызывает inactiveJointIds.push_back(idx)
1042 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1044   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
1046   Объявляет — const Eigen::Vector3<T> originalJointPosition = jointWorldTransform.Translation();
1047   Если (std::find(inactiveJointIds.begin(), inactiveJointIds.end(), jointIndex) != inactiveJointIds.end())
1049     Вызывает jointWorldTransform.SetTranslation(originalJointPosition)
1051   Иначе
1054     Объявляет — const Eigen::Vector3<T> jointTranslation = gridDeformation.EvaluateGridPosition(originalJointPosition);
1055     Вызывает jointWorldTransform.SetTranslation(jointTranslation + originalJointPosition)
1058   Вызывает jointWorldTransforms.push_back(jointWorldTransform)
1062 Перебор — for (const auto& [meshName, jointNames] : drivenJointNames)
1064   Объявляет — const int meshIndex = rigGeometry->GetMeshIndex(meshName);
1065   Если (meshIndex < 0)
1067     Вызывает LOG_ERROR("{} does not exist in the input DNA file.", meshName)
1068     Возвращает false
1071   Объявляет — const auto rigMeshVertices = rigGeometry->GetMesh(meshIndex).Vertices();
1072   Объявляет — const auto driverMeshVertices = drivingMeshes[meshName].Vertices();
1074   Перебор — for (const auto& jointName : jointNames)
1076     Если (jointNameToIndex.find(jointName) == jointNameToIndex.end())
1078       Вызывает LOG_ERROR("{} does not exist in the input DNA file.", jointName)
1079       Возвращает false
1081     Объявляет — const int jointIndex = jointNameToIndex[jointName];
1082     Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry->GetBindMatrix(jointIndex));
1083     Объявляет — Eigen::Vector3<T> jointTranslation;
1084     Если (std::find(jointsToOptimize.begin(), jointsToOptimize.end(), jointName) == jointsToOptimize.end())
1086       Записывает в jointTranslation значение JointTranslationDeltaFromMeshes(rigMeshVertices, driverMeshVertices, rigGeometry, jointIndex)
1091     Иначе
1093       Записывает в jointTranslation значение JointTranslationDeltaFromTargetShape(driverMeshVertices, rigGeometry, jointIndex, meshIndex)
1098     Вызывает jointWorldTransform.SetTranslation(jointTranslation + jointWorldTransform.Translation())
1099     Записывает в jointWorldTransforms[jointIndex] значение jointWorldTransform
1103 Перебор — for (const auto& [sourceJointName, targetJointNames] : dependentJointNames)
1105   Объявляет — auto sourceJointIndex = jointNameToIndex.find(sourceJointName)->second;
1106   Объявляет — const auto currentSourceJointTranslation = jointWorldTransforms[sourceJointIndex].Translation();
1107   Объявляет — const auto originalSourceJointTranslation = Affine<T, 3, 3>(rigGeometry->GetBindMatrix(sourceJointIndex)).Translation();
1108   Объявляет — const auto sourceTranslationDelta = currentSourceJointTranslation - originalSourceJointTranslation;
1112   Перебор — for (auto& jointName : targetJointNames)
1114     Объявляет — auto targetJointIndex = jointNameToIndex.find(jointName)->second;
1115     Вызывает jointWorldTransforms[targetJointIndex].SetTranslation(Affine<T, 3, 3>(rigGeometry->GetBindMatrix( targetJointIndex)).Translation() + sourceTranslationDelta)
1121 Объявляет — Eigen::Matrix<T, 3, -1> jointTranslations(3, numJoints);
1122 Объявляет — Eigen::Matrix<T, 3, -1> jointRotations(3, numJoints);
1125 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1127   Объявляет — Affine<T, 3, 3> localTransform;
1128   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
1129   Если (parentJointIndex >= 0)
1131     Объявляет — auto parentTransform = jointWorldTransforms[parentJointIndex];
1132     Записывает в localTransform значение parentTransform.Inverse() * jointWorldTransforms[jointIndex]
1134   Иначе
1136     Записывает в localTransform значение jointWorldTransforms[jointIndex]
1139   Записывает в jointTranslations.col(jointIndex) значение localTransform.Translation().template cast<T>()
1143 Вызывает writer->setNeutralJointTranslations((dna::Vector3*)jointTranslations.data(), numJoints)
1145 Объявляет — std::map<int, Mesh<T>> updatedMeshes;
1146 Объявляет — int lodCount = (int)reader->getLODCount();
1148 Цикл — for (int lod = 0; lod < lodCount; ++lod)
1150   Объявляет — std::vector<int> meshIds = rigGeometry->GetMeshIndicesForLOD(lod);
1152   Цикл — for (int i = 0; i < int(meshIds.size()); ++i)
1154     Объявляет — int meshId = meshIds[i];
1155     Объявляет — const std::string meshName = rigGeometry->GetMeshName(meshId);
1156     Объявляет — Mesh<T> mesh = rigGeometry->GetMesh(meshId);
1157     Вызывает mesh.Triangulate()
1158     Объявляет — Eigen::Matrix<T, 3, -1> vertices;
1160     Объявляет — const auto rigidTransformBaseMeshName = FindByValue(meshName, rigidTransformMeshNames);
1161     Объявляет — const auto uvProjectionBaseMeshName = FindByValue(meshName, uvProjectionMeshNames);
1162     Объявляет — const auto deltaTransferBaseMeshName = FindByValue(meshName, deltaTransferMeshNames);
1165     Если (drivingMeshes.find(meshName) != drivingMeshes.end())
1167       Записывает в vertices значение drivingMeshes[meshName].Vertices()
1170     Иначе
1170       Если (!deltaTransferBaseMeshName.empty())
1172         Объявляет — auto baseMesh = rigGeometry->GetMesh(rigGeometry->GetMeshIndex(deltaTransferBaseMeshName));
1173         Вызывает baseMesh.Triangulate()
1174         Объявляет — const Eigen::Matrix<T, 3, -1> baseDelta = drivingMeshes[deltaTransferBaseMeshName].Vertices() - baseMesh.Vertices();
1176         Объявляет — DeltaTransferCalcData<T> deltaTransfCalcData = CalculateDeltasUsingBaseMesh<T>(baseMesh, mesh, baseDelta);
1177         Записывает в vertices значение mesh.Vertices() + deltaTransfCalcData.resultDelta
1180       Иначе
1180         Если (!uvProjectionBaseMeshName.empty())
1182           Записывает в vertices значение mesh.Vertices() + UpdateLowerLODVerticesRaycasting<T>(drivingMeshes[uvProjectionBaseMeshName], mesh)
1185         Иначе
1185           Если (!rigidTransformBaseMeshName.empty())
1187             Записывает в vertices значение drivingMeshesDeltaTransform[rigidTransformBaseMeshName].Transform(mesh.Vertices())
1190           Иначе
1192             Записывает в vertices значение mesh.Vertices() + UpdateVerticesWithDeformationGrid<T>(gridDeformation, mesh.Vertices())
1195     Вызывает mesh.SetVertices(vertices)
1196     Вызывает mesh.CalculateVertexNormals()
1197     Записывает в updatedMeshes[meshId] значение mesh
1201 Вызывает ApplyMeshesToDna(updatedMeshes, writer)
1203 Возвращает true
```

<a id="sym-503202"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ResizeHelper.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 11–24

```
17 Объявляет — const T A = T(-0.75);
18 Объявляет — Eigen::Vector4<T> coeffs;
19 Записывает в coeffs[0] значение ((A * (t + T(1)) - T(5) * A) * (t + 1) + T(8) * A) * (t + T(1)) - T(4) * A
20 Записывает в coeffs[1] значение ((A + T(2)) * t - (A + T(3))) * t * t + T(1)
21 Записывает в coeffs[2] значение ((A + T(2)) * (T(1) - t) - (A + T(3))) * (T(1) - t) * (T(1) - t) + T(1)
22 Записывает в coeffs[3] значение T(1) - coeffs[0] - coeffs[1] - coeffs[2]
23 Возвращает coeffs
```

<a id="sym-503203"></a>

## ResizeImageCubic3fSimple

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ResizeHelper.h, строка 26 · prototype

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> ResizeImageCubic3fSimple(Eigen::Ref<const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> input,int rows,int cols,Eigen::Vector3f offset,TaskThreadPool * taskThreadPool)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 152](symbols-0504.md#sym-503301)

<a id="sym-503204"></a>

## ResizeImageCubic3fSSE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ResizeHelper.h, строка 34 · prototype

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> ResizeImageCubic3fSSE(Eigen::Ref<const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> input,int rows,int cols,Eigen::Vector3f offset,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0504.md#sym-503298)

<a id="sym-503205"></a>

## ResizeImageCubic3f

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ResizeHelper.h, строка 42 · prototype

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> ResizeImageCubic3f(Eigen::Ref<const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> input,int rows,int cols,Eigen::Vector3f offset,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0504.md#sym-503301)

<a id="sym-503206"></a>

## Model_Data::Model_Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 15 · function

```
Model_Data::Model_Data()
```

AST · строки 15–21

```
16 Инициализирует — : _rows(0), _cols(0), _word_size(0), _channels(0), _data(nullptr)
21 Пустое тело функции.
```

<a id="sym-503207"></a>

## Model_Data::Model_Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 23 · function

```
Model_Data::Model_Data(int32_t rows,int32_t cols,int32_t channels,int32_t word_size,uint8_t * data)
```

AST · строки 23–29

```
24 Инициализирует — : _rows(rows) , _cols(cols) , _word_size(word_size) , _channels(channels) , _data(data)
29 Пустое тело функции.
```

<a id="sym-503208"></a>

## Model_Data::Model_Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 31 · prototype

```
Model_Data::Model_Data(const Model_Data & rhs)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503209"></a>

## Model_Data::operator bool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 33 · function

```
Model_Data::operator bool() const
```

Результат определяет оператор != для левого операнда _data и правого операнда nullptr.

Границы Ctags · строки 33–36

```
35 Возвращает _data != nullptr
```

<a id="sym-503210"></a>

## Model_Data::cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 38 · function

```
int32_t Model_Data::cols() const
```

AST · строки 38–41

```
40 Возвращает _cols
```

<a id="sym-503211"></a>

## Model_Data::rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 43 · function

```
int32_t Model_Data::rows() const
```

AST · строки 43–46

```
45 Возвращает _rows
```

<a id="sym-503212"></a>

## Model_Data::word_size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 48 · function

```
int32_t Model_Data::word_size() const
```

AST · строки 48–51

```
50 Возвращает _word_size
```

<a id="sym-503213"></a>

## Model_Data::channels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 53 · function

```
int32_t Model_Data::channels() const
```

AST · строки 53–56

```
55 Возвращает _channels
```

<a id="sym-503214"></a>

## Model_Data::data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 59 · function

```
const T * Model_Data::data() const
```

AST · строки 59–62

```
61 Возвращает reinterpret_cast<const T*>(_data)
```

<a id="sym-503215"></a>

## Model_Data::reshape

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 64 · prototype

```
bool Model_Data::reshape(int32_t rows,int32_t cols,int32_t channels)
```

[Разбор связанной реализации](symbols-0504.md#sym-503313)

<a id="sym-503216"></a>

## Model_Data::row_view

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 67 · prototype

```
Model_Data Model_Data::row_view(int32_t row) const
```

Комментарий исходника

```
Returns a Model_Data object with the data of single row
```

<a id="sym-503217"></a>

## Model_Data::row_view_as_image

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 70 · prototype

```
Model_Data Model_Data::row_view_as_image(int32_t row,int32_t image_resolution) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503312)

Комментарий исходника

```
Returns a Model_Data object with the data of single row but reshaped as a 3 channel square image (image_resolution x image_resolution x 3)
```

<a id="sym-503218"></a>

## IModel_Data_Provider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 101 · prototype

```
Model_Data IModel_Data_Provider::load(TextureType texture_type,Frequency frequency,int map_id,int HFIndex)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-503219"></a>

## IModel_Data_Provider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 104 · prototype

```
Model_Data IModel_Data_Provider::load(TextureType texture_type)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-503220"></a>

## IModel_Data_Provider::load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/model_data_provider_interface.h, строка 107 · prototype

```
Model_Data IModel_Data_Provider::load(Data_Type type)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-503221"></a>

## PCA::PCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 15 · function

```
PCA::PCA()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-503222"></a>

## PCA::PCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 16 · function

```
PCA::PCA(const Eigen::VectorX<Scalar> & mu,const MatrixType & S,const MatrixType & T)
```

AST · строки 16–20

```
17 Инициализирует — : m_mu(mu) , m_S(S) , m_T(T)
20 Пустое тело функции.
```

<a id="sym-503223"></a>

## PCA::PCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 21 · function

```
PCA::PCA(Eigen::VectorX<Scalar> && mu,MatrixType && S,MatrixType && T)
```

AST · строки 21–25

```
22 Инициализирует — : m_mu(std::move(mu)) , m_S(std::move(S)) , m_T(std::move(T))
25 Пустое тело функции.
```

<a id="sym-503224"></a>

## PCA::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 27 · function

```
int PCA::Size() const
```

AST · строки 27–27

```
27 Возвращает (int)m_mu.size()
```

<a id="sym-503225"></a>

## PCA::NumCoeffs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 28 · function

```
int PCA::NumCoeffs() const
```

AST · строки 28–28

```
28 Возвращает (int)m_T.cols()
```

<a id="sym-503226"></a>

## PCA::Mu

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 30 · function

```
const Eigen::VectorX<Scalar> & PCA::Mu() const
```

Границы Ctags · строки 30–30

```
30 Возвращает m_mu
```

<a id="sym-503227"></a>

## PCA::S

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 31 · function

```
const MatrixType & PCA::S() const
```

Границы Ctags · строки 31–31

```
31 Возвращает m_S
```

<a id="sym-503228"></a>

## PCA::T

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 32 · function

```
const MatrixType & PCA::T() const
```

Границы Ctags · строки 32–32

```
32 Возвращает m_T
```

<a id="sym-503229"></a>

## PCA::Reconstruct

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/pca.h, строка 34 · function

```
Eigen::VectorX<Scalar> PCA::Reconstruct(const Eigen::VectorX<Scalar> & v) const
```

AST · строки 34–34

```
34 Возвращает Mu() + T() * v
```

<a id="sym-503230"></a>

## SLModel::SLModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 27 · function

```
SLModel::SLModel()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-503231"></a>

## SLModel::SLModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 28 · prototype

```
SLModel::SLModel(const TextureModelParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-503232"></a>

## SLModel::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 31 · prototype

```
bool SLModel::Load(IModel_Data_Provider & modelDataProvider)
```

[Разбор связанной реализации](symbols-0504.md#sym-503315)

Комментарий исходника

```
load the required data
```

<a id="sym-503233"></a>

## SLModel::is_valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 34 · prototype

```
bool SLModel::is_valid() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503316)

Комментарий исходника

```
! @returns True if the SL model has valid data.
```

<a id="sym-503234"></a>

## SLModel::synthesize_neutral_LF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 35 · prototype

```
ImageType SLModel::synthesize_neutral_LF(const Vector2 & v,const float yellow_offset=0.0f) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503319)

<a id="sym-503235"></a>

## SLModel::skin_tone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 36 · function

```
Vector3 SLModel::skin_tone(const Vector2 & v) const
```

Возвращает результат m_skin_tones_pca.Reconstruct с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает m_skin_tones_pca.Reconstruct(v)
```

<a id="sym-503236"></a>

## SLModel::LF_model

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 37 · prototype

```
const MatrixType & SLModel::LF_model() const
```

Реализация для этой записи пока не установлена.

<a id="sym-503237"></a>

## SLModel::ProjectSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 38 · prototype

```
Vector2 SLModel::ProjectSkinTone(const Vector3 & skin_tone) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503320)

<a id="sym-503238"></a>

## SLModel::yellow_graded_LF_model

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/sl_model.h, строка 41 · prototype

```
MatrixType SLModel::yellow_graded_LF_model(const float yellow_offset) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503318)

<a id="sym-503239"></a>

## TextureModel::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 26 · prototype

```
bool TextureModel::Load(const std::string & ts_params_path,IModel_Data_Provider & modelDataProvider)
```

[Разбор связанной реализации](symbols-0504.md#sym-503322)

Комментарий исходника

```
load the required data and initialize the texture model
```

<a id="sym-503240"></a>

## TextureModel::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 28 · prototype

```
bool TextureModel::IsValid() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503323)

<a id="sym-503241"></a>

## TextureModel::LocalModelVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 29 · function

```
std::string TextureModel::LocalModelVersion() const
```

AST · строки 29–29

```
29 Возвращает m_params.ts_version
```

<a id="sym-503242"></a>

## TextureModel::RequiredModelVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 30 · function

```
std::string TextureModel::RequiredModelVersion() const
```

AST · строки 30–30

```
30 Возвращает m_requiredTsModelVersion
```

<a id="sym-503243"></a>

## TextureModel::Parameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 31 · function

```
const TextureModelParams & TextureModel::Parameters()
```

Границы Ctags · строки 31–31

```
31 Возвращает m_params
```

<a id="sym-503244"></a>

## TextureModel::ApplyAxisTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 32 · prototype

```
Vector2 TextureModel::ApplyAxisTransform(const Vector2 & vui,int vuiAxisTransform) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503339)

<a id="sym-503245"></a>

## TextureModel::GetTexture

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 53 · prototype

```
bool TextureModel::GetTexture(Eigen::Vector4<uint8_t> * const outData,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503336)

Комментарий исходника

```
Generates the texture based on the input params
See more the SynthesizeParams & IModel_Data_Provider properties for more details

outData should be preallocated Eigen buffer matching the size of the model data providers
after a successfully execution, it will contain the returned image in BGRA 8 bits per color
optionally a TaskThreadPool can be passed to use multi threading, otherwise all operations will execute on the caller's thread
```

<a id="sym-503246"></a>

## TextureModel::SynthesizeAlbedo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 58 · prototype

```
bool TextureModel::SynthesizeAlbedo(Eigen::Vector4<uint8_t> * const outData,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503331)

<a id="sym-503247"></a>

## TextureModel::SynthesizeAlbedoAnimatedDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 63 · prototype

```
bool TextureModel::SynthesizeAlbedoAnimatedDelta(Eigen::Vector4<uint8_t> * const out_data,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503328)

<a id="sym-503248"></a>

## TextureModel::DirectSelection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 68 · prototype

```
bool TextureModel::DirectSelection(Eigen::Vector4<uint8_t> * const outData,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503324)

<a id="sym-503249"></a>

## TextureModel::SkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 73 · function

```
Vector3 TextureModel::SkinTone(const Vector2 & v) const
```

Возвращает результат m_slModel.skin_tone с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает m_slModel.skin_tone(v)
```

<a id="sym-503250"></a>

## TextureModel::VuiToV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 74 · prototype

```
Vector2 TextureModel::VuiToV(const Vector2 & vui) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503337)

<a id="sym-503251"></a>

## TextureModel::VToVui

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 75 · prototype

```
Vector2 TextureModel::VToVui(const Vector2 & v) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503338)

<a id="sym-503252"></a>

## TextureModel::BodyAlbedoGain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 76 · prototype

```
Vector3 TextureModel::BodyAlbedoGain(const Vector2 & vui) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503340)

<a id="sym-503253"></a>

## TextureModel::ProjectMigrationSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 77 · prototype

```
Vector2 TextureModel::ProjectMigrationSkinTone(const Vector3 & skin_tone,const int HF_i,IModel_Data_Provider & modelDataProvider) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503343)

<a id="sym-503254"></a>

## TextureModel::VersionCheck

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 82 · prototype

```
bool TextureModel::VersionCheck()
```

Реализация для этой записи пока не установлена.

<a id="sym-503255"></a>

## TextureModel::GradeHF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/texture_model.h, строка 83 · prototype

```
void TextureModel::GradeHF(ImageType & HF,const float redness_HF,const float saturation_HF,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503341)

<a id="sym-503256"></a>

## TextureModelParams::TextureModelParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 48 · prototype

```
TextureModelParams::TextureModelParams(const JsonElement & j)
```

Реализация для этой записи пока не установлена.

<a id="sym-503257"></a>

## TextureModelParams::TextureModelParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 49 · function

```
TextureModelParams::TextureModelParams()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-503258"></a>

## TextureModelParams::TextureTypeToStr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 52 · prototype

```
const char * TextureModelParams::TextureTypeToStr(TextureType texture_type)
```

[Разбор связанной реализации](symbols-0504.md#sym-503345)

<a id="sym-503259"></a>

## TextureModelParams::FrequencyToStr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 53 · prototype

```
const char * TextureModelParams::FrequencyToStr(Frequency frequency)
```

[Разбор связанной реализации](symbols-0504.md#sym-503346)

<a id="sym-503260"></a>

## TextureModelParams::TextureStrToTextureType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 54 · prototype

```
TextureType TextureModelParams::TextureStrToTextureType(const std::string & texture_str)
```

[Разбор связанной реализации](symbols-0504.md#sym-503347)

<a id="sym-503261"></a>

## CharacterParams::CharacterParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 68 · prototype

```
CharacterParams::CharacterParams(const JsonElement & j)
```

[Разбор связанной реализации](symbols-0504.md#sym-503348)

<a id="sym-503262"></a>

## CharacterParams::GetLFColourRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 69 · prototype

```
std::pair<Eigen::Vector3f,Eigen::Vector3f> CharacterParams::GetLFColourRange(const int map_i) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503349)

<a id="sym-503263"></a>

## CharacterParams::GetHFColourRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/ts_types.h, строка 70 · prototype

```
std::pair<Eigen::Vector3f,Eigen::Vector3f> CharacterParams::GetHFColourRange(const int res,const int map_i) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503350)

<a id="sym-503264"></a>

## CachedModelData::CachedModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 31 · function

```
CachedModelData::CachedModelData()
```

AST · строки 31–35

```
32 Инициализирует — : Model_Data() , _allocation_size(0) , _loaded(nullptr)
35 Пустое тело функции.
```

<a id="sym-503265"></a>

## CachedModelData::CachedModelData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 37 · prototype

```
CachedModelData::CachedModelData(const CachedModelData & rhs)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503266"></a>

## CachedModelData::data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 41 · function

```
T * CachedModelData::data()
```

AST · строки 41–44

```
43 Возвращает reinterpret_cast<T*>(_data)
```

<a id="sym-503267"></a>

## CachedModelData::get_cached

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 46 · prototype

```
const CachedModelData & CachedModelData::get_cached(key_t key_base)
```

[Разбор связанной реализации](symbols-0504.md#sym-503303)

<a id="sym-503268"></a>

## CachedModelData::allocate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 49 · prototype

```
const CachedModelData & CachedModelData::allocate(int32_t cols,int32_t rows,int32_t word_size,int32_t channels)
```

[Разбор связанной реализации](symbols-0504.md#sym-503304)

Комментарий исходника

```
allocate an uncached Model_Data instance
```

<a id="sym-503269"></a>

## CachedModelData::allocate_cached

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 63 · prototype

```
const CachedModelData & CachedModelData::allocate_cached(key_t key_base,int32_t cols,int32_t rows,int32_t word_size,int32_t channels)
```

[Разбор связанной реализации](symbols-0504.md#sym-503305)

Комментарий исходника

```
<summary>
allocate a cached Model_Data instance identified by the given key
</summary>
<param name="key_base">unique hash key</param>
<param name="cols"></param>
<param name="rows"></param>
<param name="word_size"></param>
<param name="channels"></param>
<returns>a valid Model_Data object, or an empty one (test with bool operator)</returns>

NOTE: if the keyed entry already exists in the cache it is returned but if the shape of the stored data mismatches the return is an empty Model_Data instance
TODO: this could be an assert, but we don't want to bomb out on it in here, or perhaps include carbon for CARBON_ASSERT?
```

<a id="sym-503270"></a>

## CachedModelData::free_all

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 69 · prototype

```
void CachedModelData::free_all()
```

[Разбор связанной реализации](symbols-0504.md#sym-503306)

Комментарий исходника

```
<summary>
free all allocated memory
</summary>
after this call any Model_Data instance is invalid and access to its data will crash
```

<a id="sym-503271"></a>

## CachedModelData::trim_cache

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 76 · prototype

```
void CachedModelData::trim_cache(size_t max_cached_allocation_size)
```

[Разбор связанной реализации](symbols-0504.md#sym-503307)

Комментарий исходника

```
<summary>
clears out cached items, if available, to drive the size of cached allocations down to or below the given ceiling
</summary>
NOTE: Only call this when no threads are using data, i.e. this can be done in serialized portions of the caller code ONLY
<param name="max_cached_allocation_size"></param>
```

<a id="sym-503272"></a>

## CachedModelData::make_available

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 78 · prototype

```
void CachedModelData::make_available()
```

[Разбор связанной реализации](symbols-0504.md#sym-503309)

<a id="sym-503273"></a>

## CachedModelData::is_available

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 80 · prototype

```
bool CachedModelData::is_available() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503310)

<a id="sym-503274"></a>

## CachedModelData::allocation_size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/cached_data_provider.h, строка 82 · function

```
size_t CachedModelData::allocation_size() const
```

AST · строки 82–85

```
84 Возвращает _allocation_size
```

<a id="sym-503275"></a>

## detail::load_npy_model_data_no_concurrency_policy::lock_shared

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 28 · function

```
lock_t detail::load_npy_model_data_no_concurrency_policy::lock_shared()
```

AST · строки 28–30

```
29 Возвращает {}
```

<a id="sym-503276"></a>

## detail::load_npy_model_data_no_concurrency_policy::lock_unique

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 31 · function

```
lock_t detail::load_npy_model_data_no_concurrency_policy::lock_unique()
```

AST · строки 31–33

```
32 Возвращает {}
```

<a id="sym-503277"></a>

## detail::load_npy_model_data_no_concurrency_policy::raise_critical_error

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 35 · function

```
void detail::load_npy_model_data_no_concurrency_policy::raise_critical_error()
```

AST · строки 35–36

```
35 Пустое тело функции.
```

<a id="sym-503278"></a>

## detail::load_npy_model_data_no_concurrency_policy::critical_error_signal_set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 38 · function

```
bool detail::load_npy_model_data_no_concurrency_policy::critical_error_signal_set()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–40

```
39 Возвращает false
```

<a id="sym-503279"></a>

## detail::ModelDataToEigenMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 44 · function

```
Eigen::Map<const Eigen::Matrix<T,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> detail::ModelDataToEigenMap(const Model_Data & model_data)
```

AST · строки 44–51

```
46 Объявляет — const T* data = model_data.data<T>();
47 Объявляет — size_t n_rows = model_data.rows();
48 Объявляет — size_t n_cols = model_data.cols();
49 Объявляет — const Eigen::Map<const Eigen::Matrix<T, -1, -1, Eigen::RowMajor>> data_map(data, n_rows, n_cols);
50 Возвращает data_map
```

<a id="sym-503280"></a>

## detail::ReshapeSquare

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 54 · function

```
Eigen::Map<const Eigen::Matrix<Eigen::Vector3<T>,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> detail::ReshapeSquare(Eigen::Ref<const Eigen::VectorX<T>> src)
```

AST · строки 54–60

```
56 Объявляет — const int n_pixels = int(src.size() / 3);
57 Объявляет — const int size = (int)sqrt(n_pixels);
58 Вызывает CARBON_ASSERT(src.size() == size * size * 3, "Input vector does not contain 3 channels.")
59 Возвращает Eigen::Map<const Eigen::Matrix<Eigen::Vector3<T>, -1, -1, Eigen::RowMajor>>((const Eigen::Vector3<T>*)src.data(), size, size)
```

<a id="sym-503281"></a>

## detail::UintToFp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 63 · function

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> detail::UintToFp(const uint8_t * imageData,const int resolution,const std::pair<Eigen::Vector3f,Eigen::Vector3f> & range,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool)
```

AST · строки 63–92

```
68 Операция — static_assert(std::is_same<T, uint8_t>::value || std::is_same<T, uint16_t>::value, "Only uint8_t or uint16_t are supported.");
69 Объявляет — const T* typed_data = reinterpret_cast<const T*>(imageData);
70 Объявляет — Eigen::Map<const Eigen::Matrix<T, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor>> in_map(typed_data, resolution, resolution * 3);
71 Объявляет — Eigen::Matrix<float, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> imageFP = in_map.template cast<float>();
73 Объявляет — const Eigen::Vector3f& minima = range.first;
74 Объявляет — const Eigen::Vector3f& maxima = range.second;
75 Объявляет — const Eigen::Vector3f interval = maxima - minima;
76 Объявляет — constexpr float scale = std::is_same<T, uint8_t>::value ? (1.0f / 255.0f) : (1.0f / 65535.0f);
78 Объявляет — Eigen::Matrix<Eigen::Vector3f, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> out(resolution, resolution);
79 Объявляет — auto convert = [&](int start, int end) { for (int i = start; i < end; ++i){ for (int j = 0; j < resolution; ++j) { const Eigen::Vector3f px = Eigen::Vector3f(imageFP(i, j * 3), imageFP(i, j * 3 + 1), imageFP(i, j * 3 + 2)); out(i, j) = minima + scale * px.cwiseProduct(interval); } } };
89 Если (task_thread_pool)
89   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution, convert)
90 Иначе
90   Вызывает convert(0, resolution)
91 Возвращает out
```

<a id="sym-503282"></a>

## detail::UintToFp::__anon408d9b740102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 79 · function

```
detail::UintToFp::__anon408d9b740102(int start, int end)
```

Лямбда AST · строки 79–88

```
79 Захват лямбды — [&]
80 Цикл — for (int i = start; i < end; ++i)
81   Цикл — for (int j = 0; j < resolution; ++j)
82     Объявляет — const Eigen::Vector3f px = Eigen::Vector3f(imageFP(i, j * 3), imageFP(i, j * 3 + 1), imageFP(i, j * 3 + 2));
85     Записывает в out(i, j) значение minima + scale * px.cwiseProduct(interval)
```

<a id="sym-503283"></a>

## detail::ResizeImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 94 · prototype

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> detail::ResizeImage(const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> & image,const int new_size,const Eigen::Vector3f & offset=Eigen::Vector3f::Zero (),TaskThreadPool * threadPool=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-503284"></a>

## detail::ModelDataToImageType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 96 · prototype

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> detail::ModelDataToImageType(const Model_Data & model_data,const std::pair<Eigen::Vector3f,Eigen::Vector3f> & range,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-503285"></a>

## detail::LoadTSParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 100 · prototype

```
bool detail::LoadTSParams(const JsonElement & ts_params_json,TextureModelParams & model_params,std::vector<CharacterParams> & character_params)
```

[Разбор связанной реализации](symbols-0504.md#sym-503356)

<a id="sym-503286"></a>

## detail::Interpolate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 102 · prototype

```
float detail::Interpolate(const std::array<float,2> & extremes,const float x)
```

[Разбор связанной реализации](symbols-0504.md#sym-503357)

<a id="sym-503287"></a>

## detail::InterpolatePiecewise

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 104 · prototype

```
float detail::InterpolatePiecewise(const std::array<float,2> & extremes,const float x,const float v_ui_chr_0,const float param_baseline)
```

[Разбор связанной реализации](symbols-0504.md#sym-503358)

<a id="sym-503288"></a>

## detail::zfill

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 106 · prototype

```
std::string detail::zfill(const std::string & input,size_t width)
```

[Разбор связанной реализации](symbols-0504.md#sym-503359)

<a id="sym-503289"></a>

## detail::AreFloatsEqual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 108 · prototype

```
bool detail::AreFloatsEqual(const float a,const float b)
```

[Разбор связанной реализации](symbols-0504.md#sym-503360)

<a id="sym-503290"></a>

## detail::HasFourTextureColourRangesFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 110 · prototype

```
bool detail::HasFourTextureColourRangesFormat(const JsonElement & texture_ranges_json)
```

[Разбор связанной реализации](symbols-0504.md#sym-503353)

<a id="sym-503291"></a>

## detail::HasTextureModelParamsFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 112 · prototype

```
bool detail::HasTextureModelParamsFormat(const JsonElement & model_json)
```

[Разбор связанной реализации](symbols-0504.md#sym-503354)

<a id="sym-503292"></a>

## detail::HasCharacterParamsFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 114 · prototype

```
bool detail::HasCharacterParamsFormat(const JsonElement & chr_json)
```

[Разбор связанной реализации](symbols-0504.md#sym-503355)

<a id="sym-503293"></a>

## load_npy_model_data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 133 · function

```
CachedModelData load_npy_model_data(const std::string & npy_path,CachedModelData::key_t key=CachedModelData::nullkey)
```

AST с фрагментами · строки 133–220

```
135 Если (!std::filesystem::exists(npy_path))
136   Вызывает CARBON_CRITICAL("ERROR: Model file doesn't exist: " + npy_path)
139 Объявляет — FILE* pFile = nullptr;
141 Ветка препроцессора — #ifdef _MSC_VER
142   Если (fopen_s(&pFile, npy_path.c_str(), "rb") == 0 && pFile != nullptr)
143     Операция — #else
144     Записывает в pFile значение fopen(npy_path.c_str(), "rb")
145     Если (pFile)
146       Операция — #endif
148       Объявляет — TITAN_NAMESPACE::npy::NPYHeader header;
149       Вызывает TITAN_NAMESPACE::npy::LoadNPYRawHeader(pFile, header)
151       Объявляет — const std::vector<int>& shape = header.m_shape;
153       Если (shape.size() > 2)
154         Вызывает ConcurrencyPolicy::raise_critical_error()
155         Вызывает fclose(pFile)
156         Вызывает CARBON_CRITICAL("Only 1D and 2D arrays are supported.")
159       Объявляет — int n_rows = static_cast<int>(shape[0]);
160       Объявляет — int n_cols = 1;
161       Если (shape.size() == 2)
162         Записывает в n_cols значение static_cast<int>(shape[1])
164       Если (sizeof(T) != header.DataTypeSize())
166         Вызывает ConcurrencyPolicy::raise_critical_error()
167         Вызывает fclose(pFile)
168         Операция — std::cout << "sizeof(T) = " << sizeof(T) << "  header.DataTypeSize() = " << header.DataTypeSize() << std::endl
169         Вызывает CARBON_CRITICAL("Mismatching type.")
172       Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, uint16_t>::value || std::is_same<T, uint8_t>::value, "Matrix element type not implemented!");
174       Объявляет — ts::CachedModelData result;
175       Если (key != CachedModelData::nullkey)
177         Объявляет — auto lock = ConcurrencyPolicy::lock_unique();
178         Операция — (void)lock
180         Записывает в result значение CachedModelData::get_cached(key)
181         Если (!result)
182           Записывает в result значение CachedModelData::allocate_cached(key, n_cols, n_rows, sizeof(T), 1)
184         Иначе
187           Вызывает fclose(pFile)
188           Возвращает result
191       Иначе
192         Объявляет — auto lock = ConcurrencyPolicy::lock_unique();
193         Операция — (void)lock
194         Записывает в result значение CachedModelData::allocate(n_cols, n_rows, sizeof(T), 1)
197       Если (fread(result.data<void*>(), 1, result.allocation_size(), pFile) != result.allocation_size())
199         Вызывает ConcurrencyPolicy::raise_critical_error()
200         Вызывает fclose(pFile)
201         Вызывает CARBON_CRITICAL("Failure to read NPY data")
205       Вызывает result.make_available()
207       Вызывает fclose(pFile)
208       Возвращает result
211       Ветка препроцессора — #ifdef _MSC_VER
213     Операция — #else
218 Вызывает ConcurrencyPolicy::raise_critical_error()
219 Вызывает CARBON_CRITICAL("Failure to read NPY data")
```

<a id="sym-503294"></a>

## vector_to_str

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/include/ts/utils/ts_utils.h, строка 223 · function

```
std::string vector_to_str(const Eigen::Vector<T,vec_size> & vec,const bool reverse=false)
```

AST · строки 223–237

```
225 Объявляет — std::string result;
227 Если (reverse)
228   Обновляет result операцией += с std::to_string(vec(vec_size - 1))
229   Цикл — for (int i = vec_size - 2; i >= 0; --i)
230     Обновляет result операцией += с ", " + std::to_string(vec[i])
231 Иначе
232   Обновляет result операцией += с std::to_string(vec(0))
233   Цикл — for (int i = 1; i < vec_size; ++i)
234     Обновляет result операцией += с ", " + std::to_string(vec[i])
236 Возвращает result
```

<a id="sym-503295"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 5–68

```
15 Объявляет — Eigen::Matrix<Eigen::Vector3f, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> tmp(input.rows(), cols);
16 Объявляет — Eigen::Vector4i indexOffset(-1, 0, 1, 2);
17 Объявляет — auto filterX = [&](int start, int end) { for (int y = start; y < end; ++y) { for (int x = 0; x < cols; ++x) { const float fx = (float(x) + 0.5f) * float(input.cols()) / float(cols) - 0.5f; const int ix = (int)std::floor(fx); Eigen::Vector4f xCoeffs = CubicCoeffs<float>(fx - std::floor(fx)); const Eigen::Vector4i xIndices = (Eigen::Vector4i::Constant(ix) + indexOffset).array().min((int)input.cols() - 1).max(0); tmp(y, x) = xCoeffs[0] * input(y, xIndices[0]) + xCoeffs[1] * input(y, xIndices[1]) + xCoeffs[2] * input(y, xIndices[2]) + xCoeffs[3] * input(y, xIndices[3]) + offset; } } };
36 Если (taskThreadPool)
36   Вызывает taskThreadPool->AddTaskRangeAndWait((int)input.rows(), filterX)
37 Иначе
37   Вызывает filterX(0, (int)input.rows())
40 Объявляет — Eigen::Matrix<Eigen::Vector3f, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> output(rows, cols);
41 Объявляет — auto filterY = [&](int start, int end) { for (int y = start; y < end; ++y) { const float fy = (float(y) + 0.5f) * float(input.rows()) / float(rows) - 0.5f; const int iy = (int)std::floor(fy); Eigen::Vector4f yCoeffs = CubicCoeffs<float>(fy - std::floor(fy)); const Eigen::Vector4i yIndices = (Eigen::Vector4i::Constant(iy) + indexOffset).array().min((int)input.rows() - 1).max(0); const Eigen::Vector3f* inPtr0 = tmp.row(yIndices[0]).data(); const Eigen::Vector3f* inPtr1 = tmp.row(yIndices[1]).data(); const Eigen::Vector3f* inPtr2 = tmp.row(yIndices[2]).data(); const Eigen::Vector3f* inPtr3 = tmp.row(yIndices[3]).data(); Eigen::Vector3f* outPtr = output.row(y).data(); for (int k = 0; k < (int)tmp.cols(); ++k) { outPtr[k] = yCoeffs[0] * inPtr0[k] + yCoeffs[1] * inPtr1[k] + yCoeffs[2] * inPtr2[k] + yCoeffs[3] * inPtr3[k]; } } };
64 Если (taskThreadPool)
64   Вызывает taskThreadPool->AddTaskRangeAndWait(rows, filterY)
65 Иначе
65   Вызывает filterY(0, rows)
67 Возвращает output
```

<a id="sym-503296"></a>

## CARBON_NAMESPACE_BEGIN::__anon96be91580102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 18 · function

```
CARBON_NAMESPACE_BEGIN::__anon96be91580102(int start, int end)
```

Лямбда AST · строки 18–35

```
17 Захват лямбды — [&]
19 Цикл — for (int y = start; y < end; ++y)
21   Цикл — for (int x = 0; x < cols; ++x)
23     Объявляет — const float fx = (float(x) + 0.5f) * float(input.cols()) / float(cols) - 0.5f;
24     Объявляет — const int ix = (int)std::floor(fx);
25     Объявляет — Eigen::Vector4f xCoeffs = CubicCoeffs<float>(fx - std::floor(fx));
26     Объявляет — const Eigen::Vector4i xIndices = (Eigen::Vector4i::Constant(ix) + indexOffset).array().min((int)input.cols() - 1).max(0);
28     Записывает в tmp(y, x) значение xCoeffs[0] * input(y, xIndices[0]) + xCoeffs[1] * input(y, xIndices[1]) + xCoeffs[2] * input(y, xIndices[2]) + xCoeffs[3] * input(y, xIndices[3]) + offset
```

<a id="sym-503297"></a>

## CARBON_NAMESPACE_BEGIN::__anon96be91580202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 42 · function

```
CARBON_NAMESPACE_BEGIN::__anon96be91580202(int start, int end)
```

Лямбда AST · строки 42–63

```
41 Захват лямбды — [&]
43 Цикл — for (int y = start; y < end; ++y)
45   Объявляет — const float fy = (float(y) + 0.5f) * float(input.rows()) / float(rows) - 0.5f;
46   Объявляет — const int iy = (int)std::floor(fy);
47   Объявляет — Eigen::Vector4f yCoeffs = CubicCoeffs<float>(fy - std::floor(fy));
48   Объявляет — const Eigen::Vector4i yIndices = (Eigen::Vector4i::Constant(iy) + indexOffset).array().min((int)input.rows() - 1).max(0);
50   Объявляет — const Eigen::Vector3f* inPtr0 = tmp.row(yIndices[0]).data();
51   Объявляет — const Eigen::Vector3f* inPtr1 = tmp.row(yIndices[1]).data();
52   Объявляет — const Eigen::Vector3f* inPtr2 = tmp.row(yIndices[2]).data();
53   Объявляет — const Eigen::Vector3f* inPtr3 = tmp.row(yIndices[3]).data();
54   Объявляет — Eigen::Vector3f* outPtr = output.row(y).data();
55   Цикл — for (int k = 0; k < (int)tmp.cols(); ++k)
57     Записывает в outPtr[k] значение yCoeffs[0] * inPtr0[k] + yCoeffs[1] * inPtr1[k] + yCoeffs[2] * inPtr2[k] + yCoeffs[3] * inPtr3[k]
```

<a id="sym-503298"></a>

## ResizeImageCubic3fSSE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 71 · function

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> ResizeImageCubic3fSSE(Eigen::Ref<const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> input,int rows,int cols,Eigen::Vector3f offset,TaskThreadPool * taskThreadPool)
```

AST · строки 71–136

```
79 Объявляет — Eigen::Matrix<Eigen::Vector3f, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> tmp(input.rows(), cols);
80 Объявляет — auto filterX = [&](int start, int end) { Eigen::Vector4i indexOffset(-1, 0, 1, 2); for (int y = start; y < end; ++y) { for (int x = 0; x < cols; ++x) { const float fx = (float(x) + 0.5f) * float(input.cols()) / float(cols) - 0.5f; const int ix = (int)std::floor(fx); Eigen::Vector4f xCoeffs = CubicCoeffs<float>(fx - std::floor(fx)); const Eigen::Vector4i xIndices = (Eigen::Vector4i::Constant(ix) + indexOffset).array().min((int)input.cols() - 1).max(0); tmp(y, x) = xCoeffs[0] * input(y, xIndices[0]) + xCoeffs[1] * input(y, xIndices[1]) + xCoeffs[2] * input(y, xIndices[2]) + xCoeffs[3] * input(y, xIndices[3]) + offset; } } };
100 Если (taskThreadPool)
100   Вызывает taskThreadPool->AddTaskRangeAndWait((int)input.rows(), filterX, 8)
101 Иначе
101   Вызывает filterX(0, (int)input.rows())
104 Объявляет — Eigen::Matrix<Eigen::Vector3f, Eigen::Dynamic, Eigen::Dynamic, Eigen::RowMajor> output(rows, cols);
105 Объявляет — auto filterY = [&](int start, int end) { Eigen::Vector4i indexOffset(-1, 0, 1, 2); for (int y = start; y < end; ++y) { const float fy = (float(y) + 0.5f) * float(input.rows()) / float(rows) - 0.5f; const int iy = (int)std::floor(fy); Eigen::Vector4f yCoeffs = CubicCoeffs<float>(fy - std::floor(fy)); Eigen::Vector4i yIndices = (Eigen::Vector4i::Constant(iy) + indexOffset).array().min((int)input.rows() - 1).max(0); const __m128* inPtr0 = (const __m128*)tmp.row(yIndices[0]).data(); const __m128* inPtr1 = (const __m128*)tmp.row(yIndices[1]).data(); const __m128* inPtr2 = (const __m128*)tmp.row(yIndices[2]).data(); const __m128* inPtr3 = (const __m128*)tmp.row(yIndices[3]).data(); __m128 yCoeffs0 = _mm_set1_ps(yCoeffs[0]); __m128 yCoeffs1 = _mm_set1_ps(yCoeffs[1]); __m128 yCoeffs2 = _mm_set1_ps(yCoeffs[2]); __m128 yCoeffs3 = _mm_set1_ps(yCoeffs[3]); __m128* outPtr = (__m128*)output.row(y).data(); for (int k = 0; k < (int)tmp.cols() * 3 / 4; ++k) { outPtr[k] = _mm_add_ps( _mm_add_ps(_mm_mul_ps(yCoeffs0, inPtr0[k]), _mm_mul_ps(yCoeffs1, inPtr1[k])), _mm_add_ps(_mm_mul_ps(yCoeffs2, inPtr2[k]), _mm_mul_ps(yCoeffs3, inPtr3[k]))); } } };
132 Если (taskThreadPool)
132   Вызывает taskThreadPool->AddTaskRangeAndWait(rows, filterY, 8)
133 Иначе
133   Вызывает filterY(0, rows)
135 Возвращает output
```

<a id="sym-503299"></a>

## ResizeImageCubic3fSSE::__anon96be91580302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 81 · function

```
ResizeImageCubic3fSSE::__anon96be91580302(int start, int end)
```

Лямбда AST · строки 81–99

```
80 Захват лямбды — [&]
82 Объявляет — Eigen::Vector4i indexOffset(-1, 0, 1, 2);
83 Цикл — for (int y = start; y < end; ++y)
85   Цикл — for (int x = 0; x < cols; ++x)
87     Объявляет — const float fx = (float(x) + 0.5f) * float(input.cols()) / float(cols) - 0.5f;
88     Объявляет — const int ix = (int)std::floor(fx);
89     Объявляет — Eigen::Vector4f xCoeffs = CubicCoeffs<float>(fx - std::floor(fx));
90     Объявляет — const Eigen::Vector4i xIndices = (Eigen::Vector4i::Constant(ix) + indexOffset).array().min((int)input.cols() - 1).max(0);
92     Записывает в tmp(y, x) значение xCoeffs[0] * input(y, xIndices[0]) + xCoeffs[1] * input(y, xIndices[1]) + xCoeffs[2] * input(y, xIndices[2]) + xCoeffs[3] * input(y, xIndices[3]) + offset
```

<a id="sym-503300"></a>

## ResizeImageCubic3fSSE::__anon96be91580402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 106 · function

```
ResizeImageCubic3fSSE::__anon96be91580402(int start, int end)
```

Лямбда AST · строки 106–131

```
105 Захват лямбды — [&]
107 Объявляет — Eigen::Vector4i indexOffset(-1, 0, 1, 2);
108 Цикл — for (int y = start; y < end; ++y)
110   Объявляет — const float fy = (float(y) + 0.5f) * float(input.rows()) / float(rows) - 0.5f;
111   Объявляет — const int iy = (int)std::floor(fy);
112   Объявляет — Eigen::Vector4f yCoeffs = CubicCoeffs<float>(fy - std::floor(fy));
113   Объявляет — Eigen::Vector4i yIndices = (Eigen::Vector4i::Constant(iy) + indexOffset).array().min((int)input.rows() - 1).max(0);
115   Объявляет — const __m128* inPtr0 = (const __m128*)tmp.row(yIndices[0]).data();
116   Объявляет — const __m128* inPtr1 = (const __m128*)tmp.row(yIndices[1]).data();
117   Объявляет — const __m128* inPtr2 = (const __m128*)tmp.row(yIndices[2]).data();
118   Объявляет — const __m128* inPtr3 = (const __m128*)tmp.row(yIndices[3]).data();
119   Объявляет — __m128 yCoeffs0 = _mm_set1_ps(yCoeffs[0]);
120   Объявляет — __m128 yCoeffs1 = _mm_set1_ps(yCoeffs[1]);
121   Объявляет — __m128 yCoeffs2 = _mm_set1_ps(yCoeffs[2]);
122   Объявляет — __m128 yCoeffs3 = _mm_set1_ps(yCoeffs[3]);
123   Объявляет — __m128* outPtr = (__m128*)output.row(y).data();
124   Цикл — for (int k = 0; k < (int)tmp.cols() * 3 / 4; ++k)
126     Записывает в outPtr[k] значение _mm_add_ps( _mm_add_ps(_mm_mul_ps(yCoeffs0, inPtr0[k]), _mm_mul_ps(yCoeffs1, inPtr1[k])), _mm_add_ps(_mm_mul_ps(yCoeffs2, inPtr2[k]), _mm_mul_ps(yCoeffs3, inPtr3[k])))
```

<a id="sym-503301"></a>

## ResizeImageCubic3f

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ResizeHelper.cpp, строка 139 · function

```
Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor> ResizeImageCubic3f(Eigen::Ref<const Eigen::Matrix<Eigen::Vector3f,Eigen::Dynamic,Eigen::Dynamic,Eigen::RowMajor>> input,int rows,int cols,Eigen::Vector3f offset,TaskThreadPool * taskThreadPool)
```

AST · строки 139–153

```
146 Ветка препроцессора — #ifdef TS_SSE_SUPPORT_RESIZE
147   Если ((cols % 4) == 0)
149     Возвращает ResizeImageCubic3fSSE(input, rows, cols, offset, taskThreadPool)
152 Возвращает ResizeImageCubic3fSimple(input, rows, cols, offset, taskThreadPool)
```

<a id="sym-503302"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-503303"></a>

## CachedModelData::get_cached

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 15 · function

```
const CachedModelData & CachedModelData::get_cached(key_t key_base)
```

Границы Ctags · строки 15–22

```
17 Если (_allocated_cached.find(key_base) != _allocated_cached.end())
19   Возвращает _allocated_cached.at(key_base)
21 Возвращает InvalidCachedData
```

<a id="sym-503304"></a>

## CachedModelData::allocate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 24 · function

```
const CachedModelData & CachedModelData::allocate(int32_t cols,int32_t rows,int32_t word_size,int32_t channels)
```

Границы Ctags · строки 24–38

```
26 Объявляет — const size_t allocation_size = size_t(cols) * size_t(rows) * size_t(word_size) * size_t(channels);
27 Объявляет — CachedModelData result;
29 Записывает в result._cols значение cols
30 Записывает в result._rows значение rows
31 Записывает в result._word_size значение word_size
32 Записывает в result._channels значение channels
33 Записывает в result._allocation_size значение allocation_size
34 Записывает в result._data значение new uint8_t[allocation_size]
36 Вызывает _allocated.push_back(result)
37 Возвращает _allocated.back()
```

<a id="sym-503305"></a>

## CachedModelData::allocate_cached

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 40 · function

```
const CachedModelData & CachedModelData::allocate_cached(key_t key_base,int32_t cols,int32_t rows,int32_t word_size,int32_t channels)
```

Границы Ctags · строки 40–60

```
43 Если (_allocated_cached.find(key_base) != _allocated_cached.end())
45   Возвращает _allocated_cached.at(key_base)
48 Объявляет — const size_t allocation_size = size_t(cols) * size_t(rows) * size_t(word_size) * size_t(channels);
49 Объявляет — CachedModelData result;
51 Записывает в result._cols значение cols
52 Записывает в result._rows значение rows
53 Записывает в result._word_size значение word_size
54 Записывает в result._channels значение channels
55 Записывает в result._allocation_size значение allocation_size
56 Записывает в result._data значение new uint8_t[allocation_size]
58 Обновляет _cached_allocation_size операцией += с allocation_size
59 Возвращает _allocated_cached.emplace(key_base, result).first->second
```

<a id="sym-503306"></a>

## CachedModelData::free_all

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 62 · function

```
void CachedModelData::free_all()
```

AST · строки 62–74

```
64 Перебор — for (auto& entry : _allocated)
66   Операция — delete[] entry._data
68 Вызывает _allocated.clear()
69 Перебор — for (auto& entry : _allocated_cached)
71   Операция — delete[] entry.second._data
73 Вызывает _allocated_cached.clear()
```

<a id="sym-503307"></a>

## CachedModelData::trim_cache

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 76 · function

```
void CachedModelData::trim_cache(size_t max_cached_allocation_size)
```

AST · строки 76–114

```
78 Если (_cached_allocation_size > max_cached_allocation_size)
81   Если (_allocated_cached.size() == 1)
83     Обновляет _cached_allocation_size операцией -= с _allocated_cached.begin()->second.allocation_size()
84     Операция — delete[] _allocated_cached.begin()->second._data
85     Вызывает _allocated_cached.clear()
86     Завершает вызов без значения
89   Операция — struct purge_candidate { key_t key; size_t size; }
94   Объявляет — std::vector<purge_candidate> purge_candidates;
95   Перебор — for (const auto& entry : _allocated_cached)
97     Вызывает purge_candidates.push_back({ entry.first, entry.second.allocation_size() })
99   Вызывает std::sort(purge_candidates.begin(), purge_candidates.end(), [](const purge_candidate& lhs, const purge_candidate& rhs) { return lhs.size > rhs.size; })
102   Перебор — for (const auto& to_purge : purge_candidates)
104     Обновляет _cached_allocation_size операцией -= с to_purge.size
105     Вызывает _allocated_cached[to_purge.key]._loaded->store(false)
106     Операция — delete[] _allocated_cached[to_purge.key]._data
107     Вызывает _allocated_cached.erase(to_purge.key)
108     Если (_cached_allocation_size < max_cached_allocation_size)
110       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-503308"></a>

## CachedModelData::trim_cache::__anonc5c755810102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 100 · function

```
CachedModelData::trim_cache::__anonc5c755810102(const purge_candidate& lhs, const purge_candidate& rhs)
```

Лямбда AST · строки 100–100

```
99 Захват лямбды — []
100 Возвращает lhs.size > rhs.size
```

<a id="sym-503309"></a>

## CachedModelData::make_available

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 116 · function

```
void CachedModelData::make_available()
```

AST · строки 116–122

```
118 Если (_loaded)
120   Вызывает _loaded->store(true)
```

<a id="sym-503310"></a>

## CachedModelData::is_available

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/cached_data_provider.cpp, строка 124 · function

```
bool CachedModelData::is_available() const
```

AST · строки 124–131

```
126 Если (_loaded)
128   Возвращает _loaded->load()
130 Возвращает true
```

<a id="sym-503311"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/model_data.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 7–18

```
11 Вызывает CARBON_ASSERT(row < _rows, "Row index out of range")
12 Возвращает Model_Data( 1, _cols, _channels, _word_size, _data + (row * _cols * _channels * _word_size))
```

<a id="sym-503312"></a>

## Model_Data::row_view_as_image

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/model_data.cpp, строка 20 · function

```
TITAN_NAMESPACE::ts::Model_Data Model_Data::row_view_as_image(int32_t row,int32_t image_resolution) const
```

AST · строки 20–29

```
22 Вызывает CARBON_ASSERT(row < _rows, "Row index out of range")
23 Возвращает Model_Data( image_resolution, image_resolution, 3, _word_size, _data + (row * _cols * _channels * _word_size))
```

<a id="sym-503313"></a>

## Model_Data::reshape

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/model_data.cpp, строка 31 · function

```
bool Model_Data::reshape(int32_t rows,int32_t cols,int32_t channels)
```

AST · строки 31–41

```
33 Если (_rows * _cols * _channels != rows * cols * channels)
35   Возвращает false
37 Записывает в _rows значение rows
38 Записывает в _cols значение cols
39 Записывает в _channels значение channels
40 Возвращает true
```

<a id="sym-503314"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 6–10

```
10 Пустое тело функции.
```

<a id="sym-503315"></a>

## SLModel::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 12 · function

```
bool SLModel::Load(IModel_Data_Provider & modelDataProvider)
```

AST · строки 12–27

```
15 Объявляет — Eigen::VectorX<Scalar> mu = detail::ModelDataToEigenMap<float>(modelDataProvider.load(Data_Type::pca_mu));
16 Объявляет — MatrixType S = detail::ModelDataToEigenMap<float>(modelDataProvider.load(Data_Type::pca_S));
17 Объявляет — MatrixType T = detail::ModelDataToEigenMap<float>(modelDataProvider.load(Data_Type::pca_T));
18 Записывает в m_skin_tones_pca значение PCA<MatrixType>(mu, S, T)
21 Записывает в m_LF_model значение detail::ModelDataToEigenMap<float>(modelDataProvider.load(TextureType::ALBEDO))
24 Записывает в m_yellow_mask значение detail::ModelDataToEigenMap<float>(modelDataProvider.load(Data_Type::yellow_mask)).transpose()
26 Возвращает is_valid()
```

<a id="sym-503316"></a>

## SLModel::is_valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 29 · function

```
bool SLModel::is_valid() const
```

AST · строки 29–53

```
31 Если (m_skin_tones_pca.Size() != 3)
33   Вызывает LOG_ERROR("unexpected skin tones pca size: {} instead of 3", m_skin_tones_pca.Size())
34   Возвращает false
36 Если (m_skin_tones_pca.NumCoeffs() != 2)
38   Вызывает LOG_ERROR("unexpected skin tones pca coefficients size: {} instead of 2", m_skin_tones_pca.NumCoeffs())
39   Возвращает false
41 Объявляет — const int size = m_res_LF * m_res_LF * 3;
42 Если (m_LF_model.cols() != size)
44   Вызывает LOG_ERROR("unexpected LF model size: {} instead of {}", m_LF_model.cols(), size)
45   Возвращает false
47 Если (m_yellow_mask.cols() != size)
49   Вызывает LOG_ERROR("unexpected yellow mask size: {} instead of {}", m_yellow_mask.cols(), size)
50   Возвращает false
52 Возвращает true
```

<a id="sym-503317"></a>

## SLModel::LF_model

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 55 · function

```
const SLModel::MatrixType & SLModel::LF_model() const
```

Границы Ctags · строки 55–58

```
57 Возвращает m_LF_model
```

<a id="sym-503318"></a>

## SLModel::yellow_graded_LF_model

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 60 · function

```
SLModel::MatrixType SLModel::yellow_graded_LF_model(const float yellow_offset) const
```

AST · строки 60–90

```
62 Если (yellow_offset == 0.0f)
64   Возвращает m_LF_model
67 Объявляет — const Scalar gain_R = 1.0f + 1.2f * yellow_offset;
68 Объявляет — const Scalar gain_G = 1.0f + 0.25f * yellow_offset;
69 Объявляет — const Scalar gain_B = 1.0f - 2.0f * yellow_offset;
70 Объявляет — const int n_pixels = m_res_LF * m_res_LF;
72 Объявляет — MatrixType graded = m_LF_model;
73 Объявляет — RowVectorX LF_1 = m_LF_model.row(1);
74 Объявляет — RowVectorX LF_1_graded = LF_1;
77 Цикл — for (int i = 0; i < n_pixels; ++i)
79   Обновляет LF_1_graded[3 * i] операцией *= с gain_R
80   Обновляет LF_1_graded[3 * i + 1] операцией *= с gain_G
81   Обновляет LF_1_graded[3 * i + 2] операцией *= с gain_B
85 Объявляет — const RowVectorX one = VectorX::Ones(3 * n_pixels).transpose();
86 Записывает в LF_1 значение LF_1.cwiseProduct(one - m_yellow_mask) + LF_1_graded.cwiseProduct(m_yellow_mask)
87 Записывает в graded.row(1) значение LF_1
89 Возвращает graded
```

<a id="sym-503319"></a>

## SLModel::synthesize_neutral_LF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 92 · function

```
SLModel::ImageType SLModel::synthesize_neutral_LF(const Vector2 & v,const float yellow_offset) const
```

AST · строки 92–98

```
94 Объявляет — const MatrixType graded_LF_model = yellow_graded_LF_model(yellow_offset);
95 Объявляет — const VectorX texture_LF_c1 = graded_LF_model.transpose() * Vector3(Scalar(1), v[0], v[1]);
96 Объявляет — const auto texture_LF = detail::ReshapeSquare<Scalar>(texture_LF_c1);
97 Возвращает texture_LF
```

<a id="sym-503320"></a>

## SLModel::ProjectSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/sl_model.cpp, строка 100 · function

```
SLModel::Vector2 SLModel::ProjectSkinTone(const Vector3 & skin_tone) const
```

AST · строки 100–105

```
102 Объявляет — const auto T = m_skin_tones_pca.T();
103 Объявляет — const auto T_pseudoinv = (T.transpose() * T).inverse() * T.transpose();
104 Возвращает T_pseudoinv * (skin_tone - m_skin_tones_pca.Mu())
```

<a id="sym-503321"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 14–28

```
18 Объявляет — const size_t dash_pos = m_params.ts_version.find('-');
19 Если (dash_pos == std::string::npos)
21   Возвращает false
23 Если (m_params.ts_version.substr(0, dash_pos) != m_requiredTsModelVersion)
25   Возвращает false
27 Возвращает true
```

<a id="sym-503322"></a>

## TextureModel::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 30 · function

```
bool TextureModel::Load(const std::string & ts_params_path,IModel_Data_Provider & modelDataProvider)
```

AST · строки 30–59

```
33 Объявляет — JsonElement ts_params_json;
34 Если (FMetaHumanFileResourceLoader::ResourceExists(ts_params_path))
36   Записывает в ts_params_json значение FMetaHumanFileResourceLoader::GetJsonElementForFile(ts_params_path.c_str())
39 Если (!ts::detail::LoadTSParams(ts_params_json, m_params, m_characterParams))
41   Возвращает false
42 Операция — ;
45 Если (!VersionCheck())
47   Возвращает false
51 Объявляет — Model_Data v1_ranges_data = modelDataProvider.load(Data_Type::v1_ranges);
52 Записывает в m_v1Ranges значение detail::ModelDataToEigenMap<float>(v1_ranges_data)
55 Записывает в m_slModel значение SLModel(m_params)
56 Вызывает m_slModel.Load(modelDataProvider)
58 Возвращает IsValid()
```

<a id="sym-503323"></a>

## TextureModel::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 61 · function

```
bool TextureModel::IsValid() const
```

AST · строки 61–69

```
63 Если (!m_slModel.is_valid())
65   Вызывает LOG_ERROR("SL model is invalid")
66   Возвращает false
68 Возвращает true
```

<a id="sym-503324"></a>

## TextureModel::DirectSelection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 71 · function

```
bool TextureModel::DirectSelection(Eigen::Vector4<uint8_t> * const out_data,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

AST · строки 71–165

```
77 Если (params.texture_type == TextureType::ALBEDO)
78   Возвращает false
80 Объявляет — const std::pair<Eigen::Vector3f, Eigen::Vector3f> noop_range { Eigen::Vector3f::Zero(), Eigen::Vector3f::Ones() };
81 Объявляет — const std::pair<Eigen::Vector3f, Eigen::Vector3f> full_range { -Eigen::Vector3f::Ones(), Eigen::Vector3f::Ones() };
83 Объявляет — Model_Data data = modelDataProvider.load(params.texture_type, Frequency::HF, params.map_id, params.HF_index);
85 Объявляет — const int resolution_HF = data.cols();
86 Вызывает CARBON_ASSERT(resolution_HF == params.resolution, "Incorrect model resolution")
88 Объявляет — ImageType texture;
89 Если (params.map_id == 0)
92   Записывает в texture значение detail::ModelDataToImageType(data, noop_range, task_thread_pool)
94 Иначе
98   Объявляет — ImageType delta = detail::ModelDataToImageType(data, full_range, task_thread_pool);
99   Вызывает texture.resize(resolution_HF, resolution_HF)
100   Если (params.animated_delta)
103     Объявляет — const float scale = 0.5f;
104     Объявляет — const Eigen::Vector3f offset(0.5f, 0.5f, 0.5f);
105     Объявляет — auto scale_and_offset = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { texture(r, c) = scale * delta(r, c) + offset; } } };
115     Если (task_thread_pool)
116       Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, scale_and_offset)
117     Иначе
118       Вызывает scale_and_offset(0, resolution_HF)
120   Иначе
122     Объявляет — Model_Data neutralData = modelDataProvider.load(params.texture_type, Frequency::HF, /*map_i=*/0, params.HF_index);
123     Объявляет — ImageType neutral = detail::ModelDataToImageType(neutralData, noop_range, task_thread_pool);
126     Объявляет — auto add_neutral_and_delta = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { texture(r, c) = neutral(r, c) + delta(r, c); } } };
136     Если (task_thread_pool)
137       Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, add_neutral_and_delta)
138     Иначе
139       Вызывает add_neutral_and_delta(0, resolution_HF)
144 Объявляет — Eigen::Map<Eigen::Matrix<Eigen::Vector4<uint8_t>, -1, -1, Eigen::RowMajor>> texture_BGRA(out_data, resolution_HF, resolution_HF);
145 Объявляет — auto finalize_synthesis = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { Eigen::Vector3f value = (texture(r, c).array()).min(1.0f).max(0.0f) * 255.0f; texture_BGRA(r, c)[0] = static_cast<uint8_t>(value[2]); texture_BGRA(r, c)[1] = static_cast<uint8_t>(value[1]); texture_BGRA(r, c)[2] = static_cast<uint8_t>(value[0]); texture_BGRA(r, c)[3] = static_cast<uint8_t>(255); } } };
159 Если (task_thread_pool)
160   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, finalize_synthesis)
161 Иначе
162   Вызывает finalize_synthesis(0, resolution_HF)
164 Возвращает true
```

<a id="sym-503325"></a>

## TextureModel::DirectSelection::__anonbf9c06a70102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 106 · function

```
TextureModel::DirectSelection::__anonbf9c06a70102(int start, int end)
```

Лямбда AST · строки 106–114

```
105 Захват лямбды — [&]
107 Цикл — for (int r = start; r < end; ++r)
109   Цикл — for (int c = 0; c < resolution_HF; ++c)
111     Записывает в texture(r, c) значение scale * delta(r, c) + offset
```

<a id="sym-503326"></a>

## TextureModel::DirectSelection::__anonbf9c06a70202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 127 · function

```
TextureModel::DirectSelection::__anonbf9c06a70202(int start, int end)
```

Лямбда AST · строки 127–135

```
126 Захват лямбды — [&]
128 Цикл — for (int r = start; r < end; ++r)
130   Цикл — for (int c = 0; c < resolution_HF; ++c)
132     Записывает в texture(r, c) значение neutral(r, c) + delta(r, c)
```

<a id="sym-503327"></a>

## TextureModel::DirectSelection::__anonbf9c06a70302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 146 · function

```
TextureModel::DirectSelection::__anonbf9c06a70302(int start, int end)
```

Лямбда AST · строки 146–158

```
145 Захват лямбды — [&]
147 Цикл — for (int r = start; r < end; ++r)
149   Цикл — for (int c = 0; c < resolution_HF; ++c)
151     Объявляет — Eigen::Vector3f value = (texture(r, c).array()).min(1.0f).max(0.0f) * 255.0f;
152     Записывает в texture_BGRA(r, c)[0] значение static_cast<uint8_t>(value[2])
153     Записывает в texture_BGRA(r, c)[1] значение static_cast<uint8_t>(value[1])
154     Записывает в texture_BGRA(r, c)[2] значение static_cast<uint8_t>(value[0])
155     Записывает в texture_BGRA(r, c)[3] значение static_cast<uint8_t>(255)
```

<a id="sym-503328"></a>

## TextureModel::SynthesizeAlbedoAnimatedDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 167 · function

```
bool TextureModel::SynthesizeAlbedoAnimatedDelta(Eigen::Vector4<uint8_t> * const out_data,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

AST · строки 167–239

```
173 Если (params.texture_type != TextureType::ALBEDO || params.map_id == 0 || !params.animated_delta)
174   Возвращает false
176 Объявляет — const int HF_i = params.HF_index;
179 Объявляет — const float v_ui_0 = params.v_ui[0];
180 Объявляет — const float v_ui_chr_0 = m_characterParams[HF_i].v_ui_chr_0;
181 Объявляет — const float gain_LF = detail::InterpolatePiecewise(m_characterParams[HF_i].gain_LF, v_ui_0, v_ui_chr_0, 1.0f);
182 Объявляет — const float gain_HF = detail::InterpolatePiecewise(m_characterParams[HF_i].gain_HF, v_ui_0, v_ui_chr_0, 1.0f);
185 Объявляет — Model_Data deltaDataLF = modelDataProvider.load(params.texture_type, Frequency::LF, params.map_id, HF_i);
186 Объявляет — Model_Data deltaDataHF = modelDataProvider.load(params.texture_type, Frequency::HF, params.map_id, HF_i);
189 Объявляет — const int resolution_HF = deltaDataHF.cols();
190 Вызывает CARBON_ASSERT(resolution_HF == params.resolution, "Incorrect model resolution")
193 Объявляет — const auto range_LF = m_characterParams[HF_i].GetLFColourRange(params.map_id);
194 Объявляет — const auto range_HF = m_characterParams[HF_i].GetHFColourRange(resolution_HF, params.map_id);
195 Объявляет — ImageType deltaLF = detail::ModelDataToImageType(deltaDataLF, range_LF, task_thread_pool);
196 Объявляет — ImageType deltaHF = detail::ModelDataToImageType(deltaDataHF, range_HF, task_thread_pool);
199 Объявляет — ImageType texture;
200 Вызывает texture.resize(resolution_HF, resolution_HF)
201 Записывает в deltaLF значение detail::ResizeImage(deltaLF, resolution_HF, Vector3::Zero(), task_thread_pool)
202 Объявляет — auto animated_synthesis = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { texture(r, c) = gain_LF * deltaLF(r, c) + gain_HF * deltaHF(r, c); } } };
212 Если (task_thread_pool)
213   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, animated_synthesis)
214 Иначе
215   Вызывает animated_synthesis(0, resolution_HF)
218 Объявляет — Eigen::Map<Eigen::Matrix<Eigen::Vector4<uint8_t>, -1, -1, Eigen::RowMajor>> texture_BGRA(out_data, resolution_HF, resolution_HF);
219 Объявляет — auto finalize_synthesis = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { Eigen::Vector3f value = (texture(r, c).array() * 2.0f + 0.5f).min(1.0f).max(0.0f) * 255.0f; texture_BGRA(r, c)[0] = static_cast<uint8_t>(value[2]); texture_BGRA(r, c)[1] = static_cast<uint8_t>(value[1]); texture_BGRA(r, c)[2] = static_cast<uint8_t>(value[0]); texture_BGRA(r, c)[3] = static_cast<uint8_t>(255); } } };
233 Если (task_thread_pool)
234   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, finalize_synthesis)
235 Иначе
236   Вызывает finalize_synthesis(0, resolution_HF)
238 Возвращает true
```

<a id="sym-503329"></a>

## TextureModel::SynthesizeAlbedoAnimatedDelta::__anonbf9c06a70402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 203 · function

```
TextureModel::SynthesizeAlbedoAnimatedDelta::__anonbf9c06a70402(int start, int end)
```

Лямбда AST · строки 203–211

```
202 Захват лямбды — [&]
204 Цикл — for (int r = start; r < end; ++r)
206   Цикл — for (int c = 0; c < resolution_HF; ++c)
208     Записывает в texture(r, c) значение gain_LF * deltaLF(r, c) + gain_HF * deltaHF(r, c)
```

<a id="sym-503330"></a>

## TextureModel::SynthesizeAlbedoAnimatedDelta::__anonbf9c06a70502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 220 · function

```
TextureModel::SynthesizeAlbedoAnimatedDelta::__anonbf9c06a70502(int start, int end)
```

Лямбда AST · строки 220–232

```
219 Захват лямбды — [&]
221 Цикл — for (int r = start; r < end; ++r)
223   Цикл — for (int c = 0; c < resolution_HF; ++c)
225     Объявляет — Eigen::Vector3f value = (texture(r, c).array() * 2.0f + 0.5f).min(1.0f).max(0.0f) * 255.0f;
226     Записывает в texture_BGRA(r, c)[0] значение static_cast<uint8_t>(value[2])
227     Записывает в texture_BGRA(r, c)[1] значение static_cast<uint8_t>(value[1])
228     Записывает в texture_BGRA(r, c)[2] значение static_cast<uint8_t>(value[0])
229     Записывает в texture_BGRA(r, c)[3] значение static_cast<uint8_t>(255)
```

<a id="sym-503331"></a>

## TextureModel::SynthesizeAlbedo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 241 · function

```
bool TextureModel::SynthesizeAlbedo(Eigen::Vector4<uint8_t> * const out_data,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

AST с фрагментами · строки 241–420

```
247 Если (params.texture_type != TextureType::ALBEDO)
248   Возвращает false
250 Объявляет — const float v_ui_0 = params.v_ui[0];
251 Объявляет — const int HF_i = params.HF_index;
253 Объявляет — const float v_ui_chr_0 = m_characterParams[HF_i].v_ui_chr_0;
254 Объявляет — const float gain_LF = detail::InterpolatePiecewise(m_characterParams[HF_i].gain_LF, v_ui_0, v_ui_chr_0, 1.0f);
255 Объявляет — const float gain_HF = detail::InterpolatePiecewise(m_characterParams[HF_i].gain_HF, v_ui_0, v_ui_chr_0, 1.0f);
256 Объявляет — const float redness_HF = detail::InterpolatePiecewise(m_characterParams[HF_i].redness_HF, v_ui_0, v_ui_chr_0, 0.0f);
257 Объявляет — const float saturation_HF = detail::InterpolatePiecewise(m_characterParams[HF_i].saturation_HF, v_ui_0, v_ui_chr_0, 1.0f);
258 Объявляет — const float yellowness_LF = detail::InterpolatePiecewise(m_characterParams[HF_i].yellowness_LF, v_ui_0, v_ui_chr_0, 0.0f);
261 Объявляет — Model_Data modelData = modelDataProvider.load(params.texture_type, Frequency::HF, params.map_id, HF_i);
262 Объявляет — Model_Data modelDataLF = modelDataProvider.load(params.texture_type, Frequency::LF, params.map_id, HF_i);
263 Объявляет — Model_Data neutralModelData = modelData;
264 Объявляет — Model_Data neutralModelDataLF = modelDataLF;
265 Если (params.map_id > 0)
267   Записывает в neutralModelData значение modelDataProvider.load(params.texture_type, Frequency::HF, /*map_i=*/0, HF_i)
268   Записывает в neutralModelDataLF значение modelDataProvider.load(params.texture_type, Frequency::LF, /*map_i=*/0, HF_i)
272 Объявляет — ImageType LF;
273 Объявляет — ImageType LF_complement;
274 Объявляет — ImageType LF_texture;
275 Объявляет — ImageType texture;
276 Объявляет — ImageType HF_neutral;
277 Объявляет — ImageType LF_delta;
278 Объявляет — ImageType HF_delta;
279 Объявляет — ImageType LF_delta_upscaled;
282 Объявляет — const Vector2 v = VuiToV(params.v_ui);
283 Объявляет — const int resolution_HF = neutralModelData.cols();
284 Объявляет — const int resolution_LF = neutralModelDataLF.cols();
286 Вызывает CARBON_ASSERT(resolution_HF == params.resolution, "Incorrect model resolution")
289 Записывает в LF значение m_slModel.synthesize_neutral_LF(v, yellowness_LF)
290 Объявляет — const auto range_LF_complement = m_characterParams.at(params.HF_index).GetLFColourRange(/*map_id=*/0);
291 Записывает в LF_complement значение detail::ModelDataToImageType(neutralModelDataLF, range_LF_complement, task_thread_pool)
293 Вызывает LF_texture.resize(resolution_LF, resolution_LF)
294 Объявляет — auto LF_synthesis = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_LF; ++c) { LF_texture(r, c) = LF(r, c) + gain_LF * LF_complement(r, c); } } };
304 Если (task_thread_pool)
305   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_LF, LF_synthesis)
306 Иначе
307   Вызывает LF_synthesis(0, resolution_LF)
310 Объявляет — Vector3 offset = Vector3::Zero();
311 Если (params.texture_type == TextureType::ALBEDO)
313   Записывает в offset значение m_slModel.skin_tone(v)
317 Записывает в texture значение detail::ResizeImage(LF_texture, resolution_HF, offset, task_thread_pool)
320 Объявляет — const auto range_HF_neutral = m_characterParams.at(params.HF_index).GetHFColourRange(resolution_HF, /*map_id=*/0);
321 Записывает в HF_neutral значение detail::ModelDataToImageType(neutralModelData, range_HF_neutral, task_thread_pool)
324 Вызывает GradeHF(HF_neutral, redness_HF, saturation_HF, task_thread_pool)
327 Объявляет — auto neutral_synthesis = [&](int start, int end) { const int size = 3 * (int)texture.cols(); Eigen::Map<Eigen::VectorXf> texture_flattened((float*)texture.data(), texture.size() * 3); Eigen::Map<const Eigen::VectorXf> HF_neutral_flattened((const float*)HF_neutral.data(), HF_neutral.size() * 3); texture_flattened.segment(start * size, (end - start) * size) += gain_HF * HF_neutral_flattened.segment(start * size, (end - start) * size); };
334 Если (task_thread_pool)
335   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, neutral_synthesis, 8)
336 Иначе
337   Вызывает neutral_synthesis(0, resolution_HF)
340 Если (params.map_id > 0)
343   Объявляет — const auto range_LF_delta = m_characterParams.at(params.HF_index).GetLFColourRange(params.map_id);
344   Записывает в LF_delta значение detail::ModelDataToImageType(modelDataLF, range_LF_delta, task_thread_pool)
345   Записывает в LF_delta значение detail::ResizeImage(LF_delta, resolution_HF, Vector3::Zero(), task_thread_pool)
348   Объявляет — const auto range_HF_delta = m_characterParams.at(params.HF_index).GetHFColourRange(resolution_HF, params.map_id);
349   Записывает в HF_delta значение detail::ModelDataToImageType(modelData, range_HF_delta, task_thread_pool)
352   Объявляет — auto animated_synthesis = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution_HF; ++c) { texture(r, c) += gain_LF * LF_delta(r, c) + gain_HF * HF_delta(r, c); } } };
362   Если (task_thread_pool)
363     Вызывает task_thread_pool->AddTaskRangeAndWait(resolution_HF, animated_synthesis)
364   Иначе
365     Вызывает animated_synthesis(0, resolution_HF)
369 Объявляет — Eigen::Map<Eigen::Matrix<Eigen::Vector4<uint8_t>, -1, -1, Eigen::RowMajor>> texture_BGRA(out_data, params.resolution, params.resolution);
370 Объявляет — auto finalize_synthesis = [&](int start, int end) { #ifdef TS_SSE_SUPPORT_TS_MODEL if ((texture.cols() % 4) == 0) { std::uint8_t* outPtr = (std::uint8_t*)(texture_BGRA.data() + start * texture_BGRA.cols()); const __m128* inPtr = (const __m128*)(texture.data() + start * texture.cols()); int outArray[12]; int pixelsToProcess = (int)texture_BGRA.cols() * (end - start); for (int i = 0; i < pixelsToProcess / 4; ++i) { for (int k = 0; k < 3; ++k) { __m128 result = _mm_min_ps(inPtr[3 * i + k], _mm_set1_ps(1.0f)); result = _mm_max_ps(result, _mm_setzero_ps()); result = _mm_mul_ps(result, _mm_set1_ps(255.0f)); __m128i out = _mm_cvttps_epi32(result); _mm_store_si128((__m128i*)(outArray + k * 4), out); } for (int j = 0; j < 4; ++j) { outPtr[4 * (4 * i + j) + 2] = (std::uint8_t)outArray[3 * j + 0]; outPtr[4 * (4 * i + j) + 1] = (std::uint8_t)outArray[3 * j + 1]; outPtr[4 * (4 * i + j) + 0] = (std::uint8_t)outArray[3 * j + 2]; outPtr[4 * (4 * i + j) + 3] = 255; } } } else #endif // TS_SSE_SUPPORT_TS_MODEL { for (int r = start; r < end; ++r) { for (int c = 0; c < params.resolution; ++c) { Eigen::Vector3f value = (texture(r, c).array()).min(1.0f).max(0.0f) * 255.0f; texture_BGRA(r, c)[0] = static_cast<uint8_t>(value[2]); texture_BGRA(r, c)[1] = static_cast<uint8_t>(value[1]); texture_BGRA(r, c)[2] = static_cast<uint8_t>(value[0]); texture_BGRA(r, c)[3] = static_cast<uint8_t>(255); } } } };
414 Если (task_thread_pool)
415   Вызывает task_thread_pool->AddTaskRangeAndWait(params.resolution, finalize_synthesis)
416 Иначе
417   Вызывает finalize_synthesis(0, params.resolution)
419 Возвращает true
```

<a id="sym-503332"></a>

## TextureModel::SynthesizeAlbedo::__anonbf9c06a70602

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 295 · function

```
TextureModel::SynthesizeAlbedo::__anonbf9c06a70602(int start, int end)
```

Лямбда AST · строки 295–303

```
294 Захват лямбды — [&]
296 Цикл — for (int r = start; r < end; ++r)
298   Цикл — for (int c = 0; c < resolution_LF; ++c)
300     Записывает в LF_texture(r, c) значение LF(r, c) + gain_LF * LF_complement(r, c)
```

<a id="sym-503333"></a>

## TextureModel::SynthesizeAlbedo::__anonbf9c06a70702

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 328 · function

```
TextureModel::SynthesizeAlbedo::__anonbf9c06a70702(int start, int end)
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [&]
329 Объявляет — const int size = 3 * (int)texture.cols();
330 Объявляет — Eigen::Map<Eigen::VectorXf> texture_flattened((float*)texture.data(), texture.size() * 3);
331 Объявляет — Eigen::Map<const Eigen::VectorXf> HF_neutral_flattened((const float*)HF_neutral.data(), HF_neutral.size() * 3);
332 Обновляет texture_flattened.segment(start * size, (end - start) * size) операцией += с gain_HF * HF_neutral_flattened.segment(start * size, (end - start) * size)
```

<a id="sym-503334"></a>

## TextureModel::SynthesizeAlbedo::__anonbf9c06a70802

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 353 · function

```
TextureModel::SynthesizeAlbedo::__anonbf9c06a70802(int start, int end)
```

Лямбда AST · строки 353–361

```
352 Захват лямбды — [&]
354 Цикл — for (int r = start; r < end; ++r)
356   Цикл — for (int c = 0; c < resolution_HF; ++c)
358     Обновляет texture(r, c) операцией += с gain_LF * LF_delta(r, c) + gain_HF * HF_delta(r, c)
```

<a id="sym-503335"></a>

## TextureModel::SynthesizeAlbedo::__anonbf9c06a70902

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 371 · function

```
TextureModel::SynthesizeAlbedo::__anonbf9c06a70902(int start, int end)
```

Лямбда AST с фрагментами · строки 371–413

```
370 Захват лямбды — [&]
372 Ветка препроцессора — #ifdef TS_SSE_SUPPORT_TS_MODEL
373   Если ((texture.cols() % 4) == 0)
375     Объявляет — std::uint8_t* outPtr = (std::uint8_t*)(texture_BGRA.data() + start * texture_BGRA.cols());
376     Объявляет — const __m128* inPtr = (const __m128*)(texture.data() + start * texture.cols());
377     Объявляет — int outArray[12];
378     Объявляет — int pixelsToProcess = (int)texture_BGRA.cols() * (end - start);
379     Цикл — for (int i = 0; i < pixelsToProcess / 4; ++i)
381       Цикл — for (int k = 0; k < 3; ++k)
383         Объявляет — __m128 result = _mm_min_ps(inPtr[3 * i + k], _mm_set1_ps(1.0f));
384         Записывает в result значение _mm_max_ps(result, _mm_setzero_ps())
385         Записывает в result значение _mm_mul_ps(result, _mm_set1_ps(255.0f))
386         Объявляет — __m128i out = _mm_cvttps_epi32(result);
387         Вызывает _mm_store_si128((__m128i*)(outArray + k * 4), out)
389       Цикл — for (int j = 0; j < 4; ++j)
391         Записывает в outPtr[4 * (4 * i + j) + 2] значение (std::uint8_t)outArray[3 * j + 0]
392         Записывает в outPtr[4 * (4 * i + j) + 1] значение (std::uint8_t)outArray[3 * j + 1]
393         Записывает в outPtr[4 * (4 * i + j) + 0] значение (std::uint8_t)outArray[3 * j + 2]
394         Записывает в outPtr[4 * (4 * i + j) + 3] значение 255
398   Фрагмент с неоднозначным синтаксисом — else
401 Цикл — for (int r = start; r < end; ++r)
403   Цикл — for (int c = 0; c < params.resolution; ++c)
405     Объявляет — Eigen::Vector3f value = (texture(r, c).array()).min(1.0f).max(0.0f) * 255.0f;
406     Записывает в texture_BGRA(r, c)[0] значение static_cast<uint8_t>(value[2])
407     Записывает в texture_BGRA(r, c)[1] значение static_cast<uint8_t>(value[1])
408     Записывает в texture_BGRA(r, c)[2] значение static_cast<uint8_t>(value[0])
409     Записывает в texture_BGRA(r, c)[3] значение static_cast<uint8_t>(255)
```

<a id="sym-503336"></a>

## TextureModel::GetTexture

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 422 · function

```
bool TextureModel::GetTexture(Eigen::Vector4<uint8_t> * const out_data,const SynthesizeParams & params,IModel_Data_Provider & modelDataProvider,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

AST · строки 422–438

```
427 Если (params.HF_index < 0 || params.HF_index >= m_params.n_HF_index)
428   Возвращает false
429 Если (params.map_id < 0 || params.map_id >= m_params.n_textures_of_type_per_chr.at(params.texture_type))
430   Возвращает false
432 Если (params.texture_type != TextureType::ALBEDO)
433   Возвращает DirectSelection(out_data, params, modelDataProvider, task_thread_pool)
434 Иначе
434   Если (params.map_id > 0 && params.animated_delta)
435     Возвращает SynthesizeAlbedoAnimatedDelta(out_data, params, modelDataProvider, task_thread_pool)
436   Иначе
437     Возвращает SynthesizeAlbedo(out_data, params, modelDataProvider, task_thread_pool)
```

<a id="sym-503337"></a>

## TextureModel::VuiToV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 440 · function

```
TextureModel::Vector2 TextureModel::VuiToV(const Vector2 & v_ui) const
```

AST · строки 440–464

```
442 Вызывает CARBON_ASSERT(v_ui[0] >= 0.0f && v_ui[0] <= 1.0f, "v_ui values out of bounds")
443 Вызывает CARBON_ASSERT(v_ui[1] >= 0.0f && v_ui[1] <= 1.0f, "vui values out of bounds")
446 Объявляет — const Vector2 v_ui_transformed = ApplyAxisTransform(v_ui, m_params.v_ui_axis_transform);
448 Объявляет — const float v0_min = m_params.v0_range_min;
449 Объявляет — const float v0_max = m_params.v0_range_max;
452 Объявляет — const float v0 = v0_min + v_ui_transformed[0] * (v0_max - v0_min);
455 Объявляет — const auto map_length = m_v1Ranges.rows();
456 Объявляет — const int v0_i = int((map_length - 1.0) * v_ui_transformed[0]);
457 Объявляет — const float v1_min = m_v1Ranges(v0_i, 0);
458 Объявляет — const float v1_max = m_v1Ranges(v0_i, 1);
461 Объявляет — const float v1 = v1_min + v_ui_transformed[1] * (v1_max - v1_min);
463 Возвращает Vector2(v0, v1)
```

<a id="sym-503338"></a>

## TextureModel::VToVui

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 466 · function

```
TextureModel::Vector2 TextureModel::VToVui(const Vector2 & v) const
```

AST · строки 466–483

```
469 Объявляет — const float v0_min = m_params.v0_range_min;
470 Объявляет — const float v0_max = m_params.v0_range_max;
471 Объявляет — const float v_ui_0 = std::clamp((v(0) - v0_min) / (v0_max - v0_min), 0.0f, 1.0f);
474 Объявляет — const int n_points = static_cast<int>(m_v1Ranges.rows());
475 Объявляет — const int closest_v0_i = static_cast<int>((n_points - 1) * v_ui_0);
476 Объявляет — const float v1_min = m_v1Ranges(closest_v0_i, 0);
477 Объявляет — const float v1_max = m_v1Ranges(closest_v0_i, 1);
478 Объявляет — const float v_ui_1 = std::clamp((v(1) - v1_min) / (v1_max - v1_min), 0.0f, 1.0f);
481 Объявляет — const Vector2 v_ui = ApplyAxisTransform(Vector2(v_ui_0, v_ui_1), m_params.v_ui_axis_transform);
482 Возвращает v_ui
```

<a id="sym-503339"></a>

## TextureModel::ApplyAxisTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 485 · function

```
TextureModel::Vector2 TextureModel::ApplyAxisTransform(const Vector2 & v_ui,int vUiAxisTransform) const
```

AST · строки 485–510

```
487 Вызывает CARBON_ASSERT(v_ui[0] >= 0.0f && v_ui[0] <= 1.0f, "v_ui values out of bounds")
488 Вызывает CARBON_ASSERT(v_ui[1] >= 0.0f && v_ui[1] <= 1.0f, "v_ui values out of bounds")
490 Объявляет — Vector2 vuitransformed = v_ui;
491 Выбор ветви — switch (vUiAxisTransform)
493   Ветка 0
494     Выходит из ближайшего цикла или switch — break;
495   Ветка 1
496     Записывает в vuitransformed[0] значение 1.0f - vuitransformed[0]
497     Выходит из ближайшего цикла или switch — break;
498   Ветка 2
499     Записывает в vuitransformed[1] значение 1.0f - vuitransformed[1]
500     Выходит из ближайшего цикла или switch — break;
501   Ветка 3
502     Записывает в vuitransformed[0] значение 1.0f - vuitransformed[0]
503     Записывает в vuitransformed[1] значение 1.0f - vuitransformed[1]
504     Выходит из ближайшего цикла или switch — break;
505   Ветка default
506     Вызывает CARBON_CRITICAL("Invalid axis transform")
509 Возвращает vuitransformed
```

<a id="sym-503340"></a>

## TextureModel::BodyAlbedoGain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 512 · function

```
TextureModel::Vector3 TextureModel::BodyAlbedoGain(const Vector2 & vui) const
```

AST · строки 512–533

```
514 Объявляет — const float x = vui(0);
517 Объявляет — const float curve1_r = 111.976f * x * x - 141.994f * x + 57.0f;
518 Объявляет — const float curve1_g = 55.9888f * x * x - 69.9972f * x + 28.0f;
519 Объявляет — const float curve1_b = 39.992f * x * x - 49.998f * x + 20.0f;
520 Объявляет — Vector3 gain1 = Vector3(curve1_r, curve1_g, curve1_b);
523 Объявляет — const float curve2_r = 56.0f * x * x - 130.0f * x + 81.0f;
524 Операция — ;
525 Объявляет — const float curve2_g = 16.0f * x * x - 40.0f * x + 26.0f;
526 Объявляет — const float curve2_b = -8.0f * x * x + 6.0f * x + 4.0f;
527 Объявляет — Vector3 gain2 = Vector3(curve2_r, curve2_g, curve2_b);
529 Объявляет — Vector3 result;
530 Записывает в result значение x < 0.5 ? gain1 : gain2
532 Возвращает result
```

<a id="sym-503341"></a>

## TextureModel::GradeHF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 535 · function

```
void TextureModel::GradeHF(ImageType & HF,const float redness_HF,const float saturation_HF,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool) const
```

AST · строки 535–564

```
540 Объявляет — const int resolution = int(HF.cols());
541 Объявляет — const Scalar div3 = static_cast<Scalar>(1.0 / 3.0);
542 Объявляет — auto grade_hf = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int c = 0; c < resolution; ++c) { // Luminance (average-based) const Eigen::Vector3<Scalar> lum = Eigen::Vector3<Scalar>::Constant(HF(r, c).sum() * div3); // Saturation HF(r, c) = lum + (HF(r, c) - lum) * saturation_HF; // Redness HF(r, c) [0] *= (1.0f - redness_HF); } } };
560 Если (task_thread_pool)
561   Вызывает task_thread_pool->AddTaskRangeAndWait(resolution, grade_hf)
562 Иначе
563   Вызывает grade_hf(0, resolution)
```

<a id="sym-503342"></a>

## TextureModel::GradeHF::__anonbf9c06a70a02

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 543 · function

```
TextureModel::GradeHF::__anonbf9c06a70a02(int start, int end)
```

Лямбда AST · строки 543–559

```
542 Захват лямбды — [&]
544 Цикл — for (int r = start; r < end; ++r)
546   Цикл — for (int c = 0; c < resolution; ++c)
549     Объявляет — const Eigen::Vector3<Scalar> lum = Eigen::Vector3<Scalar>::Constant(HF(r, c).sum() * div3);
552     Записывает в HF(r, c) значение lum + (HF(r, c) - lum) * saturation_HF
555     Обновляет HF(r, c) [0] операцией *= с (1.0f - redness_HF)
```

<a id="sym-503343"></a>

## TextureModel::ProjectMigrationSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/texture_model.cpp, строка 566 · function

```
TextureModel::Vector2 TextureModel::ProjectMigrationSkinTone(const Vector3 & skin_tone,const int HF_i,IModel_Data_Provider & modelDataProvider) const
```

AST · строки 566–602

```
570 Объявляет — Vector2 v_proj_0 = m_slModel.ProjectSkinTone(skin_tone);
571 Объявляет — Vector2 v_ui_proj_0 = VToVui(v_proj_0);
574 Объявляет — const float v_ui_chr_0 = m_characterParams[HF_i].v_ui_chr_0;
575 Объявляет — const float gain_LF = detail::InterpolatePiecewise(m_characterParams[HF_i].gain_LF, v_ui_proj_0(0), v_ui_chr_0, 1.0f);
576 Объявляет — const float yellowness_LF = detail::InterpolatePiecewise(m_characterParams[HF_i].yellowness_LF, v_ui_proj_0(0), v_ui_chr_0, 0.0f);
579 Объявляет — ImageType LF = m_slModel.synthesize_neutral_LF(v_proj_0, yellowness_LF);
580 Объявляет — const int res = static_cast<int>(LF.cols());
581 Объявляет — const auto range_LF_complement = m_characterParams.at(HF_i).GetLFColourRange(/*map_id=*/0);
582 Объявляет — Model_Data LF_complement_data = modelDataProvider.load(TextureType::ALBEDO, Frequency::LF, /*map_id=*/0, HF_i);
583 Объявляет — ImageType LF_complement = detail::ModelDataToImageType(LF_complement_data, range_LF_complement, /*taskThreadPool=*/nullptr);
584 Объявляет — Vector3 offset = Vector3::Zero();
585 Цикл — for (int r = 0; r < res; ++r)
587   Цикл — for (int c = 0; c < res; ++c)
589     Объявляет — const Vector3 LF_image_px = LF(r, c) + gain_LF * LF_complement(r, c);
590     Обновляет offset операцией += с LF_image_px
593 Обновляет offset операцией /= с static_cast<float>(res * res)
596 Объявляет — const Vector3 target = skin_tone - offset;
599 Объявляет — const Vector2 v_proj_1 = m_slModel.ProjectSkinTone(target);
600 Объявляет — const Vector2 result = VToVui(v_proj_1);
601 Возвращает result
```

<a id="sym-503344"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::ts)
```

Границы Ctags · строки 6–25

```
10 Записывает в ts_version значение j["ts_version"].Get<std::string>()
11 Записывает в resolution_LF значение j["resolution_LF"].Get<int>()
12 Записывает в n_HF_index значение j["n_characters"].Get<int>()
13 Записывает в v_ui_axis_transform значение j["v_ui_axis_transform"].Get<int>()
16 Объявляет — std::map<std::string, int> temp_texture_type_str = j["n_textures_of_type_per_chr"].Get<std::map<std::string, int>>();
17 Перебор — for (auto ntextures_of_type : temp_texture_type_str)
19   Вызывает n_textures_of_type_per_chr.emplace(TextureModelParams::TextureStrToTextureType(ntextures_of_type.first), ntextures_of_type.second)
22 Объявляет — std::vector<std::string> v0_range_str = j["v0_range"].Get<std::vector<std::string>>();
23 Записывает в v0_range_min значение std::stof(v0_range_str[0])
24 Записывает в v0_range_max значение std::stof(v0_range_str[1])
```

<a id="sym-503345"></a>

## TextureModelParams::TextureTypeToStr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 27 · function

```
const char * TextureModelParams::TextureTypeToStr(TextureType texture_type)
```

AST · строки 27–33

```
30 Объявляет — constexpr const char* texture_type_str_map[] = { "albedo", "normal", "cavity" };
32 Возвращает texture_type_str_map[static_cast<uint8_t>(texture_type)]
```

<a id="sym-503346"></a>

## TextureModelParams::FrequencyToStr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 35 · function

```
const char * TextureModelParams::FrequencyToStr(Frequency frequency)
```

AST · строки 35–41

```
38 Объявляет — constexpr const char* frequency_str_map[] = { "LF", "HF" };
40 Возвращает frequency_str_map[static_cast<uint8_t>(frequency)]
```

<a id="sym-503347"></a>

## TextureModelParams::TextureStrToTextureType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 43 · function

```
TextureType TextureModelParams::TextureStrToTextureType(const std::string & texture_str)
```

AST · строки 43–54

```
45 Если (texture_str == "albedo")
46   Возвращает TextureType::ALBEDO
47 Если (texture_str == "normal")
48   Возвращает TextureType::NORMAL
49 Если (texture_str == "cavity")
50   Возвращает TextureType::CAVITY
52 Вызывает LOG_ERROR("Unknown texture type")
53 Возвращает TextureType::ALBEDO
```

<a id="sym-503348"></a>

## CharacterParams::CharacterParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 56 · function

```
CharacterParams::CharacterParams(const JsonElement & j)
```

AST · строки 56–95

```
58 Записывает в gain_LF значение { j["gain_LF"][0].Get<float>(), j["gain_LF"][1].Get<float>() }
59 Записывает в gain_HF значение { j["gain_HF"][0].Get<float>(), j["gain_HF"][1].Get<float>() }
60 Записывает в redness_HF значение { j["redness_HF"][0].Get<float>(), j["redness_HF"][1].Get<float>() }
61 Записывает в saturation_HF значение { j["saturation_HF"][0].Get<float>(), j["saturation_HF"][1].Get<float>() }
62 Записывает в yellowness_LF значение { j["yellowness_LF"][0].Get<float>(), j["yellowness_LF"][1].Get<float>() }
63 Записывает в v_ui_chr_0 значение j["v_ui_chr_0"].Get<float>()
66 Цикл — for (int range_i = 0; range_i < 4; ++range_i)
68   Цикл — for (int i = 0; i < 2; ++i)
70     Цикл — for (int k = 0; k < 3; ++k)
72       Объявляет — const auto ranges = j["colour_ranges"]["LF"].Get<std::vector<std::vector<float>>>();
73       Записывает в colour_ranges_LF[range_i][i](k) значение ranges[range_i][3 * i + k]
79 Объявляет — const auto& HF_map = j["colour_ranges"]["HF"].Map();
80 Перебор — for (const auto& [res_str, res_HF_ranges] : HF_map)
82   Объявляет — std::array<std::array<Eigen::Vector3f, 2>, 4> HF_range;
83   Цикл — for (int range_i = 0; range_i < 4; ++range_i)
85     Цикл — for (int i = 0; i < 2; ++i)
87       Цикл — for (int k = 0; k < 3; ++k)
89         Объявляет — HF_range[range_i][i](k) = res_HF_ranges.Get<std::vector<std::vector<float>>>()[range_i][3 * i + k];
93   Записывает в colour_ranges_HF[std::stoi(res_str)] значение HF_range
```

<a id="sym-503349"></a>

## CharacterParams::GetLFColourRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 97 · function

```
std::pair<Eigen::Vector3f,Eigen::Vector3f> CharacterParams::GetLFColourRange(const int map_i) const
```

AST · строки 97–102

```
99 Объявляет — const Eigen::Vector3f minima = colour_ranges_LF[map_i][0];
100 Объявляет — const Eigen::Vector3f maxima = colour_ranges_LF[map_i][1];
101 Возвращает std::pair{minima, maxima}
```

<a id="sym-503350"></a>

## CharacterParams::GetHFColourRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_types.cpp, строка 104 · function

```
std::pair<Eigen::Vector3f,Eigen::Vector3f> CharacterParams::GetHFColourRange(const int res,const int map_i) const
```

AST · строки 104–109

```
106 Объявляет — const Eigen::Vector3f minima = colour_ranges_HF.at(res)[map_i][0];
107 Объявляет — const Eigen::Vector3f maxima = colour_ranges_HF.at(res)[map_i][1];
108 Возвращает std::pair{minima, maxima}
```

<a id="sym-503351"></a>

## detail::ResizeImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 17 · function

```
ImageType detail::ResizeImage(const ImageType & image,const int new_size,const Eigen::Vector3f & offset,TaskThreadPool * threadPool)
```

AST · строки 17–24

```
19 Если (image.cols() == new_size && offset == Eigen::Vector3f::Zero())
21   Возвращает image
23 Возвращает ResizeImageCubic3f(image, new_size, new_size, offset, threadPool)
```

<a id="sym-503352"></a>

## detail::ModelDataToImageType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 26 · function

```
ImageType detail::ModelDataToImageType(const Model_Data & model_data,const std::pair<Eigen::Vector3f,Eigen::Vector3f> & range,TITAN_NAMESPACE::TaskThreadPool * task_thread_pool)
```

AST · строки 26–35

```
30 Вызывает CARBON_ASSERT(model_data.word_size() == 1 || model_data.word_size() == 2, "Incorrect word size")
31 Если (model_data.word_size() == 1)
32   Возвращает detail::UintToFp<uint8_t>(model_data.data<uint8_t>(), model_data.cols(), range, task_thread_pool)
33 Иначе
34   Возвращает detail::UintToFp<uint16_t>(model_data.data<uint8_t>(), model_data.cols(), range, task_thread_pool)
```

<a id="sym-503353"></a>

## detail::HasFourTextureColourRangesFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 37 · function

```
bool detail::HasFourTextureColourRangesFormat(const JsonElement & four_textures_ranges_json)
```

AST · строки 37–48

```
39 Если (!four_textures_ranges_json.IsArray())
39   Возвращает false
40 Если (four_textures_ranges_json.Array().size() != 4)
40   Возвращает false
41 Цикл — for (int i = 0; i < 4; ++i )
43   Объявляет — const auto& texture_ranges_json = four_textures_ranges_json[i];
44   Если (!texture_ranges_json.IsArray())
44     Возвращает false
45   Если (texture_ranges_json.Array().size() != 6)
45     Возвращает false
47 Возвращает true
```

<a id="sym-503354"></a>

## detail::HasTextureModelParamsFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 50 · function

```
bool detail::HasTextureModelParamsFormat(const JsonElement & model_json)
```

AST · строки 50–63

```
52 Если (!model_json.IsObject())
52   Возвращает false
55 Объявляет — const auto& model_map = model_json.Map();
56 Объявляет — const std::vector<std::string> required_keys {"ts_version", "resolution_LF", "n_characters", "n_textures_of_type_per_chr", "v_ui_axis_transform", "v0_range"};
57 Перебор — for (const std::string& key : required_keys)
59   Если (model_map.find(key) == model_map.end())
59     Возвращает false
62 Возвращает true
```

<a id="sym-503355"></a>

## detail::HasCharacterParamsFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 65 · function

```
bool detail::HasCharacterParamsFormat(const JsonElement & chr_json)
```

AST · строки 65–99

```
68 Если (!chr_json.IsObject())
68   Возвращает false
69 Объявляет — const auto& chr_map = chr_json.Map();
70 Объявляет — const std::vector<std::string> chr_required_keys {"gain_LF", "gain_HF", "yellowness_LF", "redness_HF", "saturation_HF", "v_ui_chr_0", "colour_ranges"};
71 Перебор — for (const std::string& key : chr_required_keys)
73   Если (chr_map.find(key) == chr_map.end())
73     Возвращает false
77 Объявляет — const auto& ranges_json = chr_json["colour_ranges"];
78 Если (!ranges_json.IsObject())
78   Возвращает false
79 Объявляет — const auto& ranges_map = ranges_json.Map();
80 Объявляет — const std::vector<std::string> ranges_required_keys {"LF", "HF"};
81 Перебор — for (const std::string& key : ranges_required_keys)
83   Если (ranges_map.find(key) == ranges_map.end())
83     Возвращает false
87 Объявляет — const auto& LF_json = ranges_json["LF"];
88 Если (!HasFourTextureColourRangesFormat(LF_json))
88   Возвращает false
91 Объявляет — const auto& HF_json = ranges_json["HF"];
92 Если (!HF_json.IsObject())
92   Возвращает false
93 Перебор — for (const auto& [_unused_, HF_res_json] : HF_json.Map())
95   Если (!HasFourTextureColourRangesFormat(HF_res_json))
95     Возвращает false
98 Возвращает true
```

<a id="sym-503356"></a>

## detail::LoadTSParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 101 · function

```
bool detail::LoadTSParams(const JsonElement & ts_params_json,TextureModelParams & model_params,std::vector<CharacterParams> & characters_params)
```

AST · строки 101–135

```
105 Если (!ts_params_json.IsObject())
105   Возвращает false
106 Объявляет — const auto& ts_params_map = ts_params_json.Map();
107 Если (ts_params_map.find("model") == ts_params_map.end())
107   Возвращает false
108 Если (ts_params_map.find("characters") == ts_params_map.end())
108   Возвращает false
111 Объявляет — const JsonElement& model_json = ts_params_json["model"];
112 Если (!HasTextureModelParamsFormat(model_json))
112   Возвращает false
113 Записывает в model_params значение TextureModelParams(model_json)
114 Объявляет — const int n_characters = model_params.n_HF_index;
117 Объявляет — const JsonElement& characters_json = ts_params_json["characters"];
118 Если (!characters_json.IsObject())
118   Возвращает false
119 Объявляет — const auto& characters_map = characters_json.Map();
121 Вызывает characters_params.clear()
122 Вызывает characters_params.reserve(n_characters)
123 Цикл — for (int chr_i = 0; chr_i < n_characters; ++chr_i)
125   Объявляет — const std::string chr_str = "chr_" + zfill(std::to_string(chr_i + 1), 4);
128   Если (characters_map.find(chr_str) == characters_map.end())
128     Возвращает false
130   Объявляет — const JsonElement& chr_json = characters_json[chr_str];
131   Если (!HasCharacterParamsFormat(chr_json))
131     Возвращает false
132   Вызывает characters_params.push_back(CharacterParams(chr_json))
134 Возвращает true
```

<a id="sym-503357"></a>

## detail::Interpolate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 137 · function

```
float detail::Interpolate(const std::array<float,2> & extremes,const float x)
```

AST · строки 137–140

```
139 Возвращает (1.0f - x) * extremes[0] + x * extremes[1]
```

<a id="sym-503358"></a>

## detail::InterpolatePiecewise

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 142 · function

```
float detail::InterpolatePiecewise(const std::array<float,2> & extremes,const float x,const float v_ui_chr_0,const float param_baseline)
```

AST · строки 142–168

```
144 Если (AreFloatsEqual(x, v_ui_chr_0))
146   Возвращает param_baseline
148 Иначе
148   Если (AreFloatsEqual(x, 0.0f))
150     Возвращает extremes[0]
152   Иначе
152     Если (AreFloatsEqual(x, 1.0f))
154       Возвращает extremes[1]
156     Иначе
156       Если (x < v_ui_chr_0)
158         Объявляет — const std::array<float, 2> _extremes {extremes[0], param_baseline};
159         Объявляет — const float _x = x / v_ui_chr_0;
160         Возвращает Interpolate(_extremes, _x)
162       Иначе
164         Объявляет — const std::array<float, 2> _extremes {param_baseline, extremes[1]};
165         Объявляет — const float _x = (x - v_ui_chr_0) / (1.0f - v_ui_chr_0);
166         Возвращает Interpolate(_extremes, _x)
```

<a id="sym-503359"></a>

## detail::zfill

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 170 · function

```
std::string detail::zfill(const std::string & input,size_t width)
```

AST · строки 170–176

```
172 Если (input.length() >= width)
173   Возвращает input
175 Возвращает std::string(width - input.length(), '0') + input
```

<a id="sym-503360"></a>

## detail::AreFloatsEqual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/texture_synthesis/src/ts_utils.cpp, строка 178 · function

```
bool detail::AreFloatsEqual(const float a,const float b)
```

AST · строки 178–180

```
179 Возвращает std::fabs(a - b) < std::numeric_limits<float>::epsilon()
```

<a id="sym-503361"></a>

## UEvaluateRig::SetRigDNAFromAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/EvaluateRig.h, строка 37 · function

```
bool UEvaluateRig::SetRigDNAFromAsset(UDNA * InDNA)
```

Возвращает результат EvaluateRig.SetRigDNA с аргументами InDNA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает EvaluateRig.SetRigDNA(InDNA)
```

<a id="sym-503362"></a>

## UEvaluateRig::SetRigDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/EvaluateRig.h, строка 45 · function

```
bool UEvaluateRig::SetRigDNA(UDNAAsset * InDNAAsset)
```

AST с фрагментами · строки 45–50

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EvaluateRig.SetRigDNA(InDNAAsset);
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-503363"></a>

## UEvaluateRig::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/EvaluateRig.h, строка 54 · function

```
void UEvaluateRig::EvaluateRawControls(const TMap<FString,float> & InControls,const TArray<int> & InMeshIndices,int32 InLod,TArray<FArrayOfVertices> & OutMeshVertices,bool & bOutSuccess) const
```

AST · строки 54–66

```
56 Объявляет — TArray<TArray<FVector>> MeshVertices;
57 Записывает в bOutSuccess значение EvaluateRig.EvaluateRawControls(InControls, InMeshIndices, InLod, MeshVertices)
58 Если (bOutSuccess)
60   Вызывает OutMeshVertices.SetNum(MeshVertices.Num())
61   Цикл — for (int32 I = 0; I < MeshVertices.Num(); ++I)
63     Записывает в OutMeshVertices[I].Vertices значение MoveTemp(MeshVertices[I])
```

<a id="sym-503364"></a>

## dna::FReader::FReader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 17 · function

```
dna::FReader::FReader(UDNAAsset * DNAAsset)
```

AST · строки 17–20

```
19 Записывает в DNAReader значение DNAAsset->GetDNAReader()->Unwrap()
```

<a id="sym-503365"></a>

## dna::FReader::getVertexPositionCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 25 · function

```
std::uint32_t dna::FReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexPositionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает DNAReader->getVertexPositionCount(meshIndex)
```

<a id="sym-503366"></a>

## dna::FReader::getVertexPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 26 · function

```
Position dna::FReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат DNAReader->getVertexPosition с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает DNAReader->getVertexPosition(meshIndex, vertexIndex)
```

<a id="sym-503367"></a>

## dna::FReader::getVertexPositionXs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 27 · function

```
ConstArrayView<float> dna::FReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexPositionXs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает DNAReader->getVertexPositionXs(meshIndex)
```

<a id="sym-503368"></a>

## dna::FReader::getVertexPositionYs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 28 · function

```
ConstArrayView<float> dna::FReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexPositionYs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает DNAReader->getVertexPositionYs(meshIndex)
```

<a id="sym-503369"></a>

## dna::FReader::getVertexPositionZs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 29 · function

```
ConstArrayView<float> dna::FReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexPositionZs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает DNAReader->getVertexPositionZs(meshIndex)
```

<a id="sym-503370"></a>

## dna::FReader::getVertexTextureCoordinateCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 30 · function

```
std::uint32_t dna::FReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexTextureCoordinateCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает DNAReader->getVertexTextureCoordinateCount(meshIndex)
```

<a id="sym-503371"></a>

## dna::FReader::getVertexTextureCoordinate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 31 · function

```
TextureCoordinate dna::FReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

Возвращает результат DNAReader->getVertexTextureCoordinate с аргументами meshIndex, textureCoordinateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает DNAReader->getVertexTextureCoordinate(meshIndex, textureCoordinateIndex)
```

<a id="sym-503372"></a>

## dna::FReader::getVertexTextureCoordinateUs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 32 · function

```
ConstArrayView<float> dna::FReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexTextureCoordinateUs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает DNAReader->getVertexTextureCoordinateUs(meshIndex)
```

<a id="sym-503373"></a>

## dna::FReader::getVertexTextureCoordinateVs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 33 · function

```
ConstArrayView<float> dna::FReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexTextureCoordinateVs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает DNAReader->getVertexTextureCoordinateVs(meshIndex)
```

<a id="sym-503374"></a>

## dna::FReader::getVertexNormalCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 34 · function

```
std::uint32_t dna::FReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexNormalCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает DNAReader->getVertexNormalCount(meshIndex)
```

<a id="sym-503375"></a>

## dna::FReader::getVertexNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 35 · function

```
Normal dna::FReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

Возвращает результат DNAReader->getVertexNormal с аргументами meshIndex, normalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает DNAReader->getVertexNormal(meshIndex, normalIndex)
```

<a id="sym-503376"></a>

## dna::FReader::getVertexNormalXs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 36 · function

```
ConstArrayView<float> dna::FReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexNormalXs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает DNAReader->getVertexNormalXs(meshIndex)
```

<a id="sym-503377"></a>

## dna::FReader::getVertexNormalYs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 37 · function

```
ConstArrayView<float> dna::FReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexNormalYs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает DNAReader->getVertexNormalYs(meshIndex)
```

<a id="sym-503378"></a>

## dna::FReader::getVertexNormalZs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 38 · function

```
ConstArrayView<float> dna::FReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexNormalZs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает DNAReader->getVertexNormalZs(meshIndex)
```

<a id="sym-503379"></a>

## dna::FReader::getVertexLayoutCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 39 · function

```
std::uint32_t dna::FReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexLayoutCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает DNAReader->getVertexLayoutCount(meshIndex)
```

<a id="sym-503380"></a>

## dna::FReader::getVertexLayout

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 40 · function

```
VertexLayout dna::FReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

Возвращает результат DNAReader->getVertexLayout с аргументами meshIndex, layoutIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает DNAReader->getVertexLayout(meshIndex, layoutIndex)
```

<a id="sym-503381"></a>

## dna::FReader::getVertexLayoutPositionIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 41 · function

```
ConstArrayView<std::uint32_t> dna::FReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexLayoutPositionIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает DNAReader->getVertexLayoutPositionIndices(meshIndex)
```

<a id="sym-503382"></a>

## dna::FReader::getVertexLayoutTextureCoordinateIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 42 · function

```
ConstArrayView<std::uint32_t> dna::FReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexLayoutTextureCoordinateIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает DNAReader->getVertexLayoutTextureCoordinateIndices(meshIndex)
```

<a id="sym-503383"></a>

## dna::FReader::getVertexLayoutNormalIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 43 · function

```
ConstArrayView<std::uint32_t> dna::FReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getVertexLayoutNormalIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает DNAReader->getVertexLayoutNormalIndices(meshIndex)
```

<a id="sym-503384"></a>

## dna::FReader::getFaceCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 44 · function

```
std::uint32_t dna::FReader::getFaceCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getFaceCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает DNAReader->getFaceCount(meshIndex)
```

<a id="sym-503385"></a>

## dna::FReader::getFaceVertexLayoutIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 45 · function

```
ConstArrayView<std::uint32_t> dna::FReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

Возвращает результат DNAReader->getFaceVertexLayoutIndices с аргументами meshIndex, faceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает DNAReader->getFaceVertexLayoutIndices(meshIndex, faceIndex)
```

<a id="sym-503386"></a>

## dna::FReader::getMaximumInfluencePerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 46 · function

```
std::uint16_t dna::FReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getMaximumInfluencePerVertex с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает DNAReader->getMaximumInfluencePerVertex(meshIndex)
```

<a id="sym-503387"></a>

## dna::FReader::getSkinWeightsCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 47 · function

```
std::uint32_t dna::FReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getSkinWeightsCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает DNAReader->getSkinWeightsCount(meshIndex)
```

<a id="sym-503388"></a>

## dna::FReader::getSkinWeightsValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 48 · function

```
ConstArrayView<float> dna::FReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат DNAReader->getSkinWeightsValues с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает DNAReader->getSkinWeightsValues(meshIndex, vertexIndex)
```

<a id="sym-503389"></a>

## dna::FReader::getSkinWeightsJointIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 49 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат DNAReader->getSkinWeightsJointIndices с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает DNAReader->getSkinWeightsJointIndices(meshIndex, vertexIndex)
```

<a id="sym-503390"></a>

## dna::FReader::getBlendShapeTargetCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 50 · function

```
std::uint16_t dna::FReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает DNAReader->getBlendShapeTargetCount(meshIndex)
```

<a id="sym-503391"></a>

## dna::FReader::getBlendShapeChannelIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 51 · function

```
std::uint16_t dna::FReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeChannelIndex с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает DNAReader->getBlendShapeChannelIndex(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503392"></a>

## dna::FReader::getBlendShapeTargetDeltaCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 52 · function

```
std::uint32_t dna::FReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetDeltaCount с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает DNAReader->getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503393"></a>

## dna::FReader::getBlendShapeTargetDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 53 · function

```
Delta dna::FReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetDelta с аргументами meshIndex, blendShapeTargetIndex, deltaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает DNAReader->getBlendShapeTargetDelta(meshIndex, blendShapeTargetIndex, deltaIndex)
```

<a id="sym-503394"></a>

## dna::FReader::getBlendShapeTargetDeltaXs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 54 · function

```
ConstArrayView<float> dna::FReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetDeltaXs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает DNAReader->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503395"></a>

## dna::FReader::getBlendShapeTargetDeltaYs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 55 · function

```
ConstArrayView<float> dna::FReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetDeltaYs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает DNAReader->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503396"></a>

## dna::FReader::getBlendShapeTargetDeltaZs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 56 · function

```
ConstArrayView<float> dna::FReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetDeltaZs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает DNAReader->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503397"></a>

## dna::FReader::getBlendShapeTargetVertexIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 57 · function

```
ConstArrayView<std::uint32_t> dna::FReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат DNAReader->getBlendShapeTargetVertexIndices с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает DNAReader->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex)
```

<a id="sym-503398"></a>

## dna::FReader::getGUIToRawInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 60 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getGUIToRawInputIndices() const
```

Возвращает результат DNAReader->getGUIToRawInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает DNAReader->getGUIToRawInputIndices()
```

<a id="sym-503399"></a>

## dna::FReader::getGUIToRawOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 61 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getGUIToRawOutputIndices() const
```

Возвращает результат DNAReader->getGUIToRawOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает DNAReader->getGUIToRawOutputIndices()
```

<a id="sym-503400"></a>

## dna::FReader::getGUIToRawFromValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 62 · function

```
ConstArrayView<float> dna::FReader::getGUIToRawFromValues() const
```

Возвращает результат DNAReader->getGUIToRawFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает DNAReader->getGUIToRawFromValues()
```

<a id="sym-503401"></a>

## dna::FReader::getGUIToRawToValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 63 · function

```
ConstArrayView<float> dna::FReader::getGUIToRawToValues() const
```

Возвращает результат DNAReader->getGUIToRawToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает DNAReader->getGUIToRawToValues()
```

<a id="sym-503402"></a>

## dna::FReader::getGUIToRawSlopeValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 64 · function

```
ConstArrayView<float> dna::FReader::getGUIToRawSlopeValues() const
```

Возвращает результат DNAReader->getGUIToRawSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает DNAReader->getGUIToRawSlopeValues()
```

<a id="sym-503403"></a>

## dna::FReader::getGUIToRawCutValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 65 · function

```
ConstArrayView<float> dna::FReader::getGUIToRawCutValues() const
```

Возвращает результат DNAReader->getGUIToRawCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает DNAReader->getGUIToRawCutValues()
```

<a id="sym-503404"></a>

## dna::FReader::getPSDCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 66 · function

```
std::uint16_t dna::FReader::getPSDCount() const
```

Возвращает результат DNAReader->getPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает DNAReader->getPSDCount()
```

<a id="sym-503405"></a>

## dna::FReader::getPSDRowIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 67 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getPSDRowIndices() const
```

Возвращает результат DNAReader->getPSDRowIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает DNAReader->getPSDRowIndices()
```

<a id="sym-503406"></a>

## dna::FReader::getPSDColumnIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 68 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getPSDColumnIndices() const
```

Возвращает результат DNAReader->getPSDColumnIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает DNAReader->getPSDColumnIndices()
```

<a id="sym-503407"></a>

## dna::FReader::getPSDValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 69 · function

```
ConstArrayView<float> dna::FReader::getPSDValues() const
```

Возвращает результат DNAReader->getPSDValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает DNAReader->getPSDValues()
```

<a id="sym-503408"></a>

## dna::FReader::getJointRowCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 70 · function

```
std::uint16_t dna::FReader::getJointRowCount() const
```

Возвращает результат DNAReader->getJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает DNAReader->getJointRowCount()
```

<a id="sym-503409"></a>

## dna::FReader::getJointColumnCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 71 · function

```
std::uint16_t dna::FReader::getJointColumnCount() const
```

Возвращает результат DNAReader->getJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает DNAReader->getJointColumnCount()
```

<a id="sym-503410"></a>

## dna::FReader::getJointVariableAttributeIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 72 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

Возвращает результат DNAReader->getJointVariableAttributeIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает DNAReader->getJointVariableAttributeIndices(lod)
```

<a id="sym-503411"></a>

## dna::FReader::getJointGroupCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 73 · function

```
std::uint16_t dna::FReader::getJointGroupCount() const
```

Возвращает результат DNAReader->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает DNAReader->getJointGroupCount()
```

<a id="sym-503412"></a>

## dna::FReader::getJointGroupLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 74 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

Возвращает результат DNAReader->getJointGroupLODs с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает DNAReader->getJointGroupLODs(jointGroupIndex)
```

<a id="sym-503413"></a>

## dna::FReader::getJointGroupInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 75 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат DNAReader->getJointGroupInputIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает DNAReader->getJointGroupInputIndices(jointGroupIndex)
```

<a id="sym-503414"></a>

## dna::FReader::getJointGroupOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 76 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат DNAReader->getJointGroupOutputIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает DNAReader->getJointGroupOutputIndices(jointGroupIndex)
```

<a id="sym-503415"></a>

## dna::FReader::getJointGroupValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 77 · function

```
ConstArrayView<float> dna::FReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

Возвращает результат DNAReader->getJointGroupValues с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает DNAReader->getJointGroupValues(jointGroupIndex)
```

<a id="sym-503416"></a>

## dna::FReader::getJointGroupJointIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 78 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат DNAReader->getJointGroupJointIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает DNAReader->getJointGroupJointIndices(jointGroupIndex)
```

<a id="sym-503417"></a>

## dna::FReader::getBlendShapeChannelLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 79 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getBlendShapeChannelLODs() const
```

Возвращает результат DNAReader->getBlendShapeChannelLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает DNAReader->getBlendShapeChannelLODs()
```

<a id="sym-503418"></a>

## dna::FReader::getBlendShapeChannelInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 80 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getBlendShapeChannelInputIndices() const
```

Возвращает результат DNAReader->getBlendShapeChannelInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает DNAReader->getBlendShapeChannelInputIndices()
```

<a id="sym-503419"></a>

## dna::FReader::getBlendShapeChannelOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 81 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getBlendShapeChannelOutputIndices() const
```

Возвращает результат DNAReader->getBlendShapeChannelOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает DNAReader->getBlendShapeChannelOutputIndices()
```

<a id="sym-503420"></a>

## dna::FReader::getAnimatedMapLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 82 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getAnimatedMapLODs() const
```

Возвращает результат DNAReader->getAnimatedMapLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает DNAReader->getAnimatedMapLODs()
```

<a id="sym-503421"></a>

## dna::FReader::getAnimatedMapInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 83 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getAnimatedMapInputIndices() const
```

Возвращает результат DNAReader->getAnimatedMapInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает DNAReader->getAnimatedMapInputIndices()
```

<a id="sym-503422"></a>

## dna::FReader::getAnimatedMapOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 84 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getAnimatedMapOutputIndices() const
```

Возвращает результат DNAReader->getAnimatedMapOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает DNAReader->getAnimatedMapOutputIndices()
```

<a id="sym-503423"></a>

## dna::FReader::getAnimatedMapFromValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 85 · function

```
ConstArrayView<float> dna::FReader::getAnimatedMapFromValues() const
```

Возвращает результат DNAReader->getAnimatedMapFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает DNAReader->getAnimatedMapFromValues()
```

<a id="sym-503424"></a>

## dna::FReader::getAnimatedMapToValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 86 · function

```
ConstArrayView<float> dna::FReader::getAnimatedMapToValues() const
```

Возвращает результат DNAReader->getAnimatedMapToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает DNAReader->getAnimatedMapToValues()
```

<a id="sym-503425"></a>

## dna::FReader::getAnimatedMapSlopeValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 87 · function

```
ConstArrayView<float> dna::FReader::getAnimatedMapSlopeValues() const
```

Возвращает результат DNAReader->getAnimatedMapSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает DNAReader->getAnimatedMapSlopeValues()
```

<a id="sym-503426"></a>

## dna::FReader::getAnimatedMapCutValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 88 · function

```
ConstArrayView<float> dna::FReader::getAnimatedMapCutValues() const
```

Возвращает результат DNAReader->getAnimatedMapCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает DNAReader->getAnimatedMapCutValues()
```

<a id="sym-503427"></a>

## dna::FReader::getGUIControlCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 91 · function

```
std::uint16_t dna::FReader::getGUIControlCount() const
```

Возвращает результат DNAReader->getGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает DNAReader->getGUIControlCount()
```

<a id="sym-503428"></a>

## dna::FReader::getGUIControlName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 92 · function

```
StringView dna::FReader::getGUIControlName(std::uint16_t index) const
```

Возвращает результат DNAReader->getGUIControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает DNAReader->getGUIControlName(index)
```

<a id="sym-503429"></a>

## dna::FReader::getRawControlCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 93 · function

```
std::uint16_t dna::FReader::getRawControlCount() const
```

Возвращает результат DNAReader->getRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает DNAReader->getRawControlCount()
```

<a id="sym-503430"></a>

## dna::FReader::getRawControlName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 94 · function

```
StringView dna::FReader::getRawControlName(std::uint16_t index) const
```

Возвращает результат DNAReader->getRawControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает DNAReader->getRawControlName(index)
```

<a id="sym-503431"></a>

## dna::FReader::getJointCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 95 · function

```
std::uint16_t dna::FReader::getJointCount() const
```

Возвращает результат DNAReader->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает DNAReader->getJointCount()
```

<a id="sym-503432"></a>

## dna::FReader::getJointName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 96 · function

```
StringView dna::FReader::getJointName(std::uint16_t index) const
```

Возвращает результат DNAReader->getJointName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает DNAReader->getJointName(index)
```

<a id="sym-503433"></a>

## dna::FReader::getJointIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 97 · function

```
std::uint16_t dna::FReader::getJointIndexListCount() const
```

Возвращает результат DNAReader->getJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает DNAReader->getJointIndexListCount()
```

<a id="sym-503434"></a>

## dna::FReader::getJointIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 98 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getJointIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает DNAReader->getJointIndicesForLOD(lod)
```

<a id="sym-503435"></a>

## dna::FReader::getJointParentIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 99 · function

```
std::uint16_t dna::FReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат DNAReader->getJointParentIndex с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает DNAReader->getJointParentIndex(index)
```

<a id="sym-503436"></a>

## dna::FReader::getBlendShapeChannelCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 100 · function

```
std::uint16_t dna::FReader::getBlendShapeChannelCount() const
```

Возвращает результат DNAReader->getBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает DNAReader->getBlendShapeChannelCount()
```

<a id="sym-503437"></a>

## dna::FReader::getBlendShapeChannelName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 101 · function

```
StringView dna::FReader::getBlendShapeChannelName(std::uint16_t index) const
```

Возвращает результат DNAReader->getBlendShapeChannelName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает DNAReader->getBlendShapeChannelName(index)
```

<a id="sym-503438"></a>

## dna::FReader::getBlendShapeChannelIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 102 · function

```
std::uint16_t dna::FReader::getBlendShapeChannelIndexListCount() const
```

Возвращает результат DNAReader->getBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает DNAReader->getBlendShapeChannelIndexListCount()
```

<a id="sym-503439"></a>

## dna::FReader::getBlendShapeChannelIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 103 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getBlendShapeChannelIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает DNAReader->getBlendShapeChannelIndicesForLOD(lod)
```

<a id="sym-503440"></a>

## dna::FReader::getAnimatedMapCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 104 · function

```
std::uint16_t dna::FReader::getAnimatedMapCount() const
```

Возвращает результат DNAReader->getAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает DNAReader->getAnimatedMapCount()
```

<a id="sym-503441"></a>

## dna::FReader::getAnimatedMapName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 105 · function

```
StringView dna::FReader::getAnimatedMapName(std::uint16_t index) const
```

Возвращает результат DNAReader->getAnimatedMapName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает DNAReader->getAnimatedMapName(index)
```

<a id="sym-503442"></a>

## dna::FReader::getAnimatedMapIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 106 · function

```
std::uint16_t dna::FReader::getAnimatedMapIndexListCount() const
```

Возвращает результат DNAReader->getAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает DNAReader->getAnimatedMapIndexListCount()
```

<a id="sym-503443"></a>

## dna::FReader::getAnimatedMapIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 107 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getAnimatedMapIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает DNAReader->getAnimatedMapIndicesForLOD(lod)
```

<a id="sym-503444"></a>

## dna::FReader::getMeshCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 108 · function

```
std::uint16_t dna::FReader::getMeshCount() const
```

Возвращает результат DNAReader->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает DNAReader->getMeshCount()
```

<a id="sym-503445"></a>

## dna::FReader::getMeshName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 109 · function

```
StringView dna::FReader::getMeshName(std::uint16_t index) const
```

Возвращает результат DNAReader->getMeshName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает DNAReader->getMeshName(index)
```

<a id="sym-503446"></a>

## dna::FReader::getMeshIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 110 · function

```
std::uint16_t dna::FReader::getMeshIndexListCount() const
```

Возвращает результат DNAReader->getMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает DNAReader->getMeshIndexListCount()
```

<a id="sym-503447"></a>

## dna::FReader::getMeshIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 111 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getMeshIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает DNAReader->getMeshIndicesForLOD(lod)
```

<a id="sym-503448"></a>

## dna::FReader::getMeshBlendShapeChannelMappingCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 112 · function

```
std::uint16_t dna::FReader::getMeshBlendShapeChannelMappingCount() const
```

Возвращает результат DNAReader->getMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает DNAReader->getMeshBlendShapeChannelMappingCount()
```

<a id="sym-503449"></a>

## dna::FReader::getMeshBlendShapeChannelMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 113 · function

```
MeshBlendShapeChannelMapping dna::FReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

Возвращает результат DNAReader->getMeshBlendShapeChannelMapping с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает DNAReader->getMeshBlendShapeChannelMapping(index)
```

<a id="sym-503450"></a>

## dna::FReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 114 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getMeshBlendShapeChannelMappingIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает DNAReader->getMeshBlendShapeChannelMappingIndicesForLOD(lod)
```

<a id="sym-503451"></a>

## dna::FReader::getNeutralJointTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 115 · function

```
Vector3 dna::FReader::getNeutralJointTranslation(std::uint16_t index) const
```

Возвращает результат DNAReader->getNeutralJointTranslation с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает DNAReader->getNeutralJointTranslation(index)
```

<a id="sym-503452"></a>

## dna::FReader::getNeutralJointTranslationXs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 116 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointTranslationXs() const
```

Возвращает результат DNAReader->getNeutralJointTranslationXs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает DNAReader->getNeutralJointTranslationXs()
```

<a id="sym-503453"></a>

## dna::FReader::getNeutralJointTranslationYs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 117 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointTranslationYs() const
```

Возвращает результат DNAReader->getNeutralJointTranslationYs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает DNAReader->getNeutralJointTranslationYs()
```

<a id="sym-503454"></a>

## dna::FReader::getNeutralJointTranslationZs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 118 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointTranslationZs() const
```

Возвращает результат DNAReader->getNeutralJointTranslationZs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает DNAReader->getNeutralJointTranslationZs()
```

<a id="sym-503455"></a>

## dna::FReader::getNeutralJointRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 119 · function

```
Vector3 dna::FReader::getNeutralJointRotation(std::uint16_t index) const
```

Возвращает результат DNAReader->getNeutralJointRotation с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает DNAReader->getNeutralJointRotation(index)
```

<a id="sym-503456"></a>

## dna::FReader::getNeutralJointRotationXs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 120 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointRotationXs() const
```

Возвращает результат DNAReader->getNeutralJointRotationXs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает DNAReader->getNeutralJointRotationXs()
```

<a id="sym-503457"></a>

## dna::FReader::getNeutralJointRotationYs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 121 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointRotationYs() const
```

Возвращает результат DNAReader->getNeutralJointRotationYs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает DNAReader->getNeutralJointRotationYs()
```

<a id="sym-503458"></a>

## dna::FReader::getNeutralJointRotationZs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 122 · function

```
ConstArrayView<float> dna::FReader::getNeutralJointRotationZs() const
```

Возвращает результат DNAReader->getNeutralJointRotationZs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает DNAReader->getNeutralJointRotationZs()
```

<a id="sym-503459"></a>

## dna::FReader::getName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 125 · function

```
StringView dna::FReader::getName() const
```

Возвращает результат DNAReader->getName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает DNAReader->getName()
```

<a id="sym-503460"></a>

## dna::FReader::getArchetype

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 126 · function

```
Archetype dna::FReader::getArchetype() const
```

Возвращает результат DNAReader->getArchetype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает DNAReader->getArchetype()
```

<a id="sym-503461"></a>

## dna::FReader::getGender

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 127 · function

```
Gender dna::FReader::getGender() const
```

Возвращает результат DNAReader->getGender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает DNAReader->getGender()
```

<a id="sym-503462"></a>

## dna::FReader::getAge

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 128 · function

```
std::uint16_t dna::FReader::getAge() const
```

Возвращает результат DNAReader->getAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает DNAReader->getAge()
```

<a id="sym-503463"></a>

## dna::FReader::getMetaDataCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 129 · function

```
std::uint32_t dna::FReader::getMetaDataCount() const
```

Возвращает результат DNAReader->getMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает DNAReader->getMetaDataCount()
```

<a id="sym-503464"></a>

## dna::FReader::getMetaDataKey

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 130 · function

```
StringView dna::FReader::getMetaDataKey(std::uint32_t index) const
```

Возвращает результат DNAReader->getMetaDataKey с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает DNAReader->getMetaDataKey(index)
```

<a id="sym-503465"></a>

## dna::FReader::getMetaDataValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 131 · function

```
StringView dna::FReader::getMetaDataValue(const char * key) const
```

Возвращает результат DNAReader->getMetaDataValue с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает DNAReader->getMetaDataValue(key)
```

<a id="sym-503466"></a>

## dna::FReader::getTranslationUnit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 132 · function

```
TranslationUnit dna::FReader::getTranslationUnit() const
```

Возвращает результат DNAReader->getTranslationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает DNAReader->getTranslationUnit()
```

<a id="sym-503467"></a>

## dna::FReader::getRotationUnit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 133 · function

```
RotationUnit dna::FReader::getRotationUnit() const
```

Возвращает результат DNAReader->getRotationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает DNAReader->getRotationUnit()
```

<a id="sym-503468"></a>

## dna::FReader::getCoordinateSystem

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 134 · function

```
CoordinateSystem dna::FReader::getCoordinateSystem() const
```

Возвращает результат DNAReader->getCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает DNAReader->getCoordinateSystem()
```

<a id="sym-503469"></a>

## dna::FReader::getRotationSequence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 135 · function

```
RotationSequence dna::FReader::getRotationSequence() const
```

Возвращает результат DNAReader->getRotationSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает DNAReader->getRotationSequence()
```

<a id="sym-503470"></a>

## dna::FReader::getRotationSign

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 136 · function

```
RotationSign dna::FReader::getRotationSign() const
```

Возвращает результат DNAReader->getRotationSign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает DNAReader->getRotationSign()
```

<a id="sym-503471"></a>

## dna::FReader::getFaceWindingOrder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 137 · function

```
FaceWindingOrder dna::FReader::getFaceWindingOrder() const
```

Возвращает результат DNAReader->getFaceWindingOrder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает DNAReader->getFaceWindingOrder()
```

<a id="sym-503472"></a>

## dna::FReader::getLODCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 138 · function

```
std::uint16_t dna::FReader::getLODCount() const
```

Возвращает результат DNAReader->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает DNAReader->getLODCount()
```

<a id="sym-503473"></a>

## dna::FReader::getDBMaxLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 139 · function

```
std::uint16_t dna::FReader::getDBMaxLOD() const
```

Возвращает результат DNAReader->getDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает DNAReader->getDBMaxLOD()
```

<a id="sym-503474"></a>

## dna::FReader::getDBComplexity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 140 · function

```
StringView dna::FReader::getDBComplexity() const
```

Возвращает результат DNAReader->getDBComplexity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает DNAReader->getDBComplexity()
```

<a id="sym-503475"></a>

## dna::FReader::getDBName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 141 · function

```
StringView dna::FReader::getDBName() const
```

Возвращает результат DNAReader->getDBName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает DNAReader->getDBName()
```

<a id="sym-503476"></a>

## dna::FReader::getFileFormatGeneration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 144 · function

```
std::uint16_t dna::FReader::getFileFormatGeneration() const
```

Возвращает результат DNAReader->getFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает DNAReader->getFileFormatGeneration()
```

<a id="sym-503477"></a>

## dna::FReader::getFileFormatVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 145 · function

```
std::uint16_t dna::FReader::getFileFormatVersion() const
```

Возвращает результат DNAReader->getFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает DNAReader->getFileFormatVersion()
```

<a id="sym-503478"></a>

## dna::FReader::getMLControlCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 146 · function

```
std::uint16_t dna::FReader::getMLControlCount() const
```

Возвращает результат DNAReader->getMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает DNAReader->getMLControlCount()
```

<a id="sym-503479"></a>

## dna::FReader::getMLControlName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 147 · function

```
StringView dna::FReader::getMLControlName(std::uint16_t index) const
```

Возвращает результат DNAReader->getMLControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает DNAReader->getMLControlName(index)
```

<a id="sym-503480"></a>

## dna::FReader::getNeuralNetworkCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 148 · function

```
std::uint16_t dna::FReader::getNeuralNetworkCount() const
```

Возвращает результат DNAReader->getNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает DNAReader->getNeuralNetworkCount()
```

<a id="sym-503481"></a>

## dna::FReader::getNeuralNetworkIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 149 · function

```
std::uint16_t dna::FReader::getNeuralNetworkIndexListCount() const
```

Возвращает результат DNAReader->getNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает DNAReader->getNeuralNetworkIndexListCount()
```

<a id="sym-503482"></a>

## dna::FReader::getNeuralNetworkIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 150 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getNeuralNetworkIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает DNAReader->getNeuralNetworkIndicesForLOD(lod)
```

<a id="sym-503483"></a>

## dna::FReader::getMeshRegionCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 151 · function

```
std::uint16_t dna::FReader::getMeshRegionCount(std::uint16_t meshIndex) const
```

Возвращает результат DNAReader->getMeshRegionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает DNAReader->getMeshRegionCount(meshIndex)
```

<a id="sym-503484"></a>

## dna::FReader::getMeshRegionName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 152 · function

```
StringView dna::FReader::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Возвращает результат DNAReader->getMeshRegionName с аргументами meshIndex, regionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает DNAReader->getMeshRegionName(meshIndex, regionIndex)
```

<a id="sym-503485"></a>

## dna::FReader::getNeuralNetworkIndicesForMeshRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 153 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkIndicesForMeshRegion с аргументами meshIndex, regionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает DNAReader->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex)
```

<a id="sym-503486"></a>

## dna::FReader::getNeuralNetworkInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 154 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkInputIndices с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает DNAReader->getNeuralNetworkInputIndices(netIndex)
```

<a id="sym-503487"></a>

## dna::FReader::getNeuralNetworkOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 155 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkOutputIndices с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает DNAReader->getNeuralNetworkOutputIndices(netIndex)
```

<a id="sym-503488"></a>

## dna::FReader::getNeuralNetworkLayerCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 156 · function

```
std::uint16_t dna::FReader::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkLayerCount с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает DNAReader->getNeuralNetworkLayerCount(netIndex)
```

<a id="sym-503489"></a>

## dna::FReader::getNeuralNetworkLayerActivationFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 157 · function

```
ActivationFunction dna::FReader::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkLayerActivationFunction с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает DNAReader->getNeuralNetworkLayerActivationFunction(netIndex, layerIndex)
```

<a id="sym-503490"></a>

## dna::FReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 158 · function

```
ConstArrayView<float> dna::FReader::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkLayerActivationFunctionParameters с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает DNAReader->getNeuralNetworkLayerActivationFunctionParameters(netIndex, layerIndex)
```

<a id="sym-503491"></a>

## dna::FReader::getNeuralNetworkLayerBiases

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 159 · function

```
ConstArrayView<float> dna::FReader::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkLayerBiases с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает DNAReader->getNeuralNetworkLayerBiases(netIndex, layerIndex)
```

<a id="sym-503492"></a>

## dna::FReader::getNeuralNetworkLayerWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 160 · function

```
ConstArrayView<float> dna::FReader::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат DNAReader->getNeuralNetworkLayerWeights с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает DNAReader->getNeuralNetworkLayerWeights(netIndex, layerIndex)
```

<a id="sym-503493"></a>

## dna::FReader::getRBFPoseCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 163 · function

```
std::uint16_t dna::FReader::getRBFPoseCount() const
```

Возвращает результат DNAReader->getRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает DNAReader->getRBFPoseCount()
```

<a id="sym-503494"></a>

## dna::FReader::getRBFPoseName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 164 · function

```
StringView dna::FReader::getRBFPoseName(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseName с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает DNAReader->getRBFPoseName(poseIndex)
```

<a id="sym-503495"></a>

## dna::FReader::getRBFPoseJointOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 165 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseJointOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает DNAReader->getRBFPoseJointOutputIndices(poseIndex)
```

<a id="sym-503496"></a>

## dna::FReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 166 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseBlendShapeChannelOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает DNAReader->getRBFPoseBlendShapeChannelOutputIndices(poseIndex)
```

<a id="sym-503497"></a>

## dna::FReader::getRBFPoseAnimatedMapOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 167 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseAnimatedMapOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает DNAReader->getRBFPoseAnimatedMapOutputIndices(poseIndex)
```

<a id="sym-503498"></a>

## dna::FReader::getRBFPoseJointOutputValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 168 · function

```
ConstArrayView<float> dna::FReader::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseJointOutputValues с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает DNAReader->getRBFPoseJointOutputValues(poseIndex)
```

<a id="sym-503499"></a>

## dna::FReader::getRBFPoseScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 169 · function

```
float dna::FReader::getRBFPoseScale(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseScale с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает DNAReader->getRBFPoseScale(poseIndex)
```

<a id="sym-503500"></a>

## dna::FReader::getRBFPoseControlCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 170 · function

```
std::uint16_t dna::FReader::getRBFPoseControlCount() const
```

Возвращает результат DNAReader->getRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает DNAReader->getRBFPoseControlCount()
```

<a id="sym-503501"></a>

## dna::FReader::getRBFPoseControlName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 171 · function

```
StringView dna::FReader::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

Возвращает результат DNAReader->getRBFPoseControlName с аргументами poseControlIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает DNAReader->getRBFPoseControlName(poseControlIndex)
```

<a id="sym-503502"></a>

## dna::FReader::getRBFPoseInputControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 172 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseInputControlIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает DNAReader->getRBFPoseInputControlIndices(poseIndex)
```

<a id="sym-503503"></a>

## dna::FReader::getRBFPoseOutputControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 173 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseOutputControlIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает DNAReader->getRBFPoseOutputControlIndices(poseIndex)
```

<a id="sym-503504"></a>

## dna::FReader::getRBFPoseOutputControlWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 174 · function

```
ConstArrayView<float> dna::FReader::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

Возвращает результат DNAReader->getRBFPoseOutputControlWeights с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает DNAReader->getRBFPoseOutputControlWeights(poseIndex)
```

<a id="sym-503505"></a>

## dna::FReader::getRBFSolverCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 175 · function

```
std::uint16_t dna::FReader::getRBFSolverCount() const
```

Возвращает результат DNAReader->getRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает DNAReader->getRBFSolverCount()
```

<a id="sym-503506"></a>

## dna::FReader::getRBFSolverIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 176 · function

```
std::uint16_t dna::FReader::getRBFSolverIndexListCount() const
```

Возвращает результат DNAReader->getRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает DNAReader->getRBFSolverIndexListCount()
```

<a id="sym-503507"></a>

## dna::FReader::getRBFSolverIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 177 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат DNAReader->getRBFSolverIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает DNAReader->getRBFSolverIndicesForLOD(lod)
```

<a id="sym-503508"></a>

## dna::FReader::getRBFSolverName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 178 · function

```
StringView dna::FReader::getRBFSolverName(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverName с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает DNAReader->getRBFSolverName(solverIndex)
```

<a id="sym-503509"></a>

## dna::FReader::getRBFSolverRawControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 179 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverRawControlIndices с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает DNAReader->getRBFSolverRawControlIndices(solverIndex)
```

<a id="sym-503510"></a>

## dna::FReader::getRBFSolverPoseIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 180 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverPoseIndices с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает DNAReader->getRBFSolverPoseIndices(solverIndex)
```

<a id="sym-503511"></a>

## dna::FReader::getRBFSolverRawControlValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 181 · function

```
ConstArrayView<float> dna::FReader::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverRawControlValues с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает DNAReader->getRBFSolverRawControlValues(solverIndex)
```

<a id="sym-503512"></a>

## dna::FReader::getRBFSolverType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 182 · function

```
RBFSolverType dna::FReader::getRBFSolverType(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverType с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает DNAReader->getRBFSolverType(solverIndex)
```

<a id="sym-503513"></a>

## dna::FReader::getRBFSolverRadius

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 183 · function

```
float dna::FReader::getRBFSolverRadius(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverRadius с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает DNAReader->getRBFSolverRadius(solverIndex)
```

<a id="sym-503514"></a>

## dna::FReader::getRBFSolverAutomaticRadius

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 184 · function

```
AutomaticRadius dna::FReader::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverAutomaticRadius с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает DNAReader->getRBFSolverAutomaticRadius(solverIndex)
```

<a id="sym-503515"></a>

## dna::FReader::getRBFSolverWeightThreshold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 185 · function

```
float dna::FReader::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverWeightThreshold с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает DNAReader->getRBFSolverWeightThreshold(solverIndex)
```

<a id="sym-503516"></a>

## dna::FReader::getRBFSolverDistanceMethod

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 186 · function

```
RBFDistanceMethod dna::FReader::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverDistanceMethod с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает DNAReader->getRBFSolverDistanceMethod(solverIndex)
```

<a id="sym-503517"></a>

## dna::FReader::getRBFSolverNormalizeMethod

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 187 · function

```
RBFNormalizeMethod dna::FReader::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverNormalizeMethod с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает DNAReader->getRBFSolverNormalizeMethod(solverIndex)
```

<a id="sym-503518"></a>

## dna::FReader::getRBFSolverFunctionType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 188 · function

```
RBFFunctionType dna::FReader::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverFunctionType с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает DNAReader->getRBFSolverFunctionType(solverIndex)
```

<a id="sym-503519"></a>

## dna::FReader::getRBFSolverTwistAxis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 189 · function

```
TwistAxis dna::FReader::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

Возвращает результат DNAReader->getRBFSolverTwistAxis с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает DNAReader->getRBFSolverTwistAxis(solverIndex)
```

<a id="sym-503520"></a>

## dna::FReader::getJointTranslationRepresentation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 192 · function

```
TranslationRepresentation dna::FReader::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат DNAReader->getJointTranslationRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает DNAReader->getJointTranslationRepresentation(jointIndex)
```

<a id="sym-503521"></a>

## dna::FReader::getJointRotationRepresentation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 193 · function

```
RotationRepresentation dna::FReader::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат DNAReader->getJointRotationRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает DNAReader->getJointRotationRepresentation(jointIndex)
```

<a id="sym-503522"></a>

## dna::FReader::getJointScaleRepresentation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 194 · function

```
ScaleRepresentation dna::FReader::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат DNAReader->getJointScaleRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает DNAReader->getJointScaleRepresentation(jointIndex)
```

<a id="sym-503523"></a>

## dna::FReader::getTwistCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 197 · function

```
std::uint16_t dna::FReader::getTwistCount() const
```

Возвращает результат DNAReader->getTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает DNAReader->getTwistCount()
```

<a id="sym-503524"></a>

## dna::FReader::getTwistSetupTwistAxis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 198 · function

```
TwistAxis dna::FReader::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

Возвращает результат DNAReader->getTwistSetupTwistAxis с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает DNAReader->getTwistSetupTwistAxis(twistIndex)
```

<a id="sym-503525"></a>

## dna::FReader::getTwistInputControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 199 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

Возвращает результат DNAReader->getTwistInputControlIndices с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает DNAReader->getTwistInputControlIndices(twistIndex)
```

<a id="sym-503526"></a>

## dna::FReader::getTwistOutputJointIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 200 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

Возвращает результат DNAReader->getTwistOutputJointIndices с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает DNAReader->getTwistOutputJointIndices(twistIndex)
```

<a id="sym-503527"></a>

## dna::FReader::getTwistBlendWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 201 · function

```
ConstArrayView<float> dna::FReader::getTwistBlendWeights(std::uint16_t twistIndex) const
```

Возвращает результат DNAReader->getTwistBlendWeights с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает DNAReader->getTwistBlendWeights(twistIndex)
```

<a id="sym-503528"></a>

## dna::FReader::getSwingCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 202 · function

```
std::uint16_t dna::FReader::getSwingCount() const
```

Возвращает результат DNAReader->getSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает DNAReader->getSwingCount()
```

<a id="sym-503529"></a>

## dna::FReader::getSwingSetupTwistAxis

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 203 · function

```
TwistAxis dna::FReader::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

Возвращает результат DNAReader->getSwingSetupTwistAxis с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает DNAReader->getSwingSetupTwistAxis(swingIndex)
```

<a id="sym-503530"></a>

## dna::FReader::getSwingInputControlIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 204 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

Возвращает результат DNAReader->getSwingInputControlIndices с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает DNAReader->getSwingInputControlIndices(swingIndex)
```

<a id="sym-503531"></a>

## dna::FReader::getSwingOutputJointIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 205 · function

```
ConstArrayView<std::uint16_t> dna::FReader::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

Возвращает результат DNAReader->getSwingOutputJointIndices с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает DNAReader->getSwingOutputJointIndices(swingIndex)
```

<a id="sym-503532"></a>

## dna::FReader::getSwingBlendWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 206 · function

```
ConstArrayView<float> dna::FReader::getSwingBlendWeights(std::uint16_t swingIndex) const
```

Возвращает результат DNAReader->getSwingBlendWeights с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает DNAReader->getSwingBlendWeights(swingIndex)
```

<a id="sym-503533"></a>

## dna::FReader::getMLTypeCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 209 · function

```
uint16 dna::FReader::getMLTypeCount() const
```

Возвращает результат DNAReader->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает DNAReader->getMLTypeCount()
```

<a id="sym-503534"></a>

## dna::FReader::getMLOperationSetCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 210 · function

```
uint16 dna::FReader::getMLOperationSetCount(uint16 mlTypeIndex) const
```

Возвращает результат DNAReader->getMLOperationSetCount с аргументами mlTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает DNAReader->getMLOperationSetCount(mlTypeIndex)
```

<a id="sym-503535"></a>

## dna::FReader::getMLOperationCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 211 · function

```
uint16 dna::FReader::getMLOperationCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

Возвращает результат DNAReader->getMLOperationCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает DNAReader->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-503536"></a>

## dna::FReader::getMLOperationType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 212 · function

```
dna::MachineLearnedBehaviorOperationType dna::FReader::getMLOperationType(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат DNAReader->getMLOperationType с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает DNAReader->getMLOperationType(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-503537"></a>

## dna::FReader::getMLOperationParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 213 · function

```
dna::ConstArrayView<uint32> dna::FReader::getMLOperationParameters(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат DNAReader->getMLOperationParameters с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает DNAReader->getMLOperationParameters(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-503538"></a>

## dna::FReader::getMLOperationDependencyOperationSetIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 214 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLOperationDependencyOperationSetIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат DNAReader->getMLOperationDependencyOperationSetIndices с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает DNAReader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-503539"></a>

## dna::FReader::getMLOperationDependencyOperationIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 215 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLOperationDependencyOperationIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат DNAReader->getMLOperationDependencyOperationIndices с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает DNAReader->getMLOperationDependencyOperationIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-503540"></a>

## dna::FReader::getMLOperationIndexListCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 216 · function

```
uint16 dna::FReader::getMLOperationIndexListCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

Возвращает результат DNAReader->getMLOperationIndexListCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает DNAReader->getMLOperationIndexListCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-503541"></a>

## dna::FReader::getMLOperationIndicesForLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 217 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLOperationIndicesForLOD(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 lod) const
```

Возвращает результат DNAReader->getMLOperationIndicesForLOD с аргументами mlTypeIndex, mlOperationSetIndex, lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает DNAReader->getMLOperationIndicesForLOD(mlTypeIndex, mlOperationSetIndex, lod)
```

<a id="sym-503542"></a>

## dna::FReader::getMLJointsInputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 218 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLJointsInputIndices() const
```

Возвращает результат DNAReader->getMLJointsInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает DNAReader->getMLJointsInputIndices()
```

<a id="sym-503543"></a>

## dna::FReader::getMLJointsOutputIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 219 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLJointsOutputIndices() const
```

Возвращает результат DNAReader->getMLJointsOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает DNAReader->getMLJointsOutputIndices()
```

<a id="sym-503544"></a>

## dna::FReader::getMLJointsParameterKeys

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 220 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLJointsParameterKeys() const
```

Возвращает результат DNAReader->getMLJointsParameterKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает DNAReader->getMLJointsParameterKeys()
```

<a id="sym-503545"></a>

## dna::FReader::getMLJointsParameterValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 221 · function

```
dna::ConstArrayView<uint16> dna::FReader::getMLJointsParameterValues() const
```

Возвращает результат DNAReader->getMLJointsParameterValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает DNAReader->getMLJointsParameterValues()
```

<a id="sym-503546"></a>

## dna::FReader::unload

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 224 · function

```
void dna::FReader::unload(dna::DataLayer Layer)
```

AST · строки 224–224

```
224 Вызывает ensureMsgf(false, TEXT("Assest are not unloadable"))
```

<a id="sym-503547"></a>

## dna::FReader::read

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/FReader.h, строка 227 · function

```
void dna::FReader::read()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-503548"></a>

## IMetaHumanCoreTechLib::Get

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/IMetaHumanCoreTechLib.h, строка 25 · function

```
IMetaHumanCoreTechLib & IMetaHumanCoreTechLib::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IMetaHumanCoreTechLib >(UE_MODULE_NAME)
```

<a id="sym-503549"></a>

## IMetaHumanCoreTechLib::IsAvailable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/IMetaHumanCoreTechLib.h, строка 35 · function

```
bool IMetaHumanCoreTechLib::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MetaHumanCoreTechLib" )
```

<a id="sym-503550"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FMeshConformIteration,const FMetaHumanRigEvaluatedState & InRigEvaluatedState,const TArray<FMatrix44f> & InBindPoseMatrices,int32 InIterationCount,ESolveStepType InSolveStepType)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMeshConformIteration,const FMetaHumanRigEvaluatedState & InRigEvaluatedState,const TArray<FMatrix44f> & InBindPoseMatrices,int32 InIterationCount,ESolveStepType InSolveStepType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-503551"></a>

## FMetaHumanCharacterBodyIdentity::FMetaHumanCharacterBodyIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 69 · prototype

```
UE_API FMetaHumanCharacterBodyIdentity::FMetaHumanCharacterBodyIdentity()
```

[Разбор связанной реализации](symbols-0496.md#sym-495865)

<a id="sym-503552"></a>

## FMetaHumanCharacterBodyIdentity::~FMetaHumanCharacterBodyIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 70 · prototype

```
UE_API FMetaHumanCharacterBodyIdentity::~FMetaHumanCharacterBodyIdentity()
```

[Разбор связанной реализации](symbols-0496.md#sym-495867)

<a id="sym-503553"></a>

## FMetaHumanCharacterBodyIdentity::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 72 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::Init(const FString & InPCAModelPath,const FString & InLegacyBodiesPath,const TSharedPtr<FMetaHumanCharacterIdentity> & InFaceIdentity=nullptr)
```

[Разбор связанной реализации](symbols-0496.md#sym-495866)

<a id="sym-503554"></a>

## FMetaHumanCharacterBodyIdentity::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 75 · prototype

```
UE_API int32 FMetaHumanCharacterBodyIdentity::GetNumLOD0MeshVertices(bool bInCombined) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495931)

Комментарий исходника

```
get the number of vertices in the body model for LOD0, either for the body model or the combined body model
```

<a id="sym-503555"></a>

## FMetaHumanCharacterBodyIdentity::GetBodyToCombinedMapping

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 78 · prototype

```
UE_API TArray<int32> FMetaHumanCharacterBodyIdentity::GetBodyToCombinedMapping() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495932)

Комментарий исходника

```
get mapping from body mesh to combined mesh
```

<a id="sym-503556"></a>

## FMetaHumanCharacterBodyIdentity::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 81 · prototype

```
UE_API TSharedPtr<FState> FMetaHumanCharacterBodyIdentity::CreateState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-503557"></a>

## FMetaHumanCharacterBodyIdentity::FState::FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 126 · prototype

```
UE_API FMetaHumanCharacterBodyIdentity::FState::FState()
```

[Разбор связанной реализации](symbols-0496.md#sym-495869)

<a id="sym-503558"></a>

## FMetaHumanCharacterBodyIdentity::FState::~FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 127 · prototype

```
UE_API FMetaHumanCharacterBodyIdentity::FState::~FState()
```

[Разбор связанной реализации](symbols-0496.md#sym-495870)

<a id="sym-503559"></a>

## FMetaHumanCharacterBodyIdentity::FState::FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 128 · prototype

```
UE_API FMetaHumanCharacterBodyIdentity::FState::FState(const FState & InOther)
```

[Разбор связанной реализации](symbols-0496.md#sym-495871)

<a id="sym-503560"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetBodyConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 131 · prototype

```
UE_API TArray<FMetaHumanCharacterBodyConstraint> FMetaHumanCharacterBodyIdentity::FState::GetBodyConstraints(bool bScaleMeasurementRangesWithHeight=false) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495872)

Комментарий исходника

```
Get the body constraints from the model
```

<a id="sym-503561"></a>

## FMetaHumanCharacterBodyIdentity::FState::EvaluateBodyConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 134 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::EvaluateBodyConstraints(const TArray<FMetaHumanCharacterBodyConstraint> & BodyConstraints)
```

[Разбор связанной реализации](symbols-0496.md#sym-495873)

Комментарий исходника

```
Set the body constraints and evaluate the DNA vertices based on the state
```

<a id="sym-503562"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetVerticesAndVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 137 · prototype

```
UE_API FMetaHumanRigEvaluatedState FMetaHumanCharacterBodyIdentity::FState::GetVerticesAndVertexNormals() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495874)

Комментарий исходника

```
Get the DNA vertices and vertex normals from the state
```

<a id="sym-503563"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetVerticesWithAndWithoutDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 141 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetVerticesWithAndWithoutDeltas(FMetaHumanRigEvaluatedState & OutNoDelta,FMetaHumanRigEvaluatedState & OutWithDelta) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495875)

Комментарий исходника

```
Get body state evaluated with no deltas and with full deltas at scale 1.
Neither modifies the current state - both operate on internal clones.
```

<a id="sym-503564"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetNumVerticesPerLOD

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 144 · prototype

```
UE_API TArray<int32> FMetaHumanCharacterBodyIdentity::FState::GetNumVerticesPerLOD() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495876)

Комментарий исходника

```
Get the number of vertices per LOD
```

<a id="sym-503565"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetTrianglesIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 147 · prototype

```
UE_API TArray<int32> FMetaHumanCharacterBodyIdentity::FState::GetTrianglesIndices() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495877)

Комментарий исходника

```
Get the triangle indices from the state
```

<a id="sym-503566"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 150 · prototype

```
UE_API FVector3f FMetaHumanCharacterBodyIdentity::FState::GetVertex(const TArray<FVector3f> & InVertices,int32 InDNAMeshIndex,int32 InDNAVertexIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495878)

Комментарий исходника

```
Get vertex in UE coordinate system for a specific dna mesh and dna vertex index
```

<a id="sym-503567"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetRegionGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 153 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterBodyIdentity::FState::GetRegionGizmos() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495879)

Комментарий исходника

```
Get gizmo positions used for blending regions
```

<a id="sym-503568"></a>

## FMetaHumanCharacterBodyIdentity::FState::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 156 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::BlendPresets(int32 InGizmoIndex,const TArray<TPair<float,const FState * >> & InStates,EBodyBlendOptions InBodyBlendOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495881)

Комментарий исходника

```
Blend region based on preset weights
```

<a id="sym-503569"></a>

## FMetaHumanCharacterBodyIdentity::FState::SelectVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 159 · prototype

```
UE_API int32 FMetaHumanCharacterBodyIdentity::FState::SelectVertex(FVector3f InOrigin,FVector3f InDirection,FVector3f & OutVertex,FVector3f & OutNormal) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495882)

Комментарий исходника

```
Selects a vertex given the input ray
```

<a id="sym-503570"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetNumberOfConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 162 · prototype

```
UE_API int32 FMetaHumanCharacterBodyIdentity::FState::GetNumberOfConstraints() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495883)

Комментарий исходника

```
Get the number of constraints from the model
```

<a id="sym-503571"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetMeasurement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 165 · prototype

```
UE_API float FMetaHumanCharacterBodyIdentity::FState::GetMeasurement(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495884)

Комментарий исходника

```
Get the actual measurement on the mesh for a particular constraint
```

<a id="sym-503572"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetMeasurementsForFaceAndBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 168 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetMeasurementsForFaceAndBody(TSharedRef<IDNAReader> InFaceDNA,TSharedRef<IDNAReader> InBodyDNA,TMap<FString,float> & OutMeasurements) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495885)

Комментарий исходника

```
Obtains measurements map (string to float) for given face and body DNAs
```

<a id="sym-503573"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetMeasurementsForFaceAndBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 171 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetMeasurementsForFaceAndBody(const TArray<FVector3f> & InFaceRawVertices,TMap<FString,float> & OutMeasurements) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495887)

Комментарий исходника

```
Obtains measurements map (string to float) for body state with given face vertices
```

<a id="sym-503574"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetContourVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 174 · prototype

```
UE_API TArray<FVector> FMetaHumanCharacterBodyIdentity::FState::GetContourVertices(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495888)

Комментарий исходника

```
Get the contour vertex positions on the mesh for a particular constraint
```

<a id="sym-503575"></a>

## FMetaHumanCharacterBodyIdentity::FState::CopyBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 177 · prototype

```
UE_API TArray<FMatrix44f> FMetaHumanCharacterBodyIdentity::FState::CopyBindPose() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495889)

Комментарий исходника

```
Copy the bind pose transforms
```

<a id="sym-503576"></a>

## FMetaHumanCharacterBodyIdentity::FState::CopyComponentPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 180 · prototype

```
UE_API TArray<FMatrix44f> FMetaHumanCharacterBodyIdentity::FState::CopyComponentPose() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495890)

Комментарий исходника

```
Copy the current component pose transforms
```

<a id="sym-503577"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetEvaluatePose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 183 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::SetEvaluatePose(bool bEvaluatePose)
```

[Разбор связанной реализации](symbols-0496.md#sym-495891)

Комментарий исходника

```
Sets if a pose other than MetaHuman A pose should be evaluated
```

<a id="sym-503578"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetApplyFloorOffset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 186 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::SetApplyFloorOffset(bool bApplyFloorOffset)
```

[Разбор связанной реализации](symbols-0496.md#sym-495892)

Комментарий исходника

```
Sets if a floor offset should be applied to set body state on the floor
```

<a id="sym-503579"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetNumberOfJoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 188 · prototype

```
UE_API int32 FMetaHumanCharacterBodyIdentity::FState::GetNumberOfJoints() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495893)

<a id="sym-503580"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetNeutralJointTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 189 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetNeutralJointTransform(int32 JointIndex,FVector3f & OutJointTranslation,FRotator3f & OutJointRotation) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495894)

<a id="sym-503581"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetNeutralJointTransforms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 190 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetNeutralJointTransforms(const TArray<FMatrix44f> & InBindPoseMatrices,TArray<FVector3f> & OutJointTranslations,TArray<FRotator3f> & OutJointRotations) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495895)

<a id="sym-503582"></a>

## FMetaHumanCharacterBodyIdentity::FState::CopyCombinedModelVertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 193 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::CopyCombinedModelVertexInfluenceWeights(TArray<TPair<int32,TArray<FFloatTriplet>>> & OutCombinedModelVertexInfluenceWeights) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495896)

Комментарий исходника

```
Copy the combined body model skinning weights as an array of triplets which can be used to reconstruct a sparse matrix of skinning weights
```

<a id="sym-503583"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetCombinedModelVertexInfluenceWeightsLOD0

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 196 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::SetCombinedModelVertexInfluenceWeightsLOD0(TArray<FFloatTriplet> InCombinedModelVertexInfluenceWeightsLOD0)
```

[Разбор связанной реализации](symbols-0496.md#sym-495897)

Комментарий исходника

```
Copy the combined body model skinning weights as an array of triplets for LOD0
```

<a id="sym-503584"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetCombinedModelVertexInfluenceWeightsLOD0

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 199 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::GetCombinedModelVertexInfluenceWeightsLOD0(TArray<FFloatTriplet> & OutCombinedModelVertexInfluenceWeightsLOD0) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495898)

Комментарий исходника

```
Copy the combined body model skinning weights as an array of triplets for LOD0
```

<a id="sym-503585"></a>

## FMetaHumanCharacterBodyIdentity::FState::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 202 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::Reset()
```

[Разбор связанной реализации](symbols-0496.md#sym-495899)

Комментарий исходника

```
Reset the body to the archetype
```

<a id="sym-503586"></a>

## FMetaHumanCharacterBodyIdentity::FState::ResetFaceModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 205 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::ResetFaceModel()
```

[Разбор связанной реализации](symbols-0496.md#sym-495900)

Комментарий исходника

```
Reset the face model in body state
```

<a id="sym-503587"></a>

## FMetaHumanCharacterBodyIdentity::FState::ResetBodyOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 208 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::ResetBodyOnly()
```

[Разбор связанной реализации](symbols-0496.md#sym-495901)

Комментарий исходника

```
Reset the body model only in body state, leaving the face unchanged
```

<a id="sym-503588"></a>

## FMetaHumanCharacterBodyIdentity::FState::ClearVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 211 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::ClearVertexDeltas()
```

[Разбор связанной реализации](symbols-0496.md#sym-495902)

Комментарий исходника

```
Clear any vertex-level deltas from the body state
```

<a id="sym-503589"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetMetaHumanBodyType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 214 · prototype

```
UE_API EMetaHumanBodyType FMetaHumanCharacterBodyIdentity::FState::GetMetaHumanBodyType() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495903)

Комментарий исходника

```
Get MetaHuman body type
```

<a id="sym-503590"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetMetaHumanBodyType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 217 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::SetMetaHumanBodyType(EMetaHumanBodyType InMetaHumanBodyType,bool bFitFromLegacy=false)
```

[Разбор связанной реализации](symbols-0496.md#sym-495904)

Комментарий исходника

```
Set MetaHuman body type
```

<a id="sym-503591"></a>

## FMetaHumanCharacterBodyIdentity::FState::FitToBodyDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 222 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::FitToBodyDna(TSharedRef<class IDNAReader> InBodyDna,EMetaHumanCharacterBodyFitOptions InBodyFitOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495905)

Комментарий исходника

```
Fit the Character to the supplied DNA
```

<a id="sym-503592"></a>

## FMetaHumanCharacterBodyIdentity::FState::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 226 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::FitToTarget(const TArray<FVector3f> & InVertices,const TArray<FVector3f> & InComponentJointTranslations,EMetaHumanCharacterBodyFitOptions InBodyFitOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495906)

Комментарий исходника

```
Fit the Character to the supplied vertices
```

<a id="sym-503593"></a>

## FMetaHumanCharacterBodyIdentity::FState::Conform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 230 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::Conform(const TArray<FVector3f> & InVertices,const TArray<FVector3f> & InJointRotations,bool bTargetIsInAPose,bool bEstimateJointsFromMesh)
```

[Разбор связанной реализации](symbols-0496.md#sym-495907)

Комментарий исходника

```
Conforms the model to target parameters. Vertices must be in MH topology.
```

<a id="sym-503594"></a>

## FMetaHumanCharacterBodyIdentity::FState::ConformTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 233 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::ConformTarget(const FConformTargetParams & InConformTargetParams)
```

[Разбор связанной реализации](symbols-0496.md#sym-495910)

Комментарий исходника

```
Conforms the model to target parameters. Vertices can be any topology.
```

<a id="sym-503595"></a>

## FMetaHumanCharacterBodyIdentity::FState::AlignToTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 236 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::AlignToTargetMesh(const FConformTargetParams & InConformTargetParams)
```

[Разбор связанной реализации](symbols-0496.md#sym-495909)

Комментарий исходника

```
Rigidly aligns the model to the target mesh using only global controls (scale, translation).
```

<a id="sym-503596"></a>

## FMetaHumanCharacterBodyIdentity::FState::OnMeshConformIteration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 239 · prototype

```
UE_API FMeshConformIteration & FMetaHumanCharacterBodyIdentity::FState::OnMeshConformIteration() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495912)

Комментарий исходника

```
Get delegate for updates from each iteration in conform process
```

<a id="sym-503597"></a>

## FMetaHumanCharacterBodyIdentity::FState::RefineVerticesToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 242 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::RefineVerticesToTarget(const FRefinementTargetParams & InRefinementTargetParams)
```

[Разбор связанной реализации](symbols-0496.md#sym-495913)

Комментарий исходника

```
Refines vertices to the target mesh
```

<a id="sym-503598"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetJointTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 245 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::SetJointTranslations(const TArray<FVector3f> & InComponentJointTranslations,bool bImportHelperJoints)
```

[Разбор связанной реализации](symbols-0496.md#sym-495916)

Комментарий исходника

```
Set custom joint positions
```

<a id="sym-503599"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetJointRotations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 248 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::SetJointRotations(const TArray<FVector3f> & InJointRotations,bool bImportHelperJoints)
```

[Разбор связанной реализации](symbols-0496.md#sym-495918)

Комментарий исходника

```
Set custom joint rotations
```

<a id="sym-503600"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetJointTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 251 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterBodyIdentity::FState::GetJointTranslations() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495914)

Комментарий исходника

```
Get joint positions
```

<a id="sym-503601"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 254 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::SetMesh(const TArray<FVector3f> & InVertices,bool bRepositionHelperJoints)
```

[Разбор связанной реализации](symbols-0496.md#sym-495919)

Комментарий исходника

```
Set custom mesh
```

<a id="sym-503602"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetGlobalDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 257 · prototype

```
UE_API float FMetaHumanCharacterBodyIdentity::FState::GetGlobalDeltaScale() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495922)

Комментарий исходника

```
Get and set the body vertex and joint global delta scale
```

<a id="sym-503603"></a>

## FMetaHumanCharacterBodyIdentity::FState::SetGlobalDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 258 · prototype

```
UE_API void FMetaHumanCharacterBodyIdentity::FState::SetGlobalDeltaScale(float InVertexDelta)
```

[Разбор связанной реализации](symbols-0496.md#sym-495921)

<a id="sym-503604"></a>

## FMetaHumanCharacterBodyIdentity::FState::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 262 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::Serialize(FSharedBuffer & OutArchive) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495923)

Комментарий исходника

```
Serialize/Deserialize
```

<a id="sym-503605"></a>

## FMetaHumanCharacterBodyIdentity::FState::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 263 · prototype

```
UE_API bool FMetaHumanCharacterBodyIdentity::FState::Deserialize(const FSharedBuffer & InArchive)
```

[Разбор связанной реализации](symbols-0496.md#sym-495924)

<a id="sym-503606"></a>

## FMetaHumanCharacterBodyIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 266 · prototype

```
UE_API TSharedRef<IDNAReader> FMetaHumanCharacterBodyIdentity::FState::StateToDna(dna::Reader * InDnaReader,bool bIsCombined=false,bool bUsePosedJoints=false) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495925)

Комментарий исходника

```
Create updated dna from state
```

<a id="sym-503607"></a>

## FMetaHumanCharacterBodyIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 270 · prototype

```
UE_API TSharedRef<IDNAReader> FMetaHumanCharacterBodyIdentity::FState::StateToDna(UDNAAsset * InBodyDna) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495926)

Комментарий исходника

```
This function is also deprecated since it seems quite useless since we can get DNA Reader directly from DNA and here we do unnecessary writing and reading from DNA
```

<a id="sym-503608"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetPhysicsBodyVolumes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 273 · prototype

```
UE_API TArray<PhysicsBodyVolume> FMetaHumanCharacterBodyIdentity::FState::GetPhysicsBodyVolumes(const FName & InJointName) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495927)

Комментарий исходника

```
Get the list of physics volumes for a joint
```

<a id="sym-503609"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetPresetBodyKeyPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 276 · prototype

```
UE_API TMap<FName,int32> FMetaHumanCharacterBodyIdentity::FState::GetPresetBodyKeyPoints() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495928)

Комментарий исходника

```
Get preset body keypoints from the body archetype
```

<a id="sym-503610"></a>

## FMetaHumanCharacterBodyIdentity::FState::GetBodyModelCoefficients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 279 · prototype

```
UE_API TArray<float> FMetaHumanCharacterBodyIdentity::FState::GetBodyModelCoefficients() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495929)

Комментарий исходника

```
Get the GUI controls from the underlying body state
```

<a id="sym-503611"></a>

## FMetaHumanCharacterBodyIdentity::FState::TransformTargetVerticesToBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterBodyIdentity.h, строка 285 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterBodyIdentity::FState::TransformTargetVerticesToBindPose(const TArray<FVector3f> & InVertices) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495930)

Комментарий исходника

```
Transform a set of template vertices (in UE coordinate space) that are rigidly attached to
 the body's head joint into the body identity's shape-adjusted bind frame, also in UE space.
 Intended for positioning template eyes / teeth so they can be fed into the face state's
 FitToTarget as an accurate bind-pose target.
```

<a id="sym-503612"></a>

## FMetaHumanCharacterIdentity::FMetaHumanCharacterIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 78 · prototype

```
UE_API FMetaHumanCharacterIdentity::FMetaHumanCharacterIdentity()
```

[Разбор связанной реализации](symbols-0496.md#sym-495933)

<a id="sym-503613"></a>

## FMetaHumanCharacterIdentity::~FMetaHumanCharacterIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 79 · prototype

```
UE_API FMetaHumanCharacterIdentity::~FMetaHumanCharacterIdentity()
```

[Разбор связанной реализации](symbols-0496.md#sym-495938)

<a id="sym-503614"></a>

## FMetaHumanCharacterIdentity::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 82 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::Init(const FString & InMHCDataPath,const FString & InBodyMHCDataPath,class UDNAAsset * InDNAAsset,EMetaHumanCharacterOrientation InDNAAssetOrient)
```

[Разбор связанной реализации](symbols-0496.md#sym-495936)

<a id="sym-503615"></a>

## FMetaHumanCharacterIdentity::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 85 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::Init(const FString & InMHCDataPath,const FString & InBodyMHCDataPath,TNotNull<dna::Reader * > InDNAReader,EMetaHumanCharacterOrientation InDNAAssetOrient)
```

[Разбор связанной реализации](symbols-0496.md#sym-495937)

<a id="sym-503616"></a>

## FMetaHumanCharacterIdentity::CreateState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 89 · prototype

```
UE_API TSharedPtr<FState> FMetaHumanCharacterIdentity::CreateState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-503617"></a>

## FMetaHumanCharacterIdentity::GetPresetNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 95 · prototype

```
UE_API TArray<FString> FMetaHumanCharacterIdentity::GetPresetNames() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495940)

Комментарий исходника

```
Retrieve all available presets
```

<a id="sym-503618"></a>

## FMetaHumanCharacterIdentity::CopyBodyJointsToFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 98 · prototype

```
UE_API TSharedPtr<class IDNAReader> FMetaHumanCharacterIdentity::CopyBodyJointsToFace(dna::Reader * InBodyDnaReader,dna::Reader * InFaceDnaReader,bool bUpdateDescendentJoints=false) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495941)

Комментарий исходника

```
Copy joint bind poses from body to the face dna. Optionally update descendent joints, default behaviour is for descendent joints to not move in world space.
```

<a id="sym-503619"></a>

## FMetaHumanCharacterIdentity::UpdateFaceSkinWeightsFromBodyAndVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 101 · prototype

```
UE_API TSharedPtr<class IDNAReader> FMetaHumanCharacterIdentity::UpdateFaceSkinWeightsFromBodyAndVertexNormals(const TArray<TPair<int32,TArray<FFloatTriplet>>> & InCombinedBodySkinWeights,dna::Reader * InFaceDnaReader,const FMetaHumanCharacterIdentity::FState & InState) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495942)

Комментарий исходника

```
Update skin weights for the overlapping joints in the face from the body and vertex normals
```

<a id="sym-503620"></a>

## FMetaHumanCharacterIdentity::GetNumLOD0MeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 104 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::GetNumLOD0MeshVertices(EHeadFitToTargetMeshes InMeshType) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495934)

Комментарий исходника

```
! Get the number of mesh vertices for LOD 0, for the specified mesh; returns -1 if fails
```

<a id="sym-503621"></a>

## FMetaHumanCharacterIdentity::GetMHCAPIPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 108 · prototype

```
const coretechlib::titan::api::MetaHumanCreatorAPI * FMetaHumanCharacterIdentity::GetMHCAPIPtr() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495935)

<a id="sym-503622"></a>

## FMetaHumanCharacterIdentity::FSettings::FSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 117 · prototype

```
FMetaHumanCharacterIdentity::FSettings::FSettings()
```

[Разбор связанной реализации](symbols-0496.md#sym-495943)

<a id="sym-503623"></a>

## FMetaHumanCharacterIdentity::FSettings::~FSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 118 · prototype

```
UE_API FMetaHumanCharacterIdentity::FSettings::~FSettings()
```

[Разбор связанной реализации](symbols-0496.md#sym-495944)

<a id="sym-503624"></a>

## FMetaHumanCharacterIdentity::FSettings::FSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 119 · prototype

```
FMetaHumanCharacterIdentity::FSettings::FSettings(const FSettings & InOther)
```

[Разбор связанной реализации](symbols-0496.md#sym-495945)

<a id="sym-503625"></a>

## FMetaHumanCharacterIdentity::FSettings::GlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 122 · prototype

```
UE_API float FMetaHumanCharacterIdentity::FSettings::GlobalVertexDeltaScale() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495946)

Комментарий исходника

```
Return the global per vertex delta used when evaluating
```

<a id="sym-503626"></a>

## FMetaHumanCharacterIdentity::FSettings::SetGlobalVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 125 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FSettings::SetGlobalVertexDeltaScale(float InGlobalVertexDeltaScale)
```

[Разбор связанной реализации](symbols-0496.md#sym-495947)

Комментарий исходника

```
Set the global per vertex delta used when evaluating
```

<a id="sym-503627"></a>

## FMetaHumanCharacterIdentity::FSettings::UseCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 128 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FSettings::UseCompatibilityEvaluation() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495948)

Комментарий исходника

```
Return true if compatibility evaluation is used
```

<a id="sym-503628"></a>

## FMetaHumanCharacterIdentity::FSettings::SetCompatibilityEvaluation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 131 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FSettings::SetCompatibilityEvaluation(bool bInIsCompatibilityEvaluation)
```

[Разбор связанной реализации](symbols-0496.md#sym-495949)

Комментарий исходника

```
Set whether to use compatability evaluation for combining body and head
```

<a id="sym-503629"></a>

## FMetaHumanCharacterIdentity::FSettings::GlobalHighFrequencyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 134 · prototype

```
UE_API float FMetaHumanCharacterIdentity::FSettings::GlobalHighFrequencyScale() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495950)

Комментарий исходника

```
Return the global scale used for applying high frequency variant
```

<a id="sym-503630"></a>

## FMetaHumanCharacterIdentity::FSettings::SetGlobalHighFrequencyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 137 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FSettings::SetGlobalHighFrequencyScale(float InGlobalHighFrequencyScale)
```

[Разбор связанной реализации](symbols-0496.md#sym-495951)

Комментарий исходника

```
Set the global scale used for applying high frequency variant
```

<a id="sym-503631"></a>

## FMetaHumanCharacterIdentity::FSettings::SetHighFrequencyIteration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 140 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FSettings::SetHighFrequencyIteration(int32 InHighFrequencyScale)
```

[Разбор связанной реализации](symbols-0496.md#sym-495952)

Комментарий исходника

```
Set the iterations used when applying high frequency variant
```

<a id="sym-503632"></a>

## FMetaHumanCharacterIdentity::FState::FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 154 · prototype

```
UE_API FMetaHumanCharacterIdentity::FState::FState()
```

[Разбор связанной реализации](symbols-0496.md#sym-495953)

<a id="sym-503633"></a>

## FMetaHumanCharacterIdentity::FState::~FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 155 · prototype

```
UE_API FMetaHumanCharacterIdentity::FState::~FState()
```

[Разбор связанной реализации](symbols-0496.md#sym-495954)

<a id="sym-503634"></a>

## FMetaHumanCharacterIdentity::FState::FState

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 156 · prototype

```
UE_API FMetaHumanCharacterIdentity::FState::FState(const FState & InOther)
```

[Разбор связанной реализации](symbols-0496.md#sym-495955)

<a id="sym-503635"></a>

## FMetaHumanCharacterIdentity::FState::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 159 · prototype

```
UE_API FMetaHumanRigEvaluatedState FMetaHumanCharacterIdentity::FState::Evaluate() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495956)

Комментарий исходника

```
Evaluate the DNA vertices and vertex normals based on the state
```

<a id="sym-503636"></a>

## FMetaHumanCharacterIdentity::FState::GetVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 162 · prototype

```
UE_API FVector3f FMetaHumanCharacterIdentity::FState::GetVertex(const TArray<FVector3f> & InVertices,int32 InDNAMeshIndex,int32 InDNAVertexIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495962)

Комментарий исходника

```
Get vertex in UE coordinate system for a specific dna mesh and dna vertex index
```

<a id="sym-503637"></a>

## FMetaHumanCharacterIdentity::FState::GetRawVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 165 · prototype

```
UE_API FVector3f FMetaHumanCharacterIdentity::FState::GetRawVertex(const TArray<FVector3f> & InVertices,int32 InDNAMeshIndex,int32 InDNAVertexIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495963)

Комментарий исходника

```
Get vertex in unconverted for a specific dna mesh and dna vertex index
```

<a id="sym-503638"></a>

## FMetaHumanCharacterIdentity::FState::GetRawBindPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 168 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetRawBindPose(const TArray<FVector3f> & InVertices,TArray<float> & OutBindPose) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495964)

Комментарий исходника

```
Get the raw bind pose (in DNA coord system)
```

<a id="sym-503639"></a>

## FMetaHumanCharacterIdentity::FState::GetTrianglesIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 171 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetTrianglesIndices(TArray<int32> & OutTriangleIndices) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495965)

Комментарий исходника

```
Get the triangle indices from the state
```

<a id="sym-503640"></a>

## FMetaHumanCharacterIdentity::FState::GetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 174 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetFaceModelCoefficients(TArray<float> & OutCoefficients) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495966)

Комментарий исходника

```
Get the coefficients of the underlying model
```

<a id="sym-503641"></a>

## FMetaHumanCharacterIdentity::FState::SetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 177 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetFaceModelCoefficients(const TArray<float> & InCoefficients)
```

[Разбор связанной реализации](symbols-0496.md#sym-495967)

Комментарий исходника

```
Set the coefficients of the underlying model
```

<a id="sym-503642"></a>

## FMetaHumanCharacterIdentity::FState::GetModelIdentifier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 180 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetModelIdentifier(FString & OutModelIdentifier) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495968)

Комментарий исходника

```
Get the identifier of the underlying model
```

<a id="sym-503643"></a>

## FMetaHumanCharacterIdentity::FState::EvaluateGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 183 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterIdentity::FState::EvaluateGizmos(const TArray<FVector3f> & InVertices) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495971)

Комментарий исходника

```
Evaluate the Gizmos
```

<a id="sym-503644"></a>

## FMetaHumanCharacterIdentity::FState::NumGizmos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 186 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::NumGizmos() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495969)

Комментарий исходника

```
Get the number of gizmos
```

<a id="sym-503645"></a>

## FMetaHumanCharacterIdentity::FState::EvaluateLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 189 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterIdentity::FState::EvaluateLandmarks(const TArray<FVector3f> & InVertices) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495972)

Комментарий исходника

```
Evaluate the Landmarks
```

<a id="sym-503646"></a>

## FMetaHumanCharacterIdentity::FState::NumLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 192 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::NumLandmarks() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495970)

Комментарий исходника

```
get the number of landmarks
```

<a id="sym-503647"></a>

## FMetaHumanCharacterIdentity::FState::HasLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 195 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::HasLandmark(int32 InVertexIndex) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495973)

Комментарий исходника

```
Is there a landmark present for the supplied vertex index
```

<a id="sym-503648"></a>

## FMetaHumanCharacterIdentity::FState::AddLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 198 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::AddLandmark(int32 InVertexIndex)
```

[Разбор связанной реализации](symbols-0496.md#sym-495974)

Комментарий исходника

```
Adds a single landmark.
```

<a id="sym-503649"></a>

## FMetaHumanCharacterIdentity::FState::RemoveLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 201 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::RemoveLandmark(int32 InLandmarkIndex)
```

[Разбор связанной реализации](symbols-0496.md#sym-495975)

Комментарий исходника

```
Removes a single landmark for a given landmark index. The landmark index must be in the range 0-NumLandmarks() - 1
```

<a id="sym-503650"></a>

## FMetaHumanCharacterIdentity::FState::SelectFaceVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 204 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::SelectFaceVertex(FVector3f InOrigin,FVector3f InDirection,FVector3f & OutVertex,FVector3f & OutNormal)
```

[Разбор связанной реализации](symbols-0496.md#sym-495976)

Комментарий исходника

```
Selects a face vertex given the input ray
```

<a id="sym-503651"></a>

## FMetaHumanCharacterIdentity::FState::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 207 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::Reset()
```

[Разбор связанной реализации](symbols-0496.md#sym-495978)

Комментарий исходника

```
Reset the face to the archetype
```

<a id="sym-503652"></a>

## FMetaHumanCharacterIdentity::FState::ResetNeckRegion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 210 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::ResetNeckRegion()
```

[Разбор связанной реализации](symbols-0496.md#sym-495979)

Комментарий исходника

```
Reset the neck region to the body state
```

<a id="sym-503653"></a>

## FMetaHumanCharacterIdentity::FState::Randomize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 213 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::Randomize(float InMagnitude)
```

[Разбор связанной реализации](symbols-0496.md#sym-495980)

Комментарий исходника

```
Randomize the face
```

<a id="sym-503654"></a>

## FMetaHumanCharacterIdentity::FState::GetPreset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 216 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetPreset(const FString & PresetName,int32 InPresetType,int32 InPresetRegion)
```

[Разбор связанной реализации](symbols-0496.md#sym-495981)

Комментарий исходника

```
Create a state based on preset
```

<a id="sym-503655"></a>

## FMetaHumanCharacterIdentity::FState::BlendPresets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 219 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::BlendPresets(int32 InGizmoIndex,const TArray<TPair<float,const FState * >> & InStates,EBlendOptions InBlendOptions,bool bInBlendSymmetrically)
```

[Разбор связанной реализации](symbols-0496.md#sym-495982)

Комментарий исходника

```
Blend region based on preset weights
```

<a id="sym-503656"></a>

## FMetaHumanCharacterIdentity::FState::SetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 222 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetGizmoPosition(int32 InGizmoIndex,const FVector3f & InPosition,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0496.md#sym-495983)

Комментарий исходника

```
Set the gizmo position
```

<a id="sym-503657"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoPosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 225 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoPosition(int32 InGizmoIndex,FVector3f & OutPosition) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495984)

Комментарий исходника

```
Get the gizmo position
```

<a id="sym-503658"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoPositionBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 228 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoPositionBounds(int32 InGizmoIndex,FVector3f & OutMinPosition,FVector3f & OutMaxPosition,float InBBoxReduction,bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495985)

Комментарий исходника

```
Get the gizmo position bounds
```

<a id="sym-503659"></a>

## FMetaHumanCharacterIdentity::FState::SetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 231 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetGizmoRotation(int32 InGizmoIndex,const FVector3f & InRotation,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0496.md#sym-495986)

Комментарий исходника

```
Set the gizmo rotation
```

<a id="sym-503660"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 234 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoRotation(int32 InGizmoIndex,FVector3f & OutRotation) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495987)

Комментарий исходника

```
Get the gizmo rotation
```

<a id="sym-503661"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoRotationBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 237 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoRotationBounds(int32 InGizmoIndex,FVector3f & OutMinRotation,FVector3f & OutMaxRotation,bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495988)

Комментарий исходника

```
Get the gizmo rotation bounds
```

<a id="sym-503662"></a>

## FMetaHumanCharacterIdentity::FState::SetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 240 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetGizmoScale(int32 InGizmoIndex,float InScale,bool bInSymmetric,bool bInEnforceBounds)
```

[Разбор связанной реализации](symbols-0496.md#sym-495989)

Комментарий исходника

```
Scale the gizmo
```

<a id="sym-503663"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 243 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoScale(int32 InGizmoIndex,float & OutScale) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495990)

Комментарий исходника

```
Get the gizmo scale
```

<a id="sym-503664"></a>

## FMetaHumanCharacterIdentity::FState::GetGizmoScaleBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 246 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::GetGizmoScaleBounds(int32 InGizmoIndex,float & OutMinScale,float & OutMaxScale,bool bInExpandToCurrent) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495991)

Комментарий исходника

```
Get the gizmo scale bounds
```

<a id="sym-503665"></a>

## FMetaHumanCharacterIdentity::FState::TranslateLandmark

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 249 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::TranslateLandmark(int32 InLandmarkIndex,const FVector3f & InDelta,bool bInSymmetric)
```

[Разбор связанной реализации](symbols-0496.md#sym-495992)

Комментарий исходника

```
Translate the landmarks
```

<a id="sym-503666"></a>

## FMetaHumanCharacterIdentity::FState::SetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 252 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetFaceScale(float InFaceScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496008)

Комментарий исходника

```
Set the face scale relative to the body.
```

<a id="sym-503667"></a>

## FMetaHumanCharacterIdentity::FState::GetFaceScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 255 · prototype

```
UE_API float FMetaHumanCharacterIdentity::FState::GetFaceScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496007)

Комментарий исходника

```
Returns the face scale relative to the body.
```

<a id="sym-503668"></a>

## FMetaHumanCharacterIdentity::FState::FitWithVertexDeltasFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 258 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::FitWithVertexDeltasFromBody(const TArray<FMatrix44f> & InBodyJoints,const TArray<FVector3f> & InBodyStateVerticesNoDelta,const TArray<FVector3f> & InBodyStateVerticesWithDelta,const TArray<FVector3f> & InBodyVertexNormals,const TArray<int32> & InNumVerticesPerLod)
```

[Разбор связанной реализации](symbols-0496.md#sym-495961)

Комментарий исходника

```
Fits the face state to the supplied body joints and vertices, calculates the M2MH delta from NoDelta to WithDelta vertices
```

<a id="sym-503669"></a>

## FMetaHumanCharacterIdentity::FState::SetBodyJointsAndBodyFaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 265 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetBodyJointsAndBodyFaceVertices(const TArray<FMatrix44f> & InBodyJoints,const TArray<FVector3f> & InVertices)
```

[Разбор связанной реализации](symbols-0496.md#sym-495994)

Комментарий исходника

```
Update the face state from body (bind pose, vertices)
```

<a id="sym-503670"></a>

## FMetaHumanCharacterIdentity::FState::SetBodyVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 268 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetBodyVertexNormals(const TArray<FVector3f> & InVertexNormals,const TArray<int32> & InNumVerticesPerLod)
```

[Разбор связанной реализации](symbols-0496.md#sym-495993)

Комментарий исходника

```
Set the body vertex normals, and an array giving the number of vertices for each lod
```

<a id="sym-503671"></a>

## FMetaHumanCharacterIdentity::FState::ResetNeckExclusionMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 271 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::ResetNeckExclusionMask()
```

[Разбор связанной реализации](symbols-0496.md#sym-495977)

Комментарий исходника

```
Reset the neck exclusion mask
```

<a id="sym-503672"></a>

## FMetaHumanCharacterIdentity::FState::GetVariantsCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 274 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::GetVariantsCount(const FString & InVariantName) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496004)

Комментарий исходника

```
Returns the number of variants for variant of name InVariantName (can be "eyelashes" or "teeth")
```

<a id="sym-503673"></a>

## FMetaHumanCharacterIdentity::FState::SetVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 277 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetVariant(const FString & InVariantName,TConstArrayView<float> InVariantWeights)
```

[Разбор связанной реализации](symbols-0497.md#sym-496002)

Комментарий исходника

```
Sets variant of name InVariantName  to State (can be "eyelashes" or "teeth")  *
```

<a id="sym-503674"></a>

## FMetaHumanCharacterIdentity::FState::SetExpressionActivations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 280 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetExpressionActivations(TMap<FString,float> & InExpressionActivations)
```

[Разбор связанной реализации](symbols-0497.md#sym-496003)

Комментарий исходника

```
Set the expression activations for the face state to those defined in the InExpressionActivations map
```

<a id="sym-503675"></a>

## FMetaHumanCharacterIdentity::FState::GetNumHighFrequencyVariants

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 283 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::GetNumHighFrequencyVariants() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496005)

Комментарий исходника

```
Returns the maximum number of High Frequency variants supported by the state
```

<a id="sym-503676"></a>

## FMetaHumanCharacterIdentity::FState::SetHighFrequencyVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 286 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetHighFrequencyVariant(int32 InHighFrequencyVariant)
```

[Разбор связанной реализации](symbols-0497.md#sym-496006)

Комментарий исходника

```
Set the high frequency variant to be used by this state. Set <0 for no variant.
```

<a id="sym-503677"></a>

## FMetaHumanCharacterIdentity::FState::GetHighFrequencyVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 289 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::GetHighFrequencyVariant() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496012)

Комментарий исходника

```
Returns the high frequency variant used by this state.
```

<a id="sym-503678"></a>

## FMetaHumanCharacterIdentity::FState::GetInternalSerializationVersion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 292 · prototype

```
UE_API int32 FMetaHumanCharacterIdentity::FState::GetInternalSerializationVersion() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496013)

Комментарий исходника

```
Gets internal face serialization version
```

<a id="sym-503679"></a>

## FMetaHumanCharacterIdentity::FState::FitToTarget

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 298 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::FitToTarget(const TMap<int32,TArray<FVector3f>> & InPartsVertices,const FFitToTargetOptions & InFitToTargetOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495958)

Комментарий исходника

```
Fit the Character Identity to the map of supplied part vertices (which must contain the Head, but also optionally can contain Eyes and Teeth), using the supplied options.
Note that this leaves the Identity in a state where it needs autorigging. Returns true if successful, false if not
```

<a id="sym-503680"></a>

## FMetaHumanCharacterIdentity::FState::FitFromBodyVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 304 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::FitFromBodyVertices(const TArray<FVector3f> & InBodyStateVertices,const FFitToTargetOptions & InFitToTargetOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495959)

Комментарий исходника

```
Fit the Character Identity to the body state vertices, using the supplied options.
Note that this leaves the Identity in a state where it needs autorigging. Returns true if successful, false if not
```

<a id="sym-503681"></a>

## FMetaHumanCharacterIdentity::FState::GetHeadPartVerticesFromBody

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 310 · prototype

```
UE_API TArray<FVector3f> FMetaHumanCharacterIdentity::FState::GetHeadPartVerticesFromBody(const TArray<FVector3f> & InBodyStateVertices) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495960)

Комментарий исходника

```
Extract the head-mesh vertices from a combined body vertex array.
 Returns the leading face-vertex-count entries of InBodyStateVertices, matching
 the slice that FitFromBodyVertices feeds to the underlying MHC state.
 Returns an empty array if InBodyStateVertices has too few vertices.
```

<a id="sym-503682"></a>

## FMetaHumanCharacterIdentity::FState::SetFromBodyVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 314 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetFromBodyVertexDeltaScale(float InFromBodyVertexDeltaScale)
```

[Разбор связанной реализации](symbols-0497.md#sym-496009)

Комментарий исходника

```
Sets the runtime scale applied to the M2MH vertex delta during Evaluate
```

<a id="sym-503683"></a>

## FMetaHumanCharacterIdentity::FState::ClearFromBodyVertexDeltas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 317 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::ClearFromBodyVertexDeltas()
```

[Разбор связанной реализации](symbols-0497.md#sym-496010)

Комментарий исходника

```
Clears the M2MH vertex delta applied during Evaluate
```

<a id="sym-503684"></a>

## FMetaHumanCharacterIdentity::FState::GetFromBodyVertexDeltaScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 320 · prototype

```
UE_API float FMetaHumanCharacterIdentity::FState::GetFromBodyVertexDeltaScale() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496011)

Комментарий исходника

```
Gets the runtime scale applied to the M2MH vertex delta during Evaluate
```

<a id="sym-503685"></a>

## FMetaHumanCharacterIdentity::FState::FitToFaceDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 326 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::FitToFaceDna(TSharedRef<class IDNAReader> InFaceDna,const FFitToTargetOptions & InFitToTargetOptions)
```

[Разбор связанной реализации](symbols-0496.md#sym-495957)

Комментарий исходника

```
Fit the Character Identity to the supplied DNA, using the supplied options.
Note that this leaves the Identity in a state where it needs autorigging. Returns true if successful, false otherwise (for example if the DNA selected is not appropriate)
```

<a id="sym-503686"></a>

## FMetaHumanCharacterIdentity::FState::GetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 329 · prototype

```
UE_API FMetaHumanCharacterIdentity::FSettings FMetaHumanCharacterIdentity::FState::GetSettings() const
```

[Разбор связанной реализации](symbols-0496.md#sym-495999)

Комментарий исходника

```
get settings
```

<a id="sym-503687"></a>

## FMetaHumanCharacterIdentity::FState::SetSettings

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 332 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::SetSettings(const FMetaHumanCharacterIdentity::FSettings & InSettings)
```

Комментарий исходника

```
set settings
```

<a id="sym-503688"></a>

## FMetaHumanCharacterIdentity::FState::GetGlobalScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 335 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::GetGlobalScale(float & scale) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496001)

Комментарий исходника

```
get global scale
```

<a id="sym-503689"></a>

## FMetaHumanCharacterIdentity::FState::WriteDebugAutoriggingData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 337 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::WriteDebugAutoriggingData(const FString & DirectoryPath) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495995)

<a id="sym-503690"></a>

## FMetaHumanCharacterIdentity::FState::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 339 · prototype

```
UE_API void FMetaHumanCharacterIdentity::FState::Serialize(FSharedBuffer & OutArchive) const
```

[Разбор связанной реализации](symbols-0496.md#sym-495997)

<a id="sym-503691"></a>

## FMetaHumanCharacterIdentity::FState::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 340 · prototype

```
UE_API bool FMetaHumanCharacterIdentity::FState::Deserialize(const FSharedBuffer & InArchive)
```

[Разбор связанной реализации](symbols-0496.md#sym-495998)

<a id="sym-503692"></a>

## FMetaHumanCharacterIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 342 · prototype

```
UE_API TSharedRef<class IDNAReader> FMetaHumanCharacterIdentity::FState::StateToDna(TNotNull<dna::Reader * > InDnaReader) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496014)

<a id="sym-503693"></a>

## FMetaHumanCharacterIdentity::FState::StateToDna

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCharacterIdentity.h, строка 345 · prototype

```
UE_API TSharedRef<class IDNAReader> FMetaHumanCharacterIdentity::FState::StateToDna(class UDNAAsset * InFaceDNA) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496015)

<a id="sym-503694"></a>

## UE::Wrappers::FMetaHumanConformer::FMetaHumanConformer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 30 · prototype

```
UE_API UE::Wrappers::FMetaHumanConformer::FMetaHumanConformer()
```

[Разбор связанной реализации](symbols-0497.md#sym-496016)

<a id="sym-503695"></a>

## UE::Wrappers::FMetaHumanConformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 39 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::Init(const FString & InTemplateDescriptionJson,const FString & InIdentityModelJson,const FString & InFittingConfigurationJson)
```

[Разбор связанной реализации](symbols-0497.md#sym-496017)

Комментарий исходника

```
Initialize face fitting.
@param[in] InTemplateDescriptionJson  the flattened templated description json
@param[in] InIdentityModelJson		 the flattened identity model json (dna database description)
@param[in] InFittingConfigurationJson the fitting configuration json
@returns True if initialization is successful, False otherwise.
```

<a id="sym-503696"></a>

## UE::Wrappers::FMetaHumanConformer::SetDepthInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 49 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::SetDepthInputData(const TMap<FString,const FFrameTrackingContourData * > & InLandmarksDataPerCamera,const TMap<FString,const float * > & InDepthMaps)
```

[Разбор связанной реализации](symbols-0497.md#sym-496018)

Комментарий исходника

```
Set the depth input data for one frame.
@param[in] InLandmarksDataPerCamera  The distorted landmarks for each camera.
@param[in] InDepthMaps Depthmap data per (depthmap) camera.
@returns True if setting the data was successful.

@warning Fails if scan data was set before.
```

<a id="sym-503697"></a>

## UE::Wrappers::FMetaHumanConformer::SetScanInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 64 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::SetScanInputData(const TSortedMap<FString,const FFrameTrackingContourData * > & InLandmarks2DData,const TSortedMap<FString,const FTrackingContour3D * > & InLandmarks3DData,const TArray<int32_t> & InTrianlges,const TArray<float> & InVertices,bool & bOutInvalidMeshTopology)
```

[Разбор связанной реализации](symbols-0497.md#sym-496019)

Комментарий исходника

```
Set the scan input data.
@param[in] InLandmarks2DData  The distorted 2D landmarks per camera view.
@param[in] InLandmarks3DData  The distorted 3D landmarks.
@param[in] InTrianlges  Input scan data with triangles stored as numTriangles x 3  in column major format.
@param[in] InVertices  Input scan data with vertices as numVertices x 3 in column major format.
@param[out] bOutInvalidMeshTopology  bOutInvalidMeshTopology Set to false if the mesh has a valid topology, true if all 
		vertices on the input mesh are invalid eg due to all disconnected triangles
@returns True if setting the data was successful.

@warning Fails if depthmap data was set before.
```

<a id="sym-503698"></a>

## UE::Wrappers::FMetaHumanConformer::SetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 74 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::SetCameras(const TArray<FCameraCalibration> & InCalibrations)
```

[Разбор связанной реализации](symbols-0497.md#sym-496020)

<a id="sym-503699"></a>

## UE::Wrappers::FMetaHumanConformer::FitIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 88 · prototype

```
UE_API EIdentityErrorCode UE::Wrappers::FMetaHumanConformer::FitIdentity(TArray<float> & OutVerticesFace,TArray<float> & OutVerticesLeftEye,TArray<float> & OutVerticesRightEye,TArray<float> & OutStackedToScanTransforms,TArray<float> & OutStackedToScanScales,bool bInFitEyes=false,const FString & InDebuggingDataFolder={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496021)

Комментарий исходника

```
Fit identity given input data.
@param[out] OutVerticesFace: Vertex positions describing new identity face mesh as numVertices x 3 in column major format.
@param[out] OutVerticesLeftEye: Vertex positions describing new identity left eye mesh as numVertices x 3 in column major format.
@param[out] OutVerticesRightEye: Vertex positions describing new identity right eye mesh as numVertices x 3 in column major format.
@param[out] Stacked rigid transforms, one for each input depth map (this will be 1 for a single mesh) containing 16 float values per transform
@params[out] Stacked scales, one for each input depth map (this will be 1 value for a single mesh)
@params[in] bInFitEyes, a bool if set to true, fit the eye meshes during conformation, if false, don't fit the eye meshes (which will be empty on output)
@params[in] InDebuggingDataFolder, a string containing a debugging folder to save to. If not empty, tries to save debugging data including all input data 
(camera calib json, landmarks json, reference images, depth maps as images and objs, and also results of eye fitting as objs if this is enabled.
@returns an error code which described whether the fitting was successful and what went wrong if it failed
```

<a id="sym-503700"></a>

## UE::Wrappers::FMetaHumanConformer::FitTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 97 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::FitTeeth(TArray<float> & OutVerticesTeeth,const FString & InDebuggingDataFolder={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496024)

Комментарий исходника

```
Update teeth model and position in the rig given input data.
@param[out] Vertex positions describing updated identity face mesh as numVertices x 3 in column major format.
@params[in] InDebuggingDataFolder, a string containing a debugging folder to save to. If not empty, tries to save debugging data including all input data
(camera calib json, landmarks json, reference images, depth maps as images and objs, and also results of teeth fitting as obj.
@returns True if fitting and DNA update was successful.
```

<a id="sym-503701"></a>

## UE::Wrappers::FMetaHumanConformer::ResetInputData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 103 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::ResetInputData()
```

[Разбор связанной реализации](symbols-0497.md#sym-496026)

Комментарий исходника

```
Clears previous configuration.
@returns True if successful.
```

<a id="sym-503702"></a>

## UE::Wrappers::FMetaHumanConformer::GenerateBrowMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 113 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::GenerateBrowMeshLandmarks(const FString & InCameraName,TArray<uint8> & OutJsonStream,float & OutFractionLandmarksInBrowRegion,bool bInConcatenate=false) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496027)

Комментарий исходника

```
Projects brow target landmarks to fitted mesh. Outputs brows projected to mesh as mesh landmarks.
@param[in]  InCameraName  Which camera landmarks to use for projection.
@param[out] OutJsonStream  Serialized json containing all mesh landmarks.
@param[out] OutFractionLandmarksInBrowRegion  The fraction of brow landmarks in the brow region when projected onto the face mesh.
@param[in]  bInConcatenate  Should OutJsonStream contain just projected brow landmarks (false), or to concatenate with all mesh landmarks (true).
@returns True if brow landmarks are generated successfully.
```

<a id="sym-503703"></a>

## UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 123 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(const FString & InConfigurationJson,const TArray<uint8> & InDNA,TArray<uint8> & OutPCARigMemoryBuffer,const FString & InDebuggingDataFolder={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496030)

Комментарий исходника

```
Creates a PCA rig out of input DNA RigLogic rig. 
@param[in] InConfigurationJson  A json string containing the config to convert from DNA to PCA model
@param[in] InDNA  Input DNA containing RigLogic rig.
@param[out] OutPCARigMemoryBuffer  Output block of memory for the PCA rig
@params[in] InDebuggingDataFolder, a string containing a debugging folder to save to. If not empty, tries to save debugging data which in this case is the fitted face mesh as face_fitted.obj
@returns True if calculation of the PCA rig was successful
```

<a id="sym-503704"></a>

## UE::Wrappers::FMetaHumanConformer::UpdateTeethSource

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 131 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::UpdateTeethSource(const TArray<uint8> & InDNA)
```

[Разбор связанной реализации](symbols-0497.md#sym-496022)

Комментарий исходника

```
Update the teeth source for the conformer from the supplied DNA
@param[in] InDNA  Input DNA.
@returns True if update happened successfully
```

<a id="sym-503705"></a>

## UE::Wrappers::FMetaHumanConformer::CalcTeethDepthDelta

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 142 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CalcTeethDepthDelta(float InDeltaDistanceFromCamera,float & OutDx,float & OutDy,float & OutDz)
```

[Разбор связанной реализации](symbols-0497.md#sym-496023)

Комментарий исходника

```
Calculate the offset in *RIG COORDINATE SPACE* to move the teeth a distance InDeltaDistanceFromCamera away from the first (1st) camera.
Assumes FitTeeth has been called.
@param[out] OutDx delta x for teeth in *RIG COORDINATE SPACE*.
@param[out] OutDy delta y for teeth in *RIG COORDINATE SPACE*.
@param[out] OutDz delta z for teeth in *RIG COORDINATE SPACE*.
@param[in] InDeltaDistanceFromCamera The distance in cm to move the current teeth away from the camera position.
@returns True if fitting was successful.
```

<a id="sym-503706"></a>

## UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 151 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig(const FString & InConfigurationJson,UDNAAsset * InDNAAsset)
```

[Разбор связанной реализации](symbols-0497.md#sym-496028)

Комментарий исходника

```
Check that the supplied PCA from DNA rig config is valid.
@param[in] InConfigurationJson  Path to pca from dna configuration file or Json string containing the config.
@param[in] InDNAAsset  An example DNA asset to be used with the config.
@returns True if the config is valid, false otherwise
```

<a id="sym-503707"></a>

## UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 159 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CheckPcaModelFromDnaRigConfig(const FString & InConfigurationJson,TSharedPtr<IDNAReader> InDNAReader)
```

[Разбор связанной реализации](symbols-0497.md#sym-496029)

Комментарий исходника

```
Check that the supplied PCA from DNA reader rig config is valid.
@param[in] InConfigurationJson  Path to pca from dna configuration file or Json string containing the config.
@param[in] InDNAReader  An example DNA reader to be used with the config.
@returns True if the config is valid, false otherwise
```

<a id="sym-503708"></a>

## UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 168 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(const FString & InConfigurationFilename,const FString & InDNAFilename,TArray<uint8> & OutPCARigMemoryBuffer)
```

[Разбор связанной реализации](symbols-0497.md#sym-496031)

Комментарий исходника

```
Creates a PCA rig out of input DNA RigLogic rig.
@param[in] InConfigurationFilename  Path to pca from dna configuration file.
@param[in] InDNAFilename  Path to input DNA rig file.
@param[out] OutPCARigMemoryBuffer  Output block of memory for the PCA rig
@returns True if calculation of the PCA rig was successful
```

<a id="sym-503709"></a>

## UE::Wrappers::FMetaHumanConformer::FitRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 178 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::FitRigid(TArray<float> & OutVerticesFace,TArray<float> & OutStackedToScanTranform,TArray<float> & OutStackedToScanScale,int32 InIterations)
```

[Разбор связанной реализации](symbols-0497.md#sym-496032)

Комментарий исходника

```
Fit identity given input data.
@param[out] OutVerticesFace  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the transformation.
@param[in] InNumIters  Number of iterations of the optimization.
@returns True if fitting was successful.
```

<a id="sym-503710"></a>

## UE::Wrappers::FMetaHumanConformer::FitPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 190 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::FitPcaRig(const TArray<uint8> & InPcaRig,const TArray<uint8> & InNeutralDNABuffer,TArray<float> & OutVerticesFace,TArray<float> & OutStackedToScanTranform,TArray<float> & OutStackedToScanScale,const FString & InDebuggingDataFolder={})
```

[Разбор связанной реализации](symbols-0497.md#sym-496033)

Комментарий исходника

```
Fit expression using PCA rog given input data.
@param[in] InPcaRig  Input DNA -must be PCA rig- to be used as deformable model to fit the expression.
@param[in] InNeutralDNABuffer  the DNA for the neutral pose
@param[out] OutVertexPositions  Vertex positions describing new identity as numVertices x 3 in column major format placed in *RIG COORDINATE SPACE*.
@param[out] OutStackedToScanTransforms  Stacked 4x4 transform matrices in column major format.
@param[out] OutStackedToScanScales  Stacked scale values. Scale is not a linear part of ToScanTransform, and needs to be applied after the transformation.
@params[in] InDebuggingDataFolder, a string containing a debugging folder to save to. If not empty, tries to save debugging data which in this case is the fitted face mesh as face_fitted.obj
@returns True if fitting was successful.
```

<a id="sym-503711"></a>

## UE::Wrappers::FMetaHumanConformer::UpdateRigWithTeethMeshVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 199 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::UpdateRigWithTeethMeshVertices(const TArray<uint8> & InDNA,const TArray<float> & InVertices,TArray<uint8> & OutDNA)
```

[Разбор связанной реализации](symbols-0497.md#sym-496025)

Комментарий исходника

```
Update teeth model and position in the rig given input data.
@param[in] InDNA  Input DNA.
@param[in] InVertices  Input target vertex positions - Teeth mesh vertices - as numVertices x 3 in column major order..
@param[out] OutDna  Updated dna.
@returns True if fitting and DNA update was successful.
```

<a id="sym-503712"></a>

## UE::Wrappers::FMetaHumanConformer::SetModelRegularization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 206 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::SetModelRegularization(float InValue)
```

[Разбор связанной реализации](symbols-0497.md#sym-496034)

Комментарий исходника

```
Set regularization for non-rigid fitting.
@param[in] regularization multiplier
@returns True if successful.
```

<a id="sym-503713"></a>

## UE::Wrappers::FMetaHumanConformer::ApplyDeltaDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 215 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::ApplyDeltaDNA(const TArray<uint8> & InRawDNABuffer,const TArray<uint8> & InRawDeltaDNABuffer,TArray<uint8> & OutRawCombinedUnscaledDNABuffer) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496035)

Комментарий исходника

```
Apply the supplied delta DNA to the DNA, and then scale the output about the scaling pivot position, and return in the output buffer.
@param[in] InRawDNABuffer  The input base DNA supplied as a raw block of memory.
@param[in] InRawDeltaDNABuffer  The input delta DNA supplied as a raw block of memory.
@param[out] OutRawCombinedUnscaledDNABuffer  Output block of memory for the combined DNA (but not scaled to metric scale).
@returns True if calculation of the combined DNA rig was successful, false otherwise
```

<a id="sym-503714"></a>

## UE::Wrappers::FMetaHumanConformer::ApplyScaleToDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 226 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::ApplyScaleToDNA(const TArray<uint8> & InRawDNABuffer,float InScale,const FVector & InScalingPivot,TArray<uint8> & OutRawScaledDNABuffer) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496036)

Комментарий исходника

```
Scale the supplied input DNA about the scaling pivot position, and return in the output buffer.
@param[in] InRawDNABuffer  The input  DNA supplied as a raw block of memory.
@param[in] InScale  The scaling factor to apply.
@param[in] InScalingPivot  The input delta DNA supplied as a raw buffer of data.
@param[out] OutRawScaledDNABuffer  Output block of memory for the scaled DNA.
@returns True if calculation of the scaled DNA rig was successful, false otherwise
```

<a id="sym-503715"></a>

## UE::Wrappers::FMetaHumanConformer::TransformRigOrigin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 236 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::TransformRigOrigin(const TArray<uint8> & InRawDNABuffer,const FMatrix44f & InTransformMatrix,TArray<uint8> & OutTransformedDNABuffer) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496037)

Комментарий исходника

```
Apply the supplied rigid transform to the input DNA, and and return in the output buffer.
@param[in] InRawDNABuffer  The input DNA supplied as a raw block of memory.
@param[in] InTransformMatrix  The transform matrix to apply. The transform matrix should be supplied in OpenCV coordinate system.
@param[out] OutTransformedDNABuffer  Output block of memory for the transformed DNA.
@returns True if calculation of the transformed DNA rig was successful, false otherwise
```

<a id="sym-503716"></a>

## UE::Wrappers::FMetaHumanConformer::DNAToBuffer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 244 · prototype

```
UE_API TArray<uint8> UE::Wrappers::FMetaHumanConformer::DNAToBuffer(UDNAAsset * InDNAAsset)
```

[Разбор связанной реализации](symbols-0497.md#sym-496040)

Комментарий исходника

```
Converts a DNA asset into a byte array.
@param[in] InDNAAsset  DNA asset.
@returns The byte array
```

<a id="sym-503717"></a>

## UE::Wrappers::FMetaHumanConformer::DNAToBuffer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 252 · prototype

```
UE_API TArray<uint8> UE::Wrappers::FMetaHumanConformer::DNAToBuffer(TSharedPtr<IDNAReader> InDNAReader)
```

[Разбор связанной реализации](symbols-0497.md#sym-496041)

Комментарий исходника

```
Converts a DNA reader into a byte array.
@param[in] InDNAReader  DNA reader.
@returns The byte array
```

<a id="sym-503718"></a>

## UE::Wrappers::FMetaHumanConformer::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 259 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::CheckControlsConfig(const FString & InControlsConfigJson) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496038)

Комментарий исходника

```
Check that the supplied json string for the controls config is valid.
@param[in] InControlsConfigJson: the json config defining the set of shapes which help position the teeth without intersecting the mesh
@returns True if controls config json is valid, false otherwise
```

<a id="sym-503719"></a>

## UE::Wrappers::FMetaHumanConformer::RefineTeethPlacement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanConformer.h, строка 269 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanConformer::RefineTeethPlacement(const FString & InControlsConfigJson,const TArray<uint8> & InRawDNAPlusDeltaDNABuffer,const TArray<uint8> & InRawDNABuffer,TArray<uint8> & OutRawRefinedDNAPlusDeltaDNABuffer) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496039)

Комментарий исходника

```
Refine the teeth placement provided as output from the autorigging service so that they are in a better starting position
@param[in] InControlsConfigJson: the json config defining the set of shapes which help position the teeth without intersecting the mesh
@param[in] InRawDNAPlusDeltaDNABuffer: a buffer containing the raw DNA plus delta DNA from the autorigging service (unscaled)
@param[in] InRawDNABuffer: a buffer containing the raw DNA returned from the autorigging service (to be used as reference)
@param[out] OutRawRefinedDNAPlusDeltaDNABuffer: a buffer containing a refined version of InDNAPlusDeltaDNABuffer with the teeth in a better position
@returns True if calculation of DNA with refined teeth placement was successful, false otherwise
```

<a id="sym-503720"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCoreTechLibGlobals.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanCoreTechLib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-503721"></a>

## FMetaHumanCoreTechLibVersion::GetMetaHumanCoreTechLibVersionString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCoreTechLibVersion.h, строка 13 · prototype

```
UE_API FString FMetaHumanCoreTechLibVersion::GetMetaHumanCoreTechLibVersionString()
```

[Разбор связанной реализации](symbols-0497.md#sym-496047)

Комментарий исходника

```
Returns the Titan Lib version as a string
```

<a id="sym-503722"></a>

## UE::MetaHuman::GetClosestUVIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCoreTechMeshUtils.h, строка 21 · prototype

```
UE_API TArray<TPair<int32,float>> UE::MetaHuman::GetClosestUVIndices(const TArray<FVector2f> & InMeshUVs,const TArray<FVector2f> & InInputUVs)
```

[Разбор связанной реализации](symbols-0497.md#sym-496048)

Комментарий исходника

```
For each InInputUVs, find the closest UV from the InMeshUVs and return the index and distance in UV space from it
@param[in] InMeshUVs Mesh UVs to be searched within  
@param[in] InInputUVs Array of UVs. For each UV, finds the closest UV in InMeshUVs and returns it's index  
@returns Returns the index of corresponding UV in InMeshUVs and distance to UV for each input UV in InInputUVs
```

<a id="sym-503723"></a>

## UE::MetaHuman::GetNeighbouringVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCoreTechMeshUtils.h, строка 23 · prototype

```
UE_API TMap<int32,TArray<int32>> UE::MetaHuman::GetNeighbouringVertices(const TSharedPtr<IDNAReader> & InDNAReader,int32 InDNAMeshIndex,const TArray<int32> & InVertexIds)
```

[Разбор связанной реализации](symbols-0497.md#sym-496049)

<a id="sym-503724"></a>

## UE::MetaHuman::GetJointWorldTranslations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanCoreTechMeshUtils.h, строка 25 · prototype

```
UE_API TArray<FVector3f> UE::MetaHuman::GetJointWorldTranslations(const TSharedPtr<IDNAReader> & InDNAReader)
```

[Разбор связанной реализации](symbols-0497.md#sym-496050)

<a id="sym-503725"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::FMetaHumanEvaluateRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 26 · prototype

```
UE_API UE::Wrappers::FMetaHumanEvaluateRig::FMetaHumanEvaluateRig()
```

[Разбор связанной реализации](symbols-0497.md#sym-496051)

Комментарий исходника

```
Default constructor
```

<a id="sym-503726"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 33 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA(UDNA * InDNA)
```

[Разбор связанной реализации](symbols-0497.md#sym-496052)

Комментарий исходника

```
Set the DNA of the rig to be evaluated
@param[in] InDNA: the UDNA asset containing the rig to be evaluated
@returns true if the DNA is set successfully, false otherwise
```

<a id="sym-503727"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 42 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::SetRigDNA(UDNAAsset * InDNAAsset)
```

[Разбор связанной реализации](symbols-0497.md#sym-496053)

Комментарий исходника

```
Set the DNA of the rig to be evaluated (deprecated - use UDNA instead)
@param[in] InDNAAsset: the legacy DNAAsset containing the rig to be evaluated
@returns true if the DNAAsset is set successfully, false otherwise
@deprecated Use SetRigDNA(UDNA*) instead
```

<a id="sym-503728"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::IsRigDNASet

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 48 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::IsRigDNASet() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496054)

Комментарий исходника

```
Return whether the rig DNA has been set for the class
@returns true if the rig DNA has been set, false otherwise
```

<a id="sym-503729"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 59 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::EvaluateRawControls(const TMap<FString,float> & InControls,const TArray<int> & InMeshIndices,int32 InLod,TArray<TArray<FVector>> & OutMeshVertices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496055)

Комментарий исходника

```
Evaluate the supplied map of raw controls, and return the evaluated mesh vertices for the specified mesh indices. Rig must have been set using SetRigDNA.
@param[in] InControls: a map of raw control name to control value. Additional controls will be ignored; missing controls will be set to 0. Control names should 
use the control names used in MH Animation sequences ie CTRL_expressions_ rather than CTRL_expressions.
@param[in] InMeshIndices: an array of mesh indices for which we want to evaluate the vertices. Mesh Indices must be in the range 0-GetNumMeshes()-1
@param[in] InLod: the lod to evaluate the vertices for, which must be >=0 and < GetNumLods()
@param[out] OutMeshVertices: an array of array of vector. Each array contains the evaluated vertices for the specified mesh index.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503730"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetNumMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 66 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::GetNumMeshes(int32 & OutNumMeshes) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496056)

Комментарий исходника

```
Get the number of meshes for the rig DNA. Rig must have been set using SetRigDNA.
@param[out] OutNumMeshes: contains the number of meshes for the rig DNA.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503731"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetNumLODs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 73 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::GetNumLODs(int32 & OutNumLods) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496058)

Комментарий исходника

```
Get the number of lods for the rig DNA. Rig must have been set using SetRigDNA.
@param[out] OutNumLods: contains the number of lods for the rig DNA.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503732"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetMeshIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 81 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::GetMeshIndex(const FString & InMeshName,int32 & OutMeshIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496057)

Комментарий исходника

```
Get the mesh index for the specified mesh name for the rig DNA. Rig must have been set using SetRigDNA.
@param[in] InMeshName: the mesh name. Must be a valid mesh name for the rig.
@param[out] OutMeshIndex: contains the corresponding mesh index for the mesh name.
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503733"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetRawControlNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 88 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::GetRawControlNames(TArray<FString> & OutRawControlNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496059)

Комментарий исходника

```
Get the raw control names for the rig DNA. Rig must have been set using SetRigDNA.
@param[out] OutRawControlNames: contains the control names
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503734"></a>

## UE::Wrappers::FMetaHumanEvaluateRig::GetMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanEvaluateRig.h, строка 95 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanEvaluateRig::GetMeshNames(TArray<FString> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496060)

Комментарий исходника

```
Get the mesh names for the rig DNA. Rig must have been set using SetRigDNA.
@param[out] OutMeshNames: contains the mesh names
@returns true if evaluated successfully, false otherwise
```

<a id="sym-503735"></a>

## FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 21 · prototype

```
UE_API FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer()
```

[Разбор связанной реализации](symbols-0497.md#sym-496068)

<a id="sym-503736"></a>

## FMetaHumanFaceTextureSynthesizer::~FMetaHumanFaceTextureSynthesizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 22 · function

```
FMetaHumanFaceTextureSynthesizer::~FMetaHumanFaceTextureSynthesizer()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Clear()
```

<a id="sym-503737"></a>

## FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 27 · prototype

```
FMetaHumanFaceTextureSynthesizer::FMetaHumanFaceTextureSynthesizer(const FMetaHumanFaceTextureSynthesizer & InOther)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-503738"></a>

## FMetaHumanFaceTextureSynthesizer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 34 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::Init(const FString & InTextureSynthesisFolderPath,int32 InNumThreads=0)
```

[Разбор связанной реализации](symbols-0497.md#sym-496069)

Комментарий исходника

```
Initialize the Texture Synthesis object by loading all the necessary model data from the MetaHumanCharacter content
InTextureSynthesisFolderPath should point to a folder with the texture synthesis model data as used by the UE data loader
InNumThreads is the number of threads to use for each texture synthesis map, pass 0 for single thread synthesis
```

<a id="sym-503739"></a>

## FMetaHumanFaceTextureSynthesizer::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 39 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::IsValid() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496070)

Комментарий исходника

```
Returns whether the Texture Synthesis object has been initialized and the internal model data are valid
```

<a id="sym-503740"></a>

## FMetaHumanFaceTextureSynthesizer::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 44 · prototype

```
UE_API void FMetaHumanFaceTextureSynthesizer::Clear()
```

[Разбор связанной реализации](symbols-0497.md#sym-496071)

Комментарий исходника

```
Releases any memory allocated by the Texture Synthesis object
```

<a id="sym-503741"></a>

## FMetaHumanFaceTextureSynthesizer::GetMaxHighFrequencyIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 49 · prototype

```
UE_API int32 FMetaHumanFaceTextureSynthesizer::GetMaxHighFrequencyIndex() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496072)

Комментарий исходника

```
Get the maximum value for the HF index the model supports
```

<a id="sym-503742"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureSizeX

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 54 · prototype

```
UE_API int32 FMetaHumanFaceTextureSynthesizer::GetTextureSizeX() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496073)

Комментарий исходника

```
Size of the generated Textures along the first dimension
```

<a id="sym-503743"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureSizeY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 59 · prototype

```
UE_API int32 FMetaHumanFaceTextureSynthesizer::GetTextureSizeY() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496074)

Комментарий исходника

```
Size of the generated Textures along the second dimension
```

<a id="sym-503744"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 64 · prototype

```
UE_API ERawImageFormat::Type FMetaHumanFaceTextureSynthesizer::GetTextureFormat() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496075)

Комментарий исходника

```
Image format of the generated textures
```

<a id="sym-503745"></a>

## FMetaHumanFaceTextureSynthesizer::GetTextureColorSpace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 69 · prototype

```
UE_API EGammaSpace FMetaHumanFaceTextureSynthesizer::GetTextureColorSpace() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496076)

Комментарий исходника

```
Color space of the generated textures
```

<a id="sym-503746"></a>

## FMetaHumanFaceTextureSynthesizer::GetSupportedAlbedoMapTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 85 · prototype

```
UE_API TArray<EMapType> FMetaHumanFaceTextureSynthesizer::GetSupportedAlbedoMapTypes() const
```

Комментарий исходника

```
Returns the albedo map types that can be synthesized by this model (without input HF maps)
```

<a id="sym-503747"></a>

## FMetaHumanFaceTextureSynthesizer::GetSupportedNormalMapTypes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 90 · prototype

```
UE_API TArray<EMapType> FMetaHumanFaceTextureSynthesizer::GetSupportedNormalMapTypes() const
```

Комментарий исходника

```
Returns the normal map types that can be selected by this model
```

<a id="sym-503748"></a>

## FMetaHumanFaceTextureSynthesizer::GetSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 106 · prototype

```
UE_API FLinearColor FMetaHumanFaceTextureSynthesizer::GetSkinTone(const FVector2f & InUV) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496079)

Комментарий исходника

```
Gets the Skin Tone for a given Skin UV value
@returns Color in sRGB space
```

<a id="sym-503749"></a>

## FMetaHumanFaceTextureSynthesizer::ProjectSkinTone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 114 · prototype

```
UE_API FVector2f FMetaHumanFaceTextureSynthesizer::ProjectSkinTone(const FLinearColor & InSkinTone,const int HFIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496080)

Комментарий исходника

```
Projects a skin tone to the texture model and returns the Skin UV Value
The returned UV value is clamped to [0,1] if the input skin tone is projected
outside the bounds what the texture model can represent.
@param InSkinTone the skin tone to project in sRGB space.
```

<a id="sym-503750"></a>

## FMetaHumanFaceTextureSynthesizer::GetBodyAlbedoGain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 120 · prototype

```
UE_API FVector3f FMetaHumanFaceTextureSynthesizer::GetBodyAlbedoGain(const FVector2f & InUV) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496081)

Комментарий исходника

```
Gets the body albedo gain for a given Skin UV value
@returns Albedo gain
```

<a id="sym-503751"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 126 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedo(const FTextureSynthesisParams & InTextureSynthesisParams,FImageView OutAlbedoImage) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496082)

Комментарий исходника

```
Synthesize an albedo texture map with the input parameters and store in the passed ImageView object
OutAlbedoImage should be pre-allocated with the appropriate size and format
```

<a id="sym-503752"></a>

## FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 132 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::SynthesizeAlbedoWithHF(const FTextureSynthesisParams & InTextureSynthesisParams,const TStaticArray<TArray<uint8>,4> & InHFMaps,FImageView OutAlbedoImage) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496083)

Комментарий исходника

```
Synthesize an albedo texture map using the input HF maps
OutAlbedoImage should be pre-allocated with the same target resolution of the input HFMap and this model output format
```

<a id="sym-503753"></a>

## FMetaHumanFaceTextureSynthesizer::SelectNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 138 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::SelectNormal(const FTextureSynthesisParams & InTextureSynthesisParams,FImageView OutNormalImage) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496088)

Комментарий исходника

```
Select a normal texture map based on the input parameters
OutNormalImage should be pre-allocated with the appropriate size and format
```

<a id="sym-503754"></a>

## FMetaHumanFaceTextureSynthesizer::SelectCavity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 144 · prototype

```
UE_API bool FMetaHumanFaceTextureSynthesizer::SelectCavity(int32 HighFrequencyIndex,FImageView OutCavityImage) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496089)

Комментарий исходника

```
Select the cavity texture map to be used for this HF index
OutCavityImage should be pre-allocated with the appropriate size and format
```

<a id="sym-503755"></a>

## FMetaHumanFaceTextureSynthesizer::GetFaceTextureAttributeMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 150 · prototype

```
UE_API const FMetaHumanFaceTextureAttributeMap & FMetaHumanFaceTextureSynthesizer::GetFaceTextureAttributeMap() const
```

[Разбор связанной реализации](symbols-0497.md#sym-496095)

Комментарий исходника

```
Gets the texture attribute map associated with the face texture synthesizer.
```

<a id="sym-503756"></a>

## FMetaHumanFaceTextureAttributeMap::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 161 · prototype

```
UE_API bool FMetaHumanFaceTextureAttributeMap::Init(const FString & InTextureSynthesisFolderPath,int32 NumTextures)
```

[Разбор связанной реализации](symbols-0497.md#sym-496090)

<a id="sym-503757"></a>

## FMetaHumanFaceTextureAttributeMap::NumAttributes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 163 · function

```
int32 FMetaHumanFaceTextureAttributeMap::NumAttributes() const
```

Возвращает результат AttributeNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает AttributeNames.Num()
```

<a id="sym-503758"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 165 · prototype

```
UE_API const FString & FMetaHumanFaceTextureAttributeMap::GetAttributeName(int32 Idx) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496091)

<a id="sym-503759"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeValueNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 167 · prototype

```
UE_API const TArray<FString> & FMetaHumanFaceTextureAttributeMap::GetAttributeValueNames(int32 Idx) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496092)

<a id="sym-503760"></a>

## FMetaHumanFaceTextureAttributeMap::GetAttributeValues

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 169 · prototype

```
UE_API const TArray<int32> & FMetaHumanFaceTextureAttributeMap::GetAttributeValues(int32 Idx) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496093)

<a id="sym-503761"></a>

## FMetaHumanFaceTextureAttributeMap::GetAllIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 171 · function

```
const TArray<int32> & FMetaHumanFaceTextureAttributeMap::GetAllIndices() const
```

Границы Ctags · строки 171–171

```
171 Возвращает AllIndices
```

<a id="sym-503762"></a>

## FMetaHumanFaceTextureAttributeMap::Filter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 173 · prototype

```
UE_API TArray<int32> FMetaHumanFaceTextureAttributeMap::Filter(int32 AttributeIndex,int32 AttributeValue,const TArray<int32> & InIndices) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496094)

<a id="sym-503763"></a>

## FMetaHumanFilteredFaceTextureIndices::FMetaHumanFilteredFaceTextureIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 186 · prototype

```
UE_API FMetaHumanFilteredFaceTextureIndices::FMetaHumanFilteredFaceTextureIndices(const FMetaHumanFaceTextureAttributeMap & FaceTextureAttributeMap,const TArray<int32> & AttributeValues)
```

[Разбор связанной реализации](symbols-0497.md#sym-496096)

<a id="sym-503764"></a>

## FMetaHumanFilteredFaceTextureIndices::Num

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 188 · function

```
int32 FMetaHumanFilteredFaceTextureIndices::Num() const
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает Indices.Num()
```

<a id="sym-503765"></a>

## FMetaHumanFilteredFaceTextureIndices::ConvertTextureIndexToFilterIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 190 · prototype

```
UE_API int32 FMetaHumanFilteredFaceTextureIndices::ConvertTextureIndexToFilterIndex(int32 TextureIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496097)

<a id="sym-503766"></a>

## FMetaHumanFilteredFaceTextureIndices::ConvertFilterIndexToTextureIndex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanFaceTextureSynthesizer.h, строка 192 · prototype

```
UE_API int32 FMetaHumanFilteredFaceTextureIndices::ConvertFilterIndexToTextureIndex(int32 FilterIndex) const
```

[Разбор связанной реализации](symbols-0497.md#sym-496098)

<a id="sym-503767"></a>

## IsIdentityErrorCodeWarningOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Public/MetaHumanIdentityErrorCode.h, строка 44 · function

```
bool IsIdentityErrorCodeWarningOnly(EIdentityErrorCode InIdentityErrorOrWarning)
```

Результат определяет оператор == для левого операнда InIdentityErrorOrWarning и правого операнда EIdentityErrorCode::BrowsProjectionWarning.

AST · строки 44–47

```
46 Возвращает InIdentityErrorOrWarning == EIdentityErrorCode::BrowsProjectionWarning
```

<a id="sym-503768"></a>

## FMetaHumanImageViewerModule::StartupModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/MetaHumanImageViewerModule.cpp, строка 5 · function

```
void FMetaHumanImageViewerModule::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-503769"></a>

## FMetaHumanImageViewerModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/MetaHumanImageViewerModule.cpp, строка 10 · function

```
void FMetaHumanImageViewerModule::ShutdownModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-503770"></a>

## FMetaHumanImageViewerModule::StartupModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/MetaHumanImageViewerModule.h, строка 13 · prototype

```
void FMetaHumanImageViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0504.md#sym-503768)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-503771"></a>

## FMetaHumanImageViewerModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/MetaHumanImageViewerModule.h, строка 14 · prototype

```
void FMetaHumanImageViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0504.md#sym-503769)

<a id="sym-503772"></a>

## SMetaHumanImageViewer::Construct

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 8 · function

```
void SMetaHumanImageViewer::Construct(const FArguments & InArgs)
```

AST · строки 8–21

```
10 Вызывает SImage::Construct(SImage::FArguments() .Image(InArgs._Image))
13 Если (InArgs._CommandList.IsSet())
15   Записывает в CommandList значение InArgs._CommandList.Get()
17 Иначе
19   Записывает в CommandList значение MakeShared<FUICommandList>()
```

<a id="sym-503773"></a>

## SMetaHumanImageViewer::HandleMouseButtonDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 23 · function

```
FReply SMetaHumanImageViewer::HandleMouseButtonDown(const FGeometry & InGeometry,const FVector2f & InLocalMouse,const FKey & InEffectingButton)
```

AST · строки 23–45

```
25 Объявляет — FReply Reply = FReply::Unhandled();
27 Если (!bIsPanning && InEffectingButton == EKeys::RightMouseButton)
29   Записывает в MouseOrig.X значение InLocalMouse.X / InGeometry.GetLocalSize().X
30   Записывает в MouseOrig.Y значение InLocalMouse.Y / InGeometry.GetLocalSize().Y
32   Записывает в UVOrig значение GetImageAttribute().Get()->GetUVRegion()
34   Записывает в bIsPanning значение true
36   Записывает в Reply значение FReply::Handled()
39 Если (Reply.IsEventHandled())
41   Вызывает Reply.CaptureMouse(SharedThis(this))
44 Возвращает Reply
```

<a id="sym-503774"></a>

## SMetaHumanImageViewer::HandleMouseButtonUp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 47 · function

```
FReply SMetaHumanImageViewer::HandleMouseButtonUp(const FGeometry & InGeometry,const FVector2f & InLocalMouse,const FKey & InEffectingButton)
```

AST · строки 47–64

```
49 Объявляет — FReply Reply = FReply::Unhandled();
51 Если (bIsPanning && InEffectingButton == EKeys::RightMouseButton)
53   Записывает в bIsPanning значение false
55   Записывает в Reply значение FReply::Handled()
58 Если (Reply.IsEventHandled())
60   Вызывает Reply.ReleaseMouseCapture()
63 Возвращает Reply
```

<a id="sym-503775"></a>

## SMetaHumanImageViewer::HandleMouseMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 66 · function

```
FReply SMetaHumanImageViewer::HandleMouseMove(const FGeometry & InGeometry,const FVector2f & InLocalMouse)
```

AST · строки 66–87

```
68 Объявляет — FReply Reply = FReply::Unhandled();
70 Если (bIsPanning)
72   Объявляет — FVector2f Mouse;
73   Записывает в Mouse.X значение InLocalMouse.X / InGeometry.GetLocalSize().X
74   Записывает в Mouse.Y значение InLocalMouse.Y / InGeometry.GetLocalSize().Y
76   Объявляет — FVector2f MouseDelta = MouseOrig - Mouse;
78   Объявляет — FBox2f UV = UVOrig;
79   Записывает в UV значение UV.ShiftBy(FVector2f(MouseDelta.X * (UV.Max.X - UV.Min.X), MouseDelta.Y * (UV.Max.Y - UV.Min.Y)))
81   Вызывает OnViewChanged.Broadcast(UV)
83   Записывает в Reply значение FReply::Handled()
86 Возвращает Reply
```

<a id="sym-503776"></a>

## SMetaHumanImageViewer::HandleMouseWheel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 89 · function

```
FReply SMetaHumanImageViewer::HandleMouseWheel(const FGeometry & InGeometry,const FVector2f & InLocalMouse,float InWheelDelta)
```

AST · строки 89–109

```
91 Объявляет — float X = InLocalMouse.X / InGeometry.GetLocalSize().X;
92 Объявляет — float Y = InLocalMouse.Y / InGeometry.GetLocalSize().Y;
94 Объявляет — FBox2f UV = GetImageAttribute().Get()->GetUVRegion();
96 Записывает в X значение UV.Min.X + X * (UV.Max.X - UV.Min.X)
97 Записывает в Y значение UV.Min.Y + Y * (UV.Max.Y - UV.Min.Y)
99 Объявляет — float Delta = InWheelDelta < 0 ? 1.1 : 1.0 / 1.1;
101 Записывает в UV.Min.X значение X - (X - UV.Min.X) * Delta
102 Записывает в UV.Max.X значение X + (UV.Max.X - X) * Delta
103 Записывает в UV.Min.Y значение Y - (Y - UV.Min.Y) * Delta
104 Записывает в UV.Max.Y значение Y + (UV.Max.Y - Y) * Delta
106 Вызывает OnViewChanged.Broadcast(UV)
108 Возвращает FReply::Handled()
```

<a id="sym-503777"></a>

## SMetaHumanImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 111 · function

```
FReply SMetaHumanImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 111–114

```
113 Возвращает HandleMouseButtonDown(InGeometry, InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), InMouseEvent.GetEffectingButton())
```

<a id="sym-503778"></a>

## SMetaHumanImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 116 · function

```
FReply SMetaHumanImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 116–119

```
118 Возвращает HandleMouseButtonUp(InGeometry, InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), InMouseEvent.GetEffectingButton())
```

<a id="sym-503779"></a>

## SMetaHumanImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 121 · function

```
FReply SMetaHumanImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 121–124

```
123 Возвращает HandleMouseMove(InGeometry, InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()))
```

<a id="sym-503780"></a>

## SMetaHumanImageViewer::OnMouseWheel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 126 · function

```
FReply SMetaHumanImageViewer::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 126–129

```
128 Возвращает HandleMouseWheel(InGeometry, InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), InMouseEvent.GetWheelDelta())
```

<a id="sym-503781"></a>

## SMetaHumanImageViewer::OnKeyDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 131 · function

```
FReply SMetaHumanImageViewer::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 131–141

```
133 Если (CommandList->ProcessCommandBindings(InKeyEvent))
135   Возвращает FReply::Handled()
137 Иначе
139   Возвращает SImage::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-503782"></a>

## SMetaHumanImageViewer::SupportsKeyboardFocus

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 143 · function

```
bool SMetaHumanImageViewer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–146

```
145 Возвращает true
```

<a id="sym-503783"></a>

## SMetaHumanImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 148 · function

```
int32 SMetaHumanImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

AST · строки 148–216

```
152 Если (InAllottedGeometry != Geometry)
154   Записывает в Geometry значение InAllottedGeometry
155   Вызывает OnGeometryChanged.Broadcast()
158 Объявляет — FSlateColorBrush Brush = FSlateColorBrush(FLinearColor::White);
159 Объявляет — FLinearColor Colour = FLinearColor(0, 0, 0);
160 Объявляет — int32 LayerId = InLayerId;
162 Если (!GetImageAttribute().Get()->GetResourceObject())
164   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, InAllottedGeometry.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
165   Операция — LayerId++
167   Возвращает LayerId
170 Записывает в LayerId значение SImage::OnPaint(InArgs, InAllottedGeometry, InWidgetClippingRect, OutDrawElements, LayerId, InWidgetStyle, InParentEnabled)
171 Операция — LayerId++
173 Если (bDrawBlanking)
175   Объявляет — FBox2f UV = GetImageAttribute().Get()->GetUVRegion();
176   Объявляет — FVector2f Size = InAllottedGeometry.GetLocalSize();
178   Если (UV.Min.X < 0)
180     Объявляет — float Factor = FMath::Min(-UV.Min.X / (UV.Max.X - UV.Min.X), 1);
181     Объявляет — FGeometry Box = InAllottedGeometry.MakeChild(FVector2f(Factor * Size.X, Size.Y), FSlateLayoutTransform(1.f, FVector2f(0, 0)));
183     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, Box.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
184     Операция — LayerId++
187   Если (UV.Min.Y < 0)
189     Объявляет — float Factor = FMath::Min(-UV.Min.Y / (UV.Max.Y - UV.Min.Y), 1);
190     Объявляет — FGeometry Box = InAllottedGeometry.MakeChild(FVector2f(Size.X, Factor * Size.Y), FSlateLayoutTransform(1.f, FVector2f(0, 0)));
192     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, Box.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
193     Операция — LayerId++
196   Если (UV.Max.X > 1)
198     Объявляет — float Factor = FMath::Max((-UV.Min.X + 1) / (UV.Max.X - UV.Min.X), 0);
199     Объявляет — FGeometry Box = InAllottedGeometry.MakeChild(FVector2f(Size.X - Factor * Size.X, Size.Y), FSlateLayoutTransform(1.f, FVector2f(Factor * Size.X, 0)));
201     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, Box.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
202     Операция — LayerId++
205   Если (UV.Max.Y > 1)
207     Объявляет — float Factor = FMath::Max((-UV.Min.Y + 1) / (UV.Max.Y - UV.Min.Y), 0);
208     Объявляет — FGeometry box = InAllottedGeometry.MakeChild(FVector2f(Size.X, Size.Y - Factor * Size.Y), FSlateLayoutTransform(1.f, FVector2f(0, Factor * Size.Y)));
210     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, box.ToPaintGeometry(), &Brush, ESlateDrawEffect::None, Colour)
211     Операция — LayerId++
215 Возвращает LayerId
```

<a id="sym-503784"></a>

## SMetaHumanImageViewer::SetNonConstBrush

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 218 · function

```
void SMetaHumanImageViewer::SetNonConstBrush(FSlateBrush * InBrush)
```

AST · строки 218–223

```
220 Записывает в NonConstBrush значение InBrush
222 Вызывает OnGeometryChanged.AddRaw(this, &SMetaHumanImageViewer::GeometryChanged)
```

<a id="sym-503785"></a>

## SMetaHumanImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 225 · function

```
void SMetaHumanImageViewer::ResetView()
```

AST · строки 225–231

```
227 Если (NonConstBrush)
229   Вызывает GeometryChanged()
```

<a id="sym-503786"></a>

## SMetaHumanImageViewer::GeometryChanged

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 233 · function

```
void SMetaHumanImageViewer::GeometryChanged()
```

AST · строки 233–260

```
235 Объявляет — FVector2f WidgetSize = GetPaintSpaceGeometry().GetLocalSize();
236 Объявляет — FVector2f ImageSize = NonConstBrush->GetImageSize();
238 Если (WidgetSize.X < 1 || WidgetSize.Y < 1 || ImageSize.X < 1 || ImageSize.Y < 1)
240   Завершает вызов без значения
243 Объявляет — float WidgetAspect = float(WidgetSize.X) / WidgetSize.Y;
244 Объявляет — float ImageAspect = float(ImageSize.X) / ImageSize.Y;
246 Объявляет — float XRange, YRange;
248 Если (ImageAspect > WidgetAspect)
250   Записывает в XRange значение 1.0
251   Записывает в YRange значение ImageAspect / WidgetAspect
253 Иначе
255   Записывает в XRange значение WidgetAspect / ImageAspect
256   Записывает в YRange значение 1.0
259 Вызывает NonConstBrush->SetUVRegion(FBox2f(FVector2f(0.5 - XRange / 2, 0.5 - YRange / 2), FVector2f(0.5 + XRange / 2, 0.5 + YRange / 2)))
```

<a id="sym-503787"></a>

## SMetaHumanImageViewer::SetDrawBlanking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Private/SMetaHumanImageViewer.cpp, строка 262 · function

```
void SMetaHumanImageViewer::SetDrawBlanking(bool bInDrawBlanking)
```

Выполняет присваивание bDrawBlanking из bInDrawBlanking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–265

```
264 Записывает в bDrawBlanking значение bInDrawBlanking
```

<a id="sym-503788"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewChanged,FBox2f)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewChanged,FBox2f). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-503789"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGeometryChanged)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-503790"></a>

## SMetaHumanImageViewer::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 17 · function

```
SMetaHumanImageViewer::SLATE_BEGIN_ARGS(SMetaHumanImageViewer)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-503791"></a>

## SMetaHumanImageViewer::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 20 · prototype

```
SMetaHumanImageViewer::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Image resource
```

<a id="sym-503792"></a>

## SMetaHumanImageViewer::HandleMouseButtonDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 28 · prototype

```
UE_API FReply SMetaHumanImageViewer::HandleMouseButtonDown(const FGeometry & InGeometry,const FVector2f & InLocalMouse,const FKey & InEffectingButton)
```

[Разбор связанной реализации](symbols-0504.md#sym-503773)

<a id="sym-503793"></a>

## SMetaHumanImageViewer::HandleMouseButtonUp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 29 · prototype

```
UE_API FReply SMetaHumanImageViewer::HandleMouseButtonUp(const FGeometry & InGeometry,const FVector2f & InLocalMouse,const FKey & InEffectingButton)
```

[Разбор связанной реализации](symbols-0504.md#sym-503774)

<a id="sym-503794"></a>

## SMetaHumanImageViewer::HandleMouseMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 30 · prototype

```
UE_API FReply SMetaHumanImageViewer::HandleMouseMove(const FGeometry & InGeometry,const FVector2f & InLocalMouse)
```

[Разбор связанной реализации](symbols-0504.md#sym-503775)

<a id="sym-503795"></a>

## SMetaHumanImageViewer::HandleMouseWheel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 31 · prototype

```
UE_API FReply SMetaHumanImageViewer::HandleMouseWheel(const FGeometry & InGeometry,const FVector2f & InLocalMouse,float InWheelDelta)
```

[Разбор связанной реализации](symbols-0504.md#sym-503776)

<a id="sym-503796"></a>

## SMetaHumanImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 33 · prototype

```
UE_API FReply SMetaHumanImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0504.md#sym-503777)

<a id="sym-503797"></a>

## SMetaHumanImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 34 · prototype

```
UE_API FReply SMetaHumanImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0504.md#sym-503778)

<a id="sym-503798"></a>

## SMetaHumanImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 35 · prototype

```
UE_API FReply SMetaHumanImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0504.md#sym-503779)

<a id="sym-503799"></a>

## SMetaHumanImageViewer::OnMouseWheel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 36 · prototype

```
UE_API FReply SMetaHumanImageViewer::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0504.md#sym-503780)

<a id="sym-503800"></a>

## SMetaHumanImageViewer::OnKeyDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 37 · prototype

```
UE_API FReply SMetaHumanImageViewer::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0504.md#sym-503781)

<a id="sym-503801"></a>

## SMetaHumanImageViewer::SupportsKeyboardFocus

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 38 · prototype

```
UE_API bool SMetaHumanImageViewer::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0504.md#sym-503782)

<a id="sym-503802"></a>

## SMetaHumanImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 40 · prototype

```
UE_API int32 SMetaHumanImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InWidgetClippingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool InParentEnabled) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503783)

<a id="sym-503803"></a>

## SMetaHumanImageViewer::SetNonConstBrush

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 46 · prototype

```
UE_API void SMetaHumanImageViewer::SetNonConstBrush(FSlateBrush * InBrush)
```

[Разбор связанной реализации](symbols-0504.md#sym-503784)

<a id="sym-503804"></a>

## SMetaHumanImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 47 · prototype

```
UE_API void SMetaHumanImageViewer::ResetView()
```

[Разбор связанной реализации](symbols-0504.md#sym-503785)

<a id="sym-503805"></a>

## SMetaHumanImageViewer::SetDrawBlanking

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 49 · prototype

```
UE_API void SMetaHumanImageViewer::SetDrawBlanking(bool bInDrawBlanking)
```

[Разбор связанной реализации](symbols-0504.md#sym-503787)

<a id="sym-503806"></a>

## SMetaHumanImageViewer::GeometryChanged

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanImageViewer/Public/SMetaHumanImageViewer.h, строка 62 · prototype

```
UE_API void SMetaHumanImageViewer::GeometryChanged()
```

[Разбор связанной реализации](symbols-0504.md#sym-503786)

<a id="sym-503807"></a>

## FMetaHumanPipelineCoreModule::StartupModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/MetaHumanPipelineCoreModule.cpp, строка 24 · prototype

```
void FMetaHumanPipelineCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0504.md#sym-503809)

<a id="sym-503808"></a>

## FMetaHumanPipelineCoreModule::HandleRealtimeMonoCVarChanged

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/MetaHumanPipelineCoreModule.cpp, строка 28 · prototype

```
void FMetaHumanPipelineCoreModule::HandleRealtimeMonoCVarChanged(IConsoleVariable * InRealtimeMonoCVar) const
```

[Разбор связанной реализации](symbols-0504.md#sym-503810)

<a id="sym-503809"></a>

## FMetaHumanPipelineCoreModule::StartupModule

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/MetaHumanPipelineCoreModule.cpp, строка 31 · function

```
void FMetaHumanPipelineCoreModule::StartupModule()
```

AST · строки 31–38

```
34 Вызывает HandleRealtimeMonoCVarChanged(CVarEnableRealtimeMonoDebug.AsVariable())
37 Вызывает CVarEnableRealtimeMonoDebug.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FMetaHumanPipelineCoreModule::HandleRealtimeMonoCVarChanged))
```

<a id="sym-503810"></a>

## FMetaHumanPipelineCoreModule::HandleRealtimeMonoCVarChanged

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/MetaHumanPipelineCoreModule.cpp, строка 40 · function

```
void FMetaHumanPipelineCoreModule::HandleRealtimeMonoCVarChanged(IConsoleVariable * InRealtimeMonoCVar) const
```

AST · строки 40–72

```
42 Ветка препроцессора — #if WITH_METADATA
43   Объявляет — UEnum* Enum = StaticEnum<EHyprsenseRealtimeNodeDebugImage>();
45   Объявляет — const TArray<EHyprsenseRealtimeNodeDebugImage> Items = { EHyprsenseRealtimeNodeDebugImage::None, EHyprsenseRealtimeNodeDebugImage::Input, EHyprsenseRealtimeNodeDebugImage::FaceDetect, EHyprsenseRealtimeNodeDebugImage::Headpose, EHyprsenseRealtimeNodeDebugImage::Trackers, EHyprsenseRealtimeNodeDebugImage::Solver };
55   Перебор — for (const EHyprsenseRealtimeNodeDebugImage Item : Items)
57     Объявляет — int64 Index = Enum->GetIndexByValue(static_cast<int64>(Item));
59     Если (InRealtimeMonoCVar->GetBool() || Item == EHyprsenseRealtimeNodeDebugImage::None || Item == EHyprsenseRealtimeNodeDebugImage::Input || Item == EHyprsenseRealtimeNodeDebugImage::Trackers)
64       Вызывает Enum->RemoveMetaData(TEXT("Hidden"), Index)
66     Иначе
68       Вызывает Enum->SetMetaData(TEXT("Hidden"), TEXT("true"), Index)
```

<a id="sym-503811"></a>

## UE::MetaHuman::Pipeline::FAudioLoadNode::FAudioLoadNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 15 · function

```
UE::MetaHuman::Pipeline::FAudioLoadNode::FAudioLoadNode(const FString & InName)
```

AST · строки 15–18

```
15 Инициализирует — : FNode("AudioLoad", InName)
17 Вызывает Pins.Add(FPin("Audio Out", EPinDirection::Output, EPinType::Audio))
```

<a id="sym-503812"></a>

## UE::MetaHuman::Pipeline::FAudioLoadNode::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 20 · function

```
bool UE::MetaHuman::Pipeline::FAudioLoadNode::Load(const USoundWave * InSoundWave)
```

AST · строки 20–32

```
22 Вызывает PcmData.Reset()
23 Записывает в SampleRate значение 0
24 Записывает в NumChannels значение 0
26 Объявляет — bool bIsOk = false;
27 Ветка препроцессора — #if WITH_EDITOR
28   Записывает в bIsOk значение InSoundWave && InSoundWave->GetImportedSoundWaveData(PcmData, SampleRate, NumChannels)
31 Возвращает bIsOk
```

<a id="sym-503813"></a>

## UE::MetaHuman::Pipeline::FAudioLoadNode::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 34 · function

```
bool UE::MetaHuman::Pipeline::FAudioLoadNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 34–49

```
36 Если (PcmData.IsEmpty())
38   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoAudio)
39   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("No audio data"))
40   Возвращает false
43 Объявляет — const int32 FrameOffsetInSamples = FrameOffset / FrameRate * SampleRate;
44 Записывает в PcmIndex значение FrameOffsetInSamples * NumChannels * 2
46 Записывает в StartFrame значение -1
48 Возвращает true
```

<a id="sym-503814"></a>

## UE::MetaHuman::Pipeline::FAudioLoadNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 51 · function

```
bool UE::MetaHuman::Pipeline::FAudioLoadNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 51–91

```
53 Объявляет — const int32 CurrentFrame = InPipelineData->GetFrameNumber();
55 Если (StartFrame == -1)
57   Записывает в StartFrame значение CurrentFrame
60 Объявляет — const int32 EndOfFrameInSamples = (CurrentFrame - StartFrame + FrameOffset + 1) / FrameRate * SampleRate;
61 Объявляет — const int32 EndOfFrameInBytes = FMath::Min(EndOfFrameInSamples * NumChannels * 2, PcmData.Num());
62 Объявляет — const int32 BytesForThisFrame = EndOfFrameInBytes - PcmIndex;
64 Если (BytesForThisFrame > 0)
66   Объявляет — FAudioDataType Output;
67   Записывает в Output.NumChannels значение NumChannels
68   Записывает в Output.SampleRate значение SampleRate
69   Записывает в Output.NumSamples значение BytesForThisFrame / (Output.NumChannels * 2)
70   Вызывает Output.Data.SetNumUninitialized(Output.NumSamples * Output.NumChannels)
72   Объявляет — const int16* InputData = (const int16*) &PcmData[PcmIndex];
73   Объявляет — const float InputDataMaxValue = std::numeric_limits<int16>::max();
74   Объявляет — float* OutputData = Output.Data.GetData();
75   Объявляет — const int32 NumElements = Output.NumSamples * Output.NumChannels;
76   Цикл — for (int32 Index = 0; Index < NumElements; ++Index, ++InputData, ++OutputData)
78     Записывает в *OutputData значение *InputData / InputDataMaxValue
81   Обновляет PcmIndex операцией += с BytesForThisFrame
83   Вызывает InPipelineData->SetData<FAudioDataType>(Pins[0], MoveTemp(Output))
85   Возвращает true
87 Иначе
89   Возвращает false
```

<a id="sym-503815"></a>

## UE::MetaHuman::Pipeline::FAudioLoadNode::End

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 93 · function

```
bool UE::MetaHuman::Pipeline::FAudioLoadNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 93–100

```
95 Вызывает PcmData.Reset()
96 Записывает в SampleRate значение 0
97 Записывает в NumChannels значение 0
99 Возвращает true
```

<a id="sym-503816"></a>

## UE::MetaHuman::Pipeline::FAudioSaveNode::FAudioSaveNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 104 · function

```
UE::MetaHuman::Pipeline::FAudioSaveNode::FAudioSaveNode(const FString & InName)
```

AST · строки 104–107

```
104 Инициализирует — : FNode("AudioSave", InName)
106 Вызывает Pins.Add(FPin("Audio In", EPinDirection::Input, EPinType::Audio))
```

<a id="sym-503817"></a>

## UE::MetaHuman::Pipeline::FAudioSaveNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 109 · function

```
bool UE::MetaHuman::Pipeline::FAudioSaveNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 109–129

```
111 Объявляет — const FAudioDataType& Input = InPipelineData->GetData<FAudioDataType>(Pins[0]);
113 Записывает в NumChannels значение Input.NumChannels
114 Записывает в SampleRate значение Input.SampleRate
116 Объявляет — const float* InputData = (const float*) Input.Data.GetData();
117 Объявляет — const int16 PcmDataMaxValue = std::numeric_limits<int16>::max();
118 Объявляет — const int32 NumElements = Input.NumSamples * Input.NumChannels;
119 Цикл — for (int32 Index = 0; Index < NumElements; ++Index, ++InputData)
121   Объявляет — const int16 Value = *InputData * PcmDataMaxValue;
122   Объявляет — const uint8* PcmValue = (const uint8*) &Value;
124   Вызывает PcmData.Add(PcmValue[0])
125   Вызывает PcmData.Add(PcmValue[1])
128 Возвращает true
```

<a id="sym-503818"></a>

## UE::MetaHuman::Pipeline::FAudioSaveNode::End

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 131 · function

```
bool UE::MetaHuman::Pipeline::FAudioSaveNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 131–149

```
133 Если (!PcmData.IsEmpty())
135   Объявляет — TArray<uint8> WavFileData;
136   Вызывает SerializeWaveFile(WavFileData, PcmData.GetData(), PcmData.Num(), NumChannels, SampleRate)
138   Если (!FFileHelper::SaveArrayToFile(WavFileData, *FilePath))
140     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToSave)
141     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to save"))
142     Возвращает false
146 Вызывает PcmData.Reset()
148 Возвращает true
```

<a id="sym-503819"></a>

## UE::MetaHuman::Pipeline::FAudioConvertNode::FAudioConvertNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 153 · function

```
UE::MetaHuman::Pipeline::FAudioConvertNode::FAudioConvertNode(const FString & InName)
```

AST · строки 153–157

```
153 Инициализирует — : FNode("AudioResample", InName)
155 Вызывает Pins.Add(FPin("Audio In", EPinDirection::Input, EPinType::Audio))
156 Вызывает Pins.Add(FPin("Audio Out", EPinDirection::Output, EPinType::Audio))
```

<a id="sym-503820"></a>

## UE::MetaHuman::Pipeline::FAudioConvertNode::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 159 · function

```
bool UE::MetaHuman::Pipeline::FAudioConvertNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 159–164

```
161 Записывает в bResamplerInitialized значение false
163 Возвращает true
```

<a id="sym-503821"></a>

## UE::MetaHuman::Pipeline::FAudioConvertNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/AudioUtilNodes.cpp, строка 166 · function

```
bool UE::MetaHuman::Pipeline::FAudioConvertNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 166–226

```
168 Объявляет — FAudioDataType Output = InPipelineData->GetData<FAudioDataType>(Pins[0]);
170 Если (Output.NumChannels != NumChannels)
172   Если (Output.NumChannels == 2 && NumChannels == 1)
174     Объявляет — TArray<float> Mono;
175     Вызывает Mono.SetNumUninitialized(Output.NumSamples)
177     Объявляет — const float* StereoData = Output.Data.GetData();
178     Объявляет — float* MonoData = Mono.GetData();
180     Цикл — for (int32 Index = 0; Index < Output.NumSamples; ++Index, StereoData += 2, ++MonoData)
182       Записывает в *MonoData значение (StereoData[0] + StereoData[1]) / 2
185     Записывает в Output.NumChannels значение 1
186     Записывает в Output.Data значение Mono
188   Иначе
190     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::UnsupportedChannelMix)
191     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Unsupported channel mix - have %i want %i"), Output.NumChannels, NumChannels))
192     Возвращает false
196 Если (Output.SampleRate != SampleRate)
198   Если (!bResamplerInitialized)
200     Вызывает Resampler.Init(Audio::EResamplingMethod::ZeroOrderHold, float(SampleRate) / Output.SampleRate, 1)
201     Записывает в bResamplerInitialized значение true
204   Объявляет — TArray<float> ResampledBuffer;
205   Объявляет — const int32 ResampledSamplesCount = (float) Output.NumSamples / (float) Output.SampleRate * SampleRate;
206   Вызывает ResampledBuffer.SetNumZeroed(ResampledSamplesCount)
208   Объявляет — int32 ResampledNumFrames = 0;
209   Если (Resampler.ProcessAudio(Output.Data.GetData(), Output.NumSamples, true, ResampledBuffer.GetData(), ResampledSamplesCount, ResampledNumFrames) == 0)
211     Записывает в Output.SampleRate значение SampleRate
212     Записывает в Output.NumSamples значение ResampledSamplesCount
213     Записывает в Output.Data значение ResampledBuffer
215   Иначе
217     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToResample)
218     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Resampling failed"))
219     Возвращает false
223 Вызывает InPipelineData->SetData<FAudioDataType>(Pins[1], MoveTemp(Output))
225 Возвращает true
```

<a id="sym-503822"></a>

## FMonocularAnimationPipelineModels::FMonocularAnimationPipelineModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 54 · function

```
FMonocularAnimationPipelineModels::FMonocularAnimationPipelineModels()
```

AST · строки 54–58

```
56 Записывает в NNEBackend значение CVarMetaHumanRealtimeVideoBackend.GetValueOnAnyThread()
57 Вызывает SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::Default)
```

<a id="sym-503823"></a>

## FMonocularAnimationPipelineModels::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 60 · function

```
bool FMonocularAnimationPipelineModels::IsValid() const
```

AST · строки 60–63

```
62 Возвращает FaceDetector.IsValid() && FaceHeadPoseTracker.IsValid() && FaceSolver.IsValid()
```

<a id="sym-503824"></a>

## FMonocularAnimationPipelineModels::SetModelConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 65 · function

```
void FMonocularAnimationPipelineModels::SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration InModelConfiguration)
```

AST · строки 65–114

```
67 Записывает в ModelConfiguration значение InModelConfiguration
69 Объявляет — const bool bUseCoreML = NNEBackend == TEXT("NNERuntimeCoreML");
70 Объявляет — const FString ContentRoot = bUseCoreML ? TEXT("/MetaHumanCoreML") : TEXT("/MetaHumanCoreTech");
71 Объявляет — const FString RealtimeMonoRoot = ContentRoot + TEXT("/RealtimeMono");
73 Записывает в FaceHeadPoseTracker значение RealtimeMonoRoot + TEXT("/HeadPoseTracker.HeadPoseTracker")
75 Объявляет — bool bFoundBodyTrackerPlugin = false;
76 Объявляет — const FString MetaHumanBodyPluginContentDir = TEXT("/MetaHumanBodyTracker");
76 Операция — ;
77 Если (TSharedPtr<IPlugin> BodyPlugin = IPluginManager::Get().FindPlugin(TEXT("MetaHumanBodyTracker")))
79   Записывает в bFoundBodyTrackerPlugin значение true
82 Выбор ветви — switch (ModelConfiguration)
84   Ветка EHyprsenseRealtimeNodeModelConfiguration::Default
85     Записывает в FaceDetector значение ContentRoot + TEXT("/GenericTracker/FaceDetector.FaceDetector")
86     Записывает в FaceSolver значение RealtimeMonoRoot + TEXT("/GenericRigSolver.GenericRigSolver")
87     Выходит из ближайшего цикла или switch — break;
89   Ветка EHyprsenseRealtimeNodeModelConfiguration::StereoHMC
90     Записывает в FaceDetector значение ContentRoot + TEXT("/GenericTracker/FaceDetector.FaceDetector")
91     Записывает в FaceSolver значение RealtimeMonoRoot + TEXT("/StereoHMCRigSolver.StereoHMCRigSolver")
92     Выходит из ближайшего цикла или switch — break;
94   Ветка EHyprsenseRealtimeNodeModelConfiguration::SmallFace
95     Если (bFoundBodyTrackerPlugin)
98       Объявляет — const FString FaceModelsDir = MetaHumanBodyPluginContentDir + TEXT("/FaceModels") + (bUseCoreML ? TEXT("/CoreML") : TEXT(""));
99       Записывает в FaceDetector значение FaceModelsDir + TEXT("/SmallFaceDetector.SmallFaceDetector")
100       Записывает в FaceSolver значение FaceModelsDir + TEXT("/SmallFaceSolver.SmallFaceSolver")
102     Иначе
104       Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "MetaHumanBodyTracker plugin not found; using default face model configuration")
105       Записывает в FaceDetector значение ContentRoot + TEXT("/GenericTracker/FaceDetector.FaceDetector")
106       Записывает в FaceSolver значение RealtimeMonoRoot + TEXT("/GenericRigSolver.GenericRigSolver")
108     Выходит из ближайшего цикла или switch — break;
110   Ветка default
111     Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Unknown realtime model configuration")
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-503825"></a>

## UE::MetaHuman::Pipeline::CoreMLActiveControlFlags::UE_ARRAY_COUNT

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 159 · prototype

```
static_assert (==174) UE::MetaHuman::Pipeline::CoreMLActiveControlFlags::UE_ARRAY_COUNT(GenericRigSolver)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-503826"></a>

## UE::MetaHuman::Pipeline::CoreMLActiveControlFlags::UE_ARRAY_COUNT

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 182 · prototype

```
static_assert (==174) UE::MetaHuman::Pipeline::CoreMLActiveControlFlags::UE_ARRAY_COUNT(StereoHMCRigSolver)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-503827"></a>

## UE::MetaHuman::Pipeline::GetOutputShapeMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 251 · function

```
TMap<FString,UE::NNE::FSymbolicTensorShape> UE::MetaHuman::Pipeline::GetOutputShapeMap(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & Model)
```

AST · строки 251–259

```
253 Объявляет — TMap<FString, UE::NNE::FSymbolicTensorShape> Map;
254 Перебор — for (const UE::NNE::FTensorDesc& Desc : Model->GetOutputTensorDescs())
256   Вызывает Map.Add(Desc.GetName(), Desc.GetShape())
258 Возвращает Map
```

<a id="sym-503828"></a>

## UE::MetaHuman::Pipeline::ShapeMatches

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 261 · function

```
bool UE::MetaHuman::Pipeline::ShapeMatches(const UE::NNE::FSymbolicTensorShape & Actual,const UE::NNE::FTensorShape & Expected)
```

AST · строки 261–271

```
263 Объявляет — TConstArrayView<int32> ActualData = Actual.GetData();
264 Объявляет — TConstArrayView<uint32> ExpectedData = Expected.GetData();
265 Если (ActualData.Num() != ExpectedData.Num())
265   Возвращает false
266 Цикл — for (int32 Index = 0; Index < ActualData.Num(); ++Index)
268   Если (ActualData[Index] != static_cast<int32>(ExpectedData[Index]))
268     Возвращает false
270 Возвращает true
```

<a id="sym-503829"></a>

## UE::MetaHuman::Pipeline::FindMatchingVariant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 278 · function

```
int32 UE::MetaHuman::Pipeline::FindMatchingVariant(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & Model,const TArray<FModelVariant> & Variants)
```

AST · строки 278–301

```
282 Объявляет — TMap<FString, UE::NNE::FSymbolicTensorShape> Outputs = GetOutputShapeMap(Model);
283 Цикл — for (int32 VariantIndex = 0; VariantIndex < Variants.Num(); ++VariantIndex)
285   Объявляет — bool bAllMatch = true;
286   Перебор — for (const TPair<FString, FModelOutputDesc>& Entry : Variants[VariantIndex])
288     Объявляет — const UE::NNE::FSymbolicTensorShape* ActualShape = Outputs.Find(Entry.Value.Name);
289     Если (!ActualShape || !ShapeMatches(*ActualShape, Entry.Value.Shape))
291       Записывает в bAllMatch значение false
292       Выходит из ближайшего цикла или switch — break;
295   Если (bAllMatch)
297     Возвращает VariantIndex
300 Возвращает INDEX_NONE
```

<a id="sym-503830"></a>

## UE::MetaHuman::Pipeline::BuildOutputIndexMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 307 · function

```
TMap<FString,int32> UE::MetaHuman::Pipeline::BuildOutputIndexMap(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & Model)
```

AST · строки 307–316

```
309 Объявляет — TMap<FString, int32> IndexMap;
310 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputDescs = Model->GetOutputTensorDescs();
311 Цикл — for (int32 i = 0; i < OutputDescs.Num(); ++i)
313   Вызывает IndexMap.Add(OutputDescs[i].GetName(), i)
315 Возвращает IndexMap
```

<a id="sym-503831"></a>

## UE::MetaHuman::Pipeline::UEImageToHSImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 320 · function

```
TArray<float> UE::MetaHuman::Pipeline::UEImageToHSImage(int32 InWidth,int32 InHeight,const uint8 * InData,bool bInNorm)
```

AST · строки 320–356

```
322 Объявляет — TArray<float> Output;
323 Вызывает Output.SetNumUninitialized(InWidth * InHeight * 3)
325 Объявляет — const int32 FullSize = InHeight * InWidth;
326 Объявляет — const int32 TwiceFullSize = 2 * FullSize;
327 Объявляет — int32 OutputIndex = 0;
328 Объявляет — const float Sqrt2 = FMath::Sqrt(2.f);
329 Объявляет — const float ImageMean = 127.0f;
330 Объявляет — const float ImageStd = 128.0f;
332 Цикл — for (int32 Y = 0; Y < InHeight; ++Y)
334   Цикл — for (int32 X = 0; X < InWidth; ++X, ++OutputIndex, InData += 4)
336     Объявляет — const float Blue = InData[0];
337     Объявляет — const float Green = InData[1];
338     Объявляет — const float Red = InData[2];
340     Если (bInNorm)
342       Записывает в Output[OutputIndex] значение (((Red / 255.f) - 0.5) * Sqrt2)
343       Записывает в Output[OutputIndex + FullSize] значение (((Green / 255.f) - 0.5) * Sqrt2)
344       Записывает в Output[OutputIndex + TwiceFullSize] значение (((Blue / 255.f) - 0.5) * Sqrt2)
346     Иначе
348       Записывает в Output[OutputIndex] значение (Red - ImageMean) / ImageStd
349       Записывает в Output[OutputIndex + FullSize] значение (Green - ImageMean) / ImageStd
350       Записывает в Output[OutputIndex + TwiceFullSize] значение (Blue - ImageMean) / ImageStd
355 Возвращает Output
```

<a id="sym-503832"></a>

## UE::MetaHuman::Pipeline::HSImageToUEImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 358 · function

```
TArray<uint8> UE::MetaHuman::Pipeline::HSImageToUEImage(int32 InWidth,int32 InHeight,const TArray<float,TAlignedHeapAllocator<64>> & InData,bool bInNorm)
```

AST · строки 358–391

```
360 Объявляет — TArray<uint8> Output;
361 Вызывает Output.SetNumUninitialized(InWidth * InHeight * 4)
363 Объявляет — const int32 FullSize = InHeight * InWidth;
364 Объявляет — const int32 TwiceFullSize = 2 * FullSize;
365 Объявляет — int32 InputIndex = 0;
366 Объявляет — int32 OutputIndex = 0;
367 Объявляет — const float Sqrt2 = FMath::Sqrt(2.f);
369 Цикл — for (int32 Y = 0; Y < InHeight; ++Y)
371   Цикл — for (int32 X = 0; X < InWidth; ++X, OutputIndex += 4, ++InputIndex)
373     Если (bInNorm)
375       Записывает в Output[OutputIndex] значение ((InData[InputIndex + TwiceFullSize] / Sqrt2) + 0.5) * 255
376       Записывает в Output[OutputIndex + 1] значение ((InData[InputIndex + FullSize] / Sqrt2) + 0.5) * 255
377       Записывает в Output[OutputIndex + 2] значение ((InData[InputIndex] / Sqrt2) + 0.5) * 255
379     Иначе
381       Записывает в Output[OutputIndex] значение (InData[InputIndex + TwiceFullSize] * 128) + 127
382       Записывает в Output[OutputIndex + 1] значение (InData[InputIndex + FullSize] * 128) + 127
383       Записывает в Output[OutputIndex + 2] значение (InData[InputIndex] * 128) + 127
386     Записывает в Output[OutputIndex + 3] значение 255
390 Возвращает Output
```

<a id="sym-503833"></a>

## UE::MetaHuman::Pipeline::EigenToCV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 394 · function

```
cv::Mat UE::MetaHuman::Pipeline::EigenToCV(const Eigen::Matrix<float,2,3> & InMatrix)
```

AST · строки 394–407

```
396 Объявляет — cv::Mat Matrix(2, 3, CV_64FC1);
398 Цикл — for (int32 Row = 0; Row < 2; ++Row)
400   Цикл — for (int32 Col = 0; Col < 3; ++Col)
402     Записывает в Matrix.at<double>(Row, Col) значение InMatrix(Row, Col)
406 Возвращает Matrix
```

<a id="sym-503834"></a>

## UE::MetaHuman::Pipeline::estimate_head_pose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 708 · function

```
void UE::MetaHuman::Pipeline::estimate_head_pose(const float in_image_width,const float in_image_height,const float in_focal,const Eigen::Matrix2Xf & in_joint_landmarks,const Eigen::Matrix3f & in_head_rotation,const Eigen::Vector3f & in_translation,Eigen::Matrix3f & out_rotation,Eigen::Vector3f & out_translation)
```

AST · строки 708–832

```
719 Объявляет — Eigen::Matrix3f intrinsic{ { -in_focal, 0.0f, in_image_width * 0.5f }, { 0.0f, in_focal, in_image_height * 0.5f }, { 0.0f, 0.0, 1.0f } };
725 Объявляет — Eigen::Matrix3f intrinsic_inv = intrinsic.inverse();
727 Объявляет — Eigen::Matrix2Xf S(2, num_skull_points);
728 Цикл — for (int i = 0; i < num_skull_points; ++i)
730   Объявляет — int j = (i == 0) ? 0 : i + 3;
731   Записывает в S.col(i) значение (intrinsic_inv * in_joint_landmarks.col(j).homogeneous()).segment(0, 2)
734 Объявляет — float f = 1.0f;
735 Объявляет — Eigen::Matrix3f R = coordinate_shifter * in_head_rotation.transpose();
736 Объявляет — Eigen::Vector3f t = in_translation;
739 Если (t[2] >= 0.0f)
741   Объявляет — const float z_init = -50.0f;
742   Записывает в t значение { S(0, 0) * z_init, S(0, 1) * z_init, z_init }
745 Объявляет — const int num_iterations = 20;
747 Объявляет — Eigen::VectorXf X_0[6];
748 Объявляет — Eigen::VectorXf Y_0;
750 Объявляет — Eigen::VectorXf X_1[6];
751 Объявляет — Eigen::VectorXf Y_1;
753 Цикл — for (int it = 0; it < num_iterations; ++it)
756   Объявляет — Eigen::MatrixXf XTX_0 = Eigen::MatrixXf::Zero(6, 6);
757   Объявляет — Eigen::VectorXf XTY_0 = Eigen::VectorXf::Zero(6);
759   Объявляет — Eigen::MatrixXf XTX_1 = Eigen::MatrixXf::Zero(6, 6);
760   Объявляет — Eigen::VectorXf XTY_1 = Eigen::VectorXf::Zero(6);
762   Объявляет — Eigen::Matrix3Xf P = R * mat_skull_mean_shape_in_cm;
764   Записывает в X_0[0] значение Eigen::VectorXf::Constant(num_skull_points, f)
765   Записывает в X_0[1] значение Eigen::VectorXf::Constant(num_skull_points, 0.0f)
766   Записывает в X_0[2] значение -S.row(0).array() + f * t[0] / t[2]
767   Записывает в X_0[3] значение f * P.row(0)
768   Записывает в X_0[4] значение f * P.row(2).array() + P.row(0).array() * S.row(0).array()
769   Записывает в X_0[5] значение P.row(1).array() * S.row(0).array()
771   Записывает в Y_0 значение S.row(0).array() * (P.row(2).array() + t[2]) - f * (P.row(0).array() + t[0])
773   Записывает в X_1[0] значение Eigen::VectorXf::Constant(num_skull_points, 0.0f)
774   Записывает в X_1[1] значение Eigen::VectorXf::Constant(num_skull_points, f)
775   Записывает в X_1[2] значение -S.row(1).array() + f * t[1] / t[2]
776   Записывает в X_1[3] значение -f * P.row(0)
777   Записывает в X_1[4] значение P.row(0).array() * S.row(1).array()
778   Записывает в X_1[5] значение f * P.row(2).array() + P.row(1).array() * S.row(1).array()
780   Записывает в Y_1 значение S.row(1).array() * (P.row(2).array() + t[2]) - f * (P.row(1).array() + t[1])
782   Цикл — for (int i = 0; i < 6; ++i)
784     Цикл — for (int j = 0; j < 6; ++j)
786       Если (j < i)
788         Записывает в XTX_0(i, j) значение XTX_0(j, i)
789         Записывает в XTX_1(i, j) значение XTX_1(j, i)
791       Иначе
793         Записывает в XTX_0(i, j) значение X_0[i].dot(X_0[j])
794         Записывает в XTX_1(i, j) значение X_1[i].dot(X_1[j])
797     Записывает в XTY_0[i] значение X_0[i].dot(Y_0)
798     Записывает в XTY_1[i] значение X_1[i].dot(Y_1)
801   Объявляет — Eigen::VectorXf output = (XTX_0 + XTX_1).inverse() * (XTY_0 + XTY_1);
803   Объявляет — float dx = output[0];
804   Объявляет — float dy = output[1];
805   Объявляет — float dz = output[2];
807   Объявляет — float da = output[3];
808   Объявляет — float db = output[4];
809   Объявляет — float dc = output[5];
811   Объявляет — float tx = t[0];
812   Объявляет — float ty = t[1];
813   Объявляет — float tz = t[2];
815   Обновляет dx операцией += с dz * tx / tz
816   Обновляет dy операцией += с dz * ty / tz
818   Обновляет t операцией += с Eigen::Vector3f{ dx, dy, dz }
820   Объявляет — Eigen::Matrix3f Rp{ { 1.0f, da, db }, { -da, 1.0f, dc }, { -db, -dc, 1.0f } };
826   Объявляет — Eigen::JacobiSVD<Eigen::Matrix3f> svd(Rp * R, Eigen::ComputeFullU | Eigen::ComputeFullV);
827   Записывает в R значение (svd.matrixU()) * (svd.matrixV().transpose())
830 Записывает в out_rotation значение (coordinate_shifter * R).transpose()
831 Записывает в out_translation значение t
```

<a id="sym-503835"></a>

## UE::MetaHuman::Pipeline::_find_focal_length_worker

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 836 · function

```
float UE::MetaHuman::Pipeline::_find_focal_length_worker(int in_image_width,int in_image_height,float in_focal,const TArray<Eigen::Matrix2Xf> & in_joint_landmarks,const Eigen::Matrix3f & in_head_rotation)
```

AST · строки 836–874

```
842 Объявляет — float result = 0.0f;
844 Перебор — for (const Eigen::Matrix2Xf& landmarks : in_joint_landmarks)
846   Объявляет — Eigen::Matrix3f rotation;
847   Объявляет — Eigen::Vector3f translation;
848   Вызывает estimate_head_pose(in_image_width, in_image_height, in_focal, landmarks, in_head_rotation, { 0.0f, 0.0f, 0.0f }, rotation, translation)
850   Объявляет — Eigen::Matrix3f intrinsic{ { -in_focal, 0.0f, in_image_width * 0.5f }, { 0.0f, in_focal, in_image_height * 0.5f }, { 0.0f, 0.0, 1.0f } };
856   Объявляет — Eigen::MatrixXf out_head_pose(3, 4);
858   Записывает в out_head_pose.block(0, 0, 3, 3) значение coordinate_shifter * rotation.transpose()
859   Записывает в out_head_pose.block(0, 3, 3, 1) значение translation
861   Объявляет — Eigen::Matrix3Xf landmarks_inferred = intrinsic * out_head_pose * mat_skull_mean_shape_in_cm.colwise().homogeneous();
862   Объявляет — float sum_squares = 0.0f;
863   Цикл — for (int i = 0; i < 1; ++i)
866     Объявляет — int j = 0;
867     Обновляет sum_squares операцией += с (landmarks_inferred.col(i).hnormalized() - landmarks.col(j)).squaredNorm()
870   Обновляет result операцией += с sum_squares
873 Возвращает result
```

<a id="sym-503836"></a>

## UE::MetaHuman::Pipeline::find_focal_length

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 884 · function

```
float UE::MetaHuman::Pipeline::find_focal_length(int in_image_width,int in_image_height,const TArray<Eigen::Matrix2Xf> & in_joint_landmarks,const Eigen::Matrix3f & in_head_rotation)
```

AST · строки 884–915

```
888 Объявляет — float diagonal = sqrtf(in_image_width * in_image_width + in_image_height * in_image_height);
890 Объявляет — float focal_low = diagonal * (10.0 / 43.27);
891 Объявляет — float focal_high = diagonal * (100.0 / 43.27);
893 Объявляет — constexpr int num_iterations = 30;
895 Цикл — for (int it = 0; it < num_iterations; ++it)
898   Объявляет — float focal_a = 3.0f / (2.0f / focal_low + 1.0f / focal_high);
899   Объявляет — float focal_b = 3.0f / (1.0f / focal_low + 2.0f / focal_high);
901   Объявляет — float error_a = _find_focal_length_worker(in_image_width, in_image_height, focal_a, in_joint_landmarks, in_head_rotation);
902   Объявляет — float error_b = _find_focal_length_worker(in_image_width, in_image_height, focal_b, in_joint_landmarks, in_head_rotation);
904   Если (error_a < error_b)
906     Записывает в focal_high значение focal_b
908   Иначе
910     Записывает в focal_low значение focal_a
914 Возвращает 2.0f / (1.0f / focal_low + 1.0f / focal_high)
```

<a id="sym-503837"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::FHyprsenseRealtimeNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 921 · function

```
UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::FHyprsenseRealtimeNode(const FString & InName)
```

AST · строки 921–932

```
921 Инициализирует — : FNode("HyprsenseRealtimeNode", InName)
923 Вызывает check(SolverControlNames.Num() == 174)
925 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
926 Вызывает Pins.Add(FPin("Neutral Frame In", EPinDirection::Input, EPinType::Bool))
927 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
928 Вызывает Pins.Add(FPin("Confidence Out", EPinDirection::Output, EPinType::Float, 0))
929 Вызывает Pins.Add(FPin("Debug UE Image Out", EPinDirection::Output, EPinType::UE_Image))
930 Вызывает Pins.Add(FPin("State Out", EPinDirection::Output, EPinType::Int))
931 Вызывает Pins.Add(FPin("Focal Length Out", EPinDirection::Output, EPinType::Float, 1))
```

<a id="sym-503838"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 934 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetModels(const FMonocularAnimationPipelineModels & InModels)
```

Выполняет присваивание MonocularAnimationPipelineModels из InModels. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 934–937

```
936 Записывает в MonocularAnimationPipelineModels значение InModels
```

<a id="sym-503839"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetDebugImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 939 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetDebugImage(EHyprsenseRealtimeNodeDebugImage InDebugImage)
```

AST · строки 939–944

```
941 Объявляет — FScopeLock Lock(&DebugImageMutex);
943 Записывает в DebugImage значение InDebugImage
```

<a id="sym-503840"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetDebugImage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 946 · function

```
EHyprsenseRealtimeNodeDebugImage UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetDebugImage()
```

AST · строки 946–951

```
948 Объявляет — FScopeLock Lock(&DebugImageMutex);
950 Возвращает DebugImage
```

<a id="sym-503841"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetFocalLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 953 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetFocalLength(float InFocalLength)
```

AST · строки 953–958

```
955 Объявляет — FScopeLock Lock(&FocalLengthMutex);
957 Записывает в FocalLength значение InFocalLength
```

<a id="sym-503842"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetFocalLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 960 · function

```
float UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetFocalLength()
```

AST · строки 960–965

```
962 Объявляет — FScopeLock Lock(&FocalLengthMutex);
964 Возвращает FocalLength
```

<a id="sym-503843"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadStabilization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 967 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadStabilization(bool bInHeadStabilization)
```

Выполняет присваивание bHeadStabilization из bInHeadStabilization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 967–970

```
969 Записывает в bHeadStabilization значение bInHeadStabilization
```

<a id="sym-503844"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetHeadStabilization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 972 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetHeadStabilization() const
```

AST · строки 972–975

```
974 Возвращает bHeadStabilization
```

<a id="sym-503845"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadAllowedRotation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 977 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadAllowedRotation(bool bInEnabled,float InLeftRight,float InUpDown)
```

AST · строки 977–982

```
979 Записывает в bApplyAngleLimits значение bInEnabled
980 Записывает в LeftRightHeadRotationThreshold значение InLeftRight
981 Записывает в UpDownHeadRotationThreshold значение InUpDown
```

<a id="sym-503846"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadRotationErrorHandler

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 984 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetHeadRotationErrorHandler(EFaceUnsolvedFrameBehavior InHandler)
```

Выполняет присваивание HeadRotationErrorHandler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 984–987

```
986 Записывает в HeadRotationErrorHandler значение InHandler
```

<a id="sym-503847"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetNNEBackend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 989 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::SetNNEBackend(const FString & InNNEBackend)
```

Выполняет присваивание MonocularAnimationPipelineModels.NNEBackend из InNNEBackend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 989–992

```
991 Записывает в MonocularAnimationPipelineModels.NNEBackend значение InNNEBackend
```

<a id="sym-503848"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetNNEBackend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 994 · function

```
FString UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetNNEBackend() const
```

AST · строки 994–997

```
996 Возвращает MonocularAnimationPipelineModels.NNEBackend
```

<a id="sym-503849"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::CheckModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 999 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::CheckModels(TSharedPtr<UE::NNE::IModelInstanceRunSync> InDetector,TSharedPtr<UE::NNE::IModelInstanceRunSync> InHeadpose,TSharedPtr<UE::NNE::IModelInstanceRunSync> InSolver,FModelValidationResult & OutValidationResult) const
```

AST · строки 999–1067

```
1005 Записывает в OutValidationResult значение {}
1009 Если (InDetector->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({1, 3, DetectorInputSizeY, DetectorInputSizeX}) }) != UE::NNE::EResultStatus::Ok)
1011   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Failed to set inputs for FaceDetector")
1012   Возвращает false
1014 Если (InHeadpose->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({1, 3, HeadposeInputSizeY, HeadposeInputSizeX}) }) != UE::NNE::EResultStatus::Ok)
1016   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Failed to set inputs for FaceHeadPoseTracker")
1017   Возвращает false
1021 Операция — struct FAllowedSolverInput { uint32 SizeY; uint32 SizeX; }
1022 Объявляет — static const TArray<FAllowedSolverInput> AllowedSolverInputs = { {512, 256}, {256, 128} };
1023 Объявляет — bool bSolverInputSet = false;
1024 Перебор — for (const FAllowedSolverInput& AllowedInput : AllowedSolverInputs)
1026   Если (InSolver->SetInputTensorShapes({ UE::NNE::FTensorShape::Make({1, 3, AllowedInput.SizeY, AllowedInput.SizeX}) }) == UE::NNE::EResultStatus::Ok)
1028     Записывает в OutValidationResult.SolverInputSizeY значение AllowedInput.SizeY
1029     Записывает в OutValidationResult.SolverInputSizeX значение AllowedInput.SizeX
1030     Записывает в bSolverInputSet значение true
1031     Выходит из ближайшего цикла или switch — break;
1034 Если (!bSolverInputSet)
1036   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Failed to set inputs for FaceSolver")
1037   Возвращает false
1042 Записывает в OutValidationResult.DetectorVariantIndex значение FindMatchingVariant(InDetector, ModelVariants::Detector)
1043 Если (OutValidationResult.DetectorVariantIndex == INDEX_NONE)
1045   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "FaceDetector: output tensor names/shapes don't match any known variant")
1046   Возвращает false
1049 Записывает в OutValidationResult.HeadposeVariantIndex значение FindMatchingVariant(InHeadpose, ModelVariants::Headpose)
1050 Если (OutValidationResult.HeadposeVariantIndex == INDEX_NONE)
1052   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "FaceHeadPoseTracker: output tensor names/shapes don't match any known variant")
1053   Возвращает false
1056 Записывает в OutValidationResult.SolverVariantIndex значение FindMatchingVariant(InSolver, ModelVariants::Solver)
1057 Если (OutValidationResult.SolverVariantIndex == INDEX_NONE)
1059   Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "FaceSolver: output tensor names/shapes don't match any known variant")
1060   Возвращает false
1063 Вызывает UE_LOGF(LogMetaHumanPipeline, Log, "Model variants resolved - Detector:%d, Headpose:%d, Solver:%d", OutValidationResult.DetectorVariantIndex, OutValidationResult.HeadposeVariantIndex, OutValidationResult.SolverVariantIndex)
1066 Возвращает true
```

<a id="sym-503850"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LoadModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1069 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LoadModels()
```

AST · строки 1069–1200

```
1071 Объявляет — using namespace UE::NNE;
1073 Объявляет — const FString Backend = GetNNEBackend();
1074 Если (Backend.IsEmpty())
1076   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "No NNE backend specified")
1077   Возвращает false
1080 Если (!GetRuntime(Backend).IsValid())
1082   Объявляет — const FString Registered = FString::Join(GetAllRuntimeNames(), TEXT("', '"));
1083   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "NNE backend '%ls' is not available. Registered backends: '%ls'", *Backend, *Registered)
1084   Возвращает false
1087 Объявляет — const FSoftObjectPtr FaceDetectorModelAsset(MonocularAnimationPipelineModels.FaceDetector);
1088 Объявляет — UNNEModelData* FaceDetectorModelData = Cast<UNNEModelData>(FaceDetectorModelAsset.LoadSynchronous());
1089 Если (!FaceDetectorModelData)
1091   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to load face detector model")
1092   Возвращает false
1095 Объявляет — const FSoftObjectPtr HeadposeModelAsset(MonocularAnimationPipelineModels.FaceHeadPoseTracker);
1096 Объявляет — UNNEModelData* HeadposeModelData = Cast<UNNEModelData>(HeadposeModelAsset.LoadSynchronous());
1097 Если (!HeadposeModelData)
1099   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to load headpose model")
1100   Возвращает false
1103 Объявляет — const FSoftObjectPtr SolverAsset(MonocularAnimationPipelineModels.FaceSolver);
1104 Объявляет — UNNEModelData* SolverModelData = Cast<UNNEModelData>(SolverAsset.LoadSynchronous());
1105 Если (!SolverModelData)
1107   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to load solver model")
1108   Возвращает false
1118 Объявляет — auto TryCreateModelInstance = [&Backend](UNNEModelData* ModelData, const TCHAR* ModelName) -> TSharedPtr<IModelInstanceRunSync> { // NPU (e.g. Apple Neural Engine via CoreML) TWeakInterfacePtr<INNERuntimeNPU> NPURuntime = GetRuntime<INNERuntimeNPU>(Backend); if (NPURuntime.IsValid() && NPURuntime->CanCreateModelNPU(ModelData) == INNERuntimeNPU::ECanCreateModelNPUStatus::Ok) { if (TSharedPtr<IModelNPU> Model = NPURuntime->CreateModelNPU(ModelData)) { if (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceNPU()) { UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using NPU runtime (%ls)", ModelName, *Backend); return Instance; } } } // GPU (e.g. DirectML, CoreML GPU, Metal) TWeakInterfacePtr<INNERuntimeGPU> GPURuntime = GetRuntime<INNERuntimeGPU>(Backend); if (GPURuntime.IsValid() && GPURuntime->CanCreateModelGPU(ModelData) == INNERuntimeGPU::ECanCreateModelGPUStatus::Ok) { if (TSharedPtr<IModelGPU> Model = GPURuntime->CreateModelGPU(ModelData)) { if (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceGPU()) { UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using GPU runtime (%ls)", ModelName, *Backend); return Instance; } } } // CPU (e.g. ONNX Runtime CPU, CoreML CPU-only) TWeakInterfacePtr<INNERuntimeCPU> CPURuntime = GetRuntime<INNERuntimeCPU>(Backend); if (CPURuntime.IsValid() && CPURuntime->CanCreateModelCPU(ModelData) == INNERuntimeCPU::ECanCreateModelCPUStatus::Ok) { if (TSharedPtr<IModelCPU> Model = CPURuntime->CreateModelCPU(ModelData)) { if (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceCPU()) { UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using CPU runtime (%ls)", ModelName, *Backend); return Instance; } } } UE_LOGF(LogMetaHumanPipeline, Warning, "%ls: failed to create model instance (backend '%ls')", ModelName, *Backend); return nullptr; };
1166 Записывает в FaceDetector значение TryCreateModelInstance(FaceDetectorModelData, TEXT("FaceDetector"))
1167 Записывает в Headpose значение TryCreateModelInstance(HeadposeModelData, TEXT("Headpose"))
1168 Записывает в Solver значение TryCreateModelInstance(SolverModelData, TEXT("Solver"))
1170 Если (!FaceDetector || !Headpose || !Solver)
1172   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to create one or more NNE model instances")
1173   Возвращает false
1176 Объявляет — FModelValidationResult ValidationResult;
1177 Объявляет — const bool bModelsOK = CheckModels(FaceDetector, Headpose, Solver, ValidationResult);
1178 Если (!bModelsOK)
1180   Вызывает FaceDetector.Reset()
1181   Вызывает Headpose.Reset()
1182   Вызывает Solver.Reset()
1183   Возвращает false
1187 Записывает в DetectorModelVariant значение ModelVariants::Detector[ValidationResult.DetectorVariantIndex]
1188 Записывает в HeadposeModelVariant значение ModelVariants::Headpose[ValidationResult.HeadposeVariantIndex]
1189 Записывает в SolverModelVariant значение ModelVariants::Solver[ValidationResult.SolverVariantIndex]
1191 Записывает в DetectorOutputIndices значение BuildOutputIndexMap(FaceDetector)
1192 Записывает в HeadposeOutputIndices значение BuildOutputIndexMap(Headpose)
1193 Записывает в SolverOutputIndices значение BuildOutputIndexMap(Solver)
1195 Записывает в SolverInputSizeX значение ValidationResult.SolverInputSizeX
1196 Записывает в SolverInputSizeY значение ValidationResult.SolverInputSizeY
1197 Записывает в DetectorOutputCount значение DetectorModelVariant.FindChecked(OutputRole::Scores).Shape.GetData()[1]
1199 Возвращает true
```

<a id="sym-503851"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LoadModels::__anon31a646230102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1119 · function

```
TSharedPtr<IModelInstanceRunSync> UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LoadModels::__anon31a646230102(UNNEModelData* ModelData, const TCHAR* ModelName)
```

Лямбда AST · строки 1119–1164

```
1118 Захват лямбды — [&Backend]
1121 Объявляет — TWeakInterfacePtr<INNERuntimeNPU> NPURuntime = GetRuntime<INNERuntimeNPU>(Backend);
1122 Если (NPURuntime.IsValid() && NPURuntime->CanCreateModelNPU(ModelData) == INNERuntimeNPU::ECanCreateModelNPUStatus::Ok)
1124   Если (TSharedPtr<IModelNPU> Model = NPURuntime->CreateModelNPU(ModelData))
1126     Если (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceNPU())
1128       Вызывает UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using NPU runtime (%ls)", ModelName, *Backend)
1129       Возвращает Instance
1135 Объявляет — TWeakInterfacePtr<INNERuntimeGPU> GPURuntime = GetRuntime<INNERuntimeGPU>(Backend);
1136 Если (GPURuntime.IsValid() && GPURuntime->CanCreateModelGPU(ModelData) == INNERuntimeGPU::ECanCreateModelGPUStatus::Ok)
1138   Если (TSharedPtr<IModelGPU> Model = GPURuntime->CreateModelGPU(ModelData))
1140     Если (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceGPU())
1142       Вызывает UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using GPU runtime (%ls)", ModelName, *Backend)
1143       Возвращает Instance
1149 Объявляет — TWeakInterfacePtr<INNERuntimeCPU> CPURuntime = GetRuntime<INNERuntimeCPU>(Backend);
1150 Если (CPURuntime.IsValid() && CPURuntime->CanCreateModelCPU(ModelData) == INNERuntimeCPU::ECanCreateModelCPUStatus::Ok)
1152   Если (TSharedPtr<IModelCPU> Model = CPURuntime->CreateModelCPU(ModelData))
1154     Если (TSharedPtr<IModelInstanceRunSync> Instance = Model->CreateModelInstanceCPU())
1156       Вызывает UE_LOGF(LogMetaHumanPipeline, Log, "%ls: using CPU runtime (%ls)", ModelName, *Backend)
1157       Возвращает Instance
1162 Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "%ls: failed to create model instance (backend '%ls')", ModelName, *Backend)
1163 Возвращает nullptr
```

<a id="sym-503852"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1202 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 1202–1216

```
1204 Если (!FaceDetector || !Headpose || !Solver)
1206   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
1207   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to initialize"))
1208   Возвращает false
1211 Записывает в bFaceDetected значение false
1213 Записывает в HeadTranslation значение FVector::ZeroVector
1215 Возвращает true
```

<a id="sym-503853"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1218 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 1218–1751

```
1220 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
1221 Объявляет — const bool bIsNeutralFrame = InPipelineData->GetData<bool>(Pins[1]);
1222 Объявляет — float FocalLengthCopy = GetFocalLength();
1223 Если (FocalLengthCopy < 0)
1226   Объявляет — constexpr float Tan30Times2 = 0.5774f * 2.f;
1227   Записывает в FocalLengthCopy значение FMath::Sqrt((float) (Input.Width * Input.Width + Input.Height * Input.Height)) / Tan30Times2
1230 Объявляет — FFrameAnimationData AnimOut;
1231 Объявляет — FUEImageDataType DebugImageOut;
1232 Объявляет — EHyprsenseRealtimeNodeState State = EHyprsenseRealtimeNodeState::Unknown;
1233 Объявляет — TArray<UE::NNE::FTensorBindingCPU> Inputs, Outputs;
1234 Объявляет — bool bHaveFace = false;
1235 Объявляет — alignas(64) float FaceScore = 0;
1236 Объявляет — Matrix23f HeadposeTransform;
1237 Ветка препроцессора — #ifdef USE_OPENCV
1238   Объявляет — cv::Mat HeadposeTransformCV, HeadposeTransformInvCV;
1241 Объявляет — const EHyprsenseRealtimeNodeDebugImage DebugImageCopy = GetDebugImage();
1243 Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::Input)
1245   Записывает в DebugImageOut значение Input
1248 Если (bFaceDetected)
1250   Объявляет — Matrix23f HeadposeTransformInv;
1251   Записывает в HeadposeTransform значение GetTransformFromPoints(TrackingPoints, FVector2D(HeadposeInputSizeX, HeadposeInputSizeY), false, HeadposeTransformInv)
1252   Записывает в bHaveFace значение true
1254   Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::FaceDetect)
1256     Записывает в DebugImageOut.Width значение DetectorInputSizeX
1257     Записывает в DebugImageOut.Height значение DetectorInputSizeY
1258     Вызывает DebugImageOut.Data.SetNumZeroed(DebugImageOut.Width * DebugImageOut.Height * 4)
1261   Ветка препроцессора — #ifdef USE_OPENCV
1262     Записывает в HeadposeTransformCV значение EigenToCV(HeadposeTransform)
1263     Записывает в HeadposeTransformInvCV значение EigenToCV(HeadposeTransformInv)
1266 Иначе
1269   Объявляет — const Bbox DetectorBox = { 0, 0, 1.f, 1.f };
1270   Объявляет — const Matrix23f DetectorTransform = GetTransformFromBbox(DetectorBox, Input.Width, Input.Height, DetectorInputSizeX, 0.0f, false, PartType::FaceDetector);
1271   Объявляет — TArray<float, TAlignedHeapAllocator<64>> DetectorInputArray = WarpAffineBilinear(Input.Data.GetData(), Input.Width, Input.Height, DetectorTransform, DetectorInputSizeX, DetectorInputSizeY, true);
1273   Ветка препроцессора — #ifdef USE_OPENCV
1274     Объявляет — const cv::Mat InputCV(Input.Height, Input.Width, CV_8UC4, (uchar*)Input.Data.GetData());
1275     Объявляет — cv::Mat DetectorInputCV;
1276     Вызывает cv::resize(InputCV, DetectorInputCV, cv::Size(DetectorInputSizeX, DetectorInputSizeY))
1277     Записывает в DetectorInputArray значение UEImageToHSImage(DetectorInputSizeX, DetectorInputSizeY, DetectorInputCV.data, false)
1280   Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::FaceDetect)
1282     Записывает в DebugImageOut.Width значение DetectorInputSizeX
1283     Записывает в DebugImageOut.Height значение DetectorInputSizeY
1284     Записывает в DebugImageOut.Data значение HSImageToUEImage(DebugImageOut.Width, DebugImageOut.Height, DetectorInputArray, false)
1288   Объявляет — TArray<float, TAlignedHeapAllocator<64>> Scores, Boxes;
1289   Вызывает Scores.SetNumUninitialized(1 * DetectorOutputCount * 2)
1290   Вызывает Boxes.SetNumUninitialized(1 * DetectorOutputCount * 4)
1293   Записывает в Inputs значение { {(void*)DetectorInputArray.GetData(), DetectorInputArray.Num() * sizeof(float)} }
1294   Вызывает Outputs.SetNum(DetectorOutputIndices.Num())
1295   Записывает в Outputs[DetectorOutputIndices[DetectorModelVariant.FindChecked(OutputRole::Scores).Name]] значение {(void*)Scores.GetData(), Scores.Num() * sizeof(float)}
1296   Записывает в Outputs[DetectorOutputIndices[DetectorModelVariant.FindChecked(OutputRole::Boxes).Name]] значение {(void*)Boxes.GetData(), Boxes.Num() * sizeof(float)}
1298   Если (FaceDetector->RunSync(Inputs, Outputs) != UE::NNE::EResultStatus::Ok)
1300     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToDetect)
1301     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to face detect"))
1302     Возвращает false
1305   Объявляет — const float IouThreshold = 0.45f;
1306   Объявляет — const float ProbThreshold = 0.3f;
1307   Объявляет — const int32 TopK = 10;
1310   Объявляет — const TArray<Bbox> ResultBoxes = HardNMS(Scores, Boxes, IouThreshold, ProbThreshold, DetectorOutputCount, TopK);
1311   Если (ResultBoxes.IsEmpty())
1313     Вызывает UE_LOGF(LogMetaHumanPipeline, Verbose, "No face detected")
1314     Записывает в State значение EHyprsenseRealtimeNodeState::NoFace
1316   Иначе
1318     Объявляет — Bbox Face = ResultBoxes[0];
1320     Записывает в bFaceDetected значение true
1321     Записывает в bHaveFace значение true
1323     Объявляет — const float BoxHeight = Face.Y2 - Face.Y1;
1324     Обновляет Face.Y1 операцией -= с 0.33f * BoxHeight
1327     Записывает в HeadposeTransform значение GetTransformFromBbox(Face, Input.Width, Input.Height, HeadposeInputSizeX, 0.0f, false, PartType::SparseTracker)
1329     Обновляет Face.X1 операцией *= с Input.Width
1330     Обновляет Face.X2 операцией *= с Input.Width
1331     Обновляет Face.Y1 операцией *= с Input.Height
1332     Обновляет Face.Y2 операцией *= с Input.Height
1334     Ветка препроцессора — #ifdef PRINT_RESULTS
1335       Вызывает UE_LOGF(LogTemp, Warning, "JGC FACE1 %f", Face.X1)
1336       Вызывает UE_LOGF(LogTemp, Warning, "JGC FACE2 %f", Face.Y1)
1337       Вызывает UE_LOGF(LogTemp, Warning, "JGC FACE3 %f", Face.X2 - Face.X1)
1338       Вызывает UE_LOGF(LogTemp, Warning, "JGC FACE4 %f", Face.Y2 - Face.Y1)
1341     Ветка препроцессора — #ifdef USE_OPENCV
1342       Записывает в HeadposeTransformInvCV значение cv::Mat::eye(3, 3, CV_64FC1)
1344       Объявляет — const double W = Face.X2 - Face.X1;
1345       Объявляет — const double H = Face.Y2 - Face.Y1;
1346       Объявляет — const double CX = Face.X1 + 0.5 * W;
1347       Объявляет — const double CY = Face.Y1 + 0.5 * H;
1348       Объявляет — const double Size = FMath::Sqrt(double(W * W + H * H)) * 256.l / 192.l;
1349       Объявляет — const double Scale = HeadposeInputSizeX / Size;
1351       Записывает в HeadposeTransformInvCV.at<double>(0, 0) значение Scale
1352       Записывает в HeadposeTransformInvCV.at<double>(0, 2) значение HeadposeInputSizeX / 2 - Scale * CX
1353       Записывает в HeadposeTransformInvCV.at<double>(1, 1) значение Scale
1354       Записывает в HeadposeTransformInvCV.at<double>(1, 2) значение HeadposeInputSizeY / 2 - Scale * CY
1356       Записывает в HeadposeTransformCV значение HeadposeTransformInvCV.inv()
1357       Записывает в HeadposeTransformInvCV значение HeadposeTransformInvCV(cv::Rect(0, 0, 3, 2))
1362 Если (bHaveFace)
1365   Объявляет — TArray<float, TAlignedHeapAllocator<64>> HeadposeInputArray = WarpAffineBilinear(Input.Data.GetData(), Input.Width, Input.Height, HeadposeTransform, HeadposeInputSizeX, HeadposeInputSizeY, false);
1367   Ветка препроцессора — #ifdef USE_OPENCV
1368     Объявляет — const cv::Mat InputCV(Input.Height, Input.Width, CV_8UC4, (uchar*)Input.Data.GetData());
1369     Объявляет — cv::Mat HeadposeInputCV;
1371     Вызывает cv::warpAffine(InputCV, HeadposeInputCV, HeadposeTransformInvCV, cv::Size(HeadposeInputSizeX, HeadposeInputSizeY), cv::INTER_LANCZOS4)
1373     Записывает в HeadposeInputArray значение UEImageToHSImage(HeadposeInputSizeX, HeadposeInputSizeY, HeadposeInputCV.data, true)
1377   Объявляет — TArray<float, TAlignedHeapAllocator<64>> Points, Pose, Rigid;
1378   Вызывает Points.SetNumUninitialized(HeadposeModelVariant.FindChecked(OutputRole::Landmarks).Shape.Volume())
1379   Вызывает Pose.SetNumUninitialized(HeadposeModelVariant.FindChecked(OutputRole::HeadPose).Shape.Volume())
1380   Вызывает Rigid.SetNumUninitialized(HeadposeModelVariant.FindChecked(OutputRole::Joints).Shape.Volume())
1382   Записывает в Inputs значение { {(void*)HeadposeInputArray.GetData(), HeadposeInputArray.Num() * sizeof(float)} }
1383   Вызывает Outputs.SetNum(HeadposeOutputIndices.Num())
1384   Записывает в Outputs[HeadposeOutputIndices[HeadposeModelVariant.FindChecked(OutputRole::Landmarks).Name]] значение {(void*)Points.GetData(), Points.Num() * sizeof(float)}
1385   Записывает в Outputs[HeadposeOutputIndices[HeadposeModelVariant.FindChecked(OutputRole::Score).Name]] значение {(void*)&FaceScore, sizeof(float)}
1386   Записывает в Outputs[HeadposeOutputIndices[HeadposeModelVariant.FindChecked(OutputRole::HeadPose).Name]] значение {(void*)Pose.GetData(), Pose.Num() * sizeof(float)}
1387   Записывает в Outputs[HeadposeOutputIndices[HeadposeModelVariant.FindChecked(OutputRole::Joints).Name]] значение {(void*)Rigid.GetData(), Rigid.Num() * sizeof(float)}
1390   Если (Headpose->RunSync(Inputs, Outputs) != UE::NNE::EResultStatus::Ok)
1392     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
1393     Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to track"))
1394     Возвращает false
1400   Если (Pose.Num() == 6)
1402     Объявляет — Eigen::Vector3f X(Pose[0], Pose[1], Pose[2]);
1403     Объявляет — Eigen::Vector3f Y(Pose[3], Pose[4], Pose[5]);
1404     Вызывает X.normalize()
1405     Вызывает Y.normalize()
1406     Объявляет — const Eigen::Vector3f Z = X.cross(Y).normalized();
1407     Записывает в Y значение Z.cross(X)
1409     Вызывает Pose.SetNumUninitialized(9)
1410     Записывает в Pose[0] значение X.x()
1410     Записывает в Pose[1] значение X.y()
1410     Записывает в Pose[2] значение X.z()
1411     Записывает в Pose[3] значение Y.x()
1411     Записывает в Pose[4] значение Y.y()
1411     Записывает в Pose[5] значение Y.z()
1412     Записывает в Pose[6] значение Z.x()
1412     Записывает в Pose[7] значение Z.y()
1412     Записывает в Pose[8] значение Z.z()
1415   Цикл — for (int32 PointIndex = 0; PointIndex < 268; ++PointIndex)
1417     Объявляет — const Eigen::Vector3f Point((Rigid[PointIndex * 2] + 0.5) * HeadposeInputSizeX, (Rigid[PointIndex * 2 + 1] + 0.5) * HeadposeInputSizeY, 1.0f);
1418     Объявляет — const Eigen::Vector2f Transformed = HeadposeTransform * Point;
1420     Записывает в Rigid[PointIndex * 2] значение Transformed[0]
1421     Записывает в Rigid[PointIndex * 2 + 1] значение Transformed[1]
1424   Объявляет — Eigen::Matrix<float, 2, 2> NormalizedTransform;
1425   Записывает в NormalizedTransform(0, 0) значение HeadposeTransform(0, 0)
1426   Записывает в NormalizedTransform(0, 1) значение HeadposeTransform(0, 1)
1427   Записывает в NormalizedTransform(1, 0) значение HeadposeTransform(1, 0)
1428   Записывает в NormalizedTransform(1, 1) значение HeadposeTransform(1, 1)
1429   Обновляет NormalizedTransform операцией /= с FMath::Sqrt(NormalizedTransform.determinant())
1431   Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1433     Объявляет — Eigen::Vector2f Axis;
1435     Записывает в Axis(0) значение Pose[AxisIndex * 3 + 0]
1436     Записывает в Axis(1) значение Pose[AxisIndex * 3 + 1]
1438     Записывает в Axis значение NormalizedTransform * Axis
1440     Записывает в Pose[AxisIndex * 3 + 0] значение Axis(0)
1441     Записывает в Pose[AxisIndex * 3 + 1] значение Axis(1)
1444   Объявляет — const Eigen::Matrix3f HeadPose = Eigen::Map<const Eigen::Matrix<float, 3, 3, Eigen::RowMajor>>(Pose.GetData());
1445   Объявляет — const Eigen::Matrix2Xf JointLandmarks = Eigen::Map<const Eigen::Matrix<float, 268, 2, Eigen::RowMajor>>(Rigid.GetData()).transpose();
1447   Если (bIsNeutralFrame)
1449     Записывает в FocalLengthCopy значение find_focal_length(Input.Width, Input.Height, { JointLandmarks }, HeadPose)
1450     Вызывает SetFocalLength(FocalLengthCopy)
1453   Если (FocalLengthCopy > 0)
1455     Объявляет — Eigen::Vector3f PreviousTranslation;
1456     Объявляет — Eigen::Matrix3f NewRotation;
1457     Объявляет — Eigen::Vector3f NewTranslation;
1459     Записывает в PreviousTranslation(0) значение HeadTranslation.X
1460     Записывает в PreviousTranslation(1) значение HeadTranslation.Y
1461     Записывает в PreviousTranslation(2) значение HeadTranslation.Z
1463     Вызывает estimate_head_pose(Input.Width, Input.Height, FocalLengthCopy, JointLandmarks, HeadPose, PreviousTranslation, NewRotation, NewTranslation)
1465     Записывает в HeadTranslation.X значение NewTranslation(0)
1466     Записывает в HeadTranslation.Y значение NewTranslation(1)
1467     Записывает в HeadTranslation.Z значение NewTranslation(2)
1470   Объявляет — const Eigen::Vector3f HeadDown = HeadPose.row(1);
1471   Объявляет — const Eigen::Vector3f HeadForward = HeadPose.row(2);
1473   Объявляет — const float PitchRad = FMath::Atan2(HeadDown.z(), -HeadDown.y());
1474   Объявляет — const float YawRad = FMath::Atan2(HeadForward.x(), -HeadForward.z());
1476   Объявляет — bool bFaceNotDetectedDueRotation = false;
1478   Объявляет — const float PitchAngle = FMath::Abs(FMath::RadiansToDegrees(PitchRad));
1479   Объявляет — const float YawAngle = FMath::Abs(FMath::RadiansToDegrees(YawRad));
1481   Если (bApplyAngleLimits && (YawAngle > LeftRightHeadRotationThreshold || PitchAngle > UpDownHeadRotationThreshold))
1483     Записывает в bFaceNotDetectedDueRotation значение true
1486   Если (FaceScore <= FaceScoreThreshold)
1488     Записывает в bFaceDetected значение false
1489     Вызывает UE_LOGF(LogMetaHumanPipeline, Verbose, "No face detected")
1490     Записывает в State значение EHyprsenseRealtimeNodeState::NoFace
1492   Иначе
1494     Ветка препроцессора — #ifdef PRINT_RESULTS
1495       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS1 %f", Points[0])
1496       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS2 %f", Points[1])
1500     Вызывает TrackingPoints.Reset()
1501     Цикл — for (int32 Point = 0; Point < Points.Num(); Point += 2)
1503       Вызывает TrackingPoints.Add(FVector2D((Points[Point] + 0.5) * HeadposeInputSizeX, (Points[Point + 1] + 0.5) * HeadposeInputSizeY))
1506     Ветка препроцессора — #ifdef PRINT_RESULTS
1507       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS3 %f", TrackingPoints[0].X)
1508       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS4 %f", TrackingPoints[0].Y)
1511     Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::Headpose)
1513       Записывает в DebugImageOut.Width значение HeadposeInputSizeX
1514       Записывает в DebugImageOut.Height значение HeadposeInputSizeY
1515       Записывает в DebugImageOut.Data значение HSImageToUEImage(DebugImageOut.Width, DebugImageOut.Height, HeadposeInputArray, true)
1517       Вызывает epic::core::BurnPointsIntoImage(TrackingPoints, DebugImageOut.Width, DebugImageOut.Height, DebugImageOut.Data, 0, 0, 255, 1)
1521     Перебор — for (FVector2D& TrackingPoint : TrackingPoints)
1523       Ветка препроцессора — #ifdef USE_OPENCV
1524         Объявляет — cv::Mat Point(1, 1, CV_64FC3);
1525         Записывает в Point.at<cv::Vec3d>(0, 0)[0] значение TrackingPoint.X
1526         Записывает в Point.at<cv::Vec3d>(0, 0)[1] значение TrackingPoint.Y
1527         Записывает в Point.at<cv::Vec3d>(0, 0)[2] значение 1
1529         Объявляет — cv::Mat Transformed;
1530         Вызывает cv::transform(Point, Transformed, HeadposeTransformCV)
1532         Записывает в TrackingPoint.X значение Transformed.at<cv::Vec3d>(0, 0)[0]
1533         Записывает в TrackingPoint.Y значение Transformed.at<cv::Vec3d>(0, 0)[1]
1534         Ветка препроцессора — #else
1535           Объявляет — const Eigen::Vector3f Point(TrackingPoint.X, TrackingPoint.Y, 1.0f);
1536           Объявляет — const Eigen::Vector2f Transformed = HeadposeTransform * Point;
1538           Записывает в TrackingPoint.X значение Transformed[0]
1539           Записывает в TrackingPoint.Y значение Transformed[1]
1543     Ветка препроцессора — #ifdef PRINT_RESULTS
1544       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS8 %f", TrackingPoints[0].X)
1545       Вызывает UE_LOGF(LogTemp, Warning, "JGC LANDMARKS9 %f", TrackingPoints[0].Y)
1548     Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::Trackers)
1550       Записывает в DebugImageOut.Width значение Input.Width
1551       Записывает в DebugImageOut.Height значение Input.Height
1552       Записывает в DebugImageOut.Data значение Input.Data
1554       Вызывает epic::core::BurnPointsIntoImage(TrackingPoints, DebugImageOut.Width, DebugImageOut.Height, DebugImageOut.Data, 0, 0, 255, 2)
1563     Если (TrackingPoints.Num() > 0)
1565       Объявляет — double MinX = TrackingPoints[0].X;
1566       Объявляет — double MaxX = TrackingPoints[0].X;
1567       Объявляет — double MinY = TrackingPoints[0].Y;
1568       Объявляет — double MaxY = TrackingPoints[0].Y;
1569       Перебор — for (const FVector2D& TrackingPoint : TrackingPoints)
1571         Записывает в MinX значение FMath::Min(MinX, TrackingPoint.X)
1572         Записывает в MaxX значение FMath::Max(MaxX, TrackingPoint.X)
1573         Записывает в MinY значение FMath::Min(MinY, TrackingPoint.Y)
1574         Записывает в MaxY значение FMath::Max(MaxY, TrackingPoint.Y)
1576       Объявляет — const double FaceRegionWidth = MaxX - MinX;
1577       Объявляет — const double FaceRegionHeight = MaxY - MinY;
1581       Объявляет — const float FaceSizeThreshold = 0.15f;
1582       Если (FaceRegionWidth < FaceSizeThreshold * SolverInputSizeX || FaceRegionHeight < FaceSizeThreshold * SolverInputSizeY)
1584         Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Tracked face region (%.0fx%.0f px) is less than %.0f%% of the solver input size (%ux%u px). " "The face may be too small in the image, which can degrade animation quality.", FaceRegionWidth, FaceRegionHeight, FaceSizeThreshold*100, SolverInputSizeX, SolverInputSizeY)
1591     Объявляет — TMap<FString, float> SolverControlMap;
1592     Если (!bFaceNotDetectedDueRotation)
1595       Объявляет — Matrix23f SolverTransformInv;
1596       Объявляет — const Matrix23f SolverTransform = GetTransformFromPoints(TrackingPoints, FVector2D(SolverInputSizeX, SolverInputSizeY), true, SolverTransformInv);
1598       Объявляет — TArray<float, TAlignedHeapAllocator<64>> SolverInputArray = WarpAffineBilinear(Input.Data.GetData(), Input.Width, Input.Height, SolverTransform, SolverInputSizeX, SolverInputSizeY, false);
1600       Ветка препроцессора — #ifdef USE_OPENCV
1601         Объявляет — cv::Mat SolverInputCV;
1602         Объявляет — const cv::Mat SolverTransformInvCV = EigenToCV(SolverTransformInv);
1604         Вызывает cv::warpAffine(InputCV, SolverInputCV, SolverTransformInvCV, cv::Size(SolverInputSizeX, SolverInputSizeY), cv::INTER_LANCZOS4)
1606         Записывает в SolverInputArray значение UEImageToHSImage(SolverInputSizeX, SolverInputSizeY, SolverInputCV.data, true)
1609       Если (DebugImageCopy == EHyprsenseRealtimeNodeDebugImage::Solver)
1611         Записывает в DebugImageOut.Width значение SolverInputSizeX
1612         Записывает в DebugImageOut.Height значение SolverInputSizeY
1613         Записывает в DebugImageOut.Data значение HSImageToUEImage(DebugImageOut.Width, DebugImageOut.Height, SolverInputArray, true)
1617       Объявляет — TArray<float, TAlignedHeapAllocator<64>> Controls;
1618       Вызывает Controls.SetNumUninitialized(SolverModelVariant.FindChecked(OutputRole::Controls).Shape.Volume())
1620       Записывает в Inputs значение { {(void*) SolverInputArray.GetData(), SolverInputArray.Num() * sizeof(float)} }
1621       Вызывает Outputs.SetNum(SolverOutputIndices.Num())
1622       Записывает в Outputs[SolverOutputIndices[SolverModelVariant.FindChecked(OutputRole::Controls).Name]] значение { (void*) Controls.GetData(), Controls.Num() * sizeof(float) }
1625       Если (Solver->RunSync(Inputs, Outputs) != UE::NNE::EResultStatus::Ok)
1627         Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToSolve)
1628         Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to solve"))
1629         Возвращает false
1634       Объявляет — const TConstArrayView<const bool> ActiveControlFlags = SolverModelVariant.FindChecked(OutputRole::Controls).ActiveControlFlags;
1635       Если (!ActiveControlFlags.IsEmpty())
1637         Вызывает check(ActiveControlFlags.Num() == SolverControlNames.Num())
1639         Объявляет — TArray<float, TAlignedHeapAllocator<64>> ExpandedControls;
1640         Вызывает ExpandedControls.SetNumZeroed(SolverControlNames.Num())
1641         Объявляет — int32 ActiveIndex = 0;
1642         Цикл — for (int32 i = 0; i < SolverControlNames.Num(); ++i)
1644           Если (ActiveControlFlags[i])
1646             Записывает в ExpandedControls[i] значение Controls[ActiveIndex++]
1649         Вызывает check(ActiveIndex == Controls.Num())
1650         Записывает в Controls значение MoveTemp(ExpandedControls)
1653       Ветка препроцессора — #ifdef PRINT_RESULTS
1654         Вызывает UE_LOGF(LogTemp, Warning, "JGC CONTROL1 %f", Controls[0])
1655         Вызывает UE_LOGF(LogTemp, Warning, "JGC CONTROL2 %f", Controls[10])
1656         Вызывает UE_LOGF(LogTemp, Warning, "JGC CONTROL3 %f", Controls[30])
1660       Цикл — for (int32 Index = 0; Index < SolverControlNames.Num(); ++Index)
1662         Вызывает SolverControlMap.Add(SolverControlNames[Index], Controls[Index])
1665     Иначе
1667       Если (HeadRotationErrorHandler == EFaceUnsolvedFrameBehavior::NeutralPose)
1669         Перебор — for (const FString& ControlName : SolverControlNames)
1671           Вызывает SolverControlMap.Add(ControlName, 0.0f)
1687     Объявляет — const FTransform Offset = FTransform(FRotator(0, 90, 180));
1690     Объявляет — FMatrix RotationOpenCV = FRotationMatrix::MakeFromXY(FVector(Pose[0], Pose[1], Pose[2]), FVector(Pose[3], Pose[4], Pose[5]));
1692     Объявляет — FVector TranslationOpenCV = FVector(0, 0, 0);
1695     Объявляет — FRotator RotatorUE;
1696     Объявляет — FVector TranslationUE;
1697     Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(RotationOpenCV, TranslationOpenCV, RotatorUE, TranslationUE)
1700     Объявляет — FTransform Transform = FTransform(RotatorUE, FVector(HeadTranslation.Y, HeadTranslation.Z, -HeadTranslation.X));
1701     Если (bHeadStabilization && FocalLengthCopy > 0)
1703       Записывает в Transform значение LandmarkAwareSmooth(TrackingPoints, Transform, FocalLengthCopy)
1707     Записывает в AnimOut.Pose значение Offset * FTransform(Transform.Rotator(), TranslationUE)
1714     Вызывает AnimOut.Pose.SetTranslation(Transform.GetTranslation())
1718     Если (!bFaceNotDetectedDueRotation || (bFaceNotDetectedDueRotation && HeadRotationErrorHandler == EFaceUnsolvedFrameBehavior::NeutralPose))
1721       Записывает в AnimOut.AnimationData значение GuiToRawControlsUtils::ConvertGuiToRawControls(SolverControlMap)
1724       Записывает в AnimOut.AnimationData["CTRL_expressions_noseWrinkleUpperL"] значение 1
1725       Записывает в AnimOut.AnimationData["CTRL_expressions_noseWrinkleUpperR"] значение 1
1727       Записывает в AnimOut.AnimationQuality значение EFrameAnimationQuality::PostFiltered
1728       Вызывает check(AnimOut.AnimationData.Num() == 251)
1732     Объявляет — const FVector2d AnchorPt1 = TrackingPoints[838 + 56];
1733     Объявляет — const FVector2d AnchorPt2 = TrackingPoints[838 + 86];
1734     Объявляет — const double AnchorDist = FVector2D::Distance(AnchorPt1, AnchorPt2);
1735     Записывает в State значение AnchorDist / Input.Width > 0.1 ? EHyprsenseRealtimeNodeState::OK : EHyprsenseRealtimeNodeState::SubjectTooFar
1739 Если (State == EHyprsenseRealtimeNodeState::NoFace || bIsNeutralFrame)
1741   Вызывает PreviousTrackingPoints.Empty()
1744 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[2], MoveTemp(AnimOut))
1745 Вызывает InPipelineData->SetData<float>(Pins[3], FaceScore)
1746 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[4], MoveTemp(DebugImageOut))
1747 Вызывает InPipelineData->SetData<int32>(Pins[5], static_cast<int32>(State))
1748 Вызывает InPipelineData->SetData<float>(Pins[6], FocalLengthCopy)
1750 Возвращает true
```

<a id="sym-503854"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LandmarkAwareSmooth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1753 · function

```
FTransform UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::LandmarkAwareSmooth(const TArray<FVector2D> & InTrackingPoints,const FTransform & InTransform,const float InFocalLength)
```

AST · строки 1753–1807

```
1756 Если (PreviousTrackingPoints.Num() == 0)
1758   Записывает в PreviousTrackingPoints значение InTrackingPoints
1759   Записывает в PreviousTransform значение InTransform
1760   Возвращает InTransform
1762 Объявляет — constexpr int32 NumGroups = 3;
1763 Объявляет — constexpr int32 LandmarkGroups[NumGroups][2] = { {838, 894}, // Outer lip {894, 924}, // Left eye {924, 954}};
1769 Объявляет — double MinGroupDistance = INFINITY;
1770 Цикл — for (int32 GroupId = 0; GroupId < NumGroups; ++GroupId)
1772   Объявляет — double SumDistance = 0.0f;
1773   Объявляет — const int32 RangeStart = LandmarkGroups[GroupId][0];
1774   Объявляет — const int32 RangeEnd = LandmarkGroups[GroupId][1];
1775   Цикл — for (int32 Index = RangeStart; Index < RangeEnd; ++Index)
1777     Обновляет SumDistance операцией += с FVector2D::Distance(PreviousTrackingPoints[Index], InTrackingPoints[Index])
1779   Объявляет — const double AvgDistance = SumDistance / (RangeEnd - RangeStart);
1780   Записывает в MinGroupDistance значение FMath::Min(MinGroupDistance, AvgDistance)
1783 Объявляет — const double MinGroupDistanceInCm = FMath::Abs(InTransform.GetTranslation().Y * MinGroupDistance / InFocalLength);
1784 Объявляет — const double SmoothFactor = MinGroupDistanceInCm / LandmarkAwareSmoothingThresholdInCm;
1787 Если (SmoothFactor >= 1.0)
1789   Записывает в PreviousTrackingPoints значение InTrackingPoints
1790   Записывает в PreviousTransform значение InTransform
1791   Возвращает PreviousTransform
1794 Вызывает check(PreviousTrackingPoints.Num() == InTrackingPoints.Num())
1796 Цикл — for (int32 Index = 0; Index < InTrackingPoints.Num(); ++Index)
1798   Записывает в PreviousTrackingPoints[Index] значение FMath::Lerp(PreviousTrackingPoints[Index], InTrackingPoints[Index], SmoothFactor)
1801 Объявляет — const FVector Translation = FMath::Lerp(PreviousTransform.GetTranslation(), InTransform.GetTranslation(), SmoothFactor);
1802 Объявляет — const FQuat Rotation = FQuat::Slerp(PreviousTransform.GetRotation(), InTransform.GetRotation(), SmoothFactor);
1803 Объявляет — const FVector Scale = FMath::Lerp(PreviousTransform.GetScale3D(), InTransform.GetScale3D(), SmoothFactor);
1805 Записывает в PreviousTransform значение FTransform(Rotation, Translation, Scale)
1806 Возвращает PreviousTransform
```

<a id="sym-503855"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetTransformFromPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeNode.cpp, строка 1809 · function

```
FHyprsenseRealtimeNode::Matrix23f UE::MetaHuman::Pipeline::FHyprsenseRealtimeNode::GetTransformFromPoints(const TArray<FVector2D> & InPoints,const FVector2D & InSize,bool bInIsStableBox,Matrix23f & OutTransformInv) const
```

AST · строки 1809–1925

```
1811 Объявляет — const FVector2d AnchorPt1 = InPoints[838 + 56];
1812 Объявляет — const FVector2d AnchorPt2 = InPoints[838 + 86];
1813 Объявляет — const double Angle = FMath::Atan2(AnchorPt2.Y - AnchorPt1.Y, AnchorPt2.X - AnchorPt1.X);
1815 Объявляет — const FTransform2d RotMat(FQuat2d(-Angle), FVector2D::ZeroVector);
1817 Объявляет — TArray<FVector2D> RotatedPoints;
1818 Перебор — for (const FVector2D& Point : InPoints)
1820   Вызывает RotatedPoints.Add(RotMat.TransformPoint(Point))
1823 Объявляет — double CX, CY, Scale;
1824 Объявляет — Matrix23f Transform;
1826 Если (bInIsStableBox)
1828   Ветка препроцессора — #ifdef PRINT_RESULTS
1829     Вызывает UE_LOGF(LogTemp, Warning, "JGC ROT1 %f", RotatedPoints[0].X)
1830     Вызывает UE_LOGF(LogTemp, Warning, "JGC ROT2 %f", RotatedPoints[0].Y)
1833   Объявляет — const int32 AnchorIndex1 = 835;
1834   Объявляет — const int32 AnchorIndex2 = 837;
1835   Объявляет — const double PivotY = (RotatedPoints[AnchorIndex2].Y + RotatedPoints[AnchorIndex1].Y) * 0.5;
1836   Объявляет — const double LE = RotatedPoints[AnchorIndex1].X;
1837   Объявляет — const double RE = RotatedPoints[AnchorIndex2].X;
1838   Объявляет — const double Dist = RE - LE;
1839   Объявляет — const double XOffset = 0.08;
1840   Объявляет — const double YOffset = 0.83;
1841   Объявляет — double Height = 1.65;
1843   Объявляет — double XOff = int32(XOffset * Dist);
1844   Объявляет — double YOff = int32(YOffset * Dist);
1845   Записывает в Height значение int32(Height * Dist)
1847   Объявляет — const double MinX = LE - XOff;
1848   Объявляет — const double MinY = PivotY - YOff;
1849   Объявляет — const double MaxX = RE + XOff;
1850   Объявляет — const double MaxY = PivotY + Height;
1852   Записывает в CX значение (MinX + MaxX) * 0.5
1853   Записывает в CY значение (MinY + MaxY) * 0.5
1855   Объявляет — const double Width = MaxX - MinX;
1856   Записывает в Height значение MaxY - MinY
1858   Записывает в Scale значение InSize.X / Width
1860   Ветка препроцессора — #ifdef PRINT_RESULTS
1861     Вызывает UE_LOGF(LogTemp, Warning, "JGC SCALE %f", Scale)
1864 Иначе
1866   Объявляет — double MinX = 0, MaxX = 0, MinY = 0, MaxY = 0;
1867   Объявляет — bool bIsFirstPoint = true;
1869   Перебор — for (const FVector2D& RotatedPoint : RotatedPoints)
1871     Если (bIsFirstPoint || RotatedPoint.X < MinX)
1873       Записывает в MinX значение RotatedPoint.X
1876     Если (bIsFirstPoint || RotatedPoint.X > MaxX)
1878       Записывает в MaxX значение RotatedPoint.X
1881     Если (bIsFirstPoint || RotatedPoint.Y < MinY)
1883       Записывает в MinY значение RotatedPoint.Y
1886     Если (bIsFirstPoint || RotatedPoint.Y > MaxY)
1888       Записывает в MaxY значение RotatedPoint.Y
1891     Записывает в bIsFirstPoint значение false
1894   Записывает в CX значение (MinX + MaxX) * 0.5
1895   Записывает в CY значение (MinY + MaxY) * 0.5
1897   Объявляет — const double Width = MaxX - MinX;
1898   Объявляет — const double Height = MaxY - MinY;
1900   Объявляет — const double OriginalImageSize = FMath::Sqrt(Width * Width + Height * Height) * 256.0l / 192.0l;
1902   Записывает в Scale значение InSize.X / OriginalImageSize
1905 Объявляет — const FTransform2d PosMat(Scale, FVector2D(InSize.X / 2 - Scale * CX, InSize.Y / 2 - Scale * CY));
1907 Объявляет — const FTransform2d TransformInvUE = RotMat.Concatenate(PosMat);
1908 Объявляет — const FMatrix44d TransformInvUE3D = TransformInvUE.To3DMatrix();
1909 Объявляет — const FMatrix44d TransformUE3D = TransformInvUE3D.Inverse();
1911 Цикл — for (int32 I = 0; I < 2; ++I)
1913   Цикл — for (int32 J = 0; J < 2; ++J)
1915     Записывает в Transform(I, J) значение TransformUE3D.M[J][I]
1916     Записывает в OutTransformInv(I, J) значение TransformInvUE3D.M[J][I]
1919 Записывает в Transform(0, 2) значение TransformUE3D.M[3][0]
1920 Записывает в Transform(1, 2) значение TransformUE3D.M[3][1]
1921 Записывает в OutTransformInv(0, 2) значение TransformInvUE3D.M[3][0]
1922 Записывает в OutTransformInv(1, 2) значение TransformInvUE3D.M[3][1]
1924 Возвращает Transform
```

<a id="sym-503856"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::FHyprsenseRealtimeSmoothingNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeSmoothingNode.cpp, строка 10 · function

```
UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::FHyprsenseRealtimeSmoothingNode(const FString & InName)
```

AST · строки 10–14

```
10 Инициализирует — : FNode("HyprsenseRealtimeSmoothing", InName)
12 Вызывает Pins.Add(FPin("Animation In", EPinDirection::Input, EPinType::Animation))
13 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-503857"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeSmoothingNode.cpp, строка 16 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 16–22

```
18 Записывает в Smoothing значение MakeShared<FMetaHumanRealtimeSmoothing>(Parameters)
19 Вызывает Keys.Reset()
21 Возвращает true
```

<a id="sym-503858"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeSmoothingNode.cpp, строка 24 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 24–100

```
26 Объявляет — const FFrameAnimationData& Input = InPipelineData->GetData<FFrameAnimationData>(Pins[0]);
27 Объявляет — FFrameAnimationData Output = Input;
30 Если (Input.AnimationData.IsEmpty())
32   Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[1], MoveTemp(Output))
34   Возвращает true
38 Если (Keys.IsEmpty())
40   Перебор — for (const TPair<FString, float>& AnimPair : Input.AnimationData)
42     Вызывает Keys.Add(FName(AnimPair.Key))
45   Вызывает Keys.Add(FName("HeadRoll"))
46   Вызывает Keys.Add(FName("HeadPitch"))
47   Вызывает Keys.Add(FName("HeadYaw"))
48   Вызывает Keys.Add(FName("HeadTranslationX"))
49   Вызывает Keys.Add(FName("HeadTranslationY"))
50   Вызывает Keys.Add(FName("HeadTranslationZ"))
53 Объявляет — const FRotator HeadRotator = Input.Pose.Rotator();
54 Объявляет — const FVector HeadTranslation = Input.Pose.GetTranslation();
57 Объявляет — TArray<float> Values;
58 Вызывает Input.AnimationData.GenerateValueArray(Values)
60 Вызывает Values.Add(HeadRotator.Roll)
61 Вызывает Values.Add(HeadRotator.Pitch)
62 Вызывает Values.Add(HeadRotator.Yaw)
63 Вызывает Values.Add(HeadTranslation.X)
64 Вызывает Values.Add(HeadTranslation.Y)
65 Вызывает Values.Add(HeadTranslation.Z)
68 Если (!Smoothing->ProcessFrame(Keys, Values, DeltaTime))
70   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::SmoothingFailed)
71   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Smoothing failed"))
72   Возвращает false
76 Объявляет — int32 ValueIndex = 0;
77 Перебор — for (TPair<FString, float>& AnimPair : Output.AnimationData)
79   Записывает в AnimPair.Value значение Values[ValueIndex++]
83 Объявляет — const float Roll = Values[ValueIndex++];
84 Объявляет — const float Pitch = Values[ValueIndex++];
85 Объявляет — const float Yaw = Values[ValueIndex++];
86 Объявляет — const FRotator NewHeadRotator(Pitch, Yaw, Roll);
88 Объявляет — const float X = Values[ValueIndex++];
89 Объявляет — const float Y = Values[ValueIndex++];
90 Объявляет — const float Z = Values[ValueIndex++];
91 Объявляет — const FVector NewHeadTranslation(X, Y, Z);
93 Объявляет — const FTransform NewHeadPose(NewHeadRotator, NewHeadTranslation);
95 Записывает в Output.Pose значение NewHeadPose
97 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[1], MoveTemp(Output))
99 Возвращает true
```

<a id="sym-503859"></a>

## UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::End

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseRealtimeSmoothingNode.cpp, строка 102 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseRealtimeSmoothingNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 102–108

```
104 Вызывает Smoothing.Reset()
105 Вызывает Keys.Reset()
107 Возвращает true
```

<a id="sym-503860"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::GetTransformFromBbox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 10 · function

```
FHyprsenseUtils::Matrix23f UE::MetaHuman::Pipeline::FHyprsenseUtils::GetTransformFromBbox(const Bbox & InBbox,int32 InImageWidth,int32 InImageHeight,int32 InCropBoxSize,float InRotation,bool bInFlip,PartType InPartType) const
```

AST · строки 10–93

```
12 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseUtils::GetTransformFromBbox)
14 Объявляет — const float X = InBbox.X1 * InImageWidth;
15 Объявляет — const float Y = InBbox.Y1 * InImageHeight;
16 Объявляет — const float W = (InBbox.X2 - InBbox.X1) * InImageWidth;
17 Объявляет — const float H = (InBbox.Y2 - InBbox.Y1) * InImageHeight;
19 Объявляет — const float Cx = X + 0.5 * W;
20 Объявляет — const float Cy = Y + 0.5 * H;
22 Объявляет — float SizeX = 0;
23 Объявляет — float SizeY = 0;
25 Если (InPartType == PartType::FaceDetector)
27   Записывает в SizeX значение W
28   Записывает в SizeY значение H
30 Иначе
30   Если (InPartType == PartType::SparseTracker)
32     Записывает в SizeX значение FMath::Sqrt(float(W * W + H * H)) * 256.f / 192.f
33     Записывает в SizeY значение SizeX
35   Иначе
35     Если (InPartType == PartType::PartwiseTracker)
37       Записывает в SizeX значение (W > H ? W : H)
38       Записывает в SizeY значение SizeX
42 Объявляет — Matrix33f TransformFlip;
44 Если (bInFlip)
46   Операция — TransformFlip << -1, 0, InCropBoxSize, 0, 1, 0, 0, 0, 1
50 Иначе
52   Операция — TransformFlip << 1, 0, 0, 0, 1, 0, 0, 0, 1
59 Объявляет — Eigen::Matrix2f Rot;
60 Операция — Rot << std::cos(InRotation), -std::sin(InRotation), std::sin(InRotation), std::cos(InRotation)
63 Объявляет — Eigen::Vector2f center(Cx, Cy);
64 Объявляет — Eigen::Vector2f Rot_center = Rot * center;
66 Объявляет — Matrix23f TransformSrcToDst;
67 Записывает в TransformSrcToDst.leftCols(2) значение Rot
68 Записывает в TransformSrcToDst.rightCols(1) значение Rot_center
70 Объявляет — Matrix23f SrcFrame;
72 Объявляет — Eigen::Matrix3Xf SrcFrameOrig(3, 3);
74 Объявляет — const float CroppedHalfWidthX = (0.5) * SizeX;
75 Объявляет — const float CroppedHalfWidthY = (0.5) * SizeY;
76 Операция — SrcFrameOrig << -CroppedHalfWidthX, CroppedHalfWidthX, CroppedHalfWidthX, -CroppedHalfWidthY, -CroppedHalfWidthY, CroppedHalfWidthY, 1.f, 1.f, 1.f
79 Записывает в SrcFrame значение TransformSrcToDst * SrcFrameOrig
82 Объявляет — Matrix23f DstFrame;
83 Операция — DstFrame << 0, InCropBoxSize, InCropBoxSize, 0, 0, InCropBoxSize
85 Объявляет — Eigen::Matrix3Xf Src3(3, DstFrame.cols());
86 Записывает в Src3.topRows(2) значение DstFrame
87 Вызывает Src3.row(2).setOnes()
89 Объявляет — const Eigen::MatrixX3f Src3T = Src3.transpose();
90 Объявляет — const Matrix23f Transform = SrcFrame * Src3T * (Src3 * Src3T).inverse() * TransformFlip;
92 Возвращает Transform
```

<a id="sym-503861"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::WarpAffineBilinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 95 · function

```
TArray<float,TAlignedHeapAllocator<64>> UE::MetaHuman::Pipeline::FHyprsenseUtils::WarpAffineBilinear(const uint8 * InSrcImage,int32 InSrcWidth,int32 InSrcHeight,const Matrix23f & InTransform,int32 InTargetWidth,int32 InTargetHeight,bool bInIsDetector) const
```

AST · строки 95–176

```
97 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseUtils::WarpAffineBilinear)
99 Объявляет — const uint8* SourceData = InSrcImage;
101 Объявляет — const int32 PixelSize = 4;
102 Объявляет — const int32 NumPixels = InTargetWidth * InTargetHeight;
104 Объявляет — TArray<float, TAlignedHeapAllocator<64>> ResizedNNInput;
105 Вызывает ResizedNNInput.SetNum(NumPixels * 3)
107 Объявляет — float* ResizedNNInputGreen = &ResizedNNInput[NumPixels];
108 Объявляет — float* ResizedNNInputBlue = &ResizedNNInput[NumPixels * 2];
110 Объявляет — const float Sqrt2 = FMath::Sqrt(2.f);
111 Объявляет — const float ImageMean = 127.0f;
112 Объявляет — const float ImageStd = 128.0f;
114 Объявляет — const float BlackPixel = (bInIsDetector) ? -ImageMean / ImageStd : -0.5 * Sqrt2;
116 Вызывает ParallelFor(NumPixels, [&](int32 RC) { const float R = RC / InTargetWidth; const float C = RC - R * InTargetWidth; const Eigen::Vector3f TargetPixel(C, R, 1.0f); const Eigen::Vector2f SourcePixel = InTransform * TargetPixel; const float X = SourcePixel[0]; const float Y = SourcePixel[1]; const float X1 = FMath::Floor(X); const float X2 = FMath::CeilToFloat(X); const float Y1 = FMath::Floor(Y); const float Y2 = FMath::CeilToFloat(Y); const int32 OutputArrayLinearPosition = RC; if (0 <= X1 && X2 < InSrcWidth && 0 <= Y1 && Y2 < InSrcHeight) { const float XWeight1 = X2 - X; const float XWeight2 = 1.f - XWeight1; const float YWeight1 = Y2 - Y; const float YWeight2 = 1.f - YWeight1; const float Weight11 = XWeight1 * YWeight1; const float Weight12 = XWeight2 * YWeight1; const float Weight21 = XWeight1 * YWeight2; const float Weight22 = XWeight2 * YWeight2; const uint8* SrcCursor11 = &SourceData[PixelSize * int(X1 + Y1 * InSrcWidth)]; const uint8* SrcCursor21 = &SourceData[PixelSize * int(X1 + Y2 * InSrcWidth)]; const uint8* SrcCursor12 = &SourceData[PixelSize * int(X2 + Y1 * InSrcWidth)]; const uint8* SrcCursor22 = &SourceData[PixelSize * int(X2 + Y2 * InSrcWidth)]; const float Blue = FMath::Floor(Weight11 * (SrcCursor11[0]) + Weight12 * (SrcCursor12[0]) + Weight21 * (SrcCursor21[0]) + Weight22 * (SrcCursor22[0])); const float Green = FMath::Floor(Weight11 * (SrcCursor11[1]) + Weight12 * (SrcCursor12[1]) + Weight21 * (SrcCursor21[1]) + Weight22 * (SrcCursor22[1])); const float Red = FMath::Floor(Weight11 * (SrcCursor11[2]) + Weight12 * (SrcCursor12[2]) + Weight21 * (SrcCursor21[2]) + Weight22 * (SrcCursor22[2])); if (bInIsDetector) { ResizedNNInput[OutputArrayLinearPosition] = (Red - ImageMean) / ImageStd; ResizedNNInputGreen[OutputArrayLinearPosition] = (Green - ImageMean) / ImageStd; ResizedNNInputBlue[OutputArrayLinearPosition] = (Blue - ImageMean) / ImageStd; } else { ResizedNNInput[OutputArrayLinearPosition] = (((Red / 255.f) - 0.5) * Sqrt2); ResizedNNInputGreen[OutputArrayLinearPosition] = (((Green / 255.f) - 0.5) * Sqrt2); ResizedNNInputBlue[OutputArrayLinearPosition] = (((Blue / 255.f) - 0.5) * Sqrt2); } } else { ResizedNNInput[OutputArrayLinearPosition] = BlackPixel; ResizedNNInputGreen[OutputArrayLinearPosition] = BlackPixel; ResizedNNInputBlue[OutputArrayLinearPosition] = BlackPixel; } })
175 Возвращает ResizedNNInput
```

<a id="sym-503862"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::WarpAffineBilinear::__anon64709adb0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 117 · function

```
UE::MetaHuman::Pipeline::FHyprsenseUtils::WarpAffineBilinear::__anon64709adb0102(int32 RC)
```

Лямбда AST · строки 117–174

```
116 Захват лямбды — [&]
118 Объявляет — const float R = RC / InTargetWidth;
119 Объявляет — const float C = RC - R * InTargetWidth;
121 Объявляет — const Eigen::Vector3f TargetPixel(C, R, 1.0f);
122 Объявляет — const Eigen::Vector2f SourcePixel = InTransform * TargetPixel;
124 Объявляет — const float X = SourcePixel[0];
125 Объявляет — const float Y = SourcePixel[1];
127 Объявляет — const float X1 = FMath::Floor(X);
128 Объявляет — const float X2 = FMath::CeilToFloat(X);
130 Объявляет — const float Y1 = FMath::Floor(Y);
131 Объявляет — const float Y2 = FMath::CeilToFloat(Y);
133 Объявляет — const int32 OutputArrayLinearPosition = RC;
134 Если (0 <= X1 && X2 < InSrcWidth && 0 <= Y1 && Y2 < InSrcHeight)
136   Объявляет — const float XWeight1 = X2 - X;
137   Объявляет — const float XWeight2 = 1.f - XWeight1;
138   Объявляет — const float YWeight1 = Y2 - Y;
139   Объявляет — const float YWeight2 = 1.f - YWeight1;
141   Объявляет — const float Weight11 = XWeight1 * YWeight1;
142   Объявляет — const float Weight12 = XWeight2 * YWeight1;
143   Объявляет — const float Weight21 = XWeight1 * YWeight2;
144   Объявляет — const float Weight22 = XWeight2 * YWeight2;
146   Объявляет — const uint8* SrcCursor11 = &SourceData[PixelSize * int(X1 + Y1 * InSrcWidth)];
147   Объявляет — const uint8* SrcCursor21 = &SourceData[PixelSize * int(X1 + Y2 * InSrcWidth)];
148   Объявляет — const uint8* SrcCursor12 = &SourceData[PixelSize * int(X2 + Y1 * InSrcWidth)];
149   Объявляет — const uint8* SrcCursor22 = &SourceData[PixelSize * int(X2 + Y2 * InSrcWidth)];
151   Объявляет — const float Blue = FMath::Floor(Weight11 * (SrcCursor11[0]) + Weight12 * (SrcCursor12[0]) + Weight21 * (SrcCursor21[0]) + Weight22 * (SrcCursor22[0]));
152   Объявляет — const float Green = FMath::Floor(Weight11 * (SrcCursor11[1]) + Weight12 * (SrcCursor12[1]) + Weight21 * (SrcCursor21[1]) + Weight22 * (SrcCursor22[1]));
153   Объявляет — const float Red = FMath::Floor(Weight11 * (SrcCursor11[2]) + Weight12 * (SrcCursor12[2]) + Weight21 * (SrcCursor21[2]) + Weight22 * (SrcCursor22[2]));
155   Если (bInIsDetector)
157     Записывает в ResizedNNInput[OutputArrayLinearPosition] значение (Red - ImageMean) / ImageStd
158     Записывает в ResizedNNInputGreen[OutputArrayLinearPosition] значение (Green - ImageMean) / ImageStd
159     Записывает в ResizedNNInputBlue[OutputArrayLinearPosition] значение (Blue - ImageMean) / ImageStd
161   Иначе
163     Записывает в ResizedNNInput[OutputArrayLinearPosition] значение (((Red / 255.f) - 0.5) * Sqrt2)
164     Записывает в ResizedNNInputGreen[OutputArrayLinearPosition] значение (((Green / 255.f) - 0.5) * Sqrt2)
165     Записывает в ResizedNNInputBlue[OutputArrayLinearPosition] значение (((Blue / 255.f) - 0.5) * Sqrt2)
168 Иначе
170   Записывает в ResizedNNInput[OutputArrayLinearPosition] значение BlackPixel
171   Записывает в ResizedNNInputGreen[OutputArrayLinearPosition] значение BlackPixel
172   Записывает в ResizedNNInputBlue[OutputArrayLinearPosition] значение BlackPixel
```

<a id="sym-503863"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::HardNMS

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 178 · function

```
TArray<FHyprsenseUtils::Bbox> UE::MetaHuman::Pipeline::FHyprsenseUtils::HardNMS(const TArray<float,TAlignedHeapAllocator<64>> & InScores,const TArray<float,TAlignedHeapAllocator<64>> & InBoxes,float InIouThreshold,float InProbThreshold,int32 InTotalSize,int32 InTopK) const
```

AST · строки 178–216

```
180 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseUtils::HardNMS)
182 Объявляет — TArray<Bbox> FilteredBoxes;
184 Цикл — for (int32 I = 0; I < InTotalSize; ++I)
186   Объявляет — int32 ScoreIdx = I * 2 + 1;
187   Объявляет — int32 BoxIdx = I * 4;
188   Объявляет — float Score = InScores[ScoreIdx];
189   Если (Score > InProbThreshold)
191     Объявляет — Bbox Box;
192     Записывает в Box.Score значение Score
193     Записывает в Box.X1 значение InBoxes[BoxIdx]
194     Записывает в Box.Y1 значение InBoxes[BoxIdx + 1]
195     Записывает в Box.X2 значение InBoxes[BoxIdx + 2]
196     Записывает в Box.Y2 значение InBoxes[BoxIdx + 3]
197     Записывает в Box.Area значение (Box.X2 - Box.X1) * (Box.Y2 - Box.Y1)
198     Вызывает FilteredBoxes.Add(Box)
201 Вызывает FilteredBoxes.Sort([](const Bbox& a, const Bbox& b) { return a.Score > b.Score; })
203 Цикл — for (auto Iter(FilteredBoxes.CreateIterator()); Iter; ++Iter)
205   Цикл — for (auto Iter2 = Iter + 1; Iter2; ++Iter2)
207     Объявляет — float Iou = IOU(*Iter, *Iter2);
208     Если (Iou > InIouThreshold)
210       Вызывает Iter2.RemoveCurrent()
215 Возвращает FilteredBoxes
```

<a id="sym-503864"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::HardNMS::__anon64709adb0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 201 · function

```
UE::MetaHuman::Pipeline::FHyprsenseUtils::HardNMS::__anon64709adb0202(const Bbox& a, const Bbox& b)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Возвращает a.Score > b.Score
```

<a id="sym-503865"></a>

## UE::MetaHuman::Pipeline::FHyprsenseUtils::IOU

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/HyprsenseUtils.cpp, строка 218 · function

```
float UE::MetaHuman::Pipeline::FHyprsenseUtils::IOU(const Bbox & InBox1,const Bbox & InBox2) const
```

AST · строки 218–232

```
220 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseUtils::IOU)
222 Объявляет — const float MaxX = (InBox1.X1 > InBox2.X1) ? InBox1.X1 : InBox2.X1;
223 Объявляет — const float MaxY = (InBox1.Y1 > InBox2.Y1) ? InBox1.Y1 : InBox2.Y1;
224 Объявляет — const float MinX = (InBox1.X2 < InBox2.X2) ? InBox1.X2 : InBox2.X2;
225 Объявляет — const float MinY = (InBox1.Y2 < InBox2.Y2) ? InBox1.Y2 : InBox2.Y2;
227 Объявляет — const float Width = ((MinX - MaxX + 0.01f) > 0) ? (MinX - MaxX + 0.01f) : 0.0f;
228 Объявляет — const float Height = ((MinY - MaxY + 0.01f) > 0) ? (MinY - MaxY + 0.01f) : 0.0f;
229 Объявляет — const float Overlap = Width * Height;
231 Возвращает Overlap / (InBox1.Area + InBox2.Area - Overlap)
```

<a id="sym-503866"></a>

## UE::MetaHuman::Pipeline::FUEImageLoadNode::FUEImageLoadNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 21 · function

```
UE::MetaHuman::Pipeline::FUEImageLoadNode::FUEImageLoadNode(const FString & InName)
```

AST · строки 21–24

```
21 Инициализирует — : FNode("UEImageLoad", InName)
23 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503867"></a>

## UE::MetaHuman::Pipeline::FUEImageLoadNode::~FUEImageLoadNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 26 · prototype

```
UE::MetaHuman::Pipeline::FUEImageLoadNode::~FUEImageLoadNode()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503868"></a>

## UE::MetaHuman::Pipeline::FUEImageLoadNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 28 · function

```
bool UE::MetaHuman::Pipeline::FUEImageLoadNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 28–78

```
30 Вызывает check(FramePathResolver)
32 Объявляет — bool bIsOK = false;
33 Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber();
34 Объявляет — const FString ImagePath = FramePathResolver->ResolvePath(FrameNumber);
36 Если (FPaths::FileExists(ImagePath))
38   Объявляет — TArray<uint8> RawFileData;
39   Если (FFileHelper::LoadFileToArray(RawFileData, *ImagePath))
41     Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
43     Перебор — for (EImageFormat ImageFormat : { EImageFormat::PNG, EImageFormat::JPEG })
45       Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
47       Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
49         Объявляет — FUEImageDataType Output;
50         Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, Output.Data))
52           Записывает в Output.Width значение ImageWrapper->GetWidth()
53           Записывает в Output.Height значение ImageWrapper->GetHeight()
55           Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Output))
57           Записывает в bIsOK значение true
59           Выходит из ближайшего цикла или switch — break;
65   Если (!bIsOK)
67     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToLoadFile)
68     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to load file %s"), *ImagePath))
71 Иначе
71   Если (bFailOnMissingFile)
73     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToFindFile)
74     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to find file %s"), *ImagePath))
77 Возвращает bIsOK
```

<a id="sym-503869"></a>

## UE::MetaHuman::Pipeline::FUEImageSaveNode::FUEImageSaveNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 82 · function

```
UE::MetaHuman::Pipeline::FUEImageSaveNode::FUEImageSaveNode(const FString & InName)
```

AST · строки 82–85

```
82 Инициализирует — : FNode("UEImageSave", InName)
84 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
```

<a id="sym-503870"></a>

## UE::MetaHuman::Pipeline::FUEImageSaveNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 87 · function

```
bool UE::MetaHuman::Pipeline::FUEImageSaveNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 87–127

```
89 Объявляет — bool bIsOK = false;
91 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
93 Объявляет — FString Filename = FTrackingPathUtils::ExpandFilePathFormat(FilePath, FrameNumber + FrameNumberOffset);
94 Если (Filename == FilePath)
96   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::MissingFrameFormatSpecifier)
97   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Missing frame number format specifier %s"), *FilePath))
98   Возвращает false
101 Объявляет — const FUEImageDataType &Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
103 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
104 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
106 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(Input.Data.GetData(), Input.Data.Num(), Input.Width, Input.Height, ERGBFormat::BGRA, 8))
108   Объявляет — TArray64<uint8> RawData = ImageWrapper->GetCompressed();
110   Если (FFileHelper::SaveArrayToFile(RawData, *Filename))
112     Записывает в bIsOK значение true
114   Иначе
116     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToSaveFile)
117     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to save file %s"), *Filename))
120 Иначе
122   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToCompressData)
123   Вызывает InPipelineData->SetErrorNodeMessage("Failed to compress data")
126 Возвращает bIsOK
```

<a id="sym-503871"></a>

## UE::MetaHuman::Pipeline::FUEImageResizeNode::FUEImageResizeNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 131 · function

```
UE::MetaHuman::Pipeline::FUEImageResizeNode::FUEImageResizeNode(const FString & InName)
```

AST · строки 131–136

```
131 Инициализирует — : FNode("UEImageResize", InName)
133 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
134 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
135 Вызывает Pins.Add(FPin("Scaling Out", EPinDirection::Output, EPinType::Scaling))
```

<a id="sym-503872"></a>

## UE::MetaHuman::Pipeline::FUEImageResizeNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 138 · function

```
bool UE::MetaHuman::Pipeline::FUEImageResizeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 138–180

```
140 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
142 Объявляет — float WidthScale = float(Input.Width) / MaxSize;
143 Объявляет — float HeightScale = float(Input.Height) / MaxSize;
144 Объявляет — float Scale = FMath::Max(WidthScale, HeightScale);
146 Объявляет — int32 TempWidth = Input.Width / Scale;
147 Объявляет — int32 TempHeight = Input.Height / Scale;
149 Объявляет — TArray<FColor> TempOutput;
150 Вызывает TempOutput.SetNum(TempWidth * TempHeight)
152 Объявляет — TArray<FColor>* InputData = static_cast<TArray<FColor>*>((void*)&Input.Data);
154 Вызывает FImageUtils::ImageResize(Input.Width, Input.Height, *InputData, TempWidth, TempHeight, TempOutput, true)
156 Объявляет — FUEImageDataType OutputImage;
157 Записывает в OutputImage.Width значение MaxSize
158 Записывает в OutputImage.Height значение MaxSize
159 Вызывает OutputImage.Data.SetNum(OutputImage.Width * OutputImage.Height * 4)
161 Объявляет — const FColor* TempData = TempOutput.GetData();
163 Цикл — for (int32 Y = 0; Y < TempHeight; ++Y)
165   Объявляет — FColor* OutputColor = static_cast<FColor*>((void*)&OutputImage.Data[(Y * OutputImage.Width) * 4]);
167   Цикл — for (int32 X = 0; X < TempWidth; ++X)
169     Записывает в *OutputColor++ значение *TempData++
173 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[1], MoveTemp(OutputImage))
175 Объявляет — FScalingDataType OutputScaling;
176 Записывает в OutputScaling.Factor значение Scale
177 Вызывает InPipelineData->SetData<FScalingDataType>(Pins[2], MoveTemp(OutputScaling))
179 Возвращает true
```

<a id="sym-503873"></a>

## UE::MetaHuman::Pipeline::FUEImageCropNode::FUEImageCropNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 184 · function

```
UE::MetaHuman::Pipeline::FUEImageCropNode::FUEImageCropNode(const FString & InName)
```

AST · строки 184–188

```
184 Инициализирует — : FNode("UEImageCrop", InName)
186 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
187 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503874"></a>

## UE::MetaHuman::Pipeline::FUEImageCropNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 190 · function

```
bool UE::MetaHuman::Pipeline::FUEImageCropNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 190–221

```
192 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
194 Если (X < 0 || Y < 0 || Width <= 0 || Height <= 0 || X + Width > Input.Width || Y + Height > Input.Height)
196   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadValues)
197   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Invalid cropping parameters"))
198   Возвращает false
201 Объявляет — FUEImageDataType Output;
202 Записывает в Output.Width значение Width
203 Записывает в Output.Height значение Height
204 Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 4)
206 Объявляет — const uint8* InputData = Input.Data.GetData();
207 Обновляет InputData операцией += с (Y * Input.Width + X) * 4
208 Объявляет — uint8* OutputData = Output.Data.GetData();
210 Объявляет — const int32 InputLineSize = Input.Width * 4;
211 Объявляет — const int32 OutputLineSize = Output.Width * 4;
213 Цикл — for (int32 Index = 0; Index < Height; ++Index, InputData += InputLineSize, OutputData += OutputLineSize)
215   Вызывает FMemory::Memcpy(OutputData, InputData, OutputLineSize)
218 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[1], MoveTemp(Output))
220 Возвращает true
```

<a id="sym-503875"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::FUEImageRotateNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 225 · function

```
UE::MetaHuman::Pipeline::FUEImageRotateNode::FUEImageRotateNode(const FString & InName)
```

AST · строки 225–229

```
225 Инициализирует — : FNode("UEImageRotate", InName)
227 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
228 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503876"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 231 · function

```
bool UE::MetaHuman::Pipeline::FUEImageRotateNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 231–301

```
233 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
234 Объявляет — FUEImageDataType Output;
236 Объявляет — float AngleCopy = GetAngle();
238 Объявляет — auto CopyInputRow = [](const int32 InWidth, const uint32* InInputData, uint32* OutOutputData, const int32 InOutputStep) { for (int32 X = 0; X < InWidth; ++X, ++InInputData, OutOutputData += InOutputStep) { *OutOutputData = *InInputData; } };
246 Объявляет — const uint32* InputData = (const uint32*) Input.Data.GetData();
248 Если (FMath::IsNearlyEqual(AngleCopy, 0))
250   Записывает в Output значение Input
252 Иначе
252   Если (FMath::IsNearlyEqual(AngleCopy, 90))
254     Записывает в Output.Width значение Input.Height
255     Записывает в Output.Height значение Input.Width
256     Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 4)
257     Объявляет — uint32* OutputData = (uint32*) Output.Data.GetData();
259     Вызывает ParallelFor(Input.Height, [&](int32 InY) { CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + ((Output.Height - 1) * Output.Width + InY), -Output.Width); })
264   Иначе
264     Если (FMath::IsNearlyEqual(AngleCopy, 180))
266       Записывает в Output.Width значение Input.Width
267       Записывает в Output.Height значение Input.Height
268       Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 4)
269       Объявляет — uint32* OutputData = (uint32*) Output.Data.GetData();
271       Вызывает ParallelFor(Input.Height, [&](int32 InY) { CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + ((Output.Height - 1 - InY) * Output.Width) + (Output.Width - 1), -1); })
276     Иначе
276       Если (FMath::IsNearlyEqual(AngleCopy, 270))
278         Записывает в Output.Width значение Input.Height
279         Записывает в Output.Height значение Input.Width
280         Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 4)
281         Объявляет — uint32* OutputData = (uint32*) Output.Data.GetData();
283         Вызывает ParallelFor(Input.Height, [&](int32 InY) { CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + (Output.Width - 1 - InY), Output.Width); })
288       Иначе
293         Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::UnsupportedAngle)
294         Вызывает InPipelineData->SetErrorNodeMessage("Unsupported angle")
295         Возвращает false
298 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[1], MoveTemp(Output))
300 Возвращает true
```

<a id="sym-503877"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 239 · function

```
UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30102(const int32 InWidth, const uint32* InInputData, uint32* OutOutputData, const int32 InOutputStep)
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — []
240 Цикл — for (int32 X = 0; X < InWidth; ++X, ++InInputData, OutOutputData += InOutputStep)
242   Записывает в *OutOutputData значение *InInputData
```

<a id="sym-503878"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 260 · function

```
UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30202(int32 InY)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&]
261 Вызывает CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + ((Output.Height - 1) * Output.Width + InY), -Output.Width)
```

<a id="sym-503879"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 272 · function

```
UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30302(int32 InY)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [&]
273 Вызывает CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + ((Output.Height - 1 - InY) * Output.Width) + (Output.Width - 1), -1)
```

<a id="sym-503880"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 284 · function

```
UE::MetaHuman::Pipeline::FUEImageRotateNode::Process::__anon3024fea30402(int32 InY)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&]
285 Вызывает CopyInputRow(Input.Width, InputData + (InY * Input.Width), OutputData + (Output.Width - 1 - InY), Output.Width)
```

<a id="sym-503881"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::SetAngle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 303 · function

```
void UE::MetaHuman::Pipeline::FUEImageRotateNode::SetAngle(float InAngle)
```

AST · строки 303–308

```
305 Объявляет — FScopeLock Lock(&AngleMutex);
307 Записывает в Angle значение InAngle
```

<a id="sym-503882"></a>

## UE::MetaHuman::Pipeline::FUEImageRotateNode::GetAngle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 310 · function

```
float UE::MetaHuman::Pipeline::FUEImageRotateNode::GetAngle()
```

AST · строки 310–315

```
312 Объявляет — FScopeLock Lock(&AngleMutex);
314 Возвращает Angle
```

<a id="sym-503883"></a>

## UE::MetaHuman::Pipeline::FUEImageCompositeNode::FUEImageCompositeNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 319 · function

```
UE::MetaHuman::Pipeline::FUEImageCompositeNode::FUEImageCompositeNode(const FString & InName)
```

AST · строки 319–324

```
319 Инициализирует — : FNode("UEImageComposite", InName)
321 Вызывает Pins.Add(FPin("UE Image In 1", EPinDirection::Input, EPinType::UE_Image, 0))
322 Вызывает Pins.Add(FPin("UE Image In 2", EPinDirection::Input, EPinType::UE_Image, 1))
323 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503884"></a>

## UE::MetaHuman::Pipeline::FUEImageCompositeNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 326 · function

```
bool UE::MetaHuman::Pipeline::FUEImageCompositeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 326–365

```
328 Объявляет — const FUEImageDataType& Image1 = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
329 Объявляет — const FUEImageDataType& Image2 = InPipelineData->GetData<FUEImageDataType>(Pins[1]);
331 Объявляет — FUEImageDataType Output;
332 Записывает в Output.Width значение Image1.Width + Image2.Width
333 Записывает в Output.Height значение FMath::Max(Image1.Height, Image2.Height)
334 Вызывает Output.Data.Init(255, Output.Width * Output.Height * 4)
336 Объявляет — const uint8* Image1Data = Image1.Data.GetData();
337 Объявляет — const uint8* Image2Data = Image2.Data.GetData();
338 Объявляет — uint8* OutputData = Output.Data.GetData();
340 Объявляет — const int32 Image1LineWidth = Image1.Width * 4;
341 Объявляет — const int32 Image2LineWidth = Image2.Width * 4;
343 Цикл — for (int32 Y = 0; Y < Output.Height; ++Y)
345   Если (Y < Image1.Height)
347     Вызывает FMemory::Memcpy(OutputData, Image1Data, Image1LineWidth)
348     Обновляет Image1Data операцией += с Image1LineWidth
351   Обновляет OutputData операцией += с Image1LineWidth
353   Если (Y < Image2.Height)
355     Вызывает FMemory::Memcpy(OutputData, Image2Data, Image2LineWidth)
356     Обновляет Image2Data операцией += с Image2LineWidth
359   Обновляет OutputData операцией += с Image2LineWidth
362 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[2], MoveTemp(Output))
364 Возвращает true
```

<a id="sym-503885"></a>

## UE::MetaHuman::Pipeline::FUEImageToUEGrayImageNode::FUEImageToUEGrayImageNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 369 · function

```
UE::MetaHuman::Pipeline::FUEImageToUEGrayImageNode::FUEImageToUEGrayImageNode(const FString & InName)
```

AST · строки 369–373

```
369 Инициализирует — : FNode("UEImageToUEGrayImage", InName)
371 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
372 Вызывает Pins.Add(FPin("UE Gray Image Out", EPinDirection::Output, EPinType::UE_GrayImage))
```

<a id="sym-503886"></a>

## UE::MetaHuman::Pipeline::FUEImageToUEGrayImageNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 375 · function

```
bool UE::MetaHuman::Pipeline::FUEImageToUEGrayImageNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 375–401

```
377 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
379 Объявляет — FUEGrayImageDataType Output;
380 Записывает в Output.Width значение Input.Width
381 Записывает в Output.Height значение Input.Height
382 Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height)
384 Объявляет — const uint8* InputData = Input.Data.GetData();
385 Объявляет — uint8* OutputData = Output.Data.GetData();
387 Объявляет — int32 Size = Input.Height * Input.Width;
389 Цикл — for (int32 Index = 0; Index < Size; ++Index, InputData += 4, ++OutputData)
391   Объявляет — uint8 Blue = InputData[0];
392   Объявляет — uint8 Green = InputData[1];
393   Объявляет — uint8 Red = InputData[2];
394   Объявляет — float Gray = (Red / 255.0f * 0.299f) + (Green / 255.0f * 0.587f) + (Blue / 255.0f * 0.114f);
395   Записывает в *OutputData значение Gray * 255
398 Вызывает InPipelineData->SetData<FUEGrayImageDataType>(Pins[1], MoveTemp(Output))
400 Возвращает true
```

<a id="sym-503887"></a>

## UE::MetaHuman::Pipeline::FUEGrayImageToUEImageNode::FUEGrayImageToUEImageNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 405 · function

```
UE::MetaHuman::Pipeline::FUEGrayImageToUEImageNode::FUEGrayImageToUEImageNode(const FString & InName)
```

AST · строки 405–409

```
405 Инициализирует — : FNode("UEGrayImageToUEImage", InName)
407 Вызывает Pins.Add(FPin("UE Gray Image In", EPinDirection::Input, EPinType::UE_GrayImage))
408 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503888"></a>

## UE::MetaHuman::Pipeline::FUEGrayImageToUEImageNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 411 · function

```
bool UE::MetaHuman::Pipeline::FUEGrayImageToUEImageNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 411–436

```
413 Объявляет — const FUEGrayImageDataType& Input = InPipelineData->GetData<FUEGrayImageDataType>(Pins[0]);
415 Объявляет — FUEImageDataType Output;
416 Записывает в Output.Width значение Input.Width
417 Записывает в Output.Height значение Input.Height
418 Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 4)
420 Объявляет — const uint8* InputData = Input.Data.GetData();
421 Объявляет — uint8* OutputData = Output.Data.GetData();
423 Объявляет — int32 Size = Input.Height * Input.Width;
425 Цикл — for (int32 Index = 0; Index < Size; ++Index, ++InputData, OutputData += 4)
427   Записывает в OutputData[0] значение *InputData
428   Записывает в OutputData[1] значение *InputData
429   Записывает в OutputData[2] значение *InputData
430   Записывает в OutputData[3] значение 255
433 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[1], MoveTemp(Output))
435 Возвращает true
```

<a id="sym-503889"></a>

## UE::MetaHuman::Pipeline::FUEImageToHSImageNode::FUEImageToHSImageNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 440 · function

```
UE::MetaHuman::Pipeline::FUEImageToHSImageNode::FUEImageToHSImageNode(const FString & InName)
```

AST · строки 440–444

```
440 Инициализирует — : FNode("UEImageToHSImage", InName)
442 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
443 Вызывает Pins.Add(FPin("HS Image Out", EPinDirection::Output, EPinType::HS_Image))
```

<a id="sym-503890"></a>

## UE::MetaHuman::Pipeline::FUEImageToHSImageNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 446 · function

```
bool UE::MetaHuman::Pipeline::FUEImageToHSImageNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 446–475

```
448 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
450 Объявляет — FHSImageDataType Output;
451 Записывает в Output.Width значение Input.Width
452 Записывает в Output.Height значение Input.Height
453 Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height * 3)
455 Объявляет — const int32 FullSize = Input.Height * Input.Width;
456 Объявляет — const int32 TwiceFullSize = 2 * FullSize;
457 Объявляет — int32 Index = 0;
458 Объявляет — const FColor* PixelColor = static_cast<const FColor*>((void*)Input.Data.GetData());
459 Объявляет — const float Sqrt2 = FMath::Sqrt(2.f);
461 Цикл — for (int32 Y = 0; Y < Input.Height; ++Y)
463   Цикл — for (int32 X = 0; X < Input.Width; ++X, ++Index, ++PixelColor)
466     Записывает в Output.Data[Index] значение (((PixelColor->R / 255.f) - 0.5) * Sqrt2)
467     Записывает в Output.Data[FullSize + Index] значение (((PixelColor->G / 255.f) - 0.5) * Sqrt2)
468     Записывает в Output.Data[TwiceFullSize + Index] значение (((PixelColor->B / 255.f) - 0.5) * Sqrt2)
472 Вызывает InPipelineData->SetData<FHSImageDataType>(Pins[1], MoveTemp(Output))
474 Возвращает true
```

<a id="sym-503891"></a>

## UE::MetaHuman::Pipeline::FBurnContoursNode::FBurnContoursNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 479 · function

```
UE::MetaHuman::Pipeline::FBurnContoursNode::FBurnContoursNode(const FString & InName)
```

AST · строки 479–484

```
479 Инициализирует — : FNode("BurnContours", InName)
481 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
482 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
483 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503892"></a>

## UE::MetaHuman::Pipeline::FBurnContoursNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 486 · function

```
bool UE::MetaHuman::Pipeline::FBurnContoursNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 486–518

```
488 Объявляет — const FUEImageDataType& Image = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
489 Объявляет — const FFrameTrackingContourData& Contours = InPipelineData->GetData<FFrameTrackingContourData>(Pins[1]);
491 Объявляет — FUEImageDataType Output = Image;
493 Перебор — for (const auto& Contour : Contours.TrackingContours)
495   Объявляет — FString Hash = FMD5::HashAnsiString(*Contour.Key);
497   Объявляет — int32 Red = FCString::Atoi(*Hash.Mid(0, 2));
498   Объявляет — int32 Green = FCString::Atoi(*Hash.Mid(2, 2));
499   Объявляет — int32 Blue = FCString::Atoi(*Hash.Mid(4, 2));
501   Записывает в Red значение FMath::Min(Red + 140, 255)
502   Записывает в Green значение FMath::Min(Green + 140, 255)
503   Записывает в Blue значение FMath::Min(Blue + 140, 255)
505   Вызывает epic::core::BurnPointsIntoImage(Contour.Value.DensePoints, Output.Width, Output.Height, Output.Data, Red, Green, Blue, Size)
506   Если (LineWidth > 0 && Contour.Value.DensePoints.Num() > 1)
508     Цикл — for (int32 Pt = 0; Pt < Contour.Value.DensePoints.Num() - 1; ++Pt)
510       Вызывает epic::core::BurnLineIntoImage(Contour.Value.DensePoints[Pt], Contour.Value.DensePoints[Pt + 1], Output.Width, Output.Height, Output.Data, Red, Green, Blue, LineWidth)
515 Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[2], MoveTemp(Output))
517 Возвращает true
```

<a id="sym-503893"></a>

## UE::MetaHuman::Pipeline::FDepthLoadNode::FDepthLoadNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 520 · function

```
UE::MetaHuman::Pipeline::FDepthLoadNode::FDepthLoadNode(const FString & InName)
```

AST · строки 520–523

```
520 Инициализирует — : FNode("DepthLoad", InName)
522 Вызывает Pins.Add(FPin("Depth Out", EPinDirection::Output, EPinType::Depth))
```

<a id="sym-503894"></a>

## UE::MetaHuman::Pipeline::FDepthLoadNode::~FDepthLoadNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 525 · prototype

```
UE::MetaHuman::Pipeline::FDepthLoadNode::~FDepthLoadNode()
```

Явное объявление · строки 525–525

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-503895"></a>

## UE::MetaHuman::Pipeline::FDepthLoadNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 527 · function

```
bool UE::MetaHuman::Pipeline::FDepthLoadNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 527–586

```
529 Вызывает check(FramePathResolver)
531 Объявляет — bool bIsOK = false;
532 Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber();
533 Объявляет — const FString ImagePath = FramePathResolver->ResolvePath(FrameNumber);
535 Если (FPaths::FileExists(ImagePath))
537   Объявляет — TArray<uint8> RawFileData;
538   Если (FFileHelper::LoadFileToArray(RawFileData, *ImagePath))
540     Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
542     Перебор — for (EImageFormat ImageFormat : { EImageFormat::EXR })
544       Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
546       Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
548         Если (ImageWrapper->GetFormat() == ERGBFormat::GrayF)
550           Объявляет — FDepthDataType Output;
552           Записывает в Output.Width значение ImageWrapper->GetWidth()
553           Записывает в Output.Height значение ImageWrapper->GetHeight()
554           Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height)
556           Объявляет — TArray<uint8> IntData;
557           Если (ImageWrapper->GetRaw(ERGBFormat::GrayF, 32, IntData))
559             Объявляет — const float* FloatData = static_cast<const float*>((void*)IntData.GetData());
560             Вызывает FMemory::Memcpy(Output.Data.GetData(), FloatData, Output.Width * Output.Height * sizeof(float))
562             Вызывает InPipelineData->SetData<FDepthDataType>(Pins[0], MoveTemp(Output))
564             Записывает в bIsOK значение true
566             Выходит из ближайшего цикла или switch — break;
573   Если (!bIsOK)
575     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToLoadFile)
576     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to load file %s"), *ImagePath))
579 Иначе
579   Если (bFailOnMissingFile)
581     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToFindFile)
582     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to find file %s"), *ImagePath))
585 Возвращает bIsOK
```

<a id="sym-503896"></a>

## UE::MetaHuman::Pipeline::FDepthSaveNode::FDepthSaveNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 590 · function

```
UE::MetaHuman::Pipeline::FDepthSaveNode::FDepthSaveNode(const FString & InName)
```

AST · строки 590–593

```
590 Инициализирует — : FNode("DepthSave", InName)
592 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
```

<a id="sym-503897"></a>

## UE::MetaHuman::Pipeline::FDepthSaveNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 595 · function

```
bool UE::MetaHuman::Pipeline::FDepthSaveNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 595–637

```
597 Объявляет — bool bIsOK = false;
599 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
601 Объявляет — FString Filename = FTrackingPathUtils::ExpandFilePathFormat(FilePath, FrameNumber + FrameNumberOffset);
602 Если (Filename == FilePath)
604   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::MissingFrameFormatSpecifier)
605   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Missing frame number format specifier %s"), *FilePath))
606   Возвращает false
609 Объявляет — const FDepthDataType& Input = InPipelineData->GetData<FDepthDataType>(Pins[0]);
611 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
612 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR);
614 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(Input.Data.GetData(), Input.Data.Num() * 4, Input.Width, Input.Height, ERGBFormat::GrayF, 32))
616   Объявляет — EImageCompressionQuality Compression = bShouldCompressFiles ? EImageCompressionQuality::Default : EImageCompressionQuality::Uncompressed;
618   Объявляет — TArray64<uint8> RawData = ImageWrapper->GetCompressed((int32) Compression);
620   Если (FFileHelper::SaveArrayToFile(RawData, *Filename))
622     Записывает в bIsOK значение true
624   Иначе
626     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToSaveFile)
627     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to save file %s"), *Filename))
630 Иначе
632   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToCompressData)
633   Вызывает InPipelineData->SetErrorNodeMessage("Failed to compress data")
636 Возвращает bIsOK
```

<a id="sym-503898"></a>

## UE::MetaHuman::Pipeline::FDepthQuantizeNode::FDepthQuantizeNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 641 · function

```
UE::MetaHuman::Pipeline::FDepthQuantizeNode::FDepthQuantizeNode(const FString & InName)
```

AST · строки 641–645

```
641 Инициализирует — : FNode("DepthQuantize", InName)
643 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
644 Вызывает Pins.Add(FPin("Depth Out", EPinDirection::Output, EPinType::Depth))
```

<a id="sym-503899"></a>

## UE::MetaHuman::Pipeline::FDepthQuantizeNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 647 · function

```
bool UE::MetaHuman::Pipeline::FDepthQuantizeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 647–670

```
649 Объявляет — const FDepthDataType& Input = InPipelineData->GetData<FDepthDataType>(Pins[0]);
651 Объявляет — FDepthDataType Output;
652 Записывает в Output.Width значение Input.Width
653 Записывает в Output.Height значение Input.Height
653 Операция — ;
655 Объявляет — const int32 Size = Output.Width * Output.Height;
657 Вызывает Output.Data.SetNumUninitialized(Size)
659 Объявляет — const float* InputData = Input.Data.GetData();
660 Объявляет — float* OutputData = Output.Data.GetData();
662 Цикл — for (int32 Index = 0; Index < Size; ++Index, ++InputData, ++OutputData)
664   Записывает в *OutputData значение int32(*InputData * Factor) / Factor
667 Вызывает InPipelineData->SetData<FDepthDataType>(Pins[1], MoveTemp(Output))
669 Возвращает true
```

<a id="sym-503900"></a>

## UE::MetaHuman::Pipeline::FDepthResizeNode::FDepthResizeNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 674 · function

```
UE::MetaHuman::Pipeline::FDepthResizeNode::FDepthResizeNode(const FString & InName)
```

AST · строки 674–678

```
674 Инициализирует — : FNode("DepthResize", InName)
676 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
677 Вызывает Pins.Add(FPin("Depth Out", EPinDirection::Output, EPinType::Depth))
```

<a id="sym-503901"></a>

## UE::MetaHuman::Pipeline::FDepthResizeNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 680 · function

```
bool UE::MetaHuman::Pipeline::FDepthResizeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 680–721

```
682 Объявляет — const FDepthDataType& Input = InPipelineData->GetData<FDepthDataType>(Pins[0]);
684 Объявляет — FDepthDataType Output;
685 Записывает в Output.Width значение Input.Width / Factor
686 Записывает в Output.Height значение Input.Height / Factor
687 Вызывает Output.Data.SetNumUninitialized(Output.Width * Output.Height)
689 Объявляет — float* OutputData = Output.Data.GetData();
691 Цикл — for (int32 Y = 0; Y < Output.Height; ++Y)
693   Цикл — for (int32 X = 0; X < Output.Width; ++X, ++OutputData)
695     Объявляет — float SampleValue = 0;
696     Объявляет — int32 SampleCount = 0;
698     Объявляет — const float* InputRowData = Input.Data.GetData() + ((Y * Factor) * Input.Width) + (X * Factor);
700     Цикл — for (int32 YSample = 0; YSample < Factor; ++YSample, InputRowData += Input.Width)
702       Объявляет — const float* InputData = InputRowData;
704       Цикл — for (int32 XSample = 0; XSample < Factor; ++XSample, ++InputData)
706         Если (*InputData > 0)
708           Обновляет SampleValue операцией += с *InputData
709           Операция — SampleCount++
714     Записывает в *OutputData значение SampleCount == 0 ? 0 : SampleValue / SampleCount
718 Вызывает InPipelineData->SetData<FDepthDataType>(Pins[1], MoveTemp(Output))
720 Возвращает true
```

<a id="sym-503902"></a>

## UE::MetaHuman::Pipeline::FDepthToUEImageNode::FDepthToUEImageNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 725 · function

```
UE::MetaHuman::Pipeline::FDepthToUEImageNode::FDepthToUEImageNode(const FString & InName)
```

AST · строки 725–729

```
725 Инициализирует — : FNode("DepthToUEImage", InName)
727 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
728 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503903"></a>

## UE::MetaHuman::Pipeline::FDepthToUEImageNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 731 · function

```
bool UE::MetaHuman::Pipeline::FDepthToUEImageNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 731–778

```
733 Объявляет — bool bIsOK = false;
735 Объявляет — const FDepthDataType& Input = InPipelineData->GetData<FDepthDataType>(Pins[0]);
737 Объявляет — float Scale = Max - Min;
739 Если (Scale > 0.01f)
741   Объявляет — FUEImageDataType Output;
742   Записывает в Output.Width значение Input.Width
743   Записывает в Output.Height значение Input.Height
744   Вызывает Output.Data.Reserve(Output.Width * Output.Height * 4)
746   Объявляет — const float* DepthData = Input.Data.GetData();
748   Цикл — for (int32 Y = 0; Y < Input.Height; ++Y)
750     Цикл — for (int32 X = 0; X < Input.Width; ++X)
752       Объявляет — float Depth = *DepthData++;
753       Объявляет — uint8 IntDepth = 0;
755       Если (Depth >= Min && Depth <= Max)
757         Записывает в IntDepth значение (Depth - Min) / Scale * 255
760       Вызывает Output.Data.Add(IntDepth)
761       Вызывает Output.Data.Add(IntDepth)
762       Вызывает Output.Data.Add(IntDepth)
763       Вызывает Output.Data.Add(255)
767   Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[1], MoveTemp(Output))
769   Записывает в bIsOK значение true
771 Иначе
773   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadRange)
774   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Bad range %f %f"), Min, Max))
777 Возвращает bIsOK
```

<a id="sym-503904"></a>

## UE::MetaHuman::Pipeline::FFColorToUEImageNode::FFColorToUEImageNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 780 · function

```
UE::MetaHuman::Pipeline::FFColorToUEImageNode::FFColorToUEImageNode(const FString & InName)
```

AST · строки 780–783

```
780 Инициализирует — : FNode("RenderTargetNode", InName)
782 Вызывает Pins.Add(FPin("UE Image Out", EPinDirection::Output, EPinType::UE_Image))
```

<a id="sym-503905"></a>

## UE::MetaHuman::Pipeline::FFColorToUEImageNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 785 · function

```
bool UE::MetaHuman::Pipeline::FFColorToUEImageNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 785–810

```
787 Объявляет — bool bSuccess = false;
789 Если (!Samples.IsEmpty())
791   Объявляет — FUEImageDataType Output;
792   Записывает в Output.Width значение Width
793   Записывает в Output.Height значение Height
795   Вызывает Output.Data.SetNumUninitialized(4 * Width * Height)
796   Объявляет — uint8* OutputData = Output.Data.GetData();
797   Вызывает FMemory::Memcpy(OutputData, Samples.GetData(), 4 * Width * Height)
799   Вызывает InPipelineData->SetData<FUEImageDataType>(Pins[0], MoveTemp(Output))
801   Записывает в bSuccess значение true
803 Иначе
805   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoInputImage)
806   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Image for processing has not been set")))
809 Возвращает bSuccess
```

<a id="sym-503906"></a>

## UE::MetaHuman::Pipeline::FCopyImagesNode::FCopyImagesNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 812 · function

```
UE::MetaHuman::Pipeline::FCopyImagesNode::FCopyImagesNode(const FString & InName)
```

AST · строки 812–814

```
812 Инициализирует — : FNode("CopyImages", InName)
813 Пустое тело функции.
```

<a id="sym-503907"></a>

## UE::MetaHuman::Pipeline::FCopyImagesNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/ImageUtilNodes.cpp, строка 816 · function

```
bool UE::MetaHuman::Pipeline::FCopyImagesNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 816–848

```
818 Объявляет — bool bSuccess = false;
820 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
822 Объявляет — FString Filename = FTrackingPathUtils::ExpandFilePathFormat(InputFilePath, FrameNumber + FrameNumberOffset);
823 Если (Filename == InputFilePath)
825   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::MissingFrameFormatSpecifier)
826   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Missing frame number format specifier %s"), *InputFilePath))
827   Возвращает false
830 Если (!FPaths::FileExists(Filename))
832   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToFindFile)
833   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("File couldn't be found %s"), *Filename))
834   Возвращает false
837 Объявляет — const FString OutputFilePath = OutputDirectoryPath / FPaths::GetCleanFilename(Filename);
838 Объявляет — uint32 Result = IFileManager::Get().Copy(*OutputFilePath, *Filename, true, true);
840 Если (Result != COPY_OK)
842   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToCopyFile)
843   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("File couldn't be copied %s"), *Filename))
844   Возвращает false
847 Возвращает true
```

<a id="sym-503908"></a>

## UE::MetaHuman::Pipeline::FNeutralFrameNode::FNeutralFrameNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/NeutralFrameNode.cpp, строка 10 · function

```
UE::MetaHuman::Pipeline::FNeutralFrameNode::FNeutralFrameNode(const FString & InName)
```

AST · строки 10–13

```
10 Инициализирует — : FNode("NeutralFrame", InName)
12 Вызывает Pins.Add(FPin("Neutral Frame Out", EPinDirection::Output, EPinType::Bool))
```

<a id="sym-503909"></a>

## UE::MetaHuman::Pipeline::FNeutralFrameNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/NeutralFrameNode.cpp, строка 15 · function

```
bool UE::MetaHuman::Pipeline::FNeutralFrameNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 15–26

```
17 Объявляет — const bool bIsNeutralFrameCopy = bIsNeutralFrame;
18 Если (bIsNeutralFrameCopy)
20   Записывает в bIsNeutralFrame значение false
23 Вызывает InPipelineData->SetData<bool>(Pins[0], bIsNeutralFrameCopy)
25 Возвращает true
```

<a id="sym-503910"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::FRealtimeSpeechToAnimNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 38 · function

```
UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::FRealtimeSpeechToAnimNode(const FString & InName)
```

AST · строки 38–44

```
38 Инициализирует — : FNode("RealtimeSpeechToAnimNode", InName)
40 Вызывает check(StaticEnum<EAudioDrivenAnimationMood>()->NumEnums() == 14)
42 Вызывает Pins.Add(FPin("Audio In", EPinDirection::Input, EPinType::Audio))
43 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-503911"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 46 · function

```
bool UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 46–58

```
48 Если (!Solver)
50   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
51   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to initialize"))
52   Возвращает false
55 Вызывает Solver->ClearCache()
57 Возвращает true
```

<a id="sym-503912"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::Process

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 60 · function

```
bool UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 60–104

```
62 Если (!Solver)
64   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
65   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to initialize"))
66   Возвращает false
69 Объявляет — const FAudioDataType& Audio = InPipelineData->GetData<FAudioDataType>(Pins[0]);
71 Объявляет — FSpeechAnimationAudioFrame AudioFrame;
72 Записывает в AudioFrame.AudioSamples значение Audio.Data
73 Записывает в AudioFrame.SamplesCount значение Audio.NumSamples
74 Записывает в AudioFrame.SampleRate значение Audio.SampleRate
75 Записывает в AudioFrame.NumChannels значение Audio.NumChannels
76 Записывает в AudioFrame.bContiguous значение Audio.bContiguous
77 Записывает в AudioFrame.Mood значение GetMood()
78 Записывает в AudioFrame.MoodIntensity значение GetMoodIntensity()
79 Записывает в AudioFrame.Lookahead значение GetLookahead()
81 Объявляет — FSpeechAnimationFrameData FrameData;
82 Если (!Solver->SolveAudioFrame(AudioFrame, FrameData))
84   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToRun)
85   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to run"))
86   Возвращает false
89 Вызывает check(FrameData.CurveNames.Num() == FrameData.CurveValues.Num())
90 Объявляет — TMap<FString, float> SolverControlMap;
91 Цикл — for (int32 Index = 0; Index < FrameData.CurveValues.Num(); ++Index)
93   Вызывает SolverControlMap.Add(FrameData.CurveNames[Index].ToString(), FrameData.CurveValues[Index])
96 Объявляет — FFrameAnimationData AnimOut;
97 Записывает в AnimOut.AnimationData значение GuiToRawControlsUtils::ConvertGuiToRawControls(SolverControlMap)
98 Записывает в AnimOut.AnimationQuality значение EFrameAnimationQuality::PostFiltered
99 Вызывает check(AnimOut.AnimationData.Num() == 251)
101 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[1], MoveTemp(AnimOut))
103 Возвращает true
```

<a id="sym-503913"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::End

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 106 · function

```
bool UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 106–118

```
108 Если (!Solver)
110   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
111   Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Failed to initialize"))
112   Возвращает false
115 Вызывает Solver->ClearCache()
117 Возвращает true
```

<a id="sym-503914"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::LoadModels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 120 · function

```
bool UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::LoadModels()
```

AST · строки 120–140

```
122 Объявляет — UNNEModelData* ModelData = LoadObject<UNNEModelData>(GetTransientPackage(), ISpeechAnimationSolver::GetLatestModelAssetPath());
123 Если (!ModelData)
125   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to load streaming speech to animation model")
126   Возвращает false
129 Если (!Solver)
131   Записывает в Solver значение MakeShared<FSpeechAnimationSolverV4>(ModelData, GetNNEBackend())
134 Если (!Solver->Initialize())
136   Записывает в Solver значение nullptr
139 Возвращает Solver.IsValid()
```

<a id="sym-503915"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetMood

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 142 · function

```
void UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetMood(EAudioDrivenAnimationMood InMood)
```

AST · строки 142–147

```
144 Объявляет — FScopeLock Lock(&MoodMutex);
146 Записывает в Mood значение InMood
```

<a id="sym-503916"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetMood

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 149 · function

```
EAudioDrivenAnimationMood UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetMood(void)
```

AST · строки 149–154

```
151 Объявляет — FScopeLock Lock(&MoodMutex);
153 Возвращает Mood
```

<a id="sym-503917"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetMoodIntensity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 156 · function

```
void UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetMoodIntensity(float InMoodIntensity)
```

AST · строки 156–161

```
158 Объявляет — FScopeLock Lock(&MoodMutex);
160 Записывает в MoodIntensity значение InMoodIntensity
```

<a id="sym-503918"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetMoodIntensity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 163 · function

```
float UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetMoodIntensity(void)
```

AST · строки 163–168

```
165 Объявляет — FScopeLock Lock(&MoodMutex);
167 Возвращает MoodIntensity
```

<a id="sym-503919"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetLookahead

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 170 · function

```
void UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetLookahead(int32 InLookahead)
```

AST · строки 170–175

```
172 Объявляет — FScopeLock Lock(&LookaheadMutex);
174 Записывает в Lookahead значение InLookahead
```

<a id="sym-503920"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetLookahead

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 177 · function

```
int32 UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetLookahead(void)
```

AST · строки 177–182

```
179 Объявляет — FScopeLock Lock(&LookaheadMutex);
181 Возвращает Lookahead
```

<a id="sym-503921"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetNNEBackend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 184 · function

```
void UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::SetNNEBackend(const FString & InNNEBackend)
```

Выполняет присваивание NNEBackend из InNNEBackend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в NNEBackend значение InNNEBackend
```

<a id="sym-503922"></a>

## UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetNNEBackend

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Nodes/RealtimeSpeechToAnimNode.cpp, строка 189 · function

```
FString UE::MetaHuman::Pipeline::FRealtimeSpeechToAnimNode::GetNNEBackend(void) const
```

AST · строки 189–199

```
191 Если (NNEBackend.IsEmpty())
193   Возвращает CVarMetaHumanRealtimeAudioBackend.GetValueOnAnyThread()
195 Иначе
197   Возвращает NNEBackend
```

<a id="sym-503923"></a>

## UE::MetaHuman::Pipeline::FConnection::FConnection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Connection.cpp, строка 8 · function

```
UE::MetaHuman::Pipeline::FConnection::FConnection(const TSharedPtr<FNode> & InFrom,const TSharedPtr<FNode> & InTo,int32 InFromGroup,int32 InToGroup)
```

AST · строки 8–11

```
9 Инициализирует — : From(InFrom), To(InTo), FromGroup(InFromGroup), ToGroup(InToGroup)
10 Пустое тело функции.
```

<a id="sym-503924"></a>

## UE::MetaHuman::Pipeline::FDataTree::GetChild

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/DataTree.cpp, строка 8 · function

```
TSharedPtr<FDataTree> UE::MetaHuman::Pipeline::FDataTree::GetChild(const FString & InName) const
```

AST · строки 8–29

```
10 Объявляет — TSharedPtr<FDataTree> Child = nullptr;
12 Объявляет — FString Left, Right;
13 Если (InName.Split(".", &Left, &Right))
15   Если (Children.Contains(Left))
17     Записывает в Child значение Children[Left]->GetChild(Right)
20 Иначе
22   Если (Children.Contains(InName))
24     Записывает в Child значение Children[InName]
28 Возвращает Child
```

<a id="sym-503925"></a>

## UE::MetaHuman::Pipeline::FDataTree::GetChildOrCreate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/DataTree.cpp, строка 31 · function

```
TSharedPtr<FDataTree> UE::MetaHuman::Pipeline::FDataTree::GetChildOrCreate(const FString & InName)
```

AST · строки 31–62

```
33 Объявляет — TSharedPtr<FDataTree> Child = nullptr;
35 Объявляет — FString Left, Right;
36 Если (InName.Split(".", &Left, &Right))
38   Если (Children.Contains(Left))
40     Записывает в Child значение Children[Left]->GetChildOrCreate(Right)
42   Иначе
44     Вызывает Children.Add(Left, MakeShared<FDataTree>())
45     Записывает в Child значение Children[Left]->GetChildOrCreate(Right)
48 Иначе
50   Если (Children.Contains(InName))
52     Записывает в Child значение Children[InName]
54   Иначе
56     Записывает в Child значение MakeShared<FDataTree>()
57     Вызывает Children.Add(InName, Child)
61 Возвращает Child
```

<a id="sym-503926"></a>

## UE::MetaHuman::Pipeline::FDataTree::MoveTo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/DataTree.cpp, строка 64 · function

```
void UE::MetaHuman::Pipeline::FDataTree::MoveTo(TSharedPtr<FDataTree> InOther)
```

AST · строки 64–71

```
66 Объявляет — FScopeLock ScopeLock(&Mutex);
67 Объявляет — FScopeLock OtherScopeLock(&InOther->Mutex);
69 Записывает в InOther->Data значение MoveTemp(Data)
70 Записывает в InOther->Children значение MoveTemp(Children)
```

<a id="sym-503927"></a>

## UE::MetaHuman::Pipeline::FDataTree::ToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/DataTree.cpp, строка 73 · function

```
FString UE::MetaHuman::Pipeline::FDataTree::ToString(int32 InDepth) const
```

AST · строки 73–134

```
75 Объявляет — FScopeLock ScopeLock(&Mutex);
77 Объявляет — FString Message;
79 Если (InDepth == 0)
81   Обновляет Message операцией += с LINE_TERMINATOR
82   Обновляет Message операцией += с LINE_TERMINATOR
83   Обновляет Message операцией += с "--------------------"
84   Обновляет Message операцией += с LINE_TERMINATOR
87 Перебор — for (const auto &Child : Children)
89   Цикл — for (int32 Index = 0; Index < InDepth; ++Index)
91     Обновляет Message операцией += с " "
94   Обновляет Message операцией += с Child.Key
96   Если (Child.Value->Data.IsType<int32>())
98     Обновляет Message операцией += с FString::Printf(TEXT(" %i (int)"), Child.Value->Data.Get<int32>())
100   Иначе
100     Если (Child.Value->Data.IsType<float>())
102       Обновляет Message операцией += с FString::Printf(TEXT(" %f (float)"), Child.Value->Data.Get<float>())
104     Иначе
104       Если (Child.Value->Data.IsType<double>())
106         Обновляет Message операцией += с FString::Printf(TEXT(" %lf (double)"), Child.Value->Data.Get<double>())
108       Иначе
108         Если (Child.Value->Data.IsType<bool>())
110           Обновляет Message операцией += с FString::Printf(TEXT(" %s (bool)"), Child.Value->Data.Get<bool>() ? TEXT("true") : TEXT("false"))
112         Иначе
112           Если (Child.Value->Data.IsType<EPipelineExitStatus>())
114             Обновляет Message операцией += с FString::Printf(TEXT(" %i (exit status)"), (int)Child.Value->Data.Get<EPipelineExitStatus>())
116           Иначе
116             Если (Child.Value->Data.IsType<FString>())
118               Обновляет Message операцией += с FString::Printf(TEXT(" [%s] (string)"), *Child.Value->Data.Get<FString>())
121   Обновляет Message операцией += с LINE_TERMINATOR
123   Обновляет Message операцией += с Child.Value->ToString(InDepth + 1)
126 Если (InDepth == 0)
128   Обновляет Message операцией += с "--------------------"
129   Обновляет Message операцией += с LINE_TERMINATOR
130   Обновляет Message операцией += с LINE_TERMINATOR
133 Возвращает Message
```

<a id="sym-503928"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Log.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanPipeline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-503929"></a>

## UE::MetaHuman::Pipeline::FNode::FNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Node.cpp, строка 8 · function

```
UE::MetaHuman::Pipeline::FNode::FNode(const FString & InTypeName,const FString & InName)
```

AST · строки 8–12

```
8 Инициализирует — : TypeName(InTypeName), Name(InName)
10 Объявляет — static int32 NodeCount = 0;
11 Записывает в ID значение FString::Printf(TEXT("Node%i"), NodeCount++)
```

<a id="sym-503930"></a>

## UE::MetaHuman::Pipeline::FNode::~FNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Node.cpp, строка 14 · function

```
UE::MetaHuman::Pipeline::FNode::~FNode()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-503931"></a>

## UE::MetaHuman::Pipeline::FNode::ToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Node.cpp, строка 18 · function

```
FString UE::MetaHuman::Pipeline::FNode::ToString() const
```

AST · строки 18–32

```
20 Объявляет — FString Message;
22 Обновляет Message операцией += с FString::Printf(TEXT(" ID [%s] Name [%s] Type [%s] Pins:"), *ID, *Name, *TypeName)
23 Обновляет Message операцией += с LINE_TERMINATOR
25 Перебор — for (const FPin& Pin : Pins)
27   Обновляет Message операцией += с Pin.ToString()
28   Обновляет Message операцией += с LINE_TERMINATOR
31 Возвращает Message
```

<a id="sym-503932"></a>

## UE::MetaHuman::Pipeline::FPin::FPin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pin.cpp, строка 8 · function

```
UE::MetaHuman::Pipeline::FPin::FPin(const FString & InName,EPinDirection InDirection,EPinType InType)
```

AST · строки 8–11

```
9 Инициализирует — : Name(InName), Direction(InDirection), Type(InType)
10 Пустое тело функции.
```

<a id="sym-503933"></a>

## UE::MetaHuman::Pipeline::FPin::FPin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pin.cpp, строка 13 · function

```
UE::MetaHuman::Pipeline::FPin::FPin(const FString & InName,EPinDirection InDirection,EPinType InType,int32 InGroup)
```

AST · строки 13–16

```
14 Инициализирует — : Name(InName), Direction(InDirection), Type(InType), Group(InGroup)
15 Пустое тело функции.
```

<a id="sym-503934"></a>

## UE::MetaHuman::Pipeline::FPin::FPin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pin.cpp, строка 18 · function

```
UE::MetaHuman::Pipeline::FPin::FPin(const FString & InName,EPinDirection InDirection,EPinType InType,int32 InGroup,bool bInIsPassthrough,bool bInIsOptional)
```

AST · строки 18–21

```
19 Инициализирует — : Name(InName), Direction(InDirection), Type(InType), Group(InGroup), bIsPassthrough(bInIsPassthrough), bIsOptional(bInIsOptional)
20 Пустое тело функции.
```

<a id="sym-503935"></a>

## UE::MetaHuman::Pipeline::FPin::ToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pin.cpp, строка 23 · function

```
FString UE::MetaHuman::Pipeline::FPin::ToString() const
```

AST · строки 23–30

```
25 Объявляет — FString Message;
27 Обновляет Message операцией += с FString::Printf(TEXT("  Name [%s] Direction [%i] Type [%i] Group [%i] Address [%s]"), *Name, EnumToUnderlyingType(Direction), EnumToUnderlyingType(Type), Group, *Address)
29 Возвращает Message
```

<a id="sym-503936"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetMode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 21 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetMode(EPipelineMode InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в Mode значение InMode
```

<a id="sym-503937"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetMode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 26 · function

```
EPipelineMode UE::MetaHuman::Pipeline::FPipelineRunParameters::GetMode() const
```

AST · строки 26–29

```
28 Возвращает Mode
```

<a id="sym-503938"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetOnFrameComplete

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 31 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetOnFrameComplete(const FFrameComplete & InOnFrameComplete)
```

Выполняет присваивание OnFrameComplete из InOnFrameComplete. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в OnFrameComplete значение InOnFrameComplete
```

<a id="sym-503939"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetOnFrameComplete

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 36 · function

```
const FFrameComplete & UE::MetaHuman::Pipeline::FPipelineRunParameters::GetOnFrameComplete() const
```

Границы Ctags · строки 36–39

```
38 Возвращает OnFrameComplete
```

<a id="sym-503940"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetOnProcessComplete

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 41 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetOnProcessComplete(const FProcessComplete & InOnProcessComplete)
```

Выполняет присваивание OnProcessComplete из InOnProcessComplete. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в OnProcessComplete значение InOnProcessComplete
```

<a id="sym-503941"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetOnProcessComplete

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 46 · function

```
const FProcessComplete & UE::MetaHuman::Pipeline::FPipelineRunParameters::GetOnProcessComplete() const
```

Границы Ctags · строки 46–49

```
48 Возвращает OnProcessComplete
```

<a id="sym-503942"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetStartFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 51 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetStartFrame(int32 InStartFrame)
```

Выполняет присваивание StartFrame из InStartFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в StartFrame значение InStartFrame
```

<a id="sym-503943"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetStartFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 56 · function

```
int32 UE::MetaHuman::Pipeline::FPipelineRunParameters::GetStartFrame() const
```

AST · строки 56–59

```
58 Возвращает StartFrame
```

<a id="sym-503944"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetEndFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 61 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetEndFrame(int32 InEndFrame)
```

Выполняет присваивание EndFrame из InEndFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в EndFrame значение InEndFrame
```

<a id="sym-503945"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetEndFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 66 · function

```
int32 UE::MetaHuman::Pipeline::FPipelineRunParameters::GetEndFrame() const
```

AST · строки 66–69

```
68 Возвращает EndFrame
```

<a id="sym-503946"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetRestrictStartingToGameThread

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 71 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetRestrictStartingToGameThread(bool bInRestrictStartingToGameThread)
```

Выполняет присваивание bRestrictStartingToGameThread из bInRestrictStartingToGameThread. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в bRestrictStartingToGameThread значение bInRestrictStartingToGameThread
```

<a id="sym-503947"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetRestrictStartingToGameThread

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 76 · function

```
bool UE::MetaHuman::Pipeline::FPipelineRunParameters::GetRestrictStartingToGameThread() const
```

AST · строки 76–79

```
78 Возвращает bRestrictStartingToGameThread
```

<a id="sym-503948"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetProcessNodesInRandomOrder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 81 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetProcessNodesInRandomOrder(bool bInProcessNodesInRandomOrder)
```

Выполняет присваивание bProcessNodesInRandomOrder из bInProcessNodesInRandomOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bProcessNodesInRandomOrder значение bInProcessNodesInRandomOrder
```

<a id="sym-503949"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetProcessNodesInRandomOrder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 86 · function

```
bool UE::MetaHuman::Pipeline::FPipelineRunParameters::GetProcessNodesInRandomOrder() const
```

AST · строки 86–89

```
88 Возвращает bProcessNodesInRandomOrder
```

<a id="sym-503950"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetCheckThreadLimit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 91 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetCheckThreadLimit(bool bInCheckThreadLimit)
```

Выполняет присваивание bCheckThreadLimit из bInCheckThreadLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в bCheckThreadLimit значение bInCheckThreadLimit
```

<a id="sym-503951"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetCheckThreadLimit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 96 · function

```
bool UE::MetaHuman::Pipeline::FPipelineRunParameters::GetCheckThreadLimit() const
```

AST · строки 96–99

```
98 Возвращает bCheckThreadLimit
```

<a id="sym-503952"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetCheckProcessingSpeed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 101 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetCheckProcessingSpeed(bool bInCheckProcessingSpeed)
```

Выполняет присваивание bCheckProcessingSpeed из bInCheckProcessingSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в bCheckProcessingSpeed значение bInCheckProcessingSpeed
```

<a id="sym-503953"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetCheckProcessingSpeed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 106 · function

```
bool UE::MetaHuman::Pipeline::FPipelineRunParameters::GetCheckProcessingSpeed() const
```

AST · строки 106–109

```
108 Возвращает bCheckProcessingSpeed
```

<a id="sym-503954"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetVerbosity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 111 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetVerbosity(ELogVerbosity::Type InVerbosity)
```

Выполняет присваивание Verbosity из InVerbosity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в Verbosity значение InVerbosity
```

<a id="sym-503955"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetVerbosity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 116 · function

```
ELogVerbosity::Type UE::MetaHuman::Pipeline::FPipelineRunParameters::GetVerbosity() const
```

AST · строки 116–119

```
118 Возвращает Verbosity
```

<a id="sym-503956"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::SetGpuToUse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 121 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::SetGpuToUse(const FString & InUseGPU)
```

Выполняет присваивание UseGPU из InUseGPU. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в UseGPU значение InUseGPU
```

<a id="sym-503957"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::UnsetGpuToUse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 126 · function

```
void UE::MetaHuman::Pipeline::FPipelineRunParameters::UnsetGpuToUse()
```

Передаёт управление UseGPU.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает UseGPU.Reset()
```

<a id="sym-503958"></a>

## UE::MetaHuman::Pipeline::FPipelineRunParameters::GetGpuToUse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 131 · function

```
TOptional<FString> UE::MetaHuman::Pipeline::FPipelineRunParameters::GetGpuToUse() const
```

AST · строки 131–134

```
133 Возвращает UseGPU
```

<a id="sym-503959"></a>

## UE::MetaHuman::Pipeline::FPipeline::FPipeline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 137 · function

```
UE::MetaHuman::Pipeline::FPipeline::FPipeline()
```

AST · строки 137–141

```
139 Записывает в Process значение NewObject<UMetaHumanPipelineProcess>()
140 Вызывает Process->AddToRoot()
```

<a id="sym-503960"></a>

## UE::MetaHuman::Pipeline::FPipeline::~FPipeline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 143 · function

```
UE::MetaHuman::Pipeline::FPipeline::~FPipeline()
```

AST · строки 143–154

```
145 Вызывает Reset()
147 Если (Process.IsValid())
149   Вызывает Process->PipelineNowInvalid()
150   Вызывает Process->RemoveFromRoot()
153 Записывает в Process значение nullptr
```

<a id="sym-503961"></a>

## UE::MetaHuman::Pipeline::FPipeline::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 156 · function

```
void UE::MetaHuman::Pipeline::FPipeline::Reset()
```

AST · строки 156–162

```
158 Вызывает StopProcess()
160 Вызывает Nodes.Reset()
161 Вызывает Connections.Reset()
```

<a id="sym-503962"></a>

## UE::MetaHuman::Pipeline::FPipeline::AddNode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 164 · function

```
void UE::MetaHuman::Pipeline::FPipeline::AddNode(const TSharedPtr<FNode> & InNode)
```

Передаёт управление Nodes.Add с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Nodes.Add(InNode)
```

<a id="sym-503963"></a>

## UE::MetaHuman::Pipeline::FPipeline::MakeConnection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 169 · function

```
void UE::MetaHuman::Pipeline::FPipeline::MakeConnection(const TSharedPtr<FNode> & InFrom,const TSharedPtr<FNode> & InTo,int32 InFromGroup,int32 InToGroup)
```

AST · строки 169–172

```
171 Вызывает Connections.Add(FConnection(InFrom, InTo, InFromGroup, InToGroup))
```

<a id="sym-503964"></a>

## UE::MetaHuman::Pipeline::FPipeline::Run

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 174 · function

```
void UE::MetaHuman::Pipeline::FPipeline::Run(EPipelineMode InPipelineMode,const FFrameComplete & InOnFrameComplete,const FProcessComplete & InOnProcessComplete)
```

AST · строки 174–182

```
176 Объявляет — FPipelineRunParameters Params;
177 Вызывает Params.SetMode(InPipelineMode)
178 Вызывает Params.SetOnFrameComplete(InOnFrameComplete)
179 Вызывает Params.SetOnProcessComplete(InOnProcessComplete)
181 Вызывает Run(Params)
```

<a id="sym-503965"></a>

## UE::MetaHuman::Pipeline::FPipeline::Run

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 184 · function

```
void UE::MetaHuman::Pipeline::FPipeline::Run(const FPipelineRunParameters & InPipelineRunParameters)
```

AST · строки 184–236

```
186 Объявляет — FPipelineRunParameters Params = InPipelineRunParameters;
189 Объявляет — EPipelineMode Mode = Params.GetMode();
191 Если (Mode == EPipelineMode::PushSyncNodes || Mode == EPipelineMode::PushAsyncNodes)
193   Объявляет — const int32 NumOfRequiredThreads = GetNodeCount() + 1;
194   Если (FTaskGraphInterface::Get().GetNumBackgroundThreads() < NumOfRequiredThreads)
196     Если (Params.GetCheckThreadLimit())
198       Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Not enough background threads available: required %i, available %i. The MetaHuman pipeline is going to run on a single thread.", NumOfRequiredThreads, FTaskGraphInterface::Get().GetNumBackgroundThreads())
200       Если (Mode == EPipelineMode::PushSyncNodes)
202         Вызывает Params.SetMode(EPipelineMode::PushSync)
204       Иначе
206         Вызывает Params.SetMode(EPipelineMode::PushAsync)
209     Иначе
211       Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
213       Объявляет — FString ErrorMessage = FString::Format(TEXT("Not enough background threads available: required {0}, available {1}."), { NumOfRequiredThreads, FTaskGraphInterface::Get().GetNumBackgroundThreads() });
214       Вызывает PipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::InsufficientThreadsForNodes)
215       Вызывает PipelineData->SetErrorMessage(ErrorMessage)
217       Вызывает Params.GetOnProcessComplete().Broadcast(PipelineData)
218       Завершает вызов без значения
223 Если (Process.IsValid())
225   Вызывает Process->Start(Nodes, Connections, Params)
227 Иначе
229   Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
231   Вызывает PipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::OutOfScope)
232   Вызывает PipelineData->SetErrorMessage("Pipeline out of scope")
234   Вызывает Params.GetOnProcessComplete().Broadcast(PipelineData)
```

<a id="sym-503966"></a>

## UE::MetaHuman::Pipeline::FPipeline::IsRunning

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 238 · function

```
bool UE::MetaHuman::Pipeline::FPipeline::IsRunning() const
```

AST · строки 238–241

```
240 Возвращает (Process.IsValid() && Process->IsRunning())
```

<a id="sym-503967"></a>

## UE::MetaHuman::Pipeline::FPipeline::Cancel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 243 · function

```
void UE::MetaHuman::Pipeline::FPipeline::Cancel()
```

Передаёт управление StopProcess с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает StopProcess(true)
```

<a id="sym-503968"></a>

## UE::MetaHuman::Pipeline::FPipeline::ToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 248 · function

```
FString UE::MetaHuman::Pipeline::FPipeline::ToString() const
```

AST · строки 248–271

```
250 Объявляет — FString Message;
252 Обновляет Message операцией += с LINE_TERMINATOR
253 Обновляет Message операцией += с LINE_TERMINATOR
254 Обновляет Message операцией += с "--------------------"
255 Обновляет Message операцией += с LINE_TERMINATOR
256 Обновляет Message операцией += с LINE_TERMINATOR
257 Обновляет Message операцией += с TEXT("NODES:")
258 Обновляет Message операцией += с LINE_TERMINATOR
260 Перебор — for (const TSharedPtr<FNode>& Node : Nodes)
262   Обновляет Message операцией += с Node->ToString()
263   Обновляет Message операцией += с LINE_TERMINATOR
266 Обновляет Message операцией += с "--------------------"
267 Обновляет Message операцией += с LINE_TERMINATOR
268 Обновляет Message операцией += с LINE_TERMINATOR
270 Возвращает Message
```

<a id="sym-503969"></a>

## UE::MetaHuman::Pipeline::FPipeline::StopProcess

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 273 · function

```
void UE::MetaHuman::Pipeline::FPipeline::StopProcess(bool bInClearMessageQueue)
```

AST · строки 273–279

```
275 Если (Process.IsValid())
277   Вызывает Process->Stop(bInClearMessageQueue)
```

<a id="sym-503970"></a>

## UE::MetaHuman::Pipeline::FPipeline::GetPhysicalDeviceLUIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 281 · function

```
bool UE::MetaHuman::Pipeline::FPipeline::GetPhysicalDeviceLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 281–284

```
283 Возвращает false
```

<a id="sym-503971"></a>

## UE::MetaHuman::Pipeline::FPipeline::PickPhysicalDevice

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 286 · function

```
FString UE::MetaHuman::Pipeline::FPipeline::PickPhysicalDevice()
```

AST · строки 286–307

```
288 Объявляет — FString UEGPU;
289 Объявляет — TArray<FString> AllGPUs;
291 Если (FPipeline::GetPhysicalDeviceLUIDs(UEGPU, AllGPUs))
293   Если (CVarBalancedGPUSelection.GetValueOnAnyThread())
296     Возвращает FString()
298   Иначе
301     Возвращает UEGPU
306 Возвращает FString()
```

<a id="sym-503972"></a>

## UE::MetaHuman::Pipeline::FPipeline::GetNodeCount

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/Pipeline.cpp, строка 309 · function

```
int32 UE::MetaHuman::Pipeline::FPipeline::GetNodeCount() const
```

AST · строки 309–313

```
312 Возвращает Nodes.Num() + 2
```

<a id="sym-503973"></a>

## UE::MetaHuman::Pipeline::FPipelineData::FPipelineData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 19 · function

```
UE::MetaHuman::Pipeline::FPipelineData::FPipelineData()
```

AST · строки 19–30

```
21 Вызывает SetFrameNumber(-1)
22 Вызывает SetExitStatus(EPipelineExitStatus::Unknown)
23 Вызывает SetErrorMessage("")
24 Вызывает SetErrorNodeName("")
25 Вызывает SetErrorNodeCode(-1)
26 Вызывает SetErrorNodeMessage("")
27 Вызывает SetEndFrameMarker(false)
28 Вызывает SetDropFrame(false)
29 Вызывает SetUseGPU("")
```

<a id="sym-503974"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetFrameNumber

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 32 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetFrameNumber(int32 InFrameNumber)
```

AST · строки 32–35

```
34 Вызывает SetData<int32>(FrameNumberID, InFrameNumber)
```

<a id="sym-503975"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetFrameNumber

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 37 · function

```
int32 UE::MetaHuman::Pipeline::FPipelineData::GetFrameNumber() const
```

AST · строки 37–40

```
39 Возвращает GetData<int32>(FrameNumberID)
```

<a id="sym-503976"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetExitStatus

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 42 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetExitStatus(EPipelineExitStatus InExitStatus)
```

AST · строки 42–45

```
44 Вызывает SetData<EPipelineExitStatus>(ExitStatusID, InExitStatus)
```

<a id="sym-503977"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetExitStatus

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 47 · function

```
EPipelineExitStatus UE::MetaHuman::Pipeline::FPipelineData::GetExitStatus() const
```

AST · строки 47–50

```
49 Возвращает GetData<EPipelineExitStatus>(ExitStatusID)
```

<a id="sym-503978"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetErrorMessage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 52 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetErrorMessage(const FString & InErrorMessage)
```

AST · строки 52–55

```
54 Вызывает SetData<FString>(ErrorMessageID, InErrorMessage)
```

<a id="sym-503979"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetErrorMessage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 57 · function

```
const FString & UE::MetaHuman::Pipeline::FPipelineData::GetErrorMessage() const
```

Границы Ctags · строки 57–60

```
59 Возвращает GetData<FString>(ErrorMessageID)
```

<a id="sym-503980"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 62 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeName(const FString & InErrorNodeName)
```

AST · строки 62–65

```
64 Вызывает SetData<FString>(ErrorNodeNameID, InErrorNodeName)
```

<a id="sym-503981"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 67 · function

```
const FString & UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeName() const
```

Границы Ctags · строки 67–70

```
69 Возвращает GetData<FString>(ErrorNodeNameID)
```

<a id="sym-503982"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeCode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 72 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeCode(int32 InErrorNodeCode)
```

AST · строки 72–75

```
74 Вызывает SetData<int32>(ErrorNodeCodeID, InErrorNodeCode)
```

<a id="sym-503983"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeCode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 77 · function

```
int32 UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeCode() const
```

AST · строки 77–80

```
79 Возвращает GetData<int32>(ErrorNodeCodeID)
```

<a id="sym-503984"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeMessage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 82 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetErrorNodeMessage(const FString & InErrorNodeMessage)
```

AST · строки 82–85

```
84 Вызывает SetData<FString>(ErrorNodeMessageID, InErrorNodeMessage)
```

<a id="sym-503985"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeMessage

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 87 · function

```
const FString & UE::MetaHuman::Pipeline::FPipelineData::GetErrorNodeMessage() const
```

Границы Ctags · строки 87–90

```
89 Возвращает GetData<FString>(ErrorNodeMessageID)
```

<a id="sym-503986"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetEndFrameMarker

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 92 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetEndFrameMarker(bool bInEndFrameMarker)
```

AST · строки 92–95

```
94 Вызывает SetData<bool>(EndFrameMarkerID, bInEndFrameMarker)
```

<a id="sym-503987"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetEndFrameMarker

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 97 · function

```
bool UE::MetaHuman::Pipeline::FPipelineData::GetEndFrameMarker() const
```

AST · строки 97–100

```
99 Возвращает GetData<bool>(EndFrameMarkerID)
```

<a id="sym-503988"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetDropFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 102 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetDropFrame(bool bInDropFrame)
```

AST · строки 102–105

```
104 Вызывает SetData<bool>(DropFrameID, bInDropFrame)
```

<a id="sym-503989"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetDropFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 107 · function

```
bool UE::MetaHuman::Pipeline::FPipelineData::GetDropFrame() const
```

AST · строки 107–110

```
109 Возвращает GetData<bool>(DropFrameID)
```

<a id="sym-503990"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetMarkerTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 112 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetMarkerTime(const FString & InMarkerName)
```

AST · строки 112–115

```
114 Вызывает SetData<double>(MarkerTimeID + "." + InMarkerName, FDateTime::Now().GetTimeOfDay().GetTotalSeconds())
```

<a id="sym-503991"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetMarkerTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 117 · function

```
double UE::MetaHuman::Pipeline::FPipelineData::GetMarkerTime(const FString & InMarkerName) const
```

AST · строки 117–120

```
119 Возвращает GetData<double>(MarkerTimeID + "." + InMarkerName)
```

<a id="sym-503992"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetMarkerStartTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 122 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetMarkerStartTime(const FString & InMarkerName)
```

Передаёт управление SetMarkerTime с аргументами InMarkerName + "-Start". Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает SetMarkerTime(InMarkerName + "-Start")
```

<a id="sym-503993"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetMarkerStartTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 127 · function

```
double UE::MetaHuman::Pipeline::FPipelineData::GetMarkerStartTime(const FString & InMarkerName) const
```

Возвращает результат GetMarkerTime с аргументами InMarkerName + "-Start". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает GetMarkerTime(InMarkerName + "-Start")
```

<a id="sym-503994"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetMarkerEndTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 132 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetMarkerEndTime(const FString & InMarkerName)
```

Передаёт управление SetMarkerTime с аргументами InMarkerName + "-End". Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает SetMarkerTime(InMarkerName + "-End")
```

<a id="sym-503995"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetMarkerEndTime

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 137 · function

```
double UE::MetaHuman::Pipeline::FPipelineData::GetMarkerEndTime(const FString & InMarkerName) const
```

Возвращает результат GetMarkerTime с аргументами InMarkerName + "-End". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает GetMarkerTime(InMarkerName + "-End")
```

<a id="sym-503996"></a>

## UE::MetaHuman::Pipeline::FPipelineData::SetUseGPU

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 142 · function

```
void UE::MetaHuman::Pipeline::FPipelineData::SetUseGPU(const FString & InUseGPU)
```

AST · строки 142–145

```
144 Вызывает SetData<FString>(UseGPUID, InUseGPU)
```

<a id="sym-503997"></a>

## UE::MetaHuman::Pipeline::FPipelineData::GetUseGPU

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineData.cpp, строка 147 · function

```
FString UE::MetaHuman::Pipeline::FPipelineData::GetUseGPU() const
```

AST · строки 147–150

```
149 Возвращает GetData<FString>(UseGPUID)
```

<a id="sym-503998"></a>

## UMetaHumanPipelineProcess::UMetaHumanPipelineProcess

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineProcess.cpp, строка 17 · function

```
UMetaHumanPipelineProcess::UMetaHumanPipelineProcess()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-503999"></a>

## UMetaHumanPipelineProcess::BeginDestroy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineProcess.cpp, строка 21 · function

```
void UMetaHumanPipelineProcess::BeginDestroy()
```

AST · строки 21–33

```
23 Вызывает Stop()
25 Если (MessageTimerHandle.IsValid())
27   Ветка препроцессора — #if WITH_EDITOR
28     Вызывает GEditor->GetTimerManager()->ClearTimer(MessageTimerHandle)
32 Вызывает Super::BeginDestroy()
```

<a id="sym-504000"></a>

## UMetaHumanPipelineProcess::Start

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanPipelineCore/Private/Pipeline/PipelineProcess.cpp, строка 35 · function

```
void UMetaHumanPipelineProcess::Start(const TArray<TSharedPtr<UE::MetaHuman::Pipeline::FNode>> & InNodes,const TArray<UE::MetaHuman::Pipeline::FConnection> & InConnections,const UE::MetaHuman::Pipeline::FPipelineRunParameters & InPipelineRunParameters)
```

AST · строки 35–118

```
39 Записывает в PipelineRunParameters значение InPipelineRunParameters
41 Записывает в bClearMessageQueue значение false
43 Если (Process)
45   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> PipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
47   Вызывает PipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::AlreadyRunning)
48   Вызывает PipelineData->SetErrorMessage("Pipeline already running")
50   Вызывает PipelineRunParameters.GetOnProcessComplete().Broadcast(PipelineData)
52   Завершает вызов без значения
55 Если (InPipelineRunParameters.GetRestrictStartingToGameThread() && !IsInGameThread())
57   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> PipelineData = MakeShared<UE::MetaHuman::Pipeline::FPipelineData>();
59   Вызывает PipelineData->SetExitStatus(UE::MetaHuman::Pipeline::EPipelineExitStatus::NotInGameThread)
60   Вызывает PipelineData->SetErrorMessage("Pipeline must be started from game thread")
62   Вызывает PipelineRunParameters.GetOnProcessComplete().Broadcast(PipelineData)
64   Завершает вызов без значения
67 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameCompleteInternal;
68 Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessCompleteInternal;
70 Вызывает OnFrameCompleteInternal.AddUObject(this, &UMetaHumanPipelineProcess::FrameComplete)
71 Вызывает OnProcessCompleteInternal.AddUObject(this, &UMetaHumanPipelineProcess::ProcessComplete)
73 Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParametersInternal = PipelineRunParameters;
74 Вызывает PipelineRunParametersInternal.SetOnFrameComplete(OnFrameCompleteInternal)
75 Вызывает PipelineRunParametersInternal.SetOnProcessComplete(OnProcessCompleteInternal)
77 Объявляет — ENamedThreads::Type CallingThread;
79 Если (PipelineRunParameters.GetMode() == UE::MetaHuman::Pipeline::EPipelineMode::PushSync || PipelineRunParameters.GetMode() == UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
82   Записывает в CallingThread значение (ENamedThreads::Type)-1
84 Иначе
86   Записывает в CallingThread значение ENamedThreads::GameThread
89 Записывает в Process значение new UE::Geometry::FAsyncTaskExecuterWithAbort<UE::MetaHuman::Pipeline::FPipelineProcess>(InNodes, InConnections, PipelineRunParametersInternal, CallingThread)
90 Записывает в Process->GetTask().TaskWrapper значение Process
92 Объявляет — TOptional<FString> GPU = PipelineRunParameters.GetGpuToUse();
94 Если (GPU.IsSet())
96   Если (GPU.GetValue().IsEmpty())
98     Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "Pipeline using unspecified GPU")
100   Иначе
102     Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "Pipeline using GPU '%ls'", *GPU.GetValue())
106 Если (PipelineRunParameters.GetMode() == UE::MetaHuman::Pipeline::EPipelineMode::PushSync || PipelineRunParameters.GetMode() == UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
109   Вызывает Process->StartSynchronousTask()
111   Операция — delete Process
112   Записывает в Process значение nullptr
114 Иначе
116   Вызывает Process->StartBackgroundTask()
```

