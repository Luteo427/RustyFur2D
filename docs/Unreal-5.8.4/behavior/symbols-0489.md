# Записи 488001–489000

[По модулям](README.md) · [Предыдущий том](symbols-0488.md) · [Следующий том](symbols-0490.md)

<a id="sym-488001"></a>

## RBFSolverBase::getWeightThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 61 · prototype

```
float RBFSolverBase::getWeightThreshold() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488527)

<a id="sym-488002"></a>

## RBFSolverBase::getDistanceMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 62 · prototype

```
RBFDistanceMethod RBFSolverBase::getDistanceMethod() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488528)

<a id="sym-488003"></a>

## RBFSolverBase::getWeightFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 63 · prototype

```
RBFFunctionType RBFSolverBase::getWeightFunction() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488529)

<a id="sym-488004"></a>

## RBFSolverBase::getNormalizeMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 64 · prototype

```
RBFNormalizeMethod RBFSolverBase::getNormalizeMethod() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488530)

<a id="sym-488005"></a>

## RBFSolverBase::getTwistAxis

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 65 · prototype

```
TwistAxis RBFSolverBase::getTwistAxis() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488531)

<a id="sym-488006"></a>

## RBFSolverBase::normalizeAndCutOff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/RBFSolverBase.h, строка 68 · prototype

```
void RBFSolverBase::normalizeAndCutOff(dna::ArrayView<float> outputWeights) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488522)

<a id="sym-488007"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/TDMQuaternionJacobian.h, строка 18 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 18–93

```
23 Объявляет — const T x = q.x;
24 Объявляет — const T y = q.y;
25 Объявляет — const T z = q.z;
26 Объявляет — const T w = q.w;
28 Объявляет — const T x2 = x + x;
29 Объявляет — const T y2 = y + y;
30 Объявляет — const T z2 = z + z;
32 Объявляет — const T xx2 = x * x2;
33 Объявляет — const T yy2 = y * y2;
34 Объявляет — const T zz2 = z * z2;
35 Объявляет — const T xy2 = x * y2;
36 Объявляет — const T xz2 = x * z2;
37 Объявляет — const T yz2 = y * z2;
38 Объявляет — const T wx2 = w * x2;
39 Объявляет — const T wy2 = w * y2;
40 Объявляет — const T wz2 = w * z2;
42 Объявляет — Eigen::Matrix<T, 3, 4> J;
43 Вызывает J.setZero()
45 Объявляет — const T sy = xz2 + wy2;
46 Объявляет — const T threshold = static_cast<T>(0.99999999999);
47 Объявляет — const T s = sy;
48 Объявляет — const T sq = std::sqrt(std::max(T(0), 1 - s * s));
49 Записывает в J(1, 0) значение (2 * z) / sq
50 Записывает в J(1, 1) значение (2 * w) / sq
51 Записывает в J(1, 2) значение (2 * x) / sq
52 Записывает в J(1, 3) значение (2 * y) / sq
54 Если (std::abs(sy) < threshold)
57   Объявляет — const T A = wx2 - yz2;
58   Объявляет — const T B = 1 - (xx2 + yy2);
59   Объявляет — const T denom_r = A * A + B * B;
60   Записывает в J(0, 0) значение (B * 2 * w - A * -4 * x) / denom_r
61   Записывает в J(0, 1) значение (B * -2 * z - A * -4 * y) / denom_r
62   Записывает в J(0, 2) значение (B * -2 * y - A * 0) / denom_r
63   Записывает в J(0, 3) значение (B * 2 * x - A * 0) / denom_r
66   Объявляет — const T C = wz2 - xy2;
67   Объявляет — const T D = 1 - (yy2 + zz2);
68   Объявляет — const T denom_yaw = C * C + D * D;
69   Записывает в J(2, 0) значение (D * -2 * y - C * 0) / denom_yaw
70   Записывает в J(2, 1) значение (D * -2 * x - C * -4 * y) / denom_yaw
71   Записывает в J(2, 2) значение (D * 2 * w - C * -4 * z) / denom_yaw
72   Записывает в J(2, 3) значение (D * 2 * z - C * 0) / denom_yaw
74 Иначе
79   Объявляет — const T A_gimbal = yz2 + wx2;
80   Объявляет — const T B_gimbal = 1 - (xx2 + zz2);
81   Объявляет — const T denom_r_gimbal = A_gimbal * A_gimbal + B_gimbal * B_gimbal;
84   Записывает в J(0, 0) значение (B_gimbal * 2 * w - A_gimbal * -4 * x) / denom_r_gimbal
85   Записывает в J(0, 1) значение (B_gimbal * 2 * z - A_gimbal * 0) / denom_r_gimbal
86   Записывает в J(0, 2) значение (B_gimbal * 2 * y - A_gimbal * -4 * z) / denom_r_gimbal
87   Записывает в J(0, 3) значение (B_gimbal * 2 * x - A_gimbal * 0) / denom_r_gimbal
89   Вызывает J.row(2).setZero()
92 Возвращает J
```

<a id="sym-488008"></a>

## QuaternionNormalizationJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/TDMQuaternionJacobian.h, строка 96 · function

```
Eigen::Matrix<T,4,4> QuaternionNormalizationJacobian(const tdm::quat<T> & quat)
```

AST · строки 96–103

```
98 Объявляет — Eigen::Matrix<T, 4, 1> q { quat.x, quat.y, quat.z, quat.w };
99 Объявляет — T n = q.norm();
100 Объявляет — T n2 = n * n;
101 Объявляет — Eigen::Matrix<T, 4, 4> I = Eigen::Matrix<T, 4, 4>::Identity();
102 Возвращает (I - (q * q.transpose()) / n2) / n
```

<a id="sym-488009"></a>

## EulerXYZToQuaternionJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/TDMQuaternionJacobian.h, строка 106 · function

```
Eigen::Matrix<T,4,3> EulerXYZToQuaternionJacobian(const tdm::rad3<T> & rot)
```

AST · строки 106–148

```
109 Объявляет — tdm::rad3<T> h{ rot * static_cast<T>(0.5) };
112 Объявляет — auto sx = std::sin(h[0].value);
113 Объявляет — auto sy = std::sin(h[1].value);
114 Объявляет — auto sz = std::sin(h[2].value);
115 Объявляет — auto cx = std::cos(h[0].value);
116 Объявляет — auto cy = std::cos(h[1].value);
117 Объявляет — auto cz = std::cos(h[2].value);
120 Объявляет — const T x = sx*cy*cz + cx*sy*sz;
121 Объявляет — const T y = cx*sy*cz - sx*cy*sz;
122 Объявляет — const T z = cx*cy*sz + sx*sy*cz;
123 Объявляет — const T w = cx*cy*cz - sx*sy*sz;
125 Объявляет — Eigen::Matrix<T, 4, 3> J;
127 Объявляет — const T half = static_cast<T>(0.5);
130 Записывает в J(0,0) значение half * ( w)
131 Записывает в J(1,0) значение half * (-z)
132 Записывает в J(2,0) значение half * ( y)
133 Записывает в J(3,0) значение half * (-x)
136 Записывает в J(0,1) значение half * (-sx*sy*cz + cx*cy*sz)
137 Записывает в J(1,1) значение half * ( cx*cy*cz + sx*sy*sz)
138 Записывает в J(2,1) значение half * (-cx*sy*sz + sx*cy*cz)
139 Записывает в J(3,1) значение half * (-cx*sy*cz - sx*cy*sz)
142 Записывает в J(0,2) значение half * ( y)
143 Записывает в J(1,2) значение half * (-x)
144 Записывает в J(2,2) значение half * ( w)
145 Записывает в J(3,2) значение half * (-z)
147 Возвращает J
```

<a id="sym-488010"></a>

## SlerpJacobianAll

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/TDMQuaternionJacobian.h, строка 159 · function

```
SlerpJacobian<T> SlerpJacobianAll(const tdm::quat<T> & q1,const tdm::quat<T> & q2,T t)
```

AST · строки 159–242

```
160 Объявляет — SlerpJacobian<T> J;
161 Объявляет — const T c_raw = dot(q1, q2);
162 Объявляет — T c = c_raw;
163 Объявляет — T sgn = T(1);
164 Объявляет — tdm::quat<T> tmp = q2;
167 Если (c_raw < T(0))
168   Записывает в sgn значение T(-1)
169   Записывает в tmp значение q2
170   Вызывает tmp.negate()
171   Записывает в c значение -c_raw
174 Объявляет — auto asEigen = [](const tdm::quat<T> q){ Eigen::Matrix<T,4,1> v; v << q.x,q.y,q.z,q.w; return v; };
180 Объявляет — const T one = T(1);
181 Объявляет — const T eps = std::numeric_limits<T>::epsilon();
182 Объявляет — const T thresh = one - eps;
185 Если (c > thresh)
186   Объявляет — const T t1 = one - t;
187   Объявляет — const T t2 = t;
190   Записывает в J.q значение q1 * t1 + tmp * t2
193   Записывает в J.dqdq1 значение Eigen::Matrix<T,4,4>::Identity() * t1
194   Записывает в J.dqdq2 значение Eigen::Matrix<T,4,4>::Identity() * (sgn * t2)
195   Записывает в J.dqdt значение asEigen((-q1) + tmp)
197   Возвращает J
201 Объявляет — const T theta = std::acos(c);
202 Объявляет — const T S = std::sin(theta);
203 Объявляет — const T rs = one / S;
204 Объявляет — const T ct = std::cos(theta);
206 Объявляет — const T a = one - t;
207 Объявляет — const T b = t;
209 Объявляет — const T A = std::sin(a * theta);
210 Объявляет — const T B = std::sin(b * theta);
212 Объявляет — const T t1 = A * rs;
213 Объявляет — const T t2 = B * rs;
216 Записывает в J.q значение q1 * t1 + tmp * t2
219 Объявляет — const T dt1_dt = -(theta * std::cos(a * theta)) * rs;
220 Объявляет — const T dt2_dt = (theta * std::cos(b * theta)) * rs;
221 Записывает в J.dqdt значение asEigen(q1 * dt1_dt + tmp * dt2_dt)
224 Объявляет — const T dt1_dtheta = (a * std::cos(a * theta)) * rs - A * ct * (rs * rs);
225 Объявляет — const T dt2_dtheta = (b * std::cos(b * theta)) * rs - B * ct * (rs * rs);
228 Объявляет — const T dtheta_dc = -rs;
229 Объявляет — Eigen::Matrix<T,4,1> dtheta_dq1 = (dtheta_dc * sgn) * asEigen(q2);
230 Объявляет — Eigen::Matrix<T,4,1> dtheta_dq2 = (dtheta_dc * sgn) * asEigen(q1);
233 Записывает в J.dqdq1 значение Eigen::Matrix<T,4,4>::Identity() * t1 + (asEigen(q1) * (dtheta_dq1.transpose())) * dt1_dtheta + (asEigen(tmp) * (dtheta_dq1.transpose())) * dt2_dtheta
237 Записывает в J.dqdq2 значение Eigen::Matrix<T,4,4>::Identity() * (sgn * t2) + (asEigen(q1) * (dtheta_dq2.transpose())) * dt1_dtheta + (asEigen(tmp) * (dtheta_dq2.transpose())) * dt2_dtheta
241 Возвращает J
```

<a id="sym-488011"></a>

## SlerpJacobianAll::__anond5238d3a0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/rbfs/TDMQuaternionJacobian.h, строка 174 · function

```
SlerpJacobianAll::__anond5238d3a0102(const tdm::quat<T> q)
```

Лямбда AST · строки 174–178

```
174 Захват лямбды — []
175 Объявляет — Eigen::Matrix<T,4,1> v;
176 Операция — v << q.x,q.y,q.z,q.w
177 Возвращает v
```

<a id="sym-488012"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/DirectoryMeshReader.h, строка 11 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0489.md#sym-488532)

<a id="sym-488013"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/DirectoryMeshReader.h, строка 19 · prototype

```
Mesh<T> ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

[Разбор связанной реализации](symbols-0489.md#sym-488535)

Комментарий исходника

```
! meshId used only when loading DNA files (0 - head, 1 - teeth, 3 - left eye, 4 - right eye)
```

<a id="sym-488014"></a>

## GetObjsOrDNAsFromDirectory

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/DirectoryMeshReader.h, строка 21 · prototype

```
std::vector<std::string> GetObjsOrDNAsFromDirectory(const std::string & dir,bool objOnly=false)
```

[Разбор связанной реализации](symbols-0489.md#sym-488538)

<a id="sym-488015"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/JointRigSerialization.h, строка 12 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 12–125

```
39 Вызывает CARBON_PRECONDITION(j.IsObject(), "json object needs to be a dictionary")
40 Вызывает CARBON_PRECONDITION(j.Contains("joints"), "json objects needs to contain a \"joints\" key")
41 Вызывает CARBON_PRECONDITION(j["joints"].IsObject(), "json value at key \"joints\" needs to be a dictionary")
43 Операция — using T = typename JointHelper<AffineType>::SCALAR;
44 Операция — using Joint = TITAN_NAMESPACE::Joint<AffineType>;
45 Операция — using JointPtr = std::shared_ptr<Joint>;
47 Объявляет — std::map<std::string, JointPtr> joints;
50 Объявляет — const JsonElement& jointsDict = j["joints"];
51 Перебор — for (const auto& [jointName, _] : jointsDict.Map())
53   Записывает в joints[jointName] значение std::make_shared<Joint>(jointName)
57 Объявляет — int numRootJoints = 0;
58 Перебор — for (const auto& [jointName, jointDict] : jointsDict.Map())
60   Вызывает CARBON_PRECONDITION(jointDict.Contains("world"), "joints dictionary needs to contain a \"world\" key")
61   Вызывает CARBON_PRECONDITION(jointDict.Contains("local"), "joints dictionary needs to contain a \"local\" key")
62   Вызывает CARBON_PRECONDITION(jointDict.Contains("influence"), "joints dictionary needs to contain a \"influence\" key")
64   Объявляет — std::shared_ptr<Joint> joint = joints[jointName];
65   Вызывает joint->SetLocalMatrix(Affine<T, 3, 3>(io::FromJson<Eigen::Matrix<T, 4, 4>>(jointDict["local"])))
66   Вызывает joint->SetBindMatrix(Affine<T, 3, 3>(io::FromJson<Eigen::Matrix<T, 4, 4>>(jointDict["world"])))
68   Если (jointDict.Contains("parent"))
70     Объявляет — const std::string& parentName = jointDict["parent"].String();
71     Если (joints.find(parentName) == joints.end())
73       Вызывает CARBON_CRITICAL("joint {} has parent {}, but the parent is not part of the dictionary", jointName, parentName)
75     Вызывает joints[parentName]->AddChild(joint.get())
77   Иначе
80     Операция — numRootJoints++
81     Если (!joint->LocalMatrix().Matrix().isApprox(joint->WorldMatrix().Matrix(), T(1e-6)))
83       Вызывает CARBON_CRITICAL("we only support root joints that have a consistent Local and World matrix")
88 Если (numRootJoints != 1)
90   Вызывает CARBON_CRITICAL("there is more than one root joint in the rig")
94 Вызывает jointRig.Clear()
95 Перебор — for (const auto& nameJointPtrPair : joints)
97   Вызывает jointRig.AddJoint(nameJointPtrPair.second)
100 Объявляет — Timer timer;
102 Объявляет — std::map<std::string, std::map<std::string, InfluenceWeights<T>>> allJointInfluences;
103 Перебор — for (const auto& [jointName, jointDict] : jointsDict.Map())
105   Объявляет — const JsonElement& influencesDict = jointDict["influence"];
106   Вызывает CARBON_PRECONDITION(influencesDict.IsObject(), "influence json object needs to be a dictionary")
107   Перебор — for (const auto& [geometryName, influenceDict] : influencesDict.Map())
109     Вызывает CARBON_PRECONDITION(influenceDict.Contains("vertex indices"), "influence dictionary needs to contain a \"vertex indices\" key")
110     Вызывает CARBON_PRECONDITION(influenceDict.Contains("vertex weights"), "influence dictionary needs to contain a \"vertex weights\" key")
111     Объявляет — const Eigen::VectorX<T> weights = io::FromJson<Eigen::VectorX<T>>(influenceDict["vertex weights"]);
112     Объявляет — const Eigen::VectorX<int> indices = io::FromJson<Eigen::VectorX<int>>(influenceDict["vertex indices"]);
113     Записывает в allJointInfluences[geometryName][jointName] значение { indices, weights }
118 Перебор — for (auto&& [geometryName, jointInfluences] : allJointInfluences)
120   Вызывает jointRig.AddInfluenceWeights(geometryName, jointInfluences)
124 Вызывает jointRig.CheckValidity()
```

<a id="sym-488016"></a>

## JointRigStateFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/JointRigSerialization.h, строка 139 · function

```
void JointRigStateFromJson(const JsonElement & j,JointRig<AffineType> & jointRig)
```

AST · строки 139–152

```
141 Объявляет — const JsonElement& jointsDict = j["joints"];
143 Операция — using T = typename JointHelper<AffineType>::SCALAR;
144 Объявляет — std::map<std::string, Affine<T, 3, 3>> rigState;
146 Перебор — for (const auto& [jointName, jointDict] : jointsDict.Map())
148   Записывает в rigState[jointName] значение Affine<T, 3, 3>(io::FromJson<Eigen::Matrix<T, 4, 4>>(jointDict["local"]))
151 Вызывает jointRig.SetState(rigState)
```

<a id="sym-488017"></a>

## JointRigStateToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/include/rig/serialization/JointRigSerialization.h, строка 159 · function

```
JsonElement JointRigStateToJson(const JointRig<AffineType> & jointRig)
```

AST · строки 159–174

```
161 Операция — using T = typename JointHelper<AffineType>::SCALAR;
162 Объявляет — std::map<std::string, Affine<T, 3, 3>> rigState = jointRig.GetState();
164 Объявляет — JsonElement states(JsonElement::JsonType::Object);
165 Перебор — for (auto&& [jointName, aff] : rigState)
167   Объявляет — JsonElement state(JsonElement::JsonType::Object);
168   Вызывает state.Insert("local", ToJson(aff))
169   Вызывает states.Insert(jointName, std::move(state))
171 Объявляет — JsonElement out(JsonElement::JsonType::Object);
172 Вызывает out.Insert("joints", std::move(states))
173 Возвращает out
```

<a id="sym-488018"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BarycentricCoordinatesForOddLods.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–53

```
13 Вызывает m_barycentricCoordinatesForOddLods.clear()
15 Объявляет — int prevHeadMeshIndex = -1;
16 Цикл — for (int lod = 0; lod < headRigGeometry.NumLODs(); ++lod)
18   Объявляет — const int headMeshIndex = headRigGeometry.HeadMeshIndex(lod);
20   Если (lod % 2 == 1)
23     Объявляет — Mesh<T> prevMesh = headRigGeometry.GetMesh(prevHeadMeshIndex);
24     Вызывает prevMesh.Triangulate()
25     Объявляет — AABBTree<T> aabbTree(prevMesh.Vertices().transpose(), prevMesh.Triangles().transpose());
27     Объявляет — std::vector<std::pair<bool, BarycentricCoordinates<T>>> curBarycentricCoords(headRigGeometry.GetMesh(headMeshIndex).NumVertices(), std::make_pair(false, BarycentricCoordinates<T>()));
29     Цикл — for (int vID = 0; vID < headRigGeometry.GetMesh(headMeshIndex).Vertices().cols(); ++vID)
31       Объявляет — auto [tID, bcWeights, dist] = aabbTree.getClosestPoint(headRigGeometry.GetMesh(headMeshIndex).Vertices().col(vID).transpose(), std::numeric_limits<float>::infinity());
33       Если (tID != -1)
35         Объявляет — BarycentricCoordinates<T> bc(prevMesh.Triangles().col(tID), bcWeights.transpose());
38         Объявляет — auto weights = bc.Weights();
39         Цикл — for (size_t i = 0; i < 3; ++i)
41           Записывает в weights[i] значение std::clamp(weights[i], T(0.0), T(1.0))
43         Записывает в bc значение BarycentricCoordinates<T>(bc.Indices(), weights)
44         Записывает в curBarycentricCoords[size_t(vID)] значение std::make_pair(true, bc)
48     Записывает в m_barycentricCoordinatesForOddLods[lod] значение curBarycentricCoords
51   Записывает в prevHeadMeshIndex значение headMeshIndex
```

<a id="sym-488019"></a>

## BarycentricCoordinatesForOddLods::IsValidForRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BarycentricCoordinatesForOddLods.cpp, строка 56 · function

```
bool BarycentricCoordinatesForOddLods::IsValidForRig(const RigGeometry<T> & faceRigGeometry) const
```

AST · строки 56–98

```
58 Объявляет — int prevHeadMeshIndex = -1;
60 Цикл — for (int lod = 0; lod < faceRigGeometry.NumLODs(); ++lod)
62   Объявляет — const int headMeshIndex = faceRigGeometry.HeadMeshIndex(lod);
63   Если (lod % 2 == 1)
65     Объявляет — const Mesh<T>& prevMesh = faceRigGeometry.GetMesh(prevHeadMeshIndex);
67     Если (m_barycentricCoordinatesForOddLods.find(lod) == m_barycentricCoordinatesForOddLods.end())
69       Возвращает false
72     Объявляет — const auto& curBcs = m_barycentricCoordinatesForOddLods.at(lod);
73     Если (int(curBcs.size()) != faceRigGeometry.GetMesh(headMeshIndex).NumVertices())
75       Возвращает false
79     Цикл — for (size_t v = 0; v < curBcs.size(); v++)
81       Если (curBcs[v].first)
83         Цикл — for (size_t i = 0; i < 3; ++i)
85           Если (curBcs[v].second.Index(int(i)) < 0 || curBcs[v].second.Index(int(i)) > prevMesh.NumVertices())
87             Возвращает false
94   Записывает в prevHeadMeshIndex значение headMeshIndex
97 Возвращает true
```

<a id="sym-488020"></a>

## BarycentricCoordinatesForOddLods::ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BarycentricCoordinatesForOddLods.cpp, строка 101 · function

```
bool BarycentricCoordinatesForOddLods::ReadJson(const JsonElement & json)
```

AST · строки 101–197

```
103 Объявляет — const auto& barycentricCoordinatesForOddLods = json.Object();
105 Вызывает m_barycentricCoordinatesForOddLods.clear()
107 Перебор — for (const auto& lodBcsJson : barycentricCoordinatesForOddLods)
109   Объявляет — std::vector<std::pair<bool, BarycentricCoordinates<T>>> curLodBcs;
110   Объявляет — int lod;
111   Защищённый блок — try
113     Записывает в lod значение std::stoi(lodBcsJson.first)
115     Обработчик исключения — catch (std::exception &)
117       Вызывает LOG_ERROR("Failed to parse lod {} as an int", lodBcsJson.first)
118       Возвращает false
120   Если (lodBcsJson.second.IsArray())
122     Цикл — for (size_t i = 0; i < lodBcsJson.second.Array().size(); ++i)
124       Если (lodBcsJson.second.Array()[i].IsObject())
126         Объявляет — std::pair<bool, BarycentricCoordinates<T>> curBcsPair;
128         Если (lodBcsJson.second.Array()[i].Contains("valid"))
130           Записывает в curBcsPair.first значение lodBcsJson.second.Array()[i]["valid"].Boolean()
132         Иначе
134           Вызывает LOG_ERROR("No 'valid' field found for barycentric coord {}, lod {}", i, lod)
135           Возвращает false
138         Объявляет — Eigen::Vector<int, -1> indices;
139         Объявляет — Eigen::Vector<T, -1> weights;
140         Если (lodBcsJson.second.Array()[i].Contains("bcs") && lodBcsJson.second.Array()[i]["bcs"].IsObject())
142           Если (lodBcsJson.second.Array()[i]["bcs"].Contains("indices") && lodBcsJson.second.Array()[i]["bcs"]["indices"].IsArray())
144             Объявляет — const std::vector<int> indicesVec = lodBcsJson.second.Array()[i]["bcs"]["indices"].Get<std::vector<int>>();
145             Вызывает indices.resize(int(indicesVec.size()))
146             Цикл — for (int j = 0; j < indices.size(); ++j)
148               Записывает в indices(j) значение indicesVec[size_t(j)]
151           Иначе
153             Вызывает LOG_ERROR("No 'indices' field found for barycentric coord {}, lod {}", i, lod)
154             Возвращает false
157           Если (lodBcsJson.second.Array()[i]["bcs"].Contains("weights") && lodBcsJson.second.Array()[i]["bcs"]["weights"].IsArray())
159             Объявляет — const std::vector<T> weightsVec = lodBcsJson.second.Array()[i]["bcs"]["weights"].Get<std::vector<T>>();
160             Вызывает weights.resize(int(weightsVec.size()))
161             Цикл — for (int j = 0; j < weights.size(); ++j)
163               Записывает в weights(j) значение weightsVec[size_t(j)]
166           Иначе
168             Вызывает LOG_ERROR("No 'weights' field found for barycentric coord {}, lod {}", i, lod)
169             Возвращает false
172         Иначе
174           Вызывает LOG_ERROR("No 'bcs' field found for barycentric coord {}, lod {}", i, lod)
175           Возвращает false
177         Объявляет — BarycentricCoordinates<T> curBcs(indices, weights);
178         Записывает в curBcsPair.second значение curBcs
179         Вызывает curLodBcs.push_back(curBcsPair)
181       Иначе
183         Вызывает LOG_ERROR("Element {} of barycentric coords for lod {} is not an object", i, lod)
184         Возвращает false
188   Иначе
190     Вызывает LOG_ERROR("Failure parsing BarycentricCoordinatesForOddLods for lod {}", lodBcsJson.first)
191     Возвращает false
193   Записывает в m_barycentricCoordinatesForOddLods[lod] значение curLodBcs
196 Возвращает true
```

<a id="sym-488021"></a>

## BarycentricCoordinatesForOddLods::WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BarycentricCoordinatesForOddLods.cpp, строка 200 · function

```
void BarycentricCoordinatesForOddLods::WriteJson(JsonElement & json) const
```

AST · строки 200–224

```
202 Объявляет — JsonElement barycentricCoordinatesForOddLodsJson(JsonElement::JsonType::Object);
204 Перебор — for (const auto& lodBarycentricCoordinates : m_barycentricCoordinatesForOddLods)
206   Объявляет — JsonElement curLodBarycentricCoordinates(JsonElement::JsonType::Array);
207   Цикл — for (size_t i = 0; i < lodBarycentricCoordinates.second.size(); ++i)
209     Объявляет — JsonElement curBcsPair(JsonElement::JsonType::Object);
210     Объявляет — JsonElement curBcs(JsonElement::JsonType::Object);
211     Объявляет — const std::vector<int> indices(lodBarycentricCoordinates.second[i].second.Indices().data(), lodBarycentricCoordinates.second[i].second.Indices().data() + lodBarycentricCoordinates.second[i].second.Indices().size());
212     Объявляет — const std::vector<T> weights(lodBarycentricCoordinates.second[i].second.Weights().data(), lodBarycentricCoordinates.second[i].second.Weights().data() + lodBarycentricCoordinates.second[i].second.Weights().size());
213     Вызывает curBcs.Insert("indices", JsonElement(indices))
214     Вызывает curBcs.Insert("weights", JsonElement(weights))
215     Вызывает curBcsPair.Insert("valid", JsonElement(lodBarycentricCoordinates.second[i].first))
216     Вызывает curBcsPair.Insert("bcs", std::move(curBcs))
217     Вызывает curLodBarycentricCoordinates.Append(std::move(curBcsPair))
220   Вызывает barycentricCoordinatesForOddLodsJson.Insert(std::to_string(lodBarycentricCoordinates.first), std::move(curLodBarycentricCoordinates))
223 Вызывает json.Insert("barycentric_coordinates_for_odd_lods", std::move(barycentricCoordinatesForOddLodsJson))
```

<a id="sym-488022"></a>

## BarycentricCoordinatesForOddLods::GetBarycentricCoordinatesForOddLods

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BarycentricCoordinatesForOddLods.cpp, строка 228 · function

```
const std::map<int,std::vector<std::pair<bool,BarycentricCoordinates<T>>>> & BarycentricCoordinatesForOddLods::GetBarycentricCoordinatesForOddLods() const
```

Границы Ctags · строки 228–231

```
230 Возвращает m_barycentricCoordinatesForOddLods
```

<a id="sym-488023"></a>

## CalculateMean

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 23 · function

```
Eigen::Vector3f CalculateMean(const std::vector<int> & vIDs,const Eigen::Matrix<float,3,-1> & meshVertices)
```

AST · строки 23–27

```
25 Объявляет — Eigen::Matrix<float, 3, -1> selectedCols = meshVertices(Eigen::all, vIDs);
26 Возвращает selectedCols.rowwise().mean()
```

<a id="sym-488024"></a>

## LineInterpolation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 29 · function

```
Eigen::Vector3f LineInterpolation(const Eigen::Vector3f & v1,const Eigen::Vector3f & v2,float distToV1)
```

AST · строки 29–29

```
29 Возвращает v1 + distToV1 * (v2 - v1)
```

<a id="sym-488025"></a>

## TriangleBasedCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 31 · function

```
Eigen::Vector3f TriangleBasedCalculation(const Eigen::Vector3f & A,const Eigen::Vector3f & B,float angleDegrees,CalculationPlane calcPlane)
```

AST · строки 31–80

```
33 Объявляет — Eigen::Vector2f A2D, B2D;
35 Выбор ветви — switch (calcPlane)
37   Ветка CalculationPlane::YZ
38     Записывает в A2D значение Eigen::Vector2f(A.y(), A.z())
39     Записывает в B2D значение Eigen::Vector2f(B.y(), B.z())
40     Выходит из ближайшего цикла или switch — break;
41   Ветка CalculationPlane::XZ
42     Записывает в A2D значение Eigen::Vector2f(A.x(), A.z())
43     Записывает в B2D значение Eigen::Vector2f(B.x(), B.z())
44     Выходит из ближайшего цикла или switch — break;
45   Ветка CalculationPlane::NONE
46     Вызывает CARBON_CRITICAL("calcPlane input is NONE.")
47   Ветка default
48     Вызывает CARBON_CRITICAL("Invalid calcPlane input.")
51 Объявляет — Eigen::Vector2f M2D = (A2D + B2D) / 2.0f;
53 Объявляет — Eigen::Vector2f baseVector = B2D - A2D;
55 Объявляет — Eigen::Vector2f normal(-baseVector.y(), baseVector.x());
56 Объявляет — Eigen::Vector2f normalizedNormal = normal.normalized();
58 Объявляет — float baseLength = baseVector.norm();
60 Объявляет — float angleRadians = angleDegrees * (float)CARBON_PI / 180.0f;
62 Объявляет — float height = (baseLength / 2.0f) / std::tan(angleRadians / 2.0f);
64 Объявляет — Eigen::Vector2f C2D = M2D + height * normalizedNormal;
66 Объявляет — Eigen::Vector3f C = Eigen::Vector3f::Zero();
67 Выбор ветви — switch (calcPlane)
69   Ветка YZ
70     Записывает в C значение Eigen::Vector3f(0.0f, C2D.x(), C2D.y())
71     Выходит из ближайшего цикла или switch — break;
72   Ветка XZ
73     Записывает в C значение Eigen::Vector3f(C2D.x(), 0.0f, C2D.y())
74     Выходит из ближайшего цикла или switch — break;
75   Ветка CalculationPlane::NONE
76     Вызывает CARBON_CRITICAL("calcPlane input is NONE.")
79 Возвращает C
```

<a id="sym-488026"></a>

## BindPoseJointsCalculation::BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 101 · function

```
BindPoseJointsCalculation::BindPoseJointsCalculation()
```

AST · строки 101–101

```
101 Инициализирует — : m(new Private)
101 Пустое тело функции.
```

<a id="sym-488027"></a>

## BindPoseJointsCalculation::~BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 102 · prototype

```
BindPoseJointsCalculation::~BindPoseJointsCalculation()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488028"></a>

## BindPoseJointsCalculation::BindPoseJointsCalculation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 103 · prototype

```
BindPoseJointsCalculation::BindPoseJointsCalculation(BindPoseJointsCalculation && other)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488029"></a>

## BindPoseJointsCalculation::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 104 · prototype

```
BindPoseJointsCalculation & BindPoseJointsCalculation::operator =(BindPoseJointsCalculation && other)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488030"></a>

## BindPoseJointsCalculation::LoadVolumetricJointsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 106 · function

```
bool BindPoseJointsCalculation::LoadVolumetricJointsJson(const JsonElement & json)
```

AST · строки 106–213

```
108 Вызывает m->jointsToCalculate.clear()
110 Если (json.Contains("joint_correspondence"))
112   Перебор — for (const auto& jointData : json["joint_correspondence"].Array())
114     Объявляет — VolumetricJointTraits volJointData;
115     Если (jointData.Contains("joint_name"))
117       Записывает в volJointData.jointName значение jointData["joint_name"].String()
119     Иначе
121       Вызывает LOG_ERROR("every input must have joint name.")
122       Возвращает false
125     Если (jointData.Contains("mesh_name"))
127       Записывает в volJointData.meshName значение jointData["mesh_name"].String()
129     Иначе
131       Вызывает LOG_ERROR("every input must have mesh name.")
132       Возвращает false
135     Если (jointData.Contains("start_vID"))
137       Записывает в volJointData.start_vID значение jointData["start_vID"].Get<int>()
140     Если (jointData.Contains("calc_type"))
142       Объявляет — const std::string calcTypeString = jointData["calc_type"].String();
143       Если (calcTypeString == "triangle")
145         Записывает в volJointData.calcType значение CalculationType::Triangle
147       Иначе
147         Если (calcTypeString == "line")
149           Записывает в volJointData.calcType значение CalculationType::Line
151         Иначе
151           Если (calcTypeString == "mean")
153             Записывает в volJointData.calcType значение CalculationType::Mean
155           Иначе
157             Вызывает LOG_ERROR("calc_type not supported")
158             Возвращает false
161     Иначе
163       Вызывает LOG_ERROR("every input must have calculation type.")
166     Если (jointData.Contains("plane"))
168       Объявляет — const std::string planeString = jointData["plane"].String();
169       Если (planeString == "YZ")
171         Записывает в volJointData.calcPlane значение CalculationPlane::YZ
173       Иначе
173         Если (planeString == "XZ")
175           Записывает в volJointData.calcPlane значение CalculationPlane::XZ
177         Иначе
179           Вызывает LOG_ERROR("calc_type not supported")
180           Возвращает false
184     Если (jointData.Contains("vIDs"))
186       Объявляет — const auto vIDs = jointData["vIDs"].Get<std::vector<int>>();
187       Записывает в volJointData.vIDs значение vIDs
190     Если (jointData.Contains("remaining_coord_string"))
192       Записывает в volJointData.remainingCoord.first значение jointData["remaining_coord_string"].String()
195     Если (jointData.Contains("remaining_coord_array"))
197       Записывает в volJointData.remainingCoord.second значение jointData["remaining_coord_array"].Get<std::vector<int>>()
200     Если (jointData.Contains("angle"))
202       Записывает в volJointData.angle значение jointData["angle"].Get<float>()
204     Если (jointData.Contains("distance"))
206       Записывает в volJointData.distance значение jointData["distance"].Get<float>()
208     Вызывает m->jointsToCalculate.push_back(volJointData)
212 Возвращает true
```

<a id="sym-488031"></a>

## BindPoseJointsCalculation::LoadVolumetricConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 215 · function

```
bool BindPoseJointsCalculation::LoadVolumetricConfig(const std::string & filepath)
```

AST · строки 215–227

```
217 Объявляет — const bool isValidFile = std::filesystem::exists(filepath);
218 Объявляет — std::string jsonString;
219 Если (!isValidFile)
221   Возвращает false
223 Записывает в jsonString значение TITAN_NAMESPACE::ReadFile(filepath)
224 Объявляет — const TITAN_NAMESPACE::JsonElement json = TITAN_NAMESPACE::ReadJson(jsonString);
226 Возвращает LoadVolumetricJointsJson(json)
```

<a id="sym-488032"></a>

## BindPoseJointsCalculation::LoadSurfaceConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 229 · function

```
bool BindPoseJointsCalculation::LoadSurfaceConfig(const std::string & filepath)
```

AST · строки 229–241

```
231 Если (std::filesystem::exists(filepath))
233   Объявляет — const TITAN_NAMESPACE::JsonElement json = TITAN_NAMESPACE::ReadJson(TITAN_NAMESPACE::ReadFile(filepath));
234   Возвращает LoadSurfaceJointsMapFromJson(json)
236 Иначе
238   Вызывает LOG_ERROR("File {} does not exist.", filepath)
239   Возвращает false
```

<a id="sym-488033"></a>

## BindPoseJointsCalculation::LoadSurfaceJointsMapFromJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 243 · function

```
bool BindPoseJointsCalculation::LoadSurfaceJointsMapFromJson(const JsonElement & json)
```

AST · строки 243–258

```
245 Вызывает m->surfaceJointsMapping.clear()
247 Если (json.Contains("joint_correspondence"))
249   Перебор — for (const auto& element : json["joint_correspondence"].Array())
251     Объявляет — const std::string jointName = element["joint_name"].String();
252     Объявляет — const int vID = element["vID"].Get<int>();
253     Записывает в m->surfaceJointsMapping[jointName] значение vID
257 Возвращает true
```

<a id="sym-488034"></a>

## BindPoseJointsCalculation::Load

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 260 · function

```
bool BindPoseJointsCalculation::Load(const std::string & surfaceFilepath,const std::string & volumetricFilepath)
```

AST · строки 260–267

```
262 Объявляет — bool success = true;
263 Обновляет success операцией &= с LoadSurfaceConfig(surfaceFilepath)
264 Обновляет success операцией &= с LoadVolumetricConfig(volumetricFilepath)
266 Возвращает success
```

<a id="sym-488035"></a>

## BindPoseJointsCalculation::VolumetricDataLoaded

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 269 · function

```
bool BindPoseJointsCalculation::VolumetricDataLoaded() const
```

AST · строки 269–272

```
271 Возвращает !m->jointsToCalculate.empty()
```

<a id="sym-488036"></a>

## BindPoseJointsCalculation::SurfaceDataLoaded

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 274 · function

```
bool BindPoseJointsCalculation::SurfaceDataLoaded() const
```

AST · строки 274–277

```
276 Возвращает !m->surfaceJointsMapping.empty()
```

<a id="sym-488037"></a>

## BindPoseJointsCalculation::SurfaceJointsList

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 279 · function

```
std::vector<std::string> BindPoseJointsCalculation::SurfaceJointsList() const
```

AST · строки 279–288

```
281 Объявляет — std::vector<std::string> output;
283 Перебор — for (const auto& [jointName, id] : m->surfaceJointsMapping)
285   Вызывает output.push_back(jointName)
287 Возвращает output
```

<a id="sym-488038"></a>

## BindPoseJointsCalculation::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 290 · function

```
void BindPoseJointsCalculation::Update(Eigen::Matrix<float,3,-1> & vertices,const int jointOffset,const std::map<std::string,std::pair<int,int>> & meshMapping,const std::map<std::string,int> & jointNameToId) const
```

AST · строки 290–297

```
295 Вызывает UpdateSurface(vertices, jointOffset, jointNameToId)
296 Вызывает UpdateVolumetric(vertices, meshMapping, jointNameToId)
```

<a id="sym-488039"></a>

## BindPoseJointsCalculation::UpdateSurface

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 299 · function

```
void BindPoseJointsCalculation::UpdateSurface(Eigen::Matrix<float,3,-1> & vertices,const int jointOffset,const std::map<std::string,int> & jointNameToId) const
```

AST · строки 299–306

```
302 Перебор — for (const auto& [jName, vID] : m->surfaceJointsMapping)
304   Записывает в vertices.col(jointNameToId.at(jName)) значение vertices.col(jointOffset + vID)
```

<a id="sym-488040"></a>

## BindPoseJointsCalculation::UpdateVolumetric

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 308 · function

```
void BindPoseJointsCalculation::UpdateVolumetric(Eigen::Matrix<float,3,-1> & vertices,const std::map<std::string,std::pair<int,int>> & meshMapping,const std::map<std::string,int> & jointNameToId) const
```

AST · строки 308–435

```
312 Объявляет — auto calculateRemainingCoord = [&](const VolumetricJointTraits& jointToCalculate, Eigen::Vector3f& result) { if (jointToCalculate.calcPlane != CalculationPlane::NONE) { const auto [coordString, coordVec] = jointToCalculate.remainingCoord; if (!coordString.empty()) { int jntId = jointNameToId.at(coordString); Eigen::Vector3f coordinates = vertices.col(jntId); if (jointToCalculate.calcPlane == CalculationPlane::XZ) { result.y() = coordinates.y(); } else if (jointToCalculate.calcPlane == CalculationPlane::YZ) { result.x() = coordinates.x(); } else { LOG_ERROR("caclulation plane does not exist"); } } else if (!coordVec.empty()) { Eigen::Vector3f coordinates = Eigen::Vector3f::Zero(); const auto& [meshBegin, meshEnd] = meshMapping.at(jointToCalculate.meshName); const auto meshVertices = vertices(Eigen::all, Eigen::seqN(meshBegin, meshEnd - meshBegin)); if (coordVec.size() > 2) { coordinates = CalculateMean(coordVec, meshVertices); } else if (coordVec.size() == 2) { const auto v1 = meshVertices.col(coordVec[0]); const auto v2 = meshVertices.col(coordVec[1]); coordinates = LineInterpolation(v1, v2, jointToCalculate.distance); } else if (coordVec.size() == 1) { coordinates = meshVertices.col(coordVec[0]); } else { LOG_ERROR("Coord vec size not supported."); } if (jointToCalculate.calcPlane == CalculationPlane::XZ) { result.y() = coordinates.y(); } else if (jointToCalculate.calcPlane == CalculationPlane::YZ) { result.x() = coordinates.x(); } else { LOG_ERROR("caclulation plane does not exist"); } } } };
376 Перебор — for (const auto& jointToCalculate : m->jointsToCalculate)
378   Объявляет — const auto& [meshBegin, meshEnd] = meshMapping.at(jointToCalculate.meshName);
379   Объявляет — const auto meshVertices = vertices(Eigen::all, Eigen::seqN(meshBegin, meshEnd - meshBegin));
380   Если (jointToCalculate.calcType == CalculationType::Mean)
382     Объявляет — auto result = CalculateMean(jointToCalculate.vIDs, meshVertices);
383     Вызывает calculateRemainingCoord(jointToCalculate, result)
385     Объявляет — int jointId = jointNameToId.at(jointToCalculate.jointName);
386     Записывает в vertices.col(jointId) значение result
388   Иначе
388     Если (jointToCalculate.calcType == CalculationType::Line)
390       Если ((jointToCalculate.vIDs.size() != 2) && (jointToCalculate.start_vID < 0))
392         Вызывает CARBON_CRITICAL("Calc type is Line but input contains more than 2 vIDs.")
395       Если (jointToCalculate.distance < 0)
397         Вызывает CARBON_CRITICAL("Calc type is Line but distance is not set.")
400       Объявляет — Eigen::Vector3f result;
401       Если (jointToCalculate.start_vID >= 0)
403         Объявляет — auto vIDs = jointToCalculate.vIDs;
404         Вызывает vIDs.erase(vIDs.begin())
405         Объявляет — const Eigen::Vector3f v1 = meshVertices.col(jointToCalculate.vIDs[0]);
407         Объявляет — const Eigen::Vector3f v2 = CalculateMean(vIDs, meshVertices);
408         Записывает в result значение LineInterpolation(v1, v2, jointToCalculate.distance)
410       Иначе
412         Объявляет — const Eigen::Vector3f v1 = meshVertices.col(jointToCalculate.vIDs[0]);
413         Объявляет — const Eigen::Vector3f v2 = meshVertices.col(jointToCalculate.vIDs[1]);
415         Записывает в result значение LineInterpolation(v1, v2, jointToCalculate.distance)
418       Объявляет — int jointId = jointNameToId.at(jointToCalculate.jointName);
419       Записывает в vertices.col(jointId) значение result
421     Иначе
421       Если (jointToCalculate.calcType == CalculationType::Triangle)
423         Объявляет — const Eigen::Vector3f v1 = meshVertices.col(jointToCalculate.vIDs[0]);
424         Объявляет — const Eigen::Vector3f v2 = meshVertices.col(jointToCalculate.vIDs[1]);
425         Объявляет — auto result = TriangleBasedCalculation(v1, v2, jointToCalculate.angle, jointToCalculate.calcPlane);
426         Вызывает calculateRemainingCoord(jointToCalculate, result)
427         Объявляет — int jointId = jointNameToId.at(jointToCalculate.jointName);
428         Записывает в vertices.col(jointId) значение result
430       Иначе
432         Вызывает CARBON_CRITICAL("Calculation type not supported.")
```

<a id="sym-488041"></a>

## BindPoseJointsCalculation::UpdateVolumetric::__anonc24589640102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BindPoseJointsCalculation.cpp, строка 313 · function

```
BindPoseJointsCalculation::UpdateVolumetric::__anonc24589640102(const VolumetricJointTraits& jointToCalculate, Eigen::Vector3f& result)
```

Лямбда AST · строки 313–374

```
312 Захват лямбды — [&]
314 Если (jointToCalculate.calcPlane != CalculationPlane::NONE)
316   Объявляет — const auto [coordString, coordVec] = jointToCalculate.remainingCoord;
317   Если (!coordString.empty())
319     Объявляет — int jntId = jointNameToId.at(coordString);
320     Объявляет — Eigen::Vector3f coordinates = vertices.col(jntId);
322     Если (jointToCalculate.calcPlane == CalculationPlane::XZ)
324       Записывает в result.y() значение coordinates.y()
326     Иначе
326       Если (jointToCalculate.calcPlane == CalculationPlane::YZ)
328         Записывает в result.x() значение coordinates.x()
330       Иначе
332         Вызывает LOG_ERROR("caclulation plane does not exist")
335   Иначе
335     Если (!coordVec.empty())
337       Объявляет — Eigen::Vector3f coordinates = Eigen::Vector3f::Zero();
338       Объявляет — const auto& [meshBegin, meshEnd] = meshMapping.at(jointToCalculate.meshName);
339       Объявляет — const auto meshVertices = vertices(Eigen::all, Eigen::seqN(meshBegin, meshEnd - meshBegin));
340       Если (coordVec.size() > 2)
342         Записывает в coordinates значение CalculateMean(coordVec, meshVertices)
344       Иначе
344         Если (coordVec.size() == 2)
346           Объявляет — const auto v1 = meshVertices.col(coordVec[0]);
347           Объявляет — const auto v2 = meshVertices.col(coordVec[1]);
349           Записывает в coordinates значение LineInterpolation(v1, v2, jointToCalculate.distance)
351         Иначе
351           Если (coordVec.size() == 1)
353             Записывает в coordinates значение meshVertices.col(coordVec[0])
355           Иначе
357             Вызывает LOG_ERROR("Coord vec size not supported.")
360       Если (jointToCalculate.calcPlane == CalculationPlane::XZ)
362         Записывает в result.y() значение coordinates.y()
364       Иначе
364         Если (jointToCalculate.calcPlane == CalculationPlane::YZ)
366           Записывает в result.x() значение coordinates.x()
368         Иначе
370           Вызывает LOG_ERROR("caclulation plane does not exist")
```

<a id="sym-488042"></a>

## __anon84b6e2040111::CreateDiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 19 · function

```
DiffDataMatrix<T,3,-1> __anon84b6e2040111::CreateDiffDataMatrix(const Eigen::Matrix<T,3,-1> & matrix,const std::shared_ptr<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseJacobian,int colOffset)
```

AST · строки 19–31

```
23 Если (denseJacobian && (denseJacobian->size() > 0))
25   Возвращает DiffDataMatrix<T, 3, -1>(matrix, std::make_shared<DenseJacobian<T>>(denseJacobian, colOffset))
27 Иначе
29   Возвращает DiffDataMatrix<T, 3, -1>(matrix)
```

<a id="sym-488043"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 36 · function

```
BodyGeometry::BodyGeometry(const std::shared_ptr<TaskThreadPool> & taskThreadPool)
```

AST · строки 36–38

```
37 Инициализирует — : taskThreadPool(taskThreadPool)
38 Пустое тело функции.
```

<a id="sym-488044"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 41 · function

```
BodyGeometry::BodyGeometry(bool useMultithreading)
```

AST · строки 41–47

```
43 Если (useMultithreading)
45   Записывает в taskThreadPool значение TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/ true)
```

<a id="sym-488045"></a>

## BodyGeometry::BodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 50 · function

```
BodyGeometry::BodyGeometry(int numLods,bool useMultithreading)
```

AST · строки 50–57

```
51 Инициализирует — : BodyGeometry(useMultithreading)
53 Вызывает vertexInfluenceWeights.resize(numLods)
54 Вызывает mesh.resize(numLods)
55 Вызывает blendshapeControlsToMeshBlendshapeControls.resize(numLods)
56 Вызывает blendshapeMatrixDense.resize(numLods)
```

<a id="sym-488046"></a>

## BodyGeometry::GetParentIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 60 · function

```
int BodyGeometry::GetParentIndex(int jointIndex) const
```

AST · строки 60–63

```
62 Возвращает GetJointParentIndices()[size_t(jointIndex)]
```

<a id="sym-488047"></a>

## BodyGeometry::SetThreadPool

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 66 · function

```
void BodyGeometry::SetThreadPool(const std::shared_ptr<TaskThreadPool> & taskThreadPool_)
```

Выполняет присваивание taskThreadPool из taskThreadPool_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в taskThreadPool значение taskThreadPool_
```

<a id="sym-488048"></a>

## BodyGeometry::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 69 · function

```
std::shared_ptr<BodyGeometry<T>> BodyGeometry::Clone() const
```

AST · строки 69–74

```
71 Объявляет — std::shared_ptr<BodyGeometry> clone = std::make_shared<BodyGeometry>();
72 Записывает в *clone значение *this
73 Возвращает clone
```

<a id="sym-488049"></a>

## BodyGeometry::SetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 77 · function

```
void BodyGeometry::SetNumLODs(const int l)
```

AST · строки 77–83

```
79 Вызывает mesh.resize(l)
80 Вызывает blendshapeControlsToMeshBlendshapeControls.resize(l)
81 Вызывает blendshapeMatrixDense.resize(l)
82 Вызывает vertexInfluenceWeights.resize(l)
```

<a id="sym-488050"></a>

## BodyGeometry::GetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 86 · function

```
int BodyGeometry::GetNumLODs() const
```

AST · строки 86–89

```
88 Возвращает static_cast<int>(mesh.size())
```

<a id="sym-488051"></a>

## BodyGeometry::ReadMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 92 · function

```
Mesh<T> BodyGeometry::ReadMesh(const dna::Reader * reader,int meshIndex)
```

AST · строки 92–189

```
94 Объявляет — Mesh<T> mesh;
96 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, reader->getVertexPositionCount(std::uint16_t(meshIndex)));
97 Объявляет — Eigen::Matrix<T, 2, -1> texcoords(2, reader->getVertexTextureCoordinateCount(std::uint16_t(meshIndex)));
99 Цикл — for (std::uint32_t j = 0; j < reader->getVertexPositionCount(std::uint16_t(meshIndex)); j++)
101   Записывает в vertices(0, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).x
102   Записывает в vertices(1, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).y
103   Записывает в vertices(2, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).z
105 Вызывает mesh.SetVertices(vertices)
107 Цикл — for (std::uint32_t j = 0; j < reader->getVertexTextureCoordinateCount(std::uint16_t(meshIndex)); j++)
109   Записывает в texcoords(0, j) значение reader->getVertexTextureCoordinate(std::uint16_t(meshIndex), j).u
112   Записывает в texcoords(1, j) значение T(1) - reader->getVertexTextureCoordinate(std::uint16_t(meshIndex), j).v
114 Вызывает mesh.SetTexcoords(texcoords)
116 Объявляет — const int numFaces = reader->getFaceCount(std::uint16_t(meshIndex));
117 Объявляет — int numQuads = 0;
118 Объявляет — int numTris = 0;
119 Объявляет — std::map<size_t, int> numOthers;
120 Цикл — for (int faceIndex = 0; faceIndex < numFaces; faceIndex++)
122   Объявляет — rl4::ConstArrayView<std::uint32_t> faceLayoutIndices = reader->getFaceVertexLayoutIndices(std::uint16_t(meshIndex), faceIndex);
123   Если (faceLayoutIndices.size() == 3)
125     Операция — numTris++
127   Иначе
127     Если (faceLayoutIndices.size() == 4)
129       Операция — numQuads++
131     Иначе
133       Операция — numOthers[faceLayoutIndices.size()]++
136 Перебор — for (const auto& [vertexCount, numFacesWithThatCount] : numOthers)
138   Вызывает LOG_WARNING("mesh {} contains {} faces with {} vertices, but we only support triangles and quads", reader->getMeshName(std::uint16_t(meshIndex)).c_str(), numFacesWithThatCount, vertexCount)
143 Объявляет — rl4::ConstArrayView<std::uint32_t> vertexLayoutPositions = reader->getVertexLayoutPositionIndices(std::uint16_t(meshIndex));
144 Объявляет — rl4::ConstArrayView<std::uint32_t> texLayoutPositons = reader->getVertexLayoutTextureCoordinateIndices(std::uint16_t(meshIndex));
145 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
146 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
147 Объявляет — Eigen::Matrix<int, 4, -1> texQuads(4, numQuads);
148 Объявляет — Eigen::Matrix<int, 3, -1> texTris(3, numTris);
150 Объявляет — int quadsIter = 0;
151 Объявляет — int trisIter = 0;
152 Цикл — for (int faceIndex = 0; faceIndex < numFaces; faceIndex++)
154   Объявляет — rl4::ConstArrayView<std::uint32_t> faceLayoutIndices = reader->getFaceVertexLayoutIndices(std::uint16_t(meshIndex), faceIndex);
155   Если (faceLayoutIndices.size() == 3)
157     Записывает в tris(0, trisIter) значение vertexLayoutPositions[faceLayoutIndices[0]]
158     Записывает в tris(1, trisIter) значение vertexLayoutPositions[faceLayoutIndices[1]]
159     Записывает в tris(2, trisIter) значение vertexLayoutPositions[faceLayoutIndices[2]]
161     Записывает в texTris(0, trisIter) значение texLayoutPositons[faceLayoutIndices[0]]
162     Записывает в texTris(1, trisIter) значение texLayoutPositons[faceLayoutIndices[1]]
163     Записывает в texTris(2, trisIter) значение texLayoutPositons[faceLayoutIndices[2]]
165     Операция — trisIter++
167   Иначе
167     Если (faceLayoutIndices.size() == 4)
169       Записывает в quads(0, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[0]]
170       Записывает в quads(1, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[1]]
171       Записывает в quads(2, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[2]]
172       Записывает в quads(3, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[3]]
174       Записывает в texQuads(0, quadsIter) значение texLayoutPositons[faceLayoutIndices[0]]
175       Записывает в texQuads(1, quadsIter) значение texLayoutPositons[faceLayoutIndices[1]]
176       Записывает в texQuads(2, quadsIter) значение texLayoutPositons[faceLayoutIndices[2]]
177       Записывает в texQuads(3, quadsIter) значение texLayoutPositons[faceLayoutIndices[3]]
178       Операция — quadsIter++
181 Вызывает mesh.SetTriangles(tris)
182 Вызывает mesh.SetQuads(quads)
183 Вызывает mesh.SetTexQuads(texQuads)
184 Вызывает mesh.SetTexTriangles(texTris)
186 Вызывает mesh.Validate(true)
188 Возвращает mesh
```

<a id="sym-488052"></a>

## BodyGeometry::GetJointIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 192 · function

```
int BodyGeometry::GetJointIndex(const std::string & jointName) const
```

AST · строки 192–202

```
194 Цикл — for (int i = 0; i < int(jointNames.size()); ++i)
196   Если (jointName == jointNames[i])
198     Возвращает i
201 Возвращает -1
```

<a id="sym-488053"></a>

## BodyGeometry::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 205 · function

```
bool BodyGeometry::Init(const dna::Reader * reader,bool computeMeshNormals)
```

AST · строки 205–320

```
208 Объявляет — const std::uint16_t numJoints = reader->getJointCount();
209 Вызывает jointNames.clear()
210 Вызывает jointParentIndices.clear()
212 Если (numJoints > 0)
214   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
216     Вызывает jointNames.push_back(reader->getJointName(jointIndex).c_str())
217     Объявляет — const uint16_t parentIndex = reader->getJointParentIndex(jointIndex);
218     Если (jointIndex != parentIndex)
220       Вызывает jointParentIndices.push_back(parentIndex)
222     Иначе
224       Вызывает jointParentIndices.push_back(-1)
228   Записывает в jointRestPose значение Eigen::Matrix<T, 3, -1>(3, numJoints)
229   Вызывает jointRestOrientation.resize(numJoints)
230   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
232     Объявляет — rl4::Vector3 t = reader->getNeutralJointTranslation(jointIndex);
233     Объявляет — constexpr float deg2rad = float(CARBON_PI / 180.0);
234     Объявляет — rl4::Vector3 rot = reader->getNeutralJointRotation(jointIndex) * deg2rad;
235     Записывает в jointRestPose(0, jointIndex) значение t.x
236     Записывает в jointRestPose(1, jointIndex) значение t.y
237     Записывает в jointRestPose(2, jointIndex) значение t.z
238     Объявляет — Eigen::Matrix<T, 3, 3> R = EulerXYZ<T>(rot.x, rot.y, rot.z);
239     Записывает в jointRestOrientation[jointIndex] значение R
241   Вызывает UpdateBindPoses()
245 Объявляет — const std::uint16_t numLODs = reader->getLODCount();
246 Объявляет — const int numMeshes = reader->getMeshCount();
248 Если (numLODs != numMeshes)
250   Вызывает CARBON_CRITICAL("Body rig expects only one mesh per LOD for now")
253 Вызывает mesh.resize(numLODs)
254 Вызывает blendshapeMatrixDense.resize(numLODs)
255 Вызывает blendshapeControlsToMeshBlendshapeControls.resize(numLODs)
256 Вызывает vertexInfluenceWeights.resize(numLODs)
258 Цикл — for (std::uint16_t li = 0; li < numLODs; li++)
260   Объявляет — rl4::ConstArrayView<std::uint16_t> meshIndicesForLOD = reader->getMeshIndicesForLOD(li);
262   Объявляет — const std::uint16_t mi = meshIndicesForLOD[0];
263   Записывает в mesh[mi] значение ReadMesh(reader, mi)
264   Если (computeMeshNormals)
266     Объявляет — Mesh<T> triangulatedMesh = mesh[mi];
267     Вызывает triangulatedMesh.Triangulate()
268     Вызывает triangulatedMesh.CalculateVertexNormals(false, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/ false)
269     Вызывает mesh[mi].SetVertexNormals(triangulatedMesh.VertexNormals())
273   Объявляет — const std::uint16_t numBlendshapeTargets = reader->getBlendShapeTargetCount(mi);
274   Записывает в blendshapeMatrixDense[mi] значение Eigen::Matrix<T, -1, -1, Eigen::RowMajor>::Zero(3 * mesh[mi].NumVertices(), numBlendshapeTargets)
275   Вызывает blendshapeControlsToMeshBlendshapeControls[mi].resize(numBlendshapeTargets)
276   Цикл — for (std::uint16_t blendShapeTargetIndex = 0; blendShapeTargetIndex < numBlendshapeTargets; blendShapeTargetIndex++)
278     Объявляет — const std::uint16_t channelIndex = reader->getBlendShapeChannelIndex(mi, blendShapeTargetIndex);
279     Объявляет — const int psdIndex = reader->getBlendShapeChannelInputIndices()[channelIndex];
280     Записывает в blendshapeControlsToMeshBlendshapeControls[mi][blendShapeTargetIndex] значение static_cast<int>(psdIndex)
281     Объявляет — const std::uint32_t numDeltas = reader->getBlendShapeTargetDeltaCount(mi, blendShapeTargetIndex);
282     Если (numDeltas == 0)
284       Переходит к следующей итерации — continue;
286     Объявляет — rl4::ConstArrayView<std::uint32_t> vertexIndices = reader->getBlendShapeTargetVertexIndices(mi, blendShapeTargetIndex);
287     Цикл — for (int deltaIndex = 0; deltaIndex < int(numDeltas); deltaIndex++)
289       Объявляет — const dna::Delta delta = reader->getBlendShapeTargetDelta(mi, blendShapeTargetIndex, deltaIndex);
290       Записывает в blendshapeMatrixDense[mi](3 * vertexIndices[deltaIndex] + 0, blendShapeTargetIndex) значение delta.x
291       Записывает в blendshapeMatrixDense[mi](3 * vertexIndices[deltaIndex] + 1, blendShapeTargetIndex) значение delta.y
292       Записывает в blendshapeMatrixDense[mi](3 * vertexIndices[deltaIndex] + 2, blendShapeTargetIndex) значение delta.z
294     Если (blendshapeMatrixDense[mi].col(blendShapeTargetIndex).norm() == T(0))
296       Вызывает LOG_WARNING("blendshape {} ({}, psd {}) does not have any data, but {} deltas", reader->getBlendShapeChannelName(channelIndex).c_str(), channelIndex, psdIndex, numDeltas)
305   Объявляет — std::vector<Eigen::Triplet<T>> influenceTriplets;
306   Цикл — for (int vertexIndex = 0; vertexIndex < mesh[mi].NumVertices(); vertexIndex++)
308     Объявляет — rl4::ConstArrayView<float> influenceWeights = reader->getSkinWeightsValues(mi, vertexIndex);
309     Объявляет — rl4::ConstArrayView<std::uint16_t> jointIndices = reader->getSkinWeightsJointIndices(mi, vertexIndex);
310     Цикл — for (int k = 0; k < int(influenceWeights.size()); k++)
312       Вызывает influenceTriplets.emplace_back(vertexIndex, jointIndices[k], influenceWeights[k])
315   Вызывает vertexInfluenceWeights[mi].resize(mesh[mi].NumVertices(), NumJoints())
316   Вызывает vertexInfluenceWeights[mi].setFromTriplets(influenceTriplets.begin(), influenceTriplets.end())
319 Возвращает true
```

<a id="sym-488054"></a>

## BodyGeometry::UpdateBindPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 323 · function

```
void BodyGeometry::UpdateBindPoses()
```

AST · строки 323–356

```
326 Объявляет — State state;
328 Объявляет — const int numJoints = NumJoints();
330 Вызывает jointBindPoses.resize(numJoints)
331 Вызывает jointInverseBindPoses.resize(numJoints)
333 Вызывает state.localMatrices.resize(numJoints)
334 Вызывает state.worldMatrices.resize(numJoints)
336 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
338   Записывает в state.localMatrices[jointIndex].linear() значение jointRestOrientation[jointIndex]
339   Записывает в state.localMatrices[jointIndex].translation() значение jointRestPose.col(jointIndex)
342 Цикл — for (int jointIndex = 0; jointIndex < NumJoints(); jointIndex++)
344   Объявляет — const int& parentIndex = jointParentIndices[jointIndex];
345   Если (parentIndex >= 0)
347     Записывает в state.worldMatrices[jointIndex] значение state.worldMatrices[parentIndex] * state.localMatrices[jointIndex]
349   Иначе
351     Записывает в state.worldMatrices[jointIndex] значение state.localMatrices[jointIndex]
353   Записывает в jointBindPoses[jointIndex] значение state.worldMatrices[jointIndex]
354   Записывает в jointInverseBindPoses[jointIndex] значение jointBindPoses[jointIndex].inverse()
```

<a id="sym-488055"></a>

## AffineJacobianMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 360 · function

```
void AffineJacobianMultiply(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> outJacobian,const Eigen::Matrix<T,4,4> & aff1,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac1,const Eigen::Matrix<T,4,4> & aff2,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac2)
```

AST · строки 360–386

```
364 Цикл — for (int c = 0; c < 3; ++c)
366   Цикл — for (int r = 0; r < 3; ++r)
369     Записывает в outJacobian.row(3 * c + r).noalias() значение aff1.matrix()(r, 0) * jac2.row(3 * c + 0) + aff2.matrix()(0, c) * jac1.row(3 * 0 + r)
370     Цикл — for (int k = 1; k < 3; ++k)
372       Обновляет outJacobian.row(3 * c + r).noalias() операцией += с aff1(r, k) * jac2.row(3 * c + k)
373       Обновляет outJacobian.row(3 * c + r).noalias() операцией += с aff2(k, c) * jac1.row(3 * k + r)
377 Цикл — for (int r = 0; r < 3; ++r)
379   Записывает в outJacobian.row(9 + r) значение jac1.row(9 + r)
380   Цикл — for (int k = 0; k < 3; ++k)
382     Обновляет outJacobian.row(9 + r).noalias() операцией += с aff1(r, k) * jac2.row(9 + k)
383     Обновляет outJacobian.row(9 + r).noalias() операцией += с aff2(k, 3) * jac1.row(3 * k + r)
```

<a id="sym-488056"></a>

## AffineJacobianMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 390 · function

```
void AffineJacobianMultiply(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> outJacobian,const Eigen::Matrix<T,4,4> &,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac1,const Eigen::Matrix<T,4,4> & aff2)
```

AST · строки 390–413

```
393 Цикл — for (int c = 0; c < 3; ++c)
395   Цикл — for (int r = 0; r < 3; ++r)
398     Записывает в outJacobian.row(3 * c + r).noalias() значение aff2.matrix()(0, c) * jac1.row(3 * 0 + r)
399     Цикл — for (int k = 1; k < 3; ++k)
401       Обновляет outJacobian.row(3 * c + r).noalias() операцией += с aff2(k, c) * jac1.row(3 * k + r)
405 Цикл — for (int r = 0; r < 3; ++r)
407   Записывает в outJacobian.row(9 + r).noalias() значение jac1.row(9 + r)
408   Цикл — for (int k = 0; k < 3; ++k)
410     Обновляет outJacobian.row(9 + r).noalias() операцией += с aff2(k, 3) * jac1.row(3 * k + r)
```

<a id="sym-488057"></a>

## BodyGeometry::EvaluateJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 416 · function

```
void BodyGeometry::EvaluateJointDeltas(const DiffData<T> & diffJoints,State & state,bool evaluateSkinning) const
```

AST · строки 416–577

```
418 Объявляет — Eigen::Ref<const Eigen::VectorX<T>> jointState = diffJoints.Value();
420 Записывает в state.withJacobians значение true
422 Объявляет — const int numJoints = NumJoints();
423 Вызывает state.localMatrices.resize(numJoints)
424 Вызывает state.worldMatrices.resize(numJoints)
425 Вызывает state.skinningMatrices.resize(numJoints)
427 Объявляет — int startCol = std::numeric_limits<int>::max();
428 Объявляет — int endCol = 0;
429 Объявляет — auto getColumnBounds = [&](const DiffData<T>& diffData) { if (diffData.HasJacobian()) { startCol = std::min<int>(startCol, diffData.Jacobian().StartCol()); endCol = std::max<int>(endCol, diffData.Jacobian().Cols()); } };
436 Вызывает getColumnBounds(diffJoints)
438 Вызывает state.jointDeltasJacobian.resize(diffJoints.Size(), endCol - startCol)
439 Вызывает state.jointDeltasJacobian.setZero()
440 Если (diffJoints.HasJacobian())
442   Вызывает diffJoints.Jacobian().CopyToDenseMatrix(state.jointDeltasJacobian.block(0, diffJoints.Jacobian().StartCol() - startCol, diffJoints.Size(), diffJoints.Jacobian().Cols() - diffJoints.Jacobian().StartCol()))
445 Вызывает state.localMatricesJacobian.resize(numJoints * 12 + 12, state.jointDeltasJacobian.cols())
446 Вызывает state.worldMatricesJacobian.resize(numJoints * 12, state.jointDeltasJacobian.cols())
447 Вызывает state.skinningMatricesJacobian.resize(numJoints * 12, state.jointDeltasJacobian.cols())
450 Объявляет — auto updateLocalMatrices = [&](int start, int end) { constexpr int dofPerJoint = 9; Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint); for (int jointIndex = start; jointIndex < end; ++jointIndex) { const T& drx = jointState[dofPerJoint * jointIndex + 3]; const T& dry = jointState[dofPerJoint * jointIndex + 4]; const T& drz = jointState[dofPerJoint * jointIndex + 5]; const T& dsx = jointState[dofPerJoint * jointIndex + 6]; const T& dsy = jointState[dofPerJoint * jointIndex + 7]; const T& dsz = jointState[dofPerJoint * jointIndex + 8]; state.localMatrices[jointIndex].linear().noalias() = jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz); state.localMatrices[jointIndex].translation().noalias() = jointState.segment(dofPerJoint * jointIndex + 0, 3) + jointRestPose.col(jointIndex); if (diffJoints.HasJacobian()) { // gather jacobian of drx, dry, drz, dsx, dsy, dsz, and combine with euler jacobian and scale jacobian auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(jointRestOrientation[jointIndex]); auto eulerAndScaleJacobian = EulerXYZAndScaleJacobianDense<T>(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz); dmat.block(0, 3, 9, 6).noalias() = jacobianOfPreMultiply * eulerAndScaleJacobian; // translation jacobian is just the copy of the respective rows of the joint jacobians dmat(9, 0) = T(1); dmat(10, 1) = T(1); dmat(11, 2) = T(1); } state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.jointDeltasJacobian.cols()).noalias() = dmat * state.jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.jointDeltasJacobian.cols()); } };
496 Объявляет — const int numTasks = int(jointRestPose.cols());
497 Если (diffJoints.HasJacobian() && (state.localMatricesJacobian.size() > 1000) && taskThreadPool)
499   Вызывает taskThreadPool->AddTaskRangeAndWait(numTasks, updateLocalMatrices)
501 Иначе
503   Вызывает updateLocalMatrices(0, numTasks)
506 Вызывает state.localMatricesJacobian.block(numJoints * 12, 0, 12, state.localMatricesJacobian.cols()).setZero()
510 Объявляет — const int numTasks = numJoints;
511 Объявляет — auto updateWorldAndSkinningMatrices = [&](int start, int end) { for (int taskId = start; taskId < end; ++taskId) { const int jointIndex = taskId; const int parentIndex = jointParentIndices[jointIndex]; if (parentIndex >= 0) { state.worldMatrices[jointIndex] = state.worldMatrices[parentIndex] * state.localMatrices[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.worldMatrices[parentIndex].matrix(), state.worldMatricesJacobian.block(parentIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.localMatrices[jointIndex].matrix(), state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols())); } else { // root node state.worldMatrices[jointIndex] = state.localMatrices[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), Eigen::Matrix<T, 4, 4>::Identity(), state.localMatricesJacobian.block(numJoints * 12, 0, 12, state.localMatricesJacobian.cols()), state.localMatrices[jointIndex].matrix(), state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols())); } } };
541 Вызывает updateWorldAndSkinningMatrices(0, numTasks)
544 Если (evaluateSkinning)
546   Объявляет — const int numTasks = static_cast<int>(state.worldMatrices.size());
547   Объявляет — auto updateWorldAndSkinningMatrices = [&](int start, int end) { for (int taskId = start; taskId < end; ++taskId) { const int jointIndex = taskId; state.skinningMatrices[jointIndex] = state.worldMatrices[jointIndex] * jointInverseBindPoses[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.skinningMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.worldMatrices[jointIndex].matrix(), state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), jointInverseBindPoses[jointIndex].matrix()); } };
559   Если (diffJoints.HasJacobian() && (state.localMatricesJacobian.size() > 1000) && taskThreadPool)
561     Вызывает taskThreadPool->AddTaskRangeAndWait(numTasks, updateWorldAndSkinningMatrices)
563   Иначе
565     Вызывает updateWorldAndSkinningMatrices(0, numTasks)
569 Если (diffJoints.HasJacobian())
571   Записывает в state.jointJacobianColOffset значение startCol
573 Иначе
575   Записывает в state.jointJacobianColOffset значение -1
```

<a id="sym-488058"></a>

## BodyGeometry::EvaluateJointDeltas::__anon84b6e2040202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 429 · function

```
BodyGeometry::EvaluateJointDeltas::__anon84b6e2040202(const DiffData<T>& diffData)
```

Лямбда AST · строки 429–435

```
429 Захват лямбды — [&]
430 Если (diffData.HasJacobian())
432   Записывает в startCol значение std::min<int>(startCol, diffData.Jacobian().StartCol())
433   Записывает в endCol значение std::max<int>(endCol, diffData.Jacobian().Cols())
```

<a id="sym-488059"></a>

## BodyGeometry::EvaluateJointDeltas::__anon84b6e2040302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 450 · function

```
BodyGeometry::EvaluateJointDeltas::__anon84b6e2040302(int start, int end)
```

Лямбда AST · строки 450–494

```
450 Захват лямбды — [&]
451 Объявляет — constexpr int dofPerJoint = 9;
453 Объявляет — Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint);
455 Цикл — for (int jointIndex = start; jointIndex < end; ++jointIndex)
457   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
458   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
459   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
461   Объявляет — const T& dsx = jointState[dofPerJoint * jointIndex + 6];
462   Объявляет — const T& dsy = jointState[dofPerJoint * jointIndex + 7];
463   Объявляет — const T& dsz = jointState[dofPerJoint * jointIndex + 8];
465   Записывает в state.localMatrices[jointIndex].linear().noalias() значение jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz)
471   Записывает в state.localMatrices[jointIndex].translation().noalias() значение jointState.segment(dofPerJoint * jointIndex + 0, 3) + jointRestPose.col(jointIndex)
474   Если (diffJoints.HasJacobian())
477     Объявляет — auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(jointRestOrientation[jointIndex]);
478     Объявляет — auto eulerAndScaleJacobian = EulerXYZAndScaleJacobianDense<T>(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz);
479     Записывает в dmat.block(0, 3, 9, 6).noalias() значение jacobianOfPreMultiply * eulerAndScaleJacobian
482     Записывает в dmat(9, 0) значение T(1)
483     Записывает в dmat(10, 1) значение T(1)
484     Записывает в dmat(11, 2) значение T(1)
487   Записывает в state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.jointDeltasJacobian.cols()).noalias() значение dmat * state.jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.jointDeltasJacobian.cols())
```

<a id="sym-488060"></a>

## BodyGeometry::EvaluateJointDeltas::__anon84b6e2040402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 511 · function

```
BodyGeometry::EvaluateJointDeltas::__anon84b6e2040402(int start, int end)
```

Лямбда AST · строки 511–538

```
511 Захват лямбды — [&]
512 Цикл — for (int taskId = start; taskId < end; ++taskId)
514   Объявляет — const int jointIndex = taskId;
515   Объявляет — const int parentIndex = jointParentIndices[jointIndex];
516   Если (parentIndex >= 0)
518     Записывает в state.worldMatrices[jointIndex] значение state.worldMatrices[parentIndex] * state.localMatrices[jointIndex]
520     Вызывает AffineJacobianMultiply<T>(state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.worldMatrices[parentIndex].matrix(), state.worldMatricesJacobian.block(parentIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.localMatrices[jointIndex].matrix(), state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()))
526   Иначе
529     Записывает в state.worldMatrices[jointIndex] значение state.localMatrices[jointIndex]
531     Вызывает AffineJacobianMultiply<T>(state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), Eigen::Matrix<T, 4, 4>::Identity(), state.localMatricesJacobian.block(numJoints * 12, 0, 12, state.localMatricesJacobian.cols()), state.localMatrices[jointIndex].matrix(), state.localMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()))
```

<a id="sym-488061"></a>

## BodyGeometry::EvaluateJointDeltas::__anon84b6e2040502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 547 · function

```
BodyGeometry::EvaluateJointDeltas::__anon84b6e2040502(int start, int end)
```

Лямбда AST · строки 547–558

```
547 Захват лямбды — [&]
548 Цикл — for (int taskId = start; taskId < end; ++taskId)
550   Объявляет — const int jointIndex = taskId;
551   Записывает в state.skinningMatrices[jointIndex] значение state.worldMatrices[jointIndex] * jointInverseBindPoses[jointIndex]
553   Вызывает AffineJacobianMultiply<T>(state.skinningMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), state.worldMatrices[jointIndex].matrix(), state.worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.localMatricesJacobian.cols()), jointInverseBindPoses[jointIndex].matrix())
```

<a id="sym-488062"></a>

## BodyGeometry::EvaluateJointDeltasWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 580 · function

```
void BodyGeometry::EvaluateJointDeltasWithoutJacobians(const DiffData<T> & diffJoints,State & state) const
```

AST · строки 580–630

```
582 Объявляет — Eigen::Ref<const Eigen::VectorX<T>> jointState = diffJoints.Value();
584 Объявляет — const int numJoints = NumJoints();
585 Записывает в state.withJacobians значение false
586 Вызывает state.localMatrices.resize(numJoints)
587 Вызывает state.worldMatrices.resize(numJoints)
588 Вызывает state.skinningMatrices.resize(numJoints)
589 Записывает в state.jointJacobianColOffset значение -1
592 Объявляет — const int dofPerJoint = 9;
593 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
595   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
596   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
597   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
599   Объявляет — Eigen::Matrix<T, 3, 3> R;
600   Объявляет — const T& dsx = jointState[dofPerJoint * jointIndex + 6];
601   Объявляет — const T& dsy = jointState[dofPerJoint * jointIndex + 7];
602   Объявляет — const T& dsz = jointState[dofPerJoint * jointIndex + 8];
604   Записывает в R значение jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz)
606   Записывает в state.localMatrices[jointIndex].linear() значение R
607   Записывает в state.localMatrices[jointIndex].translation() значение jointState.segment(dofPerJoint * jointIndex + 0, 3) + jointRestPose.col(jointIndex)
611 Цикл — for (int jointIndex = 0; jointIndex < numJoints; jointIndex++)
613   Объявляет — const int parentIndex = jointParentIndices[jointIndex];
614   Если (parentIndex >= 0)
616     Записывает в state.worldMatrices[jointIndex] значение state.worldMatrices[parentIndex] * state.localMatrices[jointIndex]
618   Иначе
621     Записывает в state.worldMatrices[jointIndex] значение state.localMatrices[jointIndex]
626 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
628   Записывает в state.skinningMatrices[jointIndex] значение state.worldMatrices[jointIndex] * jointInverseBindPoses[jointIndex]
```

<a id="sym-488063"></a>

## BodyGeometry::EvaluateInverseJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 633 · function

```
BodyGeometry::EvaluateInverseJointDeltas(const DiffData<T> & diffJoints,const State & state) const
```

AST · строки 633–665

```
636 Объявляет — Eigen::Ref<const Eigen::VectorX<T>> jointState = diffJoints.Value();
637 Объявляет — const int numJoints = NumJoints();
639 Если ((int)state.localMatrices.size() != numJoints)
641   Вызывает CARBON_CRITICAL("state is not valid")
644 Объявляет — Eigen::Matrix<T, 3, -1> jointRestPoseResult(3, numJoints);
645 Объявляет — std::vector<Eigen::Matrix<T, 3, 3>> jointRestOrientationResult(numJoints);
648 Объявляет — const int dofPerJoint = 9;
649 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
651   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
652   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
653   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
655   Объявляет — const T& dsx = jointState[dofPerJoint * jointIndex + 6];
656   Объявляет — const T& dsy = jointState[dofPerJoint * jointIndex + 7];
657   Объявляет — const T& dsz = jointState[dofPerJoint * jointIndex + 8];
659   Записывает в jointRestOrientationResult[jointIndex] значение state.localMatrices[jointIndex].linear() * EulerXYZAndScale(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz).inverse()
661   Записывает в jointRestPoseResult.col(jointIndex) значение state.localMatrices[jointIndex].translation() - jointState.segment(dofPerJoint * jointIndex + 0, 3)
664 Возвращает { jointRestPoseResult, jointRestOrientationResult }
```

<a id="sym-488064"></a>

## BodyGeometry::EvaluateBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 668 · function

```
void BodyGeometry::EvaluateBlendshapes(const int lod,const DiffData<T> & diffPsd,State & state) const
```

AST · строки 668–742

```
671 Записывает в state.blendshapeVertices значение mesh[lod].Vertices()
672 Записывает в state.blendshapeJacobianColOffset значение -1
675 Если (blendshapeControlsToMeshBlendshapeControls[lod].size() == 0)
677   Завершает вызов без значения
680 Объявляет — auto blendshapeVerticesFlattened = state.blendshapeVertices.reshaped();
683 Записывает в state.diffMeshBlendshapes значение GatherFunction<T>::Gather(diffPsd, blendshapeControlsToMeshBlendshapeControls[lod])
686 Ветка препроцессора — #ifdef EIGEN_USE_BLAS
687   Обновляет blendshapeVerticesFlattened.noalias() операцией += с blendshapeMatrixDense[lod] * state.diffMeshBlendshapes.Value()
688   Ветка препроцессора — #else
690     Объявляет — const int numVertices = int(state.blendshapeVertices.cols());
691     Если ((blendshapeMatrixDense[lod].size() > 30000) && taskThreadPool)
694       Объявляет — auto parallelMatrixMultiply = [&](int start, int end) { blendshapeVerticesFlattened.segment(start, end - start).noalias() += blendshapeMatrixDense[lod].block(start, 0, end - start, state.diffMeshBlendshapes.Size()) * state.diffMeshBlendshapes.Value(); };
702       Вызывает taskThreadPool->AddTaskRangeAndWait(3 * numVertices, parallelMatrixMultiply)
704     Иначе
706       Обновляет blendshapeVerticesFlattened операцией += с blendshapeMatrixDense[lod] * state.diffMeshBlendshapes.Value()
710 Если (state.diffMeshBlendshapes.HasJacobian())
712   Объявляет — const int blendshapeJacobianColOffset = state.diffMeshBlendshapes.Jacobian().StartCol();
713   Объявляет — SparseMatrix<T> diffBlendshapesSparseMatrixTransposed = state.diffMeshBlendshapes.Jacobian().AsSparseMatrix()->transpose();
714   Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& jacobianMatrix = *(state.blendshapeJacobianRM);
715   Вызывает jacobianMatrix.resize(blendshapeMatrixDense[lod].rows(), state.diffMeshBlendshapes.Jacobian().Cols() - state.diffMeshBlendshapes.Jacobian().StartCol())
717   Объявляет — auto calculate_dVertex_dBlendshapes_rm = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl) { T acc = 0; for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it) { acc += it.value() * blendshapeMatrixDense[lod](r, it.col()); } jacobianMatrix(r, ctrl - blendshapeJacobianColOffset) = acc; } } };
731   Если ((jacobianMatrix.size() > 10000) && taskThreadPool)
733     Вызывает taskThreadPool->AddTaskRangeAndWait(int(state.blendshapeVertices.size()), calculate_dVertex_dBlendshapes_rm)
735   Иначе
737     Вызывает calculate_dVertex_dBlendshapes_rm(0, int(state.blendshapeVertices.size()))
740   Записывает в state.blendshapeJacobianColOffset значение blendshapeJacobianColOffset
```

<a id="sym-488065"></a>

## BodyGeometry::EvaluateBlendshapes::__anon84b6e2040602

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 695 · function

```
BodyGeometry::EvaluateBlendshapes::__anon84b6e2040602(int start, int end)
```

Лямбда AST · строки 695–701

```
694 Захват лямбды — [&]
696 Обновляет blendshapeVerticesFlattened.segment(start, end - start).noalias() операцией += с blendshapeMatrixDense[lod].block(start, 0, end - start, state.diffMeshBlendshapes.Size()) * state.diffMeshBlendshapes.Value()
```

<a id="sym-488066"></a>

## BodyGeometry::EvaluateBlendshapes::__anon84b6e2040702

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 717 · function

```
BodyGeometry::EvaluateBlendshapes::__anon84b6e2040702(int start, int end)
```

Лямбда AST · строки 717–730

```
717 Захват лямбды — [&]
718 Цикл — for (int r = start; r < end; ++r)
720   Цикл — for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl)
722     Объявляет — T acc = 0;
723     Цикл — for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it)
725       Обновляет acc операцией += с it.value() * blendshapeMatrixDense[lod](r, it.col())
727     Записывает в jacobianMatrix(r, ctrl - blendshapeJacobianColOffset) значение acc
```

<a id="sym-488067"></a>

## BodyGeometry::EvaluateIndexedBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 745 · function

```
void BodyGeometry::EvaluateIndexedBlendshapes(const int lod,const DiffData<T> & diffPsd,State & state,const std::vector<int> & indices) const
```

AST · строки 745–803

```
748 Вызывает state.blendshapeVertices.resize(3, mesh[lod].Vertices().cols())
749 Записывает в state.blendshapeJacobianColOffset значение -1
751 Перебор — for (const auto& vID : indices)
753   Записывает в state.blendshapeVertices.col(vID) значение mesh[lod].Vertices().col(vID)
757 Если (blendshapeControlsToMeshBlendshapeControls[lod].size() == 0)
759   Завершает вызов без значения
762 Объявляет — auto blendshapeVerticesFlattened = state.blendshapeVertices.reshaped();
765 Записывает в state.diffMeshBlendshapes значение GatherFunction<T>::Gather(diffPsd, blendshapeControlsToMeshBlendshapeControls[lod])
768 Перебор — for (const auto& vID : indices)
770   Обновляет blendshapeVerticesFlattened.segment(vID * 3, 3).noalias() операцией += с blendshapeMatrixDense[lod].block(vID * 3, 0, 3, state.diffMeshBlendshapes.Size()) * state.diffMeshBlendshapes.Value()
775 Если (state.diffMeshBlendshapes.HasJacobian())
777   Объявляет — const int blendshapeJacobianColOffset = state.diffMeshBlendshapes.Jacobian().StartCol();
778   Объявляет — SparseMatrix<T> diffBlendshapesSparseMatrixTransposed = state.diffMeshBlendshapes.Jacobian().AsSparseMatrix()->transpose();
779   Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& jacobianMatrix = *(state.blendshapeJacobianRM);
780   Вызывает jacobianMatrix.resize(blendshapeMatrixDense[lod].rows(), state.diffMeshBlendshapes.Jacobian().Cols() - state.diffMeshBlendshapes.Jacobian().StartCol())
782   Объявляет — auto processIndexedBlendshapesJacobian = [&](int start, int end) { for (int i = start; i < end; ++i) { const int vID = indices[i]; for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl) { Eigen::Vector3<T> acc = Eigen::Vector3<T>::Zero(); for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it) { acc += it.value() * blendshapeMatrixDense[lod](Eigen::seqN(3 * vID, 3), it.col()); } jacobianMatrix(Eigen::seqN(3 * vID, 3), ctrl - blendshapeJacobianColOffset) = acc; } } };
798   Если (taskThreadPool)
798     Вызывает taskThreadPool->AddTaskRangeAndWait((int)indices.size(), processIndexedBlendshapesJacobian)
799   Иначе
799     Вызывает processIndexedBlendshapesJacobian(0, (int)indices.size())
801   Записывает в state.blendshapeJacobianColOffset значение blendshapeJacobianColOffset
```

<a id="sym-488068"></a>

## BodyGeometry::EvaluateIndexedBlendshapes::__anon84b6e2040802

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 783 · function

```
BodyGeometry::EvaluateIndexedBlendshapes::__anon84b6e2040802(int start, int end)
```

Лямбда AST · строки 783–797

```
782 Захват лямбды — [&]
784 Цикл — for (int i = start; i < end; ++i)
786   Объявляет — const int vID = indices[i];
787   Цикл — for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl)
789     Объявляет — Eigen::Vector3<T> acc = Eigen::Vector3<T>::Zero();
790     Цикл — for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it)
792       Обновляет acc операцией += с it.value() * blendshapeMatrixDense[lod](Eigen::seqN(3 * vID, 3), it.col())
794     Записывает в jacobianMatrix(Eigen::seqN(3 * vID, 3), ctrl - blendshapeJacobianColOffset) значение acc
```

<a id="sym-488069"></a>

## BodyGeometry::EvaluateBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 807 · function

```
BodyGeometry<T>::State & BodyGeometry::EvaluateBodyGeometry(const int lod,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,State & state) const
```

Границы Ctags · строки 807–839

```
810 Объявляет — const bool requiresJacobians = diffJoints.HasJacobian() || diffPsd.HasJacobian();
811 Вызывает EvaluateBlendshapes(lod, diffPsd, state)
813 Если (NumJoints() > 0)
815   Если (requiresJacobians)
815     Вызывает EvaluateJointDeltas(diffJoints, state)
816   Иначе
816     Вызывает EvaluateJointDeltasWithoutJacobians(diffJoints, state)
818 Иначе
820   Если (diffJoints.Size() > 0)
822     Вызывает LOG_ERROR("BodyGeometry does not contain joints, but BodyGeometry is called with deltas on joints")
826 Если (requiresJacobians)
826   Вызывает EvaluateSkinningWithJacobians(lod, state)
827 Иначе
827   Вызывает EvaluateSkinningWithoutJacobians(lod, state)
829 Если (state.finalJacobianColOffset >= 0)
831   Записывает в state.vertices значение CreateDiffDataMatrix(state.finalVertices, state.finalJacobianRM, state.finalJacobianColOffset)
833 Иначе
835   Записывает в state.vertices значение DiffDataMatrix<T, 3, -1>(state.finalVertices)
838 Возвращает state
```

<a id="sym-488070"></a>

## BodyGeometry::EvaluateIndexedBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 842 · function

```
BodyGeometry<T>::State & BodyGeometry::EvaluateIndexedBodyGeometry(const int lod,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,const std::vector<int> & indices,State & state) const
```

Границы Ctags · строки 842–877

```
848 Объявляет — const bool requiresJacobians = diffJoints.HasJacobian() || diffPsd.HasJacobian();
849 Вызывает EvaluateIndexedBlendshapes(lod, diffPsd, state, indices)
851 Если (NumJoints() > 0)
853   Если (requiresJacobians)
853     Вызывает EvaluateJointDeltas(diffJoints, state)
854   Иначе
854     Вызывает EvaluateJointDeltasWithoutJacobians(diffJoints, state)
856 Иначе
858   Если (diffJoints.Size() > 0)
860     Вызывает LOG_ERROR("BodyGeometry does not contain joints, but BodyGeometry is called with deltas on joints")
864 Если (requiresJacobians)
864   Вызывает EvaluateIndexedSkinningWithJacobians(lod, state, indices)
865 Иначе
865   Вызывает EvaluateIndexedSkinningWithoutJacobians(lod, state, indices)
867 Если (state.finalJacobianColOffset >= 0)
869   Записывает в state.vertices значение CreateDiffDataMatrix(state.finalVertices, state.finalJacobianRM, state.finalJacobianColOffset)
871 Иначе
873   Записывает в state.vertices значение DiffDataMatrix<T, 3, -1>(state.finalVertices)
876 Возвращает state
```

<a id="sym-488071"></a>

## BodyGeometry::EvaluateBodyGeometryWithOffset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 880 · function

```
BodyGeometry<T>::State & BodyGeometry::EvaluateBodyGeometryWithOffset(const int lod,const DiffDataMatrix<T,3,-1> & offset,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,State & state) const
```

Границы Ctags · строки 880–931

```
886 Объявляет — const bool requiresJacobians = diffJoints.HasJacobian() || diffPsd.HasJacobian() || offset.HasJacobian();
888 Вызывает EvaluateBlendshapes(lod, diffPsd, state)
890 Обновляет state.blendshapeVertices операцией += с offset.Matrix()
893 Если (offset.HasJacobian())
895   Записывает в state.offsetJacobianColOffset значение offset.Jacobian().StartCol()
896   Объявляет — const int numActiveCols = offset.Jacobian().Cols() - offset.Jacobian().StartCol();
897   Вызывает state.offsetJacobianRM->resize(offset.Jacobian().Rows(), numActiveCols)
898   Вызывает offset.Jacobian().CopyToDenseMatrix(*state.offsetJacobianRM)
900 Иначе
902   Записывает в state.offsetJacobianColOffset значение -1
903   Вызывает state.offsetJacobianRM->resize(0, 0)
906 Если (NumJoints() > 0)
908   Если (requiresJacobians)
908     Вызывает EvaluateJointDeltas(diffJoints, state)
909   Иначе
909     Вызывает EvaluateJointDeltasWithoutJacobians(diffJoints, state)
911 Иначе
913   Если (diffJoints.Size() > 0)
915     Вызывает LOG_ERROR("BodyGeometry does not contain joints, but BodyGeometry is called with deltas on joints")
919 Если (requiresJacobians)
919   Вызывает EvaluateSkinningWithJacobians(lod, state)
920 Иначе
920   Вызывает EvaluateSkinningWithoutJacobians(lod, state)
921 Если (state.finalJacobianColOffset >= 0)
923   Записывает в state.vertices значение CreateDiffDataMatrix(state.finalVertices, state.finalJacobianRM, state.finalJacobianColOffset)
925 Иначе
927   Записывает в state.vertices значение DiffDataMatrix<T, 3, -1>(state.finalVertices)
930 Возвращает state
```

<a id="sym-488072"></a>

## BodyGeometry::EvaluateBodyGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 934 · function

```
BodyGeometry<T>::State BodyGeometry::EvaluateBodyGeometry(const int lod,const DiffData<T> & joints,const DiffData<T> & psd) const
```

AST · строки 934–939

```
936 Объявляет — State state;
937 Вызывает EvaluateBodyGeometry(lod, joints, psd, state)
938 Возвращает state
```

<a id="sym-488073"></a>

## BodyGeometry::EvaluateSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 942 · function

```
void BodyGeometry::EvaluateSkinningWithJacobians(const int lod,State & state) const
```

AST · строки 942–1049

```
945 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = state.blendshapeVertices;
946 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = state.finalVertices;
947 Вызывает deformedVertices.resize(3, restVertices.cols())
949 Объявляет — const int numVertices = int(vertexInfluenceWeights[lod].outerSize());
951 Если (int(vertexInfluenceWeights[lod].outerSize()) != int(restVertices.cols()))
953   Вызывает CARBON_CRITICAL("all vertices need to be influenced by a node")
957 Объявляет — int maxCols = -1;
958 Объявляет — int startCol = std::numeric_limits<int>::max();
960 Если (state.jointJacobianColOffset >= 0)
962   Записывает в maxCols значение std::max<int>(int(state.skinningMatricesJacobian.cols()) + state.jointJacobianColOffset, maxCols)
963   Записывает в startCol значение std::min<int>(state.jointJacobianColOffset, startCol)
966 Если (state.blendshapeJacobianColOffset >= 0)
968   Записывает в maxCols значение std::max<int>(int(state.blendshapeJacobianRM->cols()) + state.blendshapeJacobianColOffset, maxCols)
969   Записывает в startCol значение std::min<int>(state.blendshapeJacobianColOffset, startCol)
972 Если (state.offsetJacobianColOffset >= 0 && state.offsetJacobianRM->size() > 0)
974   Записывает в maxCols значение std::max<int>(int(state.offsetJacobianRM->cols()) + state.offsetJacobianColOffset, maxCols)
975   Записывает в startCol значение std::min<int>(state.offsetJacobianColOffset, startCol)
977 Записывает в startCol значение std::max<int>(0, startCol)
979 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& denseJacobian = *(state.finalJacobianRM);
980 Вызывает denseJacobian.resize(3 * numVertices, maxCols - startCol)
982 Объявляет — auto evaluateVertexSkinning = [&](int start, int end) { for (int vID = start; vID < end; ++vID) { if (denseJacobian.cols() > 0) { denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero(); } Eigen::Vector3<T> result(0, 0, 0); for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it) { const int64_t& jointIndex = it.col(); const T& weight = it.value(); result += weight * (state.skinningMatrices[jointIndex] * restVertices.col(vID)); if (state.jointJacobianColOffset >= 0) { const int colOffset = state.jointJacobianColOffset - startCol; const int jacCols = int(state.skinningMatricesJacobian.cols()); for (int j = 0; j < 3; j++) { denseJacobian.block(3 * vID, colOffset, 3, jacCols) += (weight * restVertices(j, vID)) * state.skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols); } denseJacobian.block(3 * vID, colOffset, 3, jacCols) += weight * state.skinningMatricesJacobian.block(12 * jointIndex + 9, 0, 3, jacCols); } if (state.blendshapeJacobianColOffset >= 0) { const int colOffset = state.blendshapeJacobianColOffset - startCol; denseJacobian.block(3 * vID, colOffset, 3, state.blendshapeJacobianRM->cols()) += (weight * state.skinningMatrices[jointIndex].linear()) * state.blendshapeJacobianRM->block(3 * vID, 0, 3, state.blendshapeJacobianRM->cols()); } // Propagate offset Jacobian through skinning: d(skinned_v)/d(offset) = skinning_linear * d(offset)/d(params) if (state.offsetJacobianColOffset >= 0 && state.offsetJacobianRM->size() > 0) { const int colOffset = state.offsetJacobianColOffset - startCol; denseJacobian.block(3 * vID, colOffset, 3, state.offsetJacobianRM->cols()) += (weight * state.skinningMatrices[jointIndex].linear()) * state.offsetJacobianRM->block(3 * vID, 0, 3, state.offsetJacobianRM->cols()); } } deformedVertices.col(vID) = result; } };
1039 Если ((denseJacobian.size() > 5000) && taskThreadPool)
1041   Вызывает taskThreadPool->AddTaskRangeAndWait(int(vertexInfluenceWeights[lod].outerSize()), evaluateVertexSkinning)
1043 Иначе
1045   Вызывает evaluateVertexSkinning(0, int(vertexInfluenceWeights[lod].outerSize()))
1048 Записывает в state.finalJacobianColOffset значение (maxCols > 0) ? startCol : -1
```

<a id="sym-488074"></a>

## BodyGeometry::EvaluateSkinningWithJacobians::__anon84b6e2040902

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 982 · function

```
BodyGeometry::EvaluateSkinningWithJacobians::__anon84b6e2040902(int start, int end)
```

Лямбда AST · строки 982–1037

```
982 Захват лямбды — [&]
983 Цикл — for (int vID = start; vID < end; ++vID)
985   Если (denseJacobian.cols() > 0)
987     Вызывает denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero()
989   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
990   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it)
992     Объявляет — const int64_t& jointIndex = it.col();
993     Объявляет — const T& weight = it.value();
994     Обновляет result операцией += с weight * (state.skinningMatrices[jointIndex] * restVertices.col(vID))
996     Если (state.jointJacobianColOffset >= 0)
998       Объявляет — const int colOffset = state.jointJacobianColOffset - startCol;
999       Объявляет — const int jacCols = int(state.skinningMatricesJacobian.cols());
1000       Цикл — for (int j = 0; j < 3; j++)
1002         Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols) операцией += с (weight * restVertices(j, vID)) * state.skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols)
1008       Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols) операцией += с weight * state.skinningMatricesJacobian.block(12 * jointIndex + 9, 0, 3, jacCols)
1012     Если (state.blendshapeJacobianColOffset >= 0)
1014       Объявляет — const int colOffset = state.blendshapeJacobianColOffset - startCol;
1015       Обновляет denseJacobian.block(3 * vID, colOffset, 3, state.blendshapeJacobianRM->cols()) операцией += с (weight * state.skinningMatrices[jointIndex].linear()) * state.blendshapeJacobianRM->block(3 * vID, 0, 3, state.blendshapeJacobianRM->cols())
1024     Если (state.offsetJacobianColOffset >= 0 && state.offsetJacobianRM->size() > 0)
1026       Объявляет — const int colOffset = state.offsetJacobianColOffset - startCol;
1027       Обновляет denseJacobian.block(3 * vID, colOffset, 3, state.offsetJacobianRM->cols()) операцией += с (weight * state.skinningMatrices[jointIndex].linear()) * state.offsetJacobianRM->block(3 * vID, 0, 3, state.offsetJacobianRM->cols())
1035   Записывает в deformedVertices.col(vID) значение result
```

<a id="sym-488075"></a>

## BodyGeometry::EvaluateSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 1052 · function

```
void BodyGeometry::EvaluateSkinningWithoutJacobians(const int lod,State & state) const
```

AST · строки 1052–1071

```
1054 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = state.blendshapeVertices;
1055 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = state.finalVertices;
1056 Вызывает deformedVertices.resize(3, restVertices.cols())
1058 Объявляет — const int numVertices = int(vertexInfluenceWeights[lod].outerSize());
1060 Цикл — for (int vID = 0; vID < numVertices; ++vID)
1062   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
1063   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it)
1065     Обновляет result.noalias() операцией += с it.value() * (state.skinningMatrices[it.col()] * restVertices.col(vID))
1067   Записывает в deformedVertices.col(vID) значение result
1070 Записывает в state.finalJacobianColOffset значение -1
```

<a id="sym-488076"></a>

## BodyGeometry::EvaluateInverseSkinning

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 1074 · function

```
const Eigen::Matrix3X<T> BodyGeometry::EvaluateInverseSkinning(const int lod,const BodyGeometry<T>::State & state,const Eigen::Matrix3X<T> & vertices)
```

AST · строки 1074–1092

```
1076 Объявляет — const int numVertices = int(vertexInfluenceWeights[lod].outerSize());
1078 Объявляет — Eigen::Matrix3X<T> result(3, numVertices);
1080 Цикл — for (int vID = 0; vID < numVertices; ++vID)
1082   Объявляет — Eigen::Matrix4<T> t = Eigen::Matrix4<T>::Zero();
1083   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it)
1085     Обновляет t операцией += с it.value() * state.skinningMatrices[it.col()].matrix()
1087   Записывает в t значение t.inverse().eval()
1088   Записывает в result.col(vID) значение t.template topLeftCorner<3, 3>() * vertices.col(vID) + t.template topRightCorner<3, 1>()
1091 Возвращает result
```

<a id="sym-488077"></a>

## BodyGeometry::EvaluateIndexedSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 1095 · function

```
void BodyGeometry::EvaluateIndexedSkinningWithJacobians(const int lod,State & state,const std::vector<int> & indices) const
```

AST · строки 1095–1182

```
1098 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = state.blendshapeVertices;
1099 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = state.finalVertices;
1100 Вызывает deformedVertices.resize(3, restVertices.cols())
1102 Объявляет — const int numVertices = int(vertexInfluenceWeights[lod].outerSize());
1104 Если (int(vertexInfluenceWeights[lod].outerSize()) != int(restVertices.cols()))
1106   Вызывает CARBON_CRITICAL("all vertices need to be influenced by a node")
1110 Объявляет — int maxCols = -1;
1111 Объявляет — int startCol = std::numeric_limits<int>::max();
1113 Если (state.jointJacobianColOffset >= 0)
1115   Записывает в maxCols значение std::max<int>(int(state.skinningMatricesJacobian.cols()) + state.jointJacobianColOffset, maxCols)
1116   Записывает в startCol значение std::min<int>(state.jointJacobianColOffset, startCol)
1119 Если (state.blendshapeJacobianColOffset >= 0)
1121   Записывает в maxCols значение std::max<int>(int(state.blendshapeJacobianRM->cols()) + state.blendshapeJacobianColOffset, maxCols)
1122   Записывает в startCol значение std::min<int>(state.blendshapeJacobianColOffset, startCol)
1124 Записывает в startCol значение std::max<int>(0, startCol)
1126 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& denseJacobian = *(state.finalJacobianRM);
1127 Вызывает denseJacobian.resize(3 * numVertices, maxCols - startCol)
1129 Объявляет — auto processIndexedSkinning = [&](int start, int end) { for (int i = start; i < end; ++i) { const int vID = indices[i]; if (denseJacobian.cols() > 0) { denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero(); } Eigen::Vector3<T> result(0, 0, 0); for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it) { const int64_t& jointIndex = it.col(); const T& weight = it.value(); result += weight * (state.skinningMatrices[jointIndex] * restVertices.col(vID)); if (state.jointJacobianColOffset >= 0) { const int colOffset = state.jointJacobianColOffset - startCol; const int jacCols = int(state.skinningMatricesJacobian.cols()); for (int j = 0; j < 3; j++) { denseJacobian.block(3 * vID, colOffset, 3, jacCols).noalias() += (weight * restVertices(j, vID)) * state.skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols); } denseJacobian.block(3 * vID, colOffset, 3, jacCols).noalias() += weight * state.skinningMatricesJacobian.block(12 * jointIndex + 9, 0, 3, jacCols); } if (state.blendshapeJacobianColOffset >= 0) { const int colOffset = state.blendshapeJacobianColOffset - startCol; denseJacobian.block(3 * vID, colOffset, 3, state.blendshapeJacobianRM->cols()).noalias() += (weight * state.skinningMatrices[jointIndex].linear()) * state.blendshapeJacobianRM->block( 3 * vID, 0, 3, state.blendshapeJacobianRM->cols()); } } deformedVertices.col(vID) = result; } };
1178 Если (taskThreadPool)
1178   Вызывает taskThreadPool->AddTaskRangeAndWait((int)indices.size(), processIndexedSkinning)
1179 Иначе
1179   Вызывает processIndexedSkinning(0, (int)indices.size())
1181 Записывает в state.finalJacobianColOffset значение (maxCols > 0) ? startCol : -1
```

<a id="sym-488078"></a>

## BodyGeometry::EvaluateIndexedSkinningWithJacobians::__anon84b6e2040a02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 1129 · function

```
BodyGeometry::EvaluateIndexedSkinningWithJacobians::__anon84b6e2040a02(int start, int end)
```

Лямбда AST · строки 1129–1177

```
1129 Захват лямбды — [&]
1130 Цикл — for (int i = start; i < end; ++i)
1132   Объявляет — const int vID = indices[i];
1133   Если (denseJacobian.cols() > 0)
1135     Вызывает denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero()
1137   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
1138   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it)
1140     Объявляет — const int64_t& jointIndex = it.col();
1141     Объявляет — const T& weight = it.value();
1142     Обновляет result операцией += с weight * (state.skinningMatrices[jointIndex] * restVertices.col(vID))
1144     Если (state.jointJacobianColOffset >= 0)
1146       Объявляет — const int colOffset = state.jointJacobianColOffset - startCol;
1147       Объявляет — const int jacCols = int(state.skinningMatricesJacobian.cols());
1148       Цикл — for (int j = 0; j < 3; j++)
1150         Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols).noalias() операцией += с (weight * restVertices(j, vID)) * state.skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols)
1157       Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols).noalias() операцией += с weight * state.skinningMatricesJacobian.block(12 * jointIndex + 9, 0, 3, jacCols)
1163     Если (state.blendshapeJacobianColOffset >= 0)
1165       Объявляет — const int colOffset = state.blendshapeJacobianColOffset - startCol;
1166       Обновляет denseJacobian.block(3 * vID, colOffset, 3, state.blendshapeJacobianRM->cols()).noalias() операцией += с (weight * state.skinningMatrices[jointIndex].linear()) * state.blendshapeJacobianRM->block( 3 * vID, 0, 3, state.blendshapeJacobianRM->cols())
1175   Записывает в deformedVertices.col(vID) значение result
```

<a id="sym-488079"></a>

## BodyGeometry::EvaluateIndexedSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyGeometry.cpp, строка 1185 · function

```
void BodyGeometry::EvaluateIndexedSkinningWithoutJacobians(const int lod,State & state,const std::vector<int> & indices) const
```

AST · строки 1185–1204

```
1187 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = state.blendshapeVertices;
1188 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = state.finalVertices;
1189 Вызывает deformedVertices.resize(3, restVertices.cols())
1193 Перебор — for (const auto& vID: indices)
1195   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
1196   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights[lod], vID); it; ++it)
1198     Обновляет result операцией += с it.value() * (state.skinningMatrices[it.col()] * restVertices.col(vID))
1200   Записывает в deformedVertices.col(vID) значение result
1203 Записывает в state.finalJacobianColOffset значение -1
```

<a id="sym-488080"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 12 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 12–16

```
16 Пустое тело функции.
```

<a id="sym-488081"></a>

## BodyLogic::BodyLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 19 · function

```
BodyLogic::BodyLogic(int _numLods)
```

AST · строки 19–24

```
21 Записывает в numLODs значение _numLods
22 Вызывает jointMatrix.resize(numLODs)
23 Вызывает rbfJointMatrix.resize(numLODs)
```

<a id="sym-488082"></a>

## BodyLogic::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 27 · function

```
std::shared_ptr<BodyLogic<T>> BodyLogic::Clone() const
```

AST · строки 27–32

```
29 Объявляет — std::shared_ptr<BodyLogic<T>> clone = std::make_shared<BodyLogic>();
30 Записывает в *clone значение *this
31 Возвращает clone
```

<a id="sym-488083"></a>

## BodyLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 35 · function

```
bool BodyLogic::Init(const dna::Reader * reader)
```

AST · строки 35–169

```
37 Записывает в numLODs значение reader->getLODCount()
39 Объявляет — const int guiControlCount = reader->getGUIControlCount();
42 Объявляет — std::uint16_t indexOfFirstQuaternionRawControl = reader->getRawControlCount();
43 Цикл — for (std::uint16_t si = 0u; si < reader->getRBFSolverCount(); ++si)
45   Перебор — for (const auto ri : reader->getRBFSolverRawControlIndices(si))
47     Записывает в indexOfFirstQuaternionRawControl значение std::min(indexOfFirstQuaternionRawControl, ri)
51 Объявляет — const int rawControlCount = indexOfFirstQuaternionRawControl;
52 Объявляет — const int psdControlCount = reader->getPSDCount();
53 Объявляет — const std::uint16_t rbfPoseControlsOffset = static_cast<std::uint16_t>( reader->getRawControlCount() + reader->getPSDCount() + reader->getMLControlCount());
57 Если (psdControlCount > 0)
59   Вызывает CARBON_CRITICAL("body models should not have psd controls")
62 Вызывает guiControlNames.clear()
63 Цикл — for (int i = 0; i < guiControlCount; ++i)
65   Вызывает guiControlNames.push_back(reader->getGUIControlName(std::uint16_t(i)).c_str())
68 Вызывает rawControlNames.clear()
69 Цикл — for (int i = 0; i < rawControlCount; ++i)
71   Вызывает rawControlNames.push_back(reader->getRawControlName(std::uint16_t(i)).c_str())
75 Объявляет — const int numGuiToRawAssignments = int(reader->getGUIToRawInputIndices().size());
76 Вызывает guiToRawMapping.resize(numGuiToRawAssignments)
77 Записывает в guiControlRanges значение Eigen::Matrix<T, 2, -1>(2, guiControlCount)
78 Вызывает guiControlRanges.row(0).setConstant(1e6f)
79 Вызывает guiControlRanges.row(1).setConstant(-1e6f)
81 Цикл — for (int i = 0; i < numGuiToRawAssignments; i++)
83   Объявляет — const int inputIndex = reader->getGUIToRawInputIndices()[i];
84   Объявляет — const int outputIndex = reader->getGUIToRawOutputIndices()[i];
85   Если ((inputIndex < 0) || (inputIndex >= guiControlCount))
87     Вызывает CARBON_CRITICAL("gui control input index is invalid")
89   Если ((outputIndex < 0) || (outputIndex >= rawControlCount))
91     Вызывает CARBON_CRITICAL("gui control output index is invalid")
93   Объявляет — T from = reader->getGUIToRawFromValues()[i];
94   Объявляет — T to = reader->getGUIToRawToValues()[i];
95   Если (from > to)
97     Вызывает std::swap(from, to)
99   Записывает в guiToRawMapping[i].inputIndex значение inputIndex
100   Записывает в guiToRawMapping[i].outputIndex значение outputIndex
101   Записывает в guiToRawMapping[i].from значение from
102   Записывает в guiToRawMapping[i].to значение to
103   Записывает в guiToRawMapping[i].slope значение reader->getGUIToRawSlopeValues()[i]
104   Записывает в guiToRawMapping[i].cut значение reader->getGUIToRawCutValues()[i]
105   Записывает в guiControlRanges(0, inputIndex) значение std::min<T>(guiControlRanges(0, inputIndex), from)
106   Записывает в guiControlRanges(1, inputIndex) значение std::max<T>(guiControlRanges(1, inputIndex), to)
110 Вызывает SortGuiControlMapping()
113 Объявляет — const int numJoints = reader->getJointCount();
114 Если (reader->getJointCount() * 9 != reader->getJointRowCount())
116   Вызывает CARBON_CRITICAL("number of joints and joint rows not matching")
123 Вызывает jointMatrix.resize(numLODs)
124 Вызывает rbfJointMatrix.resize(numLODs)
125 Цикл — for (int lod = 0; lod < numLODs; lod++)
127   Объявляет — std::vector<Eigen::Triplet<T>> jointMatrixTriplets;
128   Объявляет — std::vector<Eigen::Triplet<T>> rbfJointMatrixTriplets;
129   Цикл — for (std::uint16_t i = 0; i < reader->getJointGroupCount(); i++)
131     Объявляет — rl4::ConstArrayView<std::uint16_t> rowsPerLOD = reader->getJointGroupLODs(i);
132     Объявляет — rl4::ConstArrayView<std::uint16_t> jointGroupInputIndices = reader->getJointGroupInputIndices(i);
133     Объявляет — rl4::ConstArrayView<std::uint16_t> jointGroupOutputIndices = reader->getJointGroupOutputIndices(i);
134     Объявляет — rl4::ConstArrayView<float> jointGroupValues = reader->getJointGroupValues(i);
135     Цикл — for (int j = 0; j < rowsPerLOD[lod]; j++)
137       Объявляет — std::uint16_t jointIndexAndDof = jointGroupOutputIndices[j];
139       Объявляет — const std::uint16_t dof = jointIndexAndDof % 9;
140       Объявляет — constexpr T deg2rad = T(CARBON_PI / 180.0);
141       Объявляет — const T scaling = (dof >= 3 && dof < 6) ? deg2rad : T(1);
142       Цикл — for (int k = 0; k < int(jointGroupInputIndices.size()); k++)
144         Объявляет — const int& parameterIndex = jointGroupInputIndices[k];
145         Объявляет — const int valueIndex = j * int(jointGroupInputIndices.size()) + k;
146         Объявляет — const T value = scaling * T(jointGroupValues[valueIndex]);
147         Если (fabs(value) > 1e-20)
149           Если (parameterIndex < rbfPoseControlsOffset)
151             Вызывает jointMatrixTriplets.push_back(Eigen::Triplet<T>(jointIndexAndDof, parameterIndex, value))
153           Иначе
155             Вызывает rbfJointMatrixTriplets.push_back(Eigen::Triplet<T>(jointIndexAndDof, parameterIndex - rbfPoseControlsOffset, value))
162   Вызывает jointMatrix[lod].resize(numJoints * 9, rawControlCount)
163   Вызывает jointMatrix[lod].setFromTriplets(jointMatrixTriplets.begin(), jointMatrixTriplets.end())
164   Вызывает rbfJointMatrix[lod].resize(numJoints * 9, reader->getRBFPoseControlCount())
165   Вызывает rbfJointMatrix[lod].setFromTriplets(rbfJointMatrixTriplets.begin(), rbfJointMatrixTriplets.end())
168 Возвращает true
```

<a id="sym-488084"></a>

## BodyLogic::InitRBFJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 172 · function

```
bool BodyLogic::InitRBFJointMatrix(const dna::Reader * reader)
```

AST · строки 172–211

```
174 Объявляет — const std::uint16_t rbfPoseControlsOffset = static_cast<std::uint16_t>( reader->getRawControlCount() + reader->getPSDCount() + reader->getMLControlCount());
176 Цикл — for (int lod = 0; lod < numLODs; lod++)
178   Объявляет — std::vector<Eigen::Triplet<T>> rbfJointMatrixTriplets;
179   Цикл — for (std::uint16_t i = 0; i < reader->getJointGroupCount(); i++)
181     Объявляет — rl4::ConstArrayView<std::uint16_t> rowsPerLOD = reader->getJointGroupLODs(i);
182     Объявляет — rl4::ConstArrayView<std::uint16_t> jointGroupInputIndices = reader->getJointGroupInputIndices(i);
183     Объявляет — rl4::ConstArrayView<std::uint16_t> jointGroupOutputIndices = reader->getJointGroupOutputIndices(i);
184     Объявляет — rl4::ConstArrayView<float> jointGroupValues = reader->getJointGroupValues(i);
185     Цикл — for (int j = 0; j < rowsPerLOD[lod]; j++)
187       Объявляет — std::uint16_t jointIndexAndDof = jointGroupOutputIndices[j];
189       Объявляет — const std::uint16_t dof = jointIndexAndDof % 9;
190       Объявляет — constexpr T deg2rad = T(CARBON_PI / 180.0);
191       Объявляет — const T scaling = (dof >= 3 && dof < 6) ? deg2rad : T(1);
192       Цикл — for (int k = 0; k < int(jointGroupInputIndices.size()); k++)
194         Объявляет — const int& parameterIndex = jointGroupInputIndices[k];
195         Объявляет — const int valueIndex = j * int(jointGroupInputIndices.size()) + k;
196         Объявляет — const T value = scaling * T(jointGroupValues[valueIndex]);
197         Если (fabs(value) > 1e-20)
199           Если (parameterIndex >= rbfPoseControlsOffset)
201             Вызывает rbfJointMatrixTriplets.push_back(Eigen::Triplet<T>(jointIndexAndDof, parameterIndex - rbfPoseControlsOffset, value))
207   Вызывает rbfJointMatrix[lod].resize(reader->getJointCount() * 9, reader->getRBFPoseControlCount())
208   Вызывает rbfJointMatrix[lod].setFromTriplets(rbfJointMatrixTriplets.begin(), rbfJointMatrixTriplets.end())
210 Возвращает true
```

<a id="sym-488085"></a>

## BodyLogic::SetNumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 214 · function

```
void BodyLogic::SetNumLODs(const int l)
```

AST · строки 214–219

```
216 Записывает в numLODs значение l
217 Вызывает jointMatrix.resize(l)
218 Вызывает rbfJointMatrix.resize(l)
```

<a id="sym-488086"></a>

## BodyLogic::SortGuiControlMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 222 · function

```
void BodyLogic::SortGuiControlMapping()
```

AST · строки 222–238

```
224 Объявляет — std::vector<int> order(guiToRawMapping.size());
225 Вызывает std::iota(order.begin(), order.end(), 0)
226 Вызывает std::sort(order.begin(), order.end(), [&](int a, int b) { if (guiToRawMapping[a].outputIndex < guiToRawMapping[b].outputIndex) { return true; } if (guiToRawMapping[a].outputIndex > guiToRawMapping[b].outputIndex) { return false; } return (guiToRawMapping[a].inputIndex < guiToRawMapping[b].inputIndex); })
232 Объявляет — std::vector<GuiToRawInfo> newGuiToRawMapping = guiToRawMapping;
233 Цикл — for (size_t i = 0; i < order.size(); ++i)
235   Записывает в newGuiToRawMapping[i] значение guiToRawMapping[order[i]]
237 Записывает в guiToRawMapping значение newGuiToRawMapping
```

<a id="sym-488087"></a>

## BodyLogic::SortGuiControlMapping::__anondd8e2ea60102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 227 · function

```
BodyLogic::SortGuiControlMapping::__anondd8e2ea60102(int a, int b)
```

Лямбда AST · строки 227–231

```
226 Захват лямбды — [&]
228 Если (guiToRawMapping[a].outputIndex < guiToRawMapping[b].outputIndex)
228   Возвращает true
229 Если (guiToRawMapping[a].outputIndex > guiToRawMapping[b].outputIndex)
229   Возвращает false
230 Возвращает (guiToRawMapping[a].inputIndex < guiToRawMapping[b].inputIndex)
```

<a id="sym-488088"></a>

## BodyLogic::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 241 · function

```
DiffData<T> BodyLogic::EvaluateRawControls(const DiffData<T> & guiControls) const
```

AST · строки 241–296

```
243 Если (guiControls.Size() != NumGUIControls())
245   Вызывает CARBON_CRITICAL("BodyLogic::EvaluateRawControls(): guiControls control count incorrect: {} instead of {}", guiControls.Size(), NumGUIControls())
248 Объявляет — Vector<T> output = Vector<T>::Zero(NumRawControls());
251 Объявляет — const int numGuiToRawMappings = int(guiToRawMapping.size());
252 Цикл — for (int i = 0; i < numGuiToRawMappings; i++)
254   Объявляет — const int inputIndex = guiToRawMapping[i].inputIndex;
255   Объявляет — const int outputIndex = guiToRawMapping[i].outputIndex;
258   Объявляет — const T slope = guiToRawMapping[i].slope;
259   Объявляет — const T cut = guiToRawMapping[i].cut;
260   Объявляет — const T value = guiControls.Value()[inputIndex];
262   Обновляет output[outputIndex] операцией += с slope * value + cut
265 Объявляет — JacobianConstPtr<T> Jacobian;
267 Если (guiControls.HasJacobian())
270   Объявляет — SparseMatrix<T> localJacobian(NumRawControls(), guiControls.Size());
271   Вызывает localJacobian.reserve(numGuiToRawMappings)
272   Объявляет — int prevRowIndex = -1;
273   Цикл — for (int i = 0; i < numGuiToRawMappings; i++)
275     Объявляет — const int inputIndex = guiToRawMapping[i].inputIndex;
276     Объявляет — const int outputIndex = guiToRawMapping[i].outputIndex;
279     Объявляет — const T slope = guiToRawMapping[i].slope;
285     Цикл с условием — while (prevRowIndex < outputIndex)
287       Вызывает localJacobian.startVec(++prevRowIndex)
289     Записывает в localJacobian.insertBackByOuterInner(outputIndex, inputIndex) значение slope
291   Вызывает localJacobian.finalize()
292   Записывает в Jacobian значение guiControls.Jacobian().Premultiply(localJacobian)
295 Возвращает DiffData<T>(std::move(output), std::move(Jacobian))
```

<a id="sym-488089"></a>

## BodyLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 299 · function

```
DiffData<T> BodyLogic::EvaluateJoints(const int lod,const DiffData<T> & rawControls) const
```

AST · строки 299–314

```
301 Если (rawControls.Size() != NumRawControls())
303   Вызывает CARBON_CRITICAL("BodyLogic::EvaluateJoints(): psd control count incorrect")
305 Объявляет — Vector<T> output = jointMatrix[lod] * rawControls.Value();
307 Объявляет — JacobianConstPtr<T> jacobian;
308 Если (rawControls.HasJacobian())
310   Записывает в jacobian значение rawControls.Jacobian().Premultiply(jointMatrix[lod])
313 Возвращает DiffData<T>(std::move(output), jacobian)
```

<a id="sym-488090"></a>

## BodyLogic::EvaluateRbfJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/BodyLogic.cpp, строка 317 · function

```
DiffData<T> BodyLogic::EvaluateRbfJoints(const int lod,const DiffData<T> & rbfControls) const
```

AST · строки 317–332

```
319 Если (rbfControls.Size() != rbfJointMatrix[lod].cols())
321   Вызывает CARBON_CRITICAL("BodyLogic::EvaluateJoints(): rbf control count incorrect")
323 Объявляет — Vector<T> output = rbfJointMatrix[lod] * rbfControls.Value();
325 Объявляет — JacobianConstPtr<T> jacobian;
326 Если (rbfControls.HasJacobian())
328   Записывает в jacobian значение rbfControls.Jacobian().Premultiply(rbfJointMatrix[lod])
331 Возвращает DiffData<T>(std::move(output), jacobian)
```

<a id="sym-488091"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–70

```
13 Вызывает m_combinedBodyJointLodMapping.clear()
15 Если (!jointPropagationMapJson.Contains("JointPropagationMap") || !jointPropagationMapJson["JointPropagationMap"].IsArray())
17   Вызывает LOG_ERROR("CombinedBodyJointLodMapping does not contain field JointPropagationMap containing an array")
18   Возвращает false
21 Объявляет — const std::vector<JsonElement>& arr = jointPropagationMapJson["JointPropagationMap"].Array();
22 Вызывает m_combinedBodyJointLodMapping.resize(arr.size())
23 Цикл — for (size_t i = 0; i < arr.size(); ++i)
25   Если (!arr[i].IsObject())
27     Вызывает LOG_ERROR("Each element in the JointPropagationMap must be an object")
28     Возвращает false
31   Объявляет — const auto& jointNameMappingJson = arr[i].Object();
32   Объявляет — std::map<std::string, std::map<std::string, T>> curLodMap;
33   Перебор — for (const auto& mapping : jointNameMappingJson)
35     Объявляет — std::string curJointName = mapping.first;
36     Объявляет — std::map<std::string, T> curJointMap;
37     Перебор — for (const auto& curMapPair : mapping.second.Object())
39       Записывает в curJointMap[curMapPair.first] значение curMapPair.second.Get<T>()
42     Записывает в curLodMap[curJointName] значение curJointMap
44   Записывает в m_combinedBodyJointLodMapping[i] значение curLodMap
48 Если (!jointPropagationMapJson.Contains("JointsToIncludeSiblingsInPropagation") || !jointPropagationMapJson["JointsToIncludeSiblingsInPropagation"].IsArray())
50   Вызывает LOG_ERROR("CombinedBodyJointLodMapping does not contain field JointsToIncludeSiblingsInPropagationcontaining an array")
51   Возвращает false
53 Записывает в m_jointsToIncludeSiblingsInPropagation значение jointPropagationMapJson["JointsToIncludeSiblingsInPropagation"].Get<std::vector<std::string>>()
55 Если (!jointPropagationMapJson.Contains("ParentWeightForSiblingPropagation") || !jointPropagationMapJson["ParentWeightForSiblingPropagation"].IsDouble())
57   Вызывает LOG_ERROR("CombinedBodyJointLodMapping does not contain field ParentWeightForSiblingPropagation containing a double")
58   Возвращает false
60 Записывает в m_parentWeightForSiblingPropagation значение jointPropagationMapJson["ParentWeightForSiblingPropagation"].Get<T>()
62 Если (!jointPropagationMapJson.Contains("UseDistanceWeightingForSiblingPropagation"))
64   Вызывает LOG_ERROR("CombinedBodyJointLodMapping does not contain field UseDistanceWeightingForSiblingPropagation")
65   Возвращает false
67 Записывает в m_bUseDistanceWeightingForSiblingPropagation значение jointPropagationMapJson["UseDistanceWeightingForSiblingPropagation"].IsTrue()
69 Возвращает true
```

<a id="sym-488092"></a>

## CombinedBodyJointLodMapping::ToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 73 · function

```
JsonElement CombinedBodyJointLodMapping::ToJson() const
```

AST · строки 73–107

```
76 Объявляет — JsonElement jointPropagationMapJson(TITAN_NAMESPACE::JsonElement::JsonType::Object);
77 Объявляет — JsonElement arr(JsonElement::JsonType::Array);
78 Цикл — for (size_t lod = 0; lod < m_combinedBodyJointLodMapping.size(); ++lod)
80   Объявляет — JsonElement jointNameMappingJson(JsonElement::JsonType::Object);
81   Перебор — for (const auto& mapping : m_combinedBodyJointLodMapping[lod])
83     Объявляет — JsonElement curMapJson(JsonElement::JsonType::Object);
84     Объявляет — std::string curJointName = mapping.first;
85     Перебор — for (const auto& curMapping : mapping.second)
87       Вызывает curMapJson.Insert(curMapping.first, JsonElement(curMapping.second))
89     Вызывает jointNameMappingJson.Insert(curJointName, std::move(curMapJson))
91   Вызывает arr.Append(std::move(jointNameMappingJson))
93 Вызывает jointPropagationMapJson.Insert("JointPropagationMap", std::move(arr))
96 Объявляет — JsonElement sibJointNameArr(JsonElement::JsonType::Array);
97 Перебор — for (const auto& jointName : m_jointsToIncludeSiblingsInPropagation)
99   Вызывает sibJointNameArr.Append(JsonElement(jointName))
102 Вызывает jointPropagationMapJson.Insert("JointsToIncludeSiblingsInPropagation", std::move(sibJointNameArr))
103 Вызывает jointPropagationMapJson.Insert("ParentWeightForSiblingPropagation", JsonElement(m_parentWeightForSiblingPropagation))
104 Вызывает jointPropagationMapJson.Insert("UseDistanceWeightingForSiblingPropagation", JsonElement(m_bUseDistanceWeightingForSiblingPropagation))
106 Возвращает jointPropagationMapJson
```

<a id="sym-488093"></a>

## CombinedBodyJointLodMapping::UseDistanceWeightingForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 111 · function

```
bool CombinedBodyJointLodMapping::UseDistanceWeightingForSiblingPropagation() const
```

AST · строки 111–114

```
113 Возвращает m_bUseDistanceWeightingForSiblingPropagation
```

<a id="sym-488094"></a>

## CombinedBodyJointLodMapping::SetUseDistanceWeightingForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 117 · function

```
void CombinedBodyJointLodMapping::SetUseDistanceWeightingForSiblingPropagation(bool bUseDistanceWeighting)
```

Выполняет присваивание m_bUseDistanceWeightingForSiblingPropagation из bUseDistanceWeighting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в m_bUseDistanceWeightingForSiblingPropagation значение bUseDistanceWeighting
```

<a id="sym-488095"></a>

## CombinedBodyJointLodMapping::ParentWeightForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 123 · function

```
T CombinedBodyJointLodMapping::ParentWeightForSiblingPropagation() const
```

AST · строки 123–126

```
125 Возвращает m_parentWeightForSiblingPropagation
```

<a id="sym-488096"></a>

## CombinedBodyJointLodMapping::SetParentWeightForSiblingPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 129 · function

```
void CombinedBodyJointLodMapping::SetParentWeightForSiblingPropagation(const T & parentWeighting)
```

Выполняет присваивание m_parentWeightForSiblingPropagation из parentWeighting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в m_parentWeightForSiblingPropagation значение parentWeighting
```

<a id="sym-488097"></a>

## CombinedBodyJointLodMapping::JointsToIncludeSiblingsInPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 135 · function

```
const std::vector<std::string> & CombinedBodyJointLodMapping::JointsToIncludeSiblingsInPropagation() const
```

Границы Ctags · строки 135–138

```
137 Возвращает m_jointsToIncludeSiblingsInPropagation
```

<a id="sym-488098"></a>

## CombinedBodyJointLodMapping::SetJointsToIncludeSiblingsInPropagation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 141 · function

```
void CombinedBodyJointLodMapping::SetJointsToIncludeSiblingsInPropagation(const std::vector<std::string> & jointsToIncludeInSiblingPropagation)
```

Выполняет присваивание m_jointsToIncludeSiblingsInPropagation из jointsToIncludeInSiblingPropagation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в m_jointsToIncludeSiblingsInPropagation значение jointsToIncludeInSiblingPropagation
```

<a id="sym-488099"></a>

## CombinedBodyJointLodMapping::GetJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 147 · function

```
const std::vector<std::map<std::string,std::map<std::string,T>>> & CombinedBodyJointLodMapping::GetJointMapping() const
```

Границы Ctags · строки 147–150

```
149 Возвращает m_combinedBodyJointLodMapping
```

<a id="sym-488100"></a>

## CombinedBodyJointLodMapping::CalculateMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/CombinedBodyJointLodMapping.cpp, строка 154 · function

```
void CombinedBodyJointLodMapping::CalculateMapping(const RigGeometry<T> & rigGeometry)
```

AST · строки 154–325

```
156 Вызывает m_combinedBodyJointLodMapping.resize(size_t(rigGeometry.NumLODs() - 1))
159 Объявляет — std::vector<std::vector<bool>> isJointUsedInLod(rigGeometry.NumLODs(), std::vector<bool>(rigGeometry.GetJointRig().NumJoints(), false));
160 Цикл — for (size_t lod = 0; lod < rigGeometry.NumLODs(); ++lod)
162   Объявляет — const std::string meshName = rigGeometry.GetMeshName(int(lod));
163   Объявляет — const SparseMatrix<T>& skinningWeights = rigGeometry.GetJointRig().GetSkinningWeights(meshName);
165   Цикл — for (int v = 0; v < skinningWeights.rows(); ++v)
167     Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeights, v); it; ++it)
169       Записывает в isJointUsedInLod[lod][size_t(it.col())] значение true
175 Перебор — for (const auto & jointName : m_jointsToIncludeSiblingsInPropagation)
177   Если (rigGeometry.GetJointRig().GetJointIndex(jointName) == -1)
179     Вызывает CARBON_CRITICAL("Supplied rigGeometry does not contain joint {} which is has been set in the list of joints to include for sibling propagation", jointName)
185 Объявляет — std::map<int, std::vector<int>> allDescendants = skinningweightutils::GetJointChildrenRecursive<T>(rigGeometry.GetJointRig());
187 Цикл — for (size_t lod = 1; lod < rigGeometry.NumLODs(); ++lod)
189   Объявляет — std::map<std::string, std::map<std::string, T>> jointPropagationMap;
191   Цикл — for (int j = 0; j < rigGeometry.GetJointRig().NumJoints(); ++j)
193     Если (isJointUsedInLod[0][size_t(j)])
195       Объявляет — bool bFoundParentInUse = false;
196       Объявляет — bool bNoMoreParents = false;
197       Объявляет — int curJoint = j;
198       Объявляет — std::vector<int> candidateJoints;
199       Объявляет — bool bFoundCurJoint = false;
201       Если (isJointUsedInLod[lod][size_t(curJoint)])
203         Записывает в bFoundCurJoint значение true
204         Записывает в candidateJoints значение {}
206       Иначе
209         Объявляет — int parentJoint = -1;
210         Цикл с условием — while (!bFoundParentInUse && !bNoMoreParents)
212           Записывает в parentJoint значение rigGeometry.GetJointRig().GetParentIndex(curJoint)
214           Если (parentJoint == -1)
216             Записывает в bNoMoreParents значение true
218           Иначе
220             Если (isJointUsedInLod[lod][size_t(parentJoint)])
222               Записывает в bFoundParentInUse значение true
223               Записывает в candidateJoints значение { parentJoint }
226               Если (std::find(m_jointsToIncludeSiblingsInPropagation.begin(), m_jointsToIncludeSiblingsInPropagation.end(), rigGeometry.GetJointRig().GetJointNames()[size_t(parentJoint)]) != m_jointsToIncludeSiblingsInPropagation.end())
228                 Объявляет — auto curDescendants = allDescendants.at(parentJoint);
230                 Перебор — for (const auto& descendant : curDescendants)
232                   Если (descendant != j && isJointUsedInLod[lod][size_t(descendant)])
234                     Вызывает candidateJoints.push_back(descendant)
241           Записывает в curJoint значение parentJoint
244       Объявляет — const std::string curJointName = rigGeometry.GetJointRig().GetJointNames()[size_t(j)];
245       Объявляет — std::map<std::string, T> curMap;
248       Если (bFoundCurJoint)
251         Записывает в curMap[curJointName] значение T(1.0)
253       Иначе
256         Объявляет — Eigen::Matrix<T, 3, 1> origJointTrans = rigGeometry.GetBindMatrix(j).template block<3, 1>(0, 3);
257         Объявляет — Eigen::Matrix<T, 3, 1> parentJointTrans = rigGeometry.GetBindMatrix(candidateJoints[0]).template block<3, 1>(0, 3);
258         Объявляет — T parentDist = (parentJointTrans - origJointTrans).norm();
259         Объявляет — T total = 0;
260         Если (parentDist == T(0))
262           Записывает в curMap[rigGeometry.GetJointRig().GetJointNames()[size_t(candidateJoints[0])]] значение m_parentWeightForSiblingPropagation
263           Записывает в total значение m_parentWeightForSiblingPropagation
265         Иначе
267           Записывает в curMap[rigGeometry.GetJointRig().GetJointNames()[size_t(candidateJoints[0])]] значение m_parentWeightForSiblingPropagation / parentDist
268           Если (m_bUseDistanceWeightingForSiblingPropagation)
270             Записывает в total значение m_parentWeightForSiblingPropagation / parentDist
272           Иначе
274             Записывает в total значение m_parentWeightForSiblingPropagation
278           Если (candidateJoints.size() > 1)
281             Объявляет — int closestInd = -1;
282             Объявляет — T closestDist = 99999;
284             Цикл — for (int candidateJointInd = 0; candidateJointInd < int(candidateJoints.size()); ++candidateJointInd)
286               Объявляет — Eigen::Matrix<T, 3, 1> curJointTrans = rigGeometry.GetBindMatrix(candidateJoints[candidateJointInd]).template block<3, 1>(0, 3);
287               Объявляет — T dist = (curJointTrans - origJointTrans).norm();
288               Если (dist < closestDist)
290                 Записывает в closestDist значение dist
291                 Записывает в closestInd значение candidateJointInd
295             Объявляет — T curFactor = T(1.0) - m_parentWeightForSiblingPropagation;
296             Объявляет — T curWeight = T(curFactor);
297             Если (m_bUseDistanceWeightingForSiblingPropagation)
299               Обновляет curWeight операцией /= с closestDist
302             Если (closestInd != -1)
304               Записывает в curMap[rigGeometry.GetJointRig().GetJointNames()[size_t(candidateJoints[size_t(closestInd)])]] значение curWeight
305               Обновляет total операцией += с curWeight
312         Перебор — for (auto& el : curMap)
314           Обновляет el.second операцией /= с total
319       Записывает в jointPropagationMap[curJointName] значение curMap
323   Записывает в m_combinedBodyJointLodMapping[size_t(lod) - 1] значение jointPropagationMap
```

<a id="sym-488101"></a>

## DriverJointControls::~DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 21 · prototype

```
DriverJointControls::~DriverJointControls()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488102"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 22 · prototype

```
DriverJointControls::DriverJointControls(DriverJointControls && other)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488103"></a>

## DriverJointControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 23 · prototype

```
DriverJointControls & DriverJointControls::operator =(DriverJointControls && other)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488104"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 25 · function

```
DriverJointControls::DriverJointControls(const DriverJointControls & other)
```

AST · строки 25–27

```
25 Инициализирует — : m{new Private{ *other.m }}
27 Пустое тело функции.
```

<a id="sym-488105"></a>

## DriverJointControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 29 · function

```
DriverJointControls & DriverJointControls::operator =(const DriverJointControls & other)
```

Границы Ctags · строки 29–34

```
31 Объявляет — DriverJointControls temp(other);
32 Вызывает std::swap(*this, temp)
33 Возвращает *this
```

<a id="sym-488106"></a>

## DriverJointControls::DriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 36 · function

```
DriverJointControls::DriverJointControls()
```

AST · строки 36–38

```
36 Инициализирует — : m{new Private}
38 Пустое тело функции.
```

<a id="sym-488107"></a>

## DriverJointControls::EulerControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 40 · function

```
const std::vector<std::string> & DriverJointControls::EulerControlNames() const
```

Границы Ctags · строки 40–43

```
42 Возвращает m->eulerControlNames
```

<a id="sym-488108"></a>

## DriverJointControls::Mappings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 45 · function

```
const std::map<int,DriverJointControls::Mapping> & DriverJointControls::Mappings() const
```

Границы Ctags · строки 45–48

```
47 Возвращает m->mappings
```

<a id="sym-488109"></a>

## DriverJointControls::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 50 · function

```
void DriverJointControls::Init(const dna::Reader * reader)
```

AST · строки 50–60

```
52 Вызывает m->mappings.clear()
53 Вызывает m->eulerControlNames.clear()
54 Вызывает m->removedMappings.clear()
55 Вызывает m->rawControlIndices.clear()
56 Записывает в m->rawControlCount значение reader->getRawControlCount()
57 Записывает в m->mappings значение Mapping::Generate(reader)
58 Записывает в m->eulerControlNames значение Mapping::GetEulerControlNames(m->mappings)
59 Записывает в m->rawControlIndices значение Mapping::GetRawControlIndices(m->mappings)
```

<a id="sym-488110"></a>

## DriverJointControls::EvaluateRawControlsFromEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 63 · function

```
DiffData<T> DriverJointControls::EvaluateRawControlsFromEuler(const DiffData<T> & eulerControls) const
```

AST · строки 63–101

```
65 Если (eulerControls.Size() != static_cast<int>(m->eulerControlNames.size()))
67   Вызывает CARBON_CRITICAL("DriverJointControls::EvaluateRawControlsFromEuler(): eulerControls count incorrect: {} instead of {}", eulerControls.Size(), m->eulerControlNames.size())
72 Объявляет — Vector<T> rawControls = Vector<T>::Zero(m->rawControlCount);
73 Перебор — for (const auto& [jIndex, mapping] : m->mappings)
75   Объявляет — using tdm::frad;
77   Объявляет — const auto euler = tdm::frad3{ frad{ static_cast<float>(eulerControls.Value()[mapping.eulerX]) }, frad{ static_cast<float>(eulerControls.Value()[mapping.eulerY]) }, frad{ static_cast<float>(eulerControls.Value()[mapping.eulerZ]) } };
82   Объявляет — auto quaternion = tdm::quat<float>::from_euler<tdm::rot_seq::xyz>(euler, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
84   Если (mapping.rawX >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawY >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawZ >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawW >= static_cast<std::uint32_t>(rawControls.size()))
89     Вызывает CARBON_CRITICAL("DriverJointControls::EvaluateRawControlsFromEuler(): raw control index out of bounds")
91   Иначе
93     Записывает в rawControls[mapping.rawX] значение quaternion.x
94     Записывает в rawControls[mapping.rawY] значение quaternion.y
95     Записывает в rawControls[mapping.rawZ] значение quaternion.z
96     Записывает в rawControls[mapping.rawW] значение quaternion.w
100 Возвращает DiffData<T>{ std::move(rawControls) }
```

<a id="sym-488111"></a>

## DriverJointControls::EvaluateRawControlsFromEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 103 · prototype

```
DiffData DriverJointControls::EvaluateRawControlsFromEuler(const DiffData<float> & diffData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488112"></a>

## DriverJointControls::EvaluateRawControlsFromEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 104 · prototype

```
DiffData DriverJointControls::EvaluateRawControlsFromEuler(const DiffData<double> & diffData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488113"></a>

## DriverJointControls::EvaluateRawControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 107 · function

```
DiffData<T> DriverJointControls::EvaluateRawControlsFromJoints(const DiffData<T> & jointDiff) const
```

AST · строки 107–135

```
109 Объявляет — Vector<T> rawControls = Vector<T>::Zero(m->rawControlCount);
110 Перебор — for (const auto& [jointIndex, mapping] : m->mappings)
112   Объявляет — using tdm::frad;
113   Объявляет — const auto euler = tdm::frad3{ frad{ static_cast<float>(jointDiff.Value()[jointIndex * 9 + 3]) }, frad{ static_cast<float>(jointDiff.Value()[jointIndex * 9 + 4]) }, frad{ static_cast<float>(jointDiff.Value()[jointIndex * 9 + 5]) } };
118   Объявляет — auto quaternion = tdm::quat<float>::from_euler<tdm::rot_seq::xyz>(euler, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
119   Если (mapping.rawX >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawY >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawZ >= static_cast<std::uint32_t>(rawControls.size()) || mapping.rawW >= static_cast<std::uint32_t>(rawControls.size()))
124     Вызывает CARBON_CRITICAL("DriverJointControls::EvaluateRawControlsFromJoints(): raw control index out of bounds")
126   Иначе
128     Записывает в rawControls[mapping.rawX] значение quaternion.x
129     Записывает в rawControls[mapping.rawY] значение quaternion.y
130     Записывает в rawControls[mapping.rawZ] значение quaternion.z
131     Записывает в rawControls[mapping.rawW] значение quaternion.w
134 Возвращает DiffData<T>{std::move(rawControls)}
```

<a id="sym-488114"></a>

## DriverJointControls::EvaluateRawControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 137 · prototype

```
DiffData DriverJointControls::EvaluateRawControlsFromJoints(const DiffData<float> & diffData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488115"></a>

## DriverJointControls::EvaluateRawControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 138 · prototype

```
DiffData DriverJointControls::EvaluateRawControlsFromJoints(const DiffData<double> & diffData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488116"></a>

## DriverJointControls::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 140 · function

```
void DriverJointControls::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

AST · строки 140–165

```
142 Объявляет — std::map<int, Mapping> updatedMappings;
143 Перебор — for (const auto& [jointIndex, mapping] : m->mappings)
145   Объявляет — int newJointIndex = -1;
146   Цикл — for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx)
148     Если (newToOldJointMapping[newIdx] == jointIndex)
150       Записывает в newJointIndex значение newIdx
151       Выходит из ближайшего цикла или switch — break;
155   Если (newJointIndex >= 0)
157     Объявляет — Mapping updatedMapping = mapping;
158     Вызывает updatedMappings.emplace(newJointIndex, std::move(updatedMapping))
162 Вызывает LOG_VERBOSE("Removed {} out of {} mappings", m->mappings.size() - updatedMappings.size(), m->mappings.size())
163 Записывает в m->mappings значение std::move(updatedMappings)
164 Записывает в m->eulerControlNames значение Mapping::GetEulerControlNames(updatedMappings)
```

<a id="sym-488117"></a>

## DriverJointControls::JointIndexFromEulerControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 167 · function

```
int DriverJointControls::JointIndexFromEulerControl(std::uint16_t control) const
```

AST · строки 167–177

```
169 Перебор — for (const auto& [jointIndex, mapping] : m->mappings)
171   Если (mapping.eulerX == control || mapping.eulerY == control || mapping.eulerZ == control)
173     Возвращает jointIndex
176 Возвращает -1
```

<a id="sym-488118"></a>

## DriverJointControls::JointIndexFromRawControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 179 · function

```
int DriverJointControls::JointIndexFromRawControl(std::uint16_t control) const
```

AST · строки 179–189

```
181 Перебор — for (const auto& [jointIndex, mapping] : m->mappings)
183   Если (mapping.rawX == control || mapping.rawY == control || mapping.rawZ == control || mapping.rawW == control)
185     Возвращает jointIndex
188 Возвращает -1
```

<a id="sym-488119"></a>

## DriverJointControls::RawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 191 · function

```
const std::vector<std::uint16_t> & DriverJointControls::RawControlIndices() const
```

Границы Ctags · строки 191–194

```
193 Возвращает m->rawControlIndices
```

<a id="sym-488120"></a>

## DriverJointControls::Mapping::Generate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 196 · function

```
std::map<int,DriverJointControls::Mapping> DriverJointControls::Mapping::Generate(const dna::Reader * reader)
```

Границы Ctags · строки 196–274

```
198 Объявляет — std::map<int, DriverJointControls::Mapping> mappings;
199 Ветка препроцессора — #ifdef _MSC_VER
200   Операция — #pragma warning(push)
201   Операция — #pragma warning(disable: 4702)
203 Объявляет — const auto getJointIndex = [reader](const std::string& jointName) { for (std::uint16_t i = 0; i < reader->getJointCount(); ++i) { if (reader->getJointName(i) == jointName) { return static_cast<int>(i); } } CARBON_CRITICAL("Joint with name {} doesn't exist in dna file.", jointName); return -1; };
214 Ветка препроцессора — #ifdef _MSC_VER
215   Операция — #pragma warning(pop)
217 Объявляет — std::uint16_t eulerControlCount = 0u;
218 Объявляет — const auto addMapping = [&](av::ConstArrayView<std::uint16_t> quaternionControls) { for (std::uint16_t qi = 0; qi < quaternionControls.size(); qi += 4u) { // Control names are in form {jointName}.{quaternionAttribute} // e.g. "calf_l.x", "calf_l.y", "calf_l.z", " calf_l.w" const std::string fullControlName = reader->getRawControlName(quaternionControls[qi]).c_str(); const size_t dotPos = fullControlName.find('.'); const std::string jointName = fullControlName.substr(0, dotPos); const auto drivingJointIndex = getJointIndex(jointName); if (drivingJointIndex == -1) { continue; } if (mappings.contains(drivingJointIndex)) { if ((mappings[drivingJointIndex].rawX != quaternionControls[qi + 0]) || (mappings[drivingJointIndex].rawY != quaternionControls[qi + 1]) || (mappings[drivingJointIndex].rawZ != quaternionControls[qi + 2]) || (mappings[drivingJointIndex].rawW != quaternionControls[qi + 3])) { CARBON_CRITICAL("Raw control indices do not match for driving joint %s", jointName.c_str()); } continue; } DriverJointControls::Mapping mapping{}; mapping.jointName = jointName; mapping.rawX = quaternionControls[qi + 0]; mapping.rawY = quaternionControls[qi + 1]; mapping.rawZ = quaternionControls[qi + 2]; mapping.rawW = quaternionControls[qi + 3]; mapping.eulerX = eulerControlCount + 0u; mapping.eulerY = eulerControlCount + 1u; mapping.eulerZ = eulerControlCount + 2u; eulerControlCount += 3u; mappings[drivingJointIndex] = mapping; } };
256 Объявляет — std::uint16_t solverCount = reader->getRBFSolverCount();
257 Цикл — for (std::uint16_t si = 0u; si < solverCount; ++si)
259   Объявляет — auto solverRawControlIndices = reader->getRBFSolverRawControlIndices(si);
260   Вызывает addMapping(solverRawControlIndices)
262 Цикл — for (std::uint16_t ti = 0; ti < reader->getTwistCount(); ++ti)
264   Объявляет — auto inputControlIndices = reader->getTwistInputControlIndices(ti);
265   Вызывает addMapping(inputControlIndices)
267 Цикл — for (std::uint16_t si = 0u; si < reader->getSwingCount(); ++si)
269   Объявляет — auto inputControlIndices = reader->getSwingInputControlIndices(si);
270   Вызывает addMapping(inputControlIndices)
273 Возвращает mappings
```

<a id="sym-488121"></a>

## DriverJointControls::Mapping::Generate::__anon80ed9dae0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 203 · function

```
DriverJointControls::Mapping::Generate::__anon80ed9dae0102(const std::string& jointName)
```

Лямбда AST · строки 203–213

```
203 Захват лямбды — [reader]
204 Цикл — for (std::uint16_t i = 0; i < reader->getJointCount(); ++i)
206   Если (reader->getJointName(i) == jointName)
208     Возвращает static_cast<int>(i)
211 Вызывает CARBON_CRITICAL("Joint with name {} doesn't exist in dna file.", jointName)
212 Возвращает -1
```

<a id="sym-488122"></a>

## DriverJointControls::Mapping::Generate::__anon80ed9dae0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 218 · function

```
DriverJointControls::Mapping::Generate::__anon80ed9dae0202(av::ConstArrayView<std::uint16_t> quaternionControls)
```

Лямбда AST · строки 218–254

```
218 Захват лямбды — [&]
219 Цикл — for (std::uint16_t qi = 0; qi < quaternionControls.size(); qi += 4u)
223   Объявляет — const std::string fullControlName = reader->getRawControlName(quaternionControls[qi]).c_str();
224   Объявляет — const size_t dotPos = fullControlName.find('.');
225   Объявляет — const std::string jointName = fullControlName.substr(0, dotPos);
226   Объявляет — const auto drivingJointIndex = getJointIndex(jointName);
227   Если (drivingJointIndex == -1)
229     Переходит к следующей итерации — continue;
231   Если (mappings.contains(drivingJointIndex))
233     Если ((mappings[drivingJointIndex].rawX != quaternionControls[qi + 0]) || (mappings[drivingJointIndex].rawY != quaternionControls[qi + 1]) || (mappings[drivingJointIndex].rawZ != quaternionControls[qi + 2]) || (mappings[drivingJointIndex].rawW != quaternionControls[qi + 3]))
238       Вызывает CARBON_CRITICAL("Raw control indices do not match for driving joint %s", jointName.c_str())
240     Переходит к следующей итерации — continue;
242   Объявляет — DriverJointControls::Mapping mapping{};
243   Записывает в mapping.jointName значение jointName
244   Записывает в mapping.rawX значение quaternionControls[qi + 0]
245   Записывает в mapping.rawY значение quaternionControls[qi + 1]
246   Записывает в mapping.rawZ значение quaternionControls[qi + 2]
247   Записывает в mapping.rawW значение quaternionControls[qi + 3]
248   Записывает в mapping.eulerX значение eulerControlCount + 0u
249   Записывает в mapping.eulerY значение eulerControlCount + 1u
250   Записывает в mapping.eulerZ значение eulerControlCount + 2u
251   Обновляет eulerControlCount операцией += с 3u
252   Записывает в mappings[drivingJointIndex] значение mapping
```

<a id="sym-488123"></a>

## DriverJointControls::Mapping::GetEulerControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 276 · function

```
std::vector<std::string> DriverJointControls::Mapping::GetEulerControlNames(const std::map<int,DriverJointControls::Mapping> & mappings)
```

Границы Ctags · строки 276–288

```
278 Объявляет — std::vector<std::string> eulerJointControls;
279 Вызывает eulerJointControls.resize(mappings.size() * 3u)
281 Перебор — for (const auto& [jointIndex, mapping] : mappings)
283   Записывает в eulerJointControls[mapping.eulerX] значение mapping.jointName + ".x"
284   Записывает в eulerJointControls[mapping.eulerY] значение mapping.jointName + ".y"
285   Записывает в eulerJointControls[mapping.eulerZ] значение mapping.jointName + ".z"
287 Возвращает eulerJointControls
```

<a id="sym-488124"></a>

## DriverJointControls::Mapping::GetRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/DriverJointControls.cpp, строка 290 · function

```
std::vector<std::uint16_t> DriverJointControls::Mapping::GetRawControlIndices(const std::map<int,DriverJointControls::Mapping> & mappings)
```

Границы Ctags · строки 290–301

```
292 Объявляет — std::vector<std::uint16_t> rawControlIndices;
293 Перебор — for (const auto& [jointIndex, mapping] : mappings)
295   Вызывает rawControlIndices.push_back(mapping.rawX)
296   Вызывает rawControlIndices.push_back(mapping.rawY)
297   Вызывает rawControlIndices.push_back(mapping.rawZ)
298   Вызывает rawControlIndices.push_back(mapping.rawW)
300 Возвращает rawControlIndices
```

<a id="sym-488125"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–107

```
15 Записывает в eyelashConnectedVertices значение std::vector<std::shared_ptr<EyelashConnectedVertices<T>>>(eyelashesMesh.NumVertices())
16 Объявляет — const std::vector<std::pair<int, int>> headEdges = headMesh.GetEdges({});
17 Объявляет — TITAN_NAMESPACE::KdTree<T> headKdTree(headMesh.Vertices().transpose());
19 Объявляет — const std::vector<std::pair<int, int>> edges = eyelashesMesh.GetEdges({});
20 Объявляет — std::vector<std::vector<int>> neighbors(eyelashesMesh.NumVertices());
21 Перебор — for (const auto& [vID0, vID1] : edges)
23   Вызывает neighbors[vID0].push_back(vID1)
24   Вызывает neighbors[vID1].push_back(vID0)
26 Объявляет — std::set<int> toProcess;
27 Перебор — for (const auto& [vID, weight] : eyelashRoots)
29   Если (vID >= eyelashesMesh.NumVertices())
31     Возвращает false
33   Если (weight > T(0.5))
35     Записывает в eyelashConnectedVertices[vID] значение std::make_shared<EyelashConnectedVertices<T>>()
36     Вызывает eyelashConnectedVertices[vID]->indices.push_back(vID)
37     Вызывает toProcess.insert(vID)
40 Цикл с условием — while (toProcess.size() > 0)
42   Объявляет — const int vID = *toProcess.begin();
43   Вызывает toProcess.erase(toProcess.begin())
44   Перебор — for (int othervID : neighbors[vID])
47     Если (eyelashConnectedVertices[vID] == eyelashConnectedVertices[othervID])
49       Переходит к следующей итерации — continue;
52     Если (eyelashConnectedVertices[vID])
54       Если (eyelashConnectedVertices[othervID])
56         Перебор — for (int k : eyelashConnectedVertices[othervID]->indices)
58           Вызывает eyelashConnectedVertices[vID]->indices.push_back(k)
60         Записывает в eyelashConnectedVertices[othervID] значение eyelashConnectedVertices[vID]
61         Вызывает toProcess.insert(othervID)
63       Иначе
65         Записывает в eyelashConnectedVertices[othervID] значение eyelashConnectedVertices[vID]
66         Вызывает eyelashConnectedVertices[vID]->indices.push_back(othervID)
67         Вызывает toProcess.insert(othervID)
70     Иначе
70       Если (eyelashConnectedVertices[othervID])
72         Записывает в eyelashConnectedVertices[vID] значение eyelashConnectedVertices[othervID]
73         Вызывает eyelashConnectedVertices[othervID]->indices.push_back(vID)
74         Вызывает toProcess.insert(vID)
78 Цикл — for (int i = 0; i < eyelashesMesh.NumVertices(); ++i)
80   Если (!eyelashConnectedVertices[i]->valid)
82     Объявляет — std::set<int> headvIDs;
83     Перебор — for (int vID : eyelashConnectedVertices[i]->indices)
86       Объявляет — const int headvID = (int)headKdTree.getClosestPoint(eyelashesMesh.Vertices().col(vID).transpose(), T(1e9)).first;
87       Вызывает headvIDs.insert(headvID)
88       Перебор — for (const auto& [vID0, vID1] : headEdges)
90         Если ((headvID == vID0) || (headvID == vID1))
92           Вызывает headvIDs.insert(vID0)
93           Вызывает headvIDs.insert(vID1)
97     Записывает в eyelashConnectedVertices[i]->headvIDs значение std::vector<int>(headvIDs.begin(), headvIDs.end())
98     Объявляет — std::set<int> uniqueIndices(eyelashConnectedVertices[i]->indices.begin(), eyelashConnectedVertices[i]->indices.end());
99     Записывает в eyelashConnectedVertices[i]->indices значение std::vector(uniqueIndices.begin(), uniqueIndices.end())
100     Записывает в eyelashConnectedVertices[i]->valid значение true
104 Вызывает Reduce(eyelashConnectedVertices)
106 Возвращает true
```

<a id="sym-488126"></a>

## EyelashConnectedVertices::ApplyEyelashMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 110 · function

```
void EyelashConnectedVertices::ApplyEyelashMapping(const Mesh<T> & srcHeadMesh,const Eigen::Matrix<T,3,-1> & targetHeadMeshVertices,const Mesh<T> & srcEyelashesMesh,const std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> & eyelashConnectedVertices,Eigen::Matrix<T,3,-1> & updatedEyelashVertices)
```

AST · строки 110–138

```
113 Если (srcHeadMesh.NumVertices() != targetHeadMeshVertices.cols())
115   Вызывает CARBON_CRITICAL("src head mesh and target head mesh number of vertices do not match")
117 Записывает в updatedEyelashVertices значение srcEyelashesMesh.Vertices()
119 Цикл — for (int i = 0; i < (int)eyelashConnectedVertices.size(); ++i)
128   Объявляет — Eigen::Vector3<T> src = Eigen::Vector3<T>::Zero();
129   Объявляет — Eigen::Vector3<T> target = Eigen::Vector3<T>::Zero();
130   Перебор — for (int vID : eyelashConnectedVertices[i]->headvIDs)
132     Обновляет src операцией += с srcHeadMesh.Vertices().col(vID)
133     Обновляет target операцией += с targetHeadMeshVertices.col(vID)
135   Объявляет — Eigen::Vector3<T> offset = (target - src) / T(eyelashConnectedVertices[i]->headvIDs.size());
136   Обновляет updatedEyelashVertices(Eigen::all, eyelashConnectedVertices[i]->indices).colwise() операцией += с offset
```

<a id="sym-488127"></a>

## EyelashConnectedVertices::Reduce

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 141 · function

```
void EyelashConnectedVertices::Reduce(std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> & eyelashConnectedVertices)
```

AST · строки 141–185

```
144 Объявляет — bool hasDuplicates = false;
145 Объявляет — std::vector<bool> duplicate(eyelashConnectedVertices.size(), false);
146 Цикл — for (size_t i = 0; i < eyelashConnectedVertices.size(); ++i)
148   Цикл — for (size_t j = 0; j < i; ++j)
150     Если (eyelashConnectedVertices[i]->indices == eyelashConnectedVertices[j]->indices)
152       Записывает в eyelashConnectedVertices[i] значение eyelashConnectedVertices[j]
153       Записывает в duplicate[i] значение true
154       Записывает в hasDuplicates значение true
155       Выходит из ближайшего цикла или switch — break;
160 Если (hasDuplicates)
164   Цикл — for (size_t i = 0; i < eyelashConnectedVertices.size(); ++i)
166     Вызывает eyelashConnectedVertices[i]->indices.push_back((int)i)
169   Цикл — for (size_t i = 0; i < eyelashConnectedVertices.size(); ++i)
171     Объявляет — std::set<int> indices(eyelashConnectedVertices[i]->indices.begin(), eyelashConnectedVertices[i]->indices.end());
172     Записывает в eyelashConnectedVertices[i]->indices значение std::vector<int>(indices.begin(), indices.end())
175   Объявляет — std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> newEyelashConnectedVertices;
176   Цикл — for (size_t i = 0; i < duplicate.size(); ++i)
178     Если (!duplicate[i])
180       Вызывает newEyelashConnectedVertices.push_back(eyelashConnectedVertices[i])
183   Записывает в eyelashConnectedVertices значение newEyelashConnectedVertices
```

<a id="sym-488128"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 188 · function

```
bool ToBinaryFile(FILE * pFile,const EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

AST · строки 188–197

```
190 Объявляет — bool success = true;
191 Обновляет success операцией &= с io::ToBinaryFile(pFile, eyelashConnectedVertices.version)
192 Обновляет success операцией &= с io::ToBinaryFile(pFile, eyelashConnectedVertices.valid)
193 Обновляет success операцией &= с io::ToBinaryFile(pFile, eyelashConnectedVertices.indices)
194 Обновляет success операцией &= с ToBinaryFile(pFile, eyelashConnectedVertices.affine)
195 Обновляет success операцией &= с io::ToBinaryFile(pFile, eyelashConnectedVertices.headvIDs)
196 Возвращает success
```

<a id="sym-488129"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 200 · function

```
bool FromBinaryFile(FILE * pFile,EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

AST · строки 200–217

```
202 Объявляет — bool success = true;
203 Объявляет — int32_t version;
204 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
205 Если (success && version == 1)
207   Обновляет success операцией &= с io::FromBinaryFile(pFile, eyelashConnectedVertices.valid)
208   Обновляет success операцией &= с io::FromBinaryFile(pFile, eyelashConnectedVertices.indices)
209   Обновляет success операцией &= с FromBinaryFile(pFile, eyelashConnectedVertices.affine)
210   Обновляет success операцией &= с io::FromBinaryFile(pFile, eyelashConnectedVertices.headvIDs)
212 Иначе
214   Записывает в success значение false
216 Возвращает success
```

<a id="sym-488130"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/EyelashConnectedVertices.cpp, строка 231 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,EyelashConnectedVertices<T> & eyelashConnectedVertices)
```

AST · строки 231–256

```
233 Если (!stream)
235   Возвращает false
238 Объявляет — bool success = true;
239 Объявляет — int32_t version;
241 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
243 Если (success && version == 1)
245   Обновляет success операцией &= с io::FromBinaryFile(stream, eyelashConnectedVertices.valid)
246   Обновляет success операцией &= с io::FromBinaryFile(stream, eyelashConnectedVertices.indices)
247   Обновляет success операцией &= с FromBinaryFile(stream, eyelashConnectedVertices.affine)
248   Обновляет success операцией &= с io::FromBinaryFile(stream, eyelashConnectedVertices.headvIDs)
250 Иначе
252   Записывает в success значение false
255 Возвращает success
```

<a id="sym-488131"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 13 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 13–58

```
19 Если (m_vertexInfluenceWeights.count(geometryName) == 0)
21   Вызывает CARBON_CRITICAL("joint rig does not influence the geometry")
24 Объявляет — Eigen::Matrix<T, 3, Eigen::Dynamic> outputVertices(restVertices.rows(), restVertices.cols());
26 Объявляет — const SparseMatrix<T>& vertexInfluenceWeights = m_vertexInfluenceWeights.find(geometryName)->second;
28 Если (vertexInfluenceWeights.rows() > outputVertices.cols())
30   Вызывает CARBON_CRITICAL("joint mapping does not match the number of vertices")
33 Объявляет — std::vector<Eigen::Matrix<T, 4, 4>> skinningMatrices(m_jointsVector.size());
34 Цикл — for (int i = 0; i < int(m_jointsVector.size()); i++)
36   Записывает в skinningMatrices[i] значение m_jointsVector[i]->SkinningMatrix().Matrix()
39 Цикл — for (int vID = 0; vID < int(vertexInfluenceWeights.outerSize()); ++vID)
41   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
42   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights, vID); it; ++it)
44     Объявляет — const int jointIndex = int(it.col());
45     Объявляет — const T weight = it.value();
46     Объявляет — const Eigen::Matrix<T, 4, 4>& mat = skinningMatrices[jointIndex];
47     Обновляет result операцией += с weight * (mat.template topLeftCorner<3, 3>() * restVertices.col(vID) + mat.template topRightCorner<3, 1>())
49   Записывает в outputVertices.col(vID) значение result
52 Цикл — for (int vID = int(vertexInfluenceWeights.outerSize()); vID < int(restVertices.cols()); ++vID)
54   Записывает в outputVertices.col(vID) значение restVertices.col(vID)
57 Возвращает outputVertices
```

<a id="sym-488132"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 61 · function

```
DiffDataMatrix<typename JointRig<AffineType>::T,3,-1> JointRig::EvaluateGeometry(const std::string & geometryName,const DiffDataMatrix<T,3,-1> & restVertices) const
```

AST · строки 61–209

```
64 Если (m_vertexInfluenceWeights.count(geometryName) == 0)
66   Вызывает CARBON_CRITICAL("joint rig does not influence the geometry")
69 Объявляет — Vector<T> values(restVertices.Size());
70 Объявляет — JacobianConstPtr<T> Jacobian;
72 Объявляет — const int N = int(restVertices.Cols());
73 Объявляет — Eigen::Map<Eigen::Matrix<T, 3, -1>> outputVerticesMap(values.data(), restVertices.Rows(), restVertices.Cols());
75 Объявляет — const SparseMatrix<T>& vertexInfluenceWeights = m_vertexInfluenceWeights.find(geometryName)->second;
78 Объявляет — std::vector<std::reference_wrapper<const AffineType>> skinningMatrices;
79 Объявляет — std::vector<SparseMatrixConstPtr<T>> linearJacobians(m_jointsVector.size());
80 Объявляет — std::vector<SparseMatrixConstPtr<T>> tJacobians(m_jointsVector.size());
81 Цикл — for (int i = 0; i < int(m_jointsVector.size()); i++)
83   Вызывает skinningMatrices.push_back(std::cref(m_jointsVector[i]->SkinningMatrix()))
84   Объявляет — const AffineType& skinningMatrix = skinningMatrices[i];
85   Если (skinningMatrix.Linear().HasJacobian())
87     Записывает в linearJacobians[i] значение skinningMatrix.Linear().Jacobian().AsSparseMatrix()
89   Если (skinningMatrix.Translation().HasJacobian())
91     Записывает в tJacobians[i] значение skinningMatrix.Translation().Jacobian().AsSparseMatrix()
96 Объявляет — int maxCols = -1;
97 Объявляет — int startCol = std::numeric_limits<int>::max();
98 Перебор — for (const AffineType& aff : skinningMatrices)
100   Если (aff.Linear().HasJacobian())
102     Записывает в maxCols значение std::max<int>(aff.Linear().Jacobian().Cols(), maxCols)
103     Записывает в startCol значение std::min<int>(aff.Linear().Jacobian().StartCol(), startCol)
105   Если (aff.Translation().HasJacobian())
107     Записывает в maxCols значение std::max<int>(aff.Translation().Jacobian().Cols(), maxCols)
108     Записывает в startCol значение std::min<int>(aff.Translation().Jacobian().StartCol(), startCol)
112 Если (restVertices.HasJacobian())
114   Записывает в maxCols значение std::max<int>(restVertices.Jacobian().Cols(), maxCols)
115   Записывает в startCol значение std::min<int>(restVertices.Jacobian().StartCol(), startCol)
118 Объявляет — const bool computeJacobian = (maxCols >= 0);
119 Объявляет — SparseMatrixConstPtr<T> restVerticesJacobian = (computeJacobian && restVertices.HasJacobian()) ? restVertices.Jacobian().AsSparseMatrix() : nullptr;
121 Объявляет — SparseMatrixBuilder<T, 3> sparseMatrixBuilder(3 * N, std::max<int>(0, maxCols));
123 Цикл — for (int vID = 0; vID < int(vertexInfluenceWeights.outerSize()); ++vID)
125   Если (computeJacobian)
127     Вызывает sparseMatrixBuilder.StartBlock(3 * vID)
129   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
130   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights, vID); it; ++it)
132     Объявляет — const int jointIndex = int(it.col());
133     Объявляет — const T weight = it.value();
134     Объявляет — const AffineType& skinningMatrix = skinningMatrices[jointIndex];
135     Объявляет — const DiffDataMatrix<T, 3, 3>& linear = skinningMatrix.Linear();
136     Объявляет — const DiffDataMatrix<T, 3, 1>& t = skinningMatrix.Translation();
137     Обновляет result операцией += с weight * (linear.Matrix() * restVertices.Matrix().col(vID) + t.Matrix())
139     Если (computeJacobian)
142       Цикл — for (int k = 0; k < 3; k++)
144         Если (linear.HasJacobian())
146           Цикл — for (int j = 0; j < 3; j++)
148             Цикл — for (typename SparseMatrix<T>::InnerIterator jit(*linearJacobians[jointIndex], 3 * j + k); jit; ++jit)
150               Вызывает sparseMatrixBuilder.Add(3 * vID + k, int(jit.col()), weight * jit.value() * restVertices.Matrix()(j, vID))
154         Если (t.HasJacobian())
156           Цикл — for (typename SparseMatrix<T>::InnerIterator jit(*tJacobians[jointIndex], k); jit; ++jit)
158             Вызывает sparseMatrixBuilder.Add(3 * vID + k, int(jit.col()), weight * jit.value())
161         Если (restVertices.HasJacobian())
163           Цикл — for (int j = 0; j < 3; j++)
165             Цикл — for (typename SparseMatrix<T>::InnerIterator jit(*restVerticesJacobian, 3 * vID + j); jit; ++jit)
167               Вызывает sparseMatrixBuilder.Add(3 * vID + k, int(jit.col()), weight * jit.value() * linear.Matrix()(k, j))
174   Записывает в outputVerticesMap.col(vID) значение result
176   Если (computeJacobian)
178     Вызывает sparseMatrixBuilder.FinalizeBlock()
182 Цикл — for (int vID = int(vertexInfluenceWeights.outerSize()); vID < restVertices.Cols(); ++vID)
184   Записывает в outputVerticesMap.col(vID) значение restVertices.Matrix().col(vID)
185   Если (computeJacobian)
187     Вызывает sparseMatrixBuilder.StartBlock(3 * vID)
188     Цикл — for (int k = 0; k < 3; k++)
190       Цикл — for (typename SparseMatrix<T>::InnerIterator it(*restVerticesJacobian, 3 * vID + k); it; ++it)
192         Вызывает sparseMatrixBuilder.Add(3 * vID + k, int(it.col()), it.value())
195     Вызывает sparseMatrixBuilder.FinalizeBlock()
199 Если (computeJacobian)
201   Объявляет — SparseMatrixPtr<T> sparseMatrix = std::make_shared<SparseMatrix<T>>();
202   Вызывает sparseMatrixBuilder.Build(*sparseMatrix)
203   Записывает в Jacobian значение std::make_shared<SparseJacobian<T>>(sparseMatrix, startCol)
206 Возвращает DiffDataMatrix<T, 3, -1>(3, N, DiffData<T>(std::move(values), Jacobian))
```

<a id="sym-488133"></a>

## JointRig::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 212 · function

```
DiffData<typename JointRig<AffineType>::T> JointRig::EvaluateRegularization(const T rotationWeight,const T translationWeight,const std::map<std::string,Affine<T,3,3>> & restStates,const bool regularizeRoot) const
```

AST · строки 212–301

```
217 Объявляет — const int numJoints = int(restStates.size()) - (regularizeRoot ? 0 : 1);
218 Объявляет — Vector<T> values(numJoints * 3 * 4);
219 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
221 Объявляет — int varIndex = 0;
222 Объявляет — int maxCols = 0;
223 Объявляет — int startCol = std::numeric_limits<int>::max();
225 Перебор — for (auto&& [jointName, restState] : restStates)
227   Объявляет — JointPtr joint = this->GetJoint(jointName);
228   Если (!joint)
230     Вызывает CARBON_CRITICAL("joint rig does not contain " + jointName)
232   Объявляет — const bool isRoot = joint->IsRoot();
233   Если (isRoot && !regularizeRoot)
236     Переходит к следующей итерации — continue;
240   Объявляет — const Eigen::Matrix<T, 3, 3> restStateRotation = restState.Linear();
241   Объявляет — const DiffDataMatrix<T, 3, 3> restStateRotationInverse(restStateRotation.inverse());
242   Объявляет — const DiffDataMatrix<T, 3, 1> restStateTranslation = restState.Translation();
244   Объявляет — const DiffDataAffine<T, 3, 3>& deformedState = joint->LocalMatrix();
245   Объявляет — const DiffDataMatrix<T, 3, 3>& deformedStateRotation = deformedState.Linear();
246   Объявляет — const DiffDataMatrix<T, 3, 3>& deltaRotation = deformedStateRotation.Multiply(restStateRotationInverse);
247   Объявляет — Eigen::Vector<T, 9> deltaRotationFlattened = deltaRotation.Value();
248   Обновляет deltaRotationFlattened[0] операцией -= с T(1.0)
249   Обновляет deltaRotationFlattened[4] операцией -= с T(1.0)
250   Обновляет deltaRotationFlattened[8] операцией -= с T(1.0)
252   Объявляет — const DiffDataMatrix<T, 3, 1>& deformedStateTranslation = deformedState.Translation();
253   Объявляет — const DiffDataMatrix<T, 3, 1>& deltaTranslate = deformedStateTranslation - restStateTranslation;
255   Записывает в values.segment(12 * varIndex, 9) значение deltaRotationFlattened * rotationWeight
256   Записывает в values.segment(12 * varIndex + 9, 3) значение deltaTranslate.Value() * translationWeight
257   Если (deltaRotation.HasJacobian())
259     Объявляет — SparseMatrixConstPtr<T> deltaRotationJacobianSMat = deltaRotation.Jacobian().AsSparseMatrix();
260     Вызывает CARBON_ASSERT(deltaRotationJacobianSMat->rows() == 9, "delta rotation jacobian needs to have 9 rows")
261     Записывает в maxCols значение std::max<int>(maxCols, deltaRotation.Jacobian().Cols())
262     Записывает в startCol значение std::min<int>(startCol, deltaRotation.Jacobian().StartCol())
264     Цикл — for (int r = 0; r < deltaRotationJacobianSMat->rows(); r++)
266       Цикл — for (typename SparseMatrix<T>::InnerIterator it(*deltaRotationJacobianSMat, r); it; ++it)
268         Вызывает triplets.push_back(Eigen::Triplet<T>(12 * varIndex + r, int(it.col()), it.value() * rotationWeight))
273   Если (deltaTranslate.HasJacobian())
275     Объявляет — SparseMatrixConstPtr<T> deltaTranslateJacobianSMat = deltaTranslate.Jacobian().AsSparseMatrix();
276     Вызывает CARBON_ASSERT(deltaTranslateJacobianSMat->rows() == 3, "delta translation jacobian needs to have 3 rows")
277     Записывает в maxCols значение std::max<int>(maxCols, deltaTranslate.Jacobian().Cols())
278     Записывает в startCol значение std::min<int>(startCol, deltaTranslate.Jacobian().StartCol())
280     Цикл — for (int r = 0; r < deltaTranslateJacobianSMat->rows(); r++)
282       Цикл — for (typename SparseMatrix<T>::InnerIterator it(*deltaTranslateJacobianSMat, r); it; ++it)
284         Вызывает triplets.push_back(Eigen::Triplet<T>(12 * varIndex + 9 + r, int(it.col()), it.value() * translationWeight))
288   Операция — varIndex++
291 Объявляет — JacobianConstPtr<T> Jacobian;
292 Если (triplets.size() > 0)
294   Объявляет — SparseMatrixPtr<T> sparseMatrix = std::make_shared<SparseMatrix<T>>(numJoints * 12, maxCols);
295   Вызывает sparseMatrix->setFromTriplets(triplets.begin(), triplets.end())
296   Записывает в Jacobian значение std::make_shared<SparseJacobian<T>>(sparseMatrix, startCol)
299 Возвращает DiffData<T>(std::move(values), Jacobian)
```

<a id="sym-488134"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 308 · prototype

```
JointRig::EvaluateGeometry(const std::string & geometryName,const Eigen::Matrix<float,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488135"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 310 · prototype

```
Eigen::Matrix JointRig::EvaluateGeometry(const std::string & geometryName,const Eigen::Matrix<double,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488136"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 312 · prototype

```
Eigen::Matrix JointRig::EvaluateGeometry(const std::string & geometryName,const Eigen::Matrix<float,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488137"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 314 · prototype

```
Eigen::Matrix JointRig::EvaluateGeometry(const std::string & geometryName,const Eigen::Matrix<double,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488138"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 319 · prototype

```
DiffDataMatrix JointRig::EvaluateGeometry(const std::string & geometryName,const DiffDataMatrix<float,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488139"></a>

## JointRig::EvaluateGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 321 · prototype

```
DiffDataMatrix JointRig::EvaluateGeometry(const std::string & geometryName,const DiffDataMatrix<double,3,-1> & restVertices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488140"></a>

## JointRig::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 326 · prototype

```
DiffData JointRig::EvaluateRegularization(const float rotationWeight,const float translationWeight,const std::map<std::string,Affine<float,3,3>> & restStates,const bool regularizeRoot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488141"></a>

## JointRig::EvaluateRegularization

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig.cpp, строка 330 · prototype

```
DiffData JointRig::EvaluateRegularization(const double rotationWeight,const double translationWeight,const std::map<std::string,Affine<double,3,3>> & restStates,const bool regularizeRoot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-488142"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–16

```
13 Вызывает m_jointNames.clear()
14 Вызывает m_jointParentIndices.clear()
15 Вызывает m_skinningWeights.clear()
```

<a id="sym-488143"></a>

## JointRig2::AddJoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 19 · function

```
void JointRig2::AddJoint(const std::string & newJointName)
```

AST · строки 19–30

```
21 Перебор — for (const std::string& jointName : m_jointNames)
23   Если (jointName == newJointName)
25     Вызывает CARBON_CRITICAL("joint with name \"{}\" already exists", newJointName)
28 Вызывает m_jointNames.push_back(newJointName)
29 Вызывает m_jointParentIndices.push_back(-1)
```

<a id="sym-488144"></a>

## JointRig2::GetJointIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 33 · function

```
int JointRig2::GetJointIndex(const std::string & jointName) const
```

AST · строки 33–43

```
35 Цикл — for (int i = 0; i < int(m_jointNames.size()); ++i)
37   Если (jointName == m_jointNames[i])
39     Возвращает i
42 Возвращает -1
```

<a id="sym-488145"></a>

## JointRig2::AttachJointToParent

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 46 · function

```
void JointRig2::AttachJointToParent(const std::string & childJointName,const std::string & parentJointName)
```

AST · строки 46–75

```
48 Объявляет — const int childIndex = GetJointIndex(childJointName);
49 Объявляет — const int parentIndex = GetJointIndex(parentJointName);
50 Если (childIndex < 0)
52   Вызывает CARBON_CRITICAL("joint \"{}\" does not exist", childJointName)
54 Если (parentIndex < 0)
56   Вызывает CARBON_CRITICAL("joint \"{}\" does not exist", parentJointName)
58 Если (m_jointParentIndices[childIndex] >= 0)
60   Вызывает CARBON_CRITICAL("joint \"{}\" already has a parent", childJointName)
62 Если (IsChildOf(parentJointName, childJointName))
64   Вызывает CARBON_CRITICAL("joint \"{}\" is a child of \"{}\"", parentJointName, childJointName)
66 Если (childIndex == parentIndex)
68   Вызывает CARBON_CRITICAL("cannot parent joint to itself")
70 Если (childIndex < parentIndex)
72   Вызывает CARBON_CRITICAL("cannot have child with lower index compared to parent")
74 Записывает в m_jointParentIndices[childIndex] значение parentIndex
```

<a id="sym-488146"></a>

## JointRig2::IsChildOf

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 78 · function

```
bool JointRig2::IsChildOf(const std::string & jointName,const std::string & parentJointName) const
```

AST · строки 78–100

```
80 Объявляет — const int jointIndex = GetJointIndex(jointName);
81 Объявляет — const int parentIndex = GetJointIndex(parentJointName);
82 Если (jointIndex < 0)
84   Вызывает CARBON_CRITICAL("joint \"{}\" does not exist", jointName)
86 Если (parentIndex < 0)
88   Вызывает CARBON_CRITICAL("joint \"{}\" does not exist", parentJointName)
90 Объявляет — int currentIndex = jointIndex;
91 Цикл с условием — while (m_jointParentIndices[currentIndex] >= 0)
93   Если (m_jointParentIndices[currentIndex] == parentIndex)
95     Возвращает true
97   Записывает в currentIndex значение m_jointParentIndices[currentIndex]
99 Возвращает false
```

<a id="sym-488147"></a>

## JointRig2::HierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 103 · function

```
int JointRig2::HierarchyLevel(const std::string & jointName) const
```

AST · строки 103–111

```
105 Объявляет — const int jointIndex = GetJointIndex(jointName);
106 Если (jointIndex < 0)
108   Вызывает CARBON_CRITICAL("joint \"{}\" does not exist", jointName)
110 Возвращает HierarchyLevel(jointIndex)
```

<a id="sym-488148"></a>

## JointRig2::HierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 114 · function

```
int JointRig2::HierarchyLevel(int jointIndex) const
```

AST · строки 114–128

```
116 Если ((jointIndex < 0) || (jointIndex >= NumJoints()))
118   Вызывает CARBON_CRITICAL("invalid joint index {}", jointIndex)
120 Объявляет — int level = 0;
121 Объявляет — int currentIndex = jointIndex;
122 Цикл с условием — while (m_jointParentIndices[currentIndex] >= 0)
124   Операция — level++
125   Записывает в currentIndex значение m_jointParentIndices[currentIndex]
127 Возвращает level
```

<a id="sym-488149"></a>

## JointRig2::GetJointsPerHierarchyLevel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 131 · function

```
std::vector<std::vector<int>> JointRig2::GetJointsPerHierarchyLevel() const
```

AST · строки 131–143

```
133 Объявляет — int maxLevel = 0;
134 Объявляет — std::vector<std::vector<int>> jointsPerHierarchyLevel(NumJoints());
135 Цикл — for (int jointIndex = 0; jointIndex < NumJoints(); ++jointIndex)
137   Объявляет — const int hierarchyLevel = HierarchyLevel(jointIndex);
138   Вызывает jointsPerHierarchyLevel[hierarchyLevel].push_back(jointIndex)
139   Записывает в maxLevel значение std::max<int>(hierarchyLevel, maxLevel)
141 Вызывает jointsPerHierarchyLevel.resize(maxLevel + 1)
142 Возвращает jointsPerHierarchyLevel
```

<a id="sym-488150"></a>

## JointRig2::SetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 146 · function

```
void JointRig2::SetSkinningWeights(const std::string & geometryName,const std::map<std::string,InfluenceWeights<T>> & jointSkinningWeights,int numVertices,bool normalizeWeights,bool allowNegativeWeights,ErrorInfo * errorInfo)
```

AST · строки 146–274

```
153 Если (errorInfo)
155   Вызывает errorInfo->unskinnedVertices.clear()
156   Вызывает errorInfo->unnormalizedVertices.clear()
157   Вызывает errorInfo->negativeWeightsVertices.clear()
160 Если (m_skinningWeights.find(geometryName) != m_skinningWeights.end())
162   Вызывает CARBON_CRITICAL("influence weights for geometry \"{}\" have already been defined", geometryName)
165 Перебор — for (const auto& [jointName, _] : jointSkinningWeights)
167   Если (GetJointIndex(jointName) < 0)
169     Вызывает CARBON_CRITICAL("no joint {} in joint rig", jointName)
173 Объявляет — int maxInfluenceVertex = std::max<int>(numVertices - 1, -1);
174 Если (numVertices <= 0)
176   Перебор — for (auto&& [_, influenceWeights] : jointSkinningWeights)
178     Записывает в maxInfluenceVertex значение std::max<int>(maxInfluenceVertex, influenceWeights.indices.maxCoeff())
183 Объявляет — std::vector<T> totalVertexInfluence(maxInfluenceVertex + 1, 0);
184 Объявляет — std::set<int> negativeWeightsVertices;
185 Перебор — for (const auto& [_, influenceWeights] : jointSkinningWeights)
187   Цикл — for (int k = 0; k < influenceWeights.indices.size(); ++k)
189     Если (influenceWeights.weights[k] < 0)
191       Вызывает negativeWeightsVertices.insert(influenceWeights.indices[k])
193     Обновляет totalVertexInfluence[influenceWeights.indices[k]] операцией += с allowNegativeWeights ? influenceWeights.weights[k] : std::max(T(0), influenceWeights.weights[k])
197 Объявляет — int numVerticesNotFullyInfluenced = 0;
198 Объявляет — std::vector<int> verticesToConnectToRoot;
199 Объявляет — const T totalVertInfluenceTolerance = T(2e-3);
200 Цикл — for (int vID = 0; vID < static_cast<int>(totalVertexInfluence.size()); ++vID)
202   Если (totalVertexInfluence[vID] == T(0))
204     Вызывает LOG_WARNING("Vertex {} is not influenced by any rig joint. Connecting vertex to the root.", vID)
205     Вызывает verticesToConnectToRoot.push_back(vID)
207   Иначе
207     Если (fabs(totalVertexInfluence[vID] - T(1)) > totalVertInfluenceTolerance)
209       Вызывает LOG_WARNING("Vertex {} is not fully influenced, total weight is {}.", vID, totalVertexInfluence[vID])
210       Операция — numVerticesNotFullyInfluenced++
211       Если (errorInfo)
212         Вызывает errorInfo->unnormalizedVertices.push_back(vID)
215 Если (negativeWeightsVertices.size() > 0)
217   Вызывает LOG_WARNING("Geometry \"{}\" has {} negative weights.", geometryName, negativeWeightsVertices.size())
219 Если (numVerticesNotFullyInfluenced > 0)
221   Вызывает LOG_WARNING("Geometry \"{}\" has {} out of {} vertices where the total weights of all joints do not add up to 1.0", geometryName, numVerticesNotFullyInfluenced, numVertices)
226 Если (verticesToConnectToRoot.size() > 0)
228   Вызывает LOG_WARNING( "Geometry \"{}\" has {} vertices that are not influenced by any rig joint and are therefore connected to the root.", geometryName, verticesToConnectToRoot.size())
234 Если (errorInfo)
236   Записывает в errorInfo->negativeWeightsVertices значение std::vector<int>(negativeWeightsVertices.begin(), negativeWeightsVertices.end())
237   Записывает в errorInfo->unskinnedVertices значение verticesToConnectToRoot
241 Объявляет — SparseMatrix<T> mat(NumJoints(), maxInfluenceVertex + 1);
242 Цикл — for (int jointIndex = 0; jointIndex < NumJoints(); jointIndex++)
244   Вызывает mat.startVec(jointIndex)
245   Объявляет — auto it = jointSkinningWeights.find(m_jointNames[jointIndex]);
246   Если (it != jointSkinningWeights.end())
248     Цикл — for (int k = 0; k < int(it->second.indices.size()); k++)
250       Объявляет — const int vID = it->second.indices[k];
251       Объявляет — T weight = it->second.weights[k];
252       Если (!allowNegativeWeights)
254         Записывает в weight значение std::max(T(0), weight)
256       Если (normalizeWeights && (totalVertexInfluence[vID] != 0))
258         Записывает в weight значение weight / totalVertexInfluence[vID]
260       Записывает в mat.insertBackByOuterInner(jointIndex, vID) значение weight
263   Если (m_jointParentIndices[jointIndex] < 0)
265     Перебор — for (int vID : verticesToConnectToRoot)
267       Записывает в mat.insertBackByOuterInner(jointIndex, vID) значение T(1)
271 Вызывает mat.finalize()
273 Записывает в m_skinningWeights[geometryName] значение mat.transpose()
```

<a id="sym-488151"></a>

## JointRig2::GetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 277 · function

```
Eigen::VectorX<T> JointRig2::GetSkinningWeights(const std::string & jointName,const std::string & geometryName,bool includingChildren) const
```

AST · строки 277–307

```
279 Если (m_skinningWeights.find(geometryName) == m_skinningWeights.end())
281   Вызывает CARBON_CRITICAL("no geometry {} is influenced by the jointrig", geometryName)
284 Объявляет — const int jointIndex = GetJointIndex(jointName);
285 Если (jointIndex < 0)
287   Вызывает CARBON_CRITICAL("no joint with name {}", jointName)
290 Объявляет — const SparseMatrix<T>& skinningWeights = m_skinningWeights.find(geometryName)->second;
291 Если (includingChildren)
293   Объявляет — Eigen::VectorX<T> weights = Eigen::VectorX<T>::Zero(skinningWeights.rows());
294   Цикл — for (int i = 0; i < NumJoints(); ++i)
296     Если (i == jointIndex || IsChildOf(GetJointNames()[i], jointName))
298       Обновляет weights операцией += с skinningWeights.col(i)
301   Возвращает weights
303 Иначе
305   Возвращает skinningWeights.col(jointIndex)
```

<a id="sym-488152"></a>

## JointRig2::GetSkinningWeightsAsStruct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 311 · function

```
InfluenceWeights<T> JointRig2::GetSkinningWeightsAsStruct(const std::string & jointName,const std::string & geometryName) const
```

AST · строки 311–348

```
313 Если (m_skinningWeights.find(geometryName) == m_skinningWeights.end())
315   Вызывает CARBON_CRITICAL("no geometry {} is influenced by the jointrig", geometryName)
318 Объявляет — const int jointIndex = GetJointIndex(jointName);
319 Если (jointIndex < 0)
321   Вызывает CARBON_CRITICAL("no joint with name {}", jointName)
325 Объявляет — std::vector<std::pair<int, T>> weights;
326 Объявляет — const SparseMatrix<T>& skinningWeights = m_skinningWeights.find(geometryName)->second;
327 Цикл — for (int vID = 0; vID < int(skinningWeights.rows()); vID++)
329   Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeights, vID); it; ++it)
331     Если (jointIndex == it.col())
333       Вызывает weights.push_back(std::pair<int, T>(vID, it.value()))
338 Объявляет — InfluenceWeights<T> influenceWeights;
339 Вызывает influenceWeights.indices.resize(weights.size())
340 Вызывает influenceWeights.weights.resize(weights.size())
341 Цикл — for (int k = 0; k < int(weights.size()); k++)
343   Записывает в influenceWeights.indices[k] значение weights[k].first
344   Записывает в influenceWeights.weights[k] значение weights[k].second
347 Возвращает influenceWeights
```

<a id="sym-488153"></a>

## JointRig2::HasSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 351 · function

```
bool JointRig2::HasSkinningWeights(const std::string & geometryName) const
```

AST · строки 351–354

```
353 Возвращает (m_skinningWeights.find(geometryName) != m_skinningWeights.end())
```

<a id="sym-488154"></a>

## JointRig2::RemoveSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 357 · function

```
void JointRig2::RemoveSkinningWeights(const std::string & geometryName)
```

AST · строки 357–364

```
359 Объявляет — auto it = m_skinningWeights.find(geometryName);
360 Если (it != m_skinningWeights.end())
362   Вызывает m_skinningWeights.erase(it)
```

<a id="sym-488155"></a>

## JointRig2::GetGeometryNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 367 · function

```
std::vector<std::string> JointRig2::GetGeometryNames() const
```

AST · строки 367–375

```
369 Объявляет — std::vector<std::string> names;
370 Перебор — for (auto&& [name, _] : m_skinningWeights)
372   Вызывает names.push_back(name)
374 Возвращает names
```

<a id="sym-488156"></a>

## JointRig2::CheckValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 378 · function

```
void JointRig2::CheckValidity()
```

Передаёт управление CheckSingleRoot без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–378

```
378 Вызывает CheckSingleRoot()
```

<a id="sym-488157"></a>

## JointRig2::CheckSingleRoot

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 381 · function

```
void JointRig2::CheckSingleRoot()
```

AST · строки 381–395

```
383 Объявляет — int numRootJoints = 0;
384 Перебор — for (int parentIndex : m_jointParentIndices)
386   Если (parentIndex < 0)
388     Операция — numRootJoints++
391 Если (numRootJoints != 1)
393   Вызывает CARBON_CRITICAL("The rig containts {} root joints, but only a single one is supported", numRootJoints)
```

<a id="sym-488158"></a>

## JointRig2::GetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 398 · function

```
const SparseMatrix<T> & JointRig2::GetSkinningWeights(const std::string & geometryName) const
```

Границы Ctags · строки 398–406

```
400 Объявляет — auto it = m_skinningWeights.find(geometryName);
401 Если (it != m_skinningWeights.end())
403   Возвращает it->second
405 Вызывает CARBON_CRITICAL("no geometry skin cluster for geometry \"{}\"", geometryName)
```

<a id="sym-488159"></a>

## JointRig2::SetSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 409 · function

```
void JointRig2::SetSkinningWeights(const std::string & geometryName,const SparseMatrix<T> & smat)
```

AST · строки 409–412

```
411 Записывает в m_skinningWeights[geometryName] значение smat
```

<a id="sym-488160"></a>

## JointRig2::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 415 · function

```
void JointRig2::Resample(const std::string & geometryName,const std::vector<int> & newToOldMap)
```

AST · строки 415–429

```
417 Объявляет — auto it = m_skinningWeights.find(geometryName);
418 Если (it != m_skinningWeights.end())
420   Объявляет — const SparseMatrix<T>& oldInfluenceVertices = it->second;
421   Объявляет — SparseMatrix<T> newInfluenceVertices(newToOldMap.size(), oldInfluenceVertices.cols());
422   Цикл — for (size_t i = 0; i < newToOldMap.size(); ++i)
424     Записывает в newInfluenceVertices.row(i) значение oldInfluenceVertices.row(newToOldMap[i])
426   Вызывает newInfluenceVertices.makeCompressed()
427   Записывает в it->second значение newInfluenceVertices
```

<a id="sym-488161"></a>

## JointRig2::RemoveUnusedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 432 · function

```
std::vector<int> JointRig2::RemoveUnusedJoints()
```

AST · строки 432–525

```
435 Объявляет — Eigen::VectorX<T> totalInfluenceWeightsPerJoints = Eigen::VectorX<T>::Zero(NumJoints());
436 Перебор — for (const auto& [_, skinningWeights] : m_skinningWeights)
438   Цикл — for (int vID = 0; vID < int(skinningWeights.rows()); vID++)
440     Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeights, vID); it; ++it)
442       Обновляет totalInfluenceWeightsPerJoints[it.col()] операцией += с it.value()
446 Объявляет — std::vector<bool> used(NumJoints(), false);
447 Цикл — for (int i = 0; i < NumJoints(); ++i)
449   Записывает в used[i] значение (totalInfluenceWeightsPerJoints[i] > 0)
452 Цикл — for (int i = 0; i < NumJoints(); ++i)
454   Если (totalInfluenceWeightsPerJoints[i] > 0)
456     Объявляет — int currIdx = i;
457     Цикл с условием — while (currIdx >= 0)
459       Если (!used[currIdx])
461         Записывает в used[currIdx] значение true
464       Записывает в currIdx значение m_jointParentIndices[currIdx]
470 Объявляет — std::vector<int> oldToNew(NumJoints(), -1);
471 Объявляет — std::vector<int> newToOld;
472 Цикл — for (int i = 0; i < NumJoints(); ++i)
474   Если (used[i])
476     Записывает в oldToNew[i] значение int(newToOld.size())
477     Вызывает newToOld.push_back(i)
480 Объявляет — const int numNewJoints = int(newToOld.size());
481 Вызывает LOG_VERBOSE("reducing rig from {} to {} joints", NumJoints(), numNewJoints)
484 Объявляет — std::vector<std::string> jointNames(numNewJoints);
485 Цикл — for (int i = 0; i < numNewJoints; ++i)
487   Записывает в jointNames[i] значение m_jointNames[newToOld[i]]
489 Записывает в m_jointNames значение jointNames
492 Объявляет — std::vector<int> jointParentIndices(numNewJoints, -1);
493 Цикл — for (int i = 0; i < numNewJoints; ++i)
495   Объявляет — const int oldIndex = newToOld[i];
496   Объявляет — const int oldParentIndex = m_jointParentIndices[oldIndex];
497   Если (oldParentIndex >= 0)
499     Объявляет — const int newParentIndex = oldToNew[oldParentIndex];
500     Записывает в jointParentIndices[i] значение newParentIndex
503 Записывает в m_jointParentIndices значение jointParentIndices
506 Перебор — for (auto& [_, skinningWeights] : m_skinningWeights)
508   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
509   Цикл — for (int vID = 0; vID < int(skinningWeights.rows()); vID++)
511     Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeights, vID); it; ++it)
513       Объявляет — const int newIdx = oldToNew[int(it.col())];
514       Если (newIdx >= 0)
516         Вызывает triplets.push_back(Eigen::Triplet<T>(vID, newIdx, it.value()))
520   Вызывает skinningWeights.resize(skinningWeights.rows(), numNewJoints)
521   Вызывает skinningWeights.setFromTriplets(triplets.begin(), triplets.end())
524 Возвращает newToOld
```

<a id="sym-488162"></a>

## JointRig2::GetSymmetricJointIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/JointRig2.cpp, строка 528 · function

```
std::vector<int> JointRig2::GetSymmetricJointIndices() const
```

AST · строки 528–586

```
530 Объявляет — std::vector<int> symmetricJointIndices(NumJoints(), -1);
531 Цикл — for (int i = 0; i < NumJoints(); ++i)
533   Объявляет — const std::string& jointName = GetJointNames()[i];
534   Объявляет — const std::vector<std::string> tokens = TITAN_NAMESPACE::Split(jointName, "_");
535   Объявляет — std::vector<std::string> mirroredTokens;
536   Перебор — for (const std::string& token : tokens)
538     Если (token == "R")
540       Вызывает mirroredTokens.push_back("L")
542     Иначе
542       Если (token == "r")
544         Вызывает mirroredTokens.push_back("l")
546       Иначе
546         Если (token == "L")
548           Вызывает mirroredTokens.push_back("R")
550         Иначе
550           Если (token == "l")
552             Вызывает mirroredTokens.push_back("r")
554           Иначе
556             Вызывает mirroredTokens.push_back(token)
559   Объявляет — std::string mirrorName;
560   Цикл — for (size_t k = 0; k < mirroredTokens.size(); ++k)
562     Если (k > 0)
564       Вызывает mirrorName.append("_")
566     Вызывает mirrorName.append(mirroredTokens[k])
568   Если (mirrorName != jointName)
570     Объявляет — const int mirrorIndex = TITAN_NAMESPACE::GetItemIndex<std::string>(GetJointNames(), mirrorName);
571     Если (mirrorIndex >= 0)
573       Записывает в symmetricJointIndices[i] значение mirrorIndex
575     Иначе
577       Вызывает CARBON_CRITICAL("no symmetry for {} (searched {})", jointName, mirrorName)
580   Иначе
582     Записывает в symmetricJointIndices[i] значение (int)i
585 Возвращает symmetricJointIndices
```

<a id="sym-488163"></a>

## RBFLogic::Private::Private

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 45 · prototype

```
RBFLogic::Private::Private()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488164"></a>

## RBFLogic::Private::Private

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 46 · prototype

```
RBFLogic::Private::Private(Private &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488165"></a>

## RBFLogic::Private::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 47 · prototype

```
Private & RBFLogic::Private::operator =(Private &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488166"></a>

## RBFLogic::Private::Private

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 49 · function

```
RBFLogic::Private::Private(const Private & other)
```

AST · строки 49–73

```
49 Инициализирует — : driverJointControls{ other.driverJointControls }, solvers{}, poseInputControlIndices{ other.poseInputControlIndices }, poseOutputControlIndices{ other.poseOutputControlIndices }, poseOutputControlWeights{ other.poseOutputControlWeights }, solverPoseIndices{ other.solverPoseIndices }, solverDriverJointIndices{ other.solverDriverJointIndices }, solverNames{ other.solverNames }, poseNames{ other.poseNames }, poseControlNames{ other.poseControlNames }, poseScales{ other.poseScales }, isAutomaticRadius{ other.isAutomaticRadius }, rawTargetValues{ other.rawTargetValues }, jointRepresentations{ other.jointRepresentations }, rawControlCount{ other.rawControlCount }, poseControlOffset{ other.poseControlOffset }, poseControlCount{ other.poseControlCount }, maxDrivingJointsCount{ other.maxDrivingJointsCount }
69 Перебор — for (const auto& solver : other.solvers)
71   Вызывает solvers.push_back(pma::makeScoped<rbfs::RBFSolver>(solver.get()))
```

<a id="sym-488167"></a>

## RBFLogic::Private::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 75 · function

```
Private & RBFLogic::Private::operator =(const Private & rhs)
```

Границы Ctags · строки 75–80

```
77 Объявляет — Private tmp{ rhs };
78 Записывает в *this значение std::move(tmp)
79 Возвращает *this
```

<a id="sym-488168"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 103 · function

```
RBFLogic::RBFLogic()
```

AST · строки 103–104

```
103 Инициализирует — : m{new Private()}
104 Пустое тело функции.
```

<a id="sym-488169"></a>

## RBFLogic::~RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 106 · prototype

```
RBFLogic::~RBFLogic()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488170"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 108 · function

```
RBFLogic::RBFLogic(const RBFLogic<T> & other)
```

AST · строки 108–109

```
108 Инициализирует — : m{new Private(*other.m)}
109 Пустое тело функции.
```

<a id="sym-488171"></a>

## RBFLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 112 · function

```
RBFLogic<T> & RBFLogic::operator =(const RBFLogic<T> & other)
```

Границы Ctags · строки 112–117

```
114 Объявляет — RBFLogic<T> temp(other);
115 Вызывает std::swap(*this, temp)
116 Возвращает *this
```

<a id="sym-488172"></a>

## RBFLogic::RBFLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 119 · prototype

```
RBFLogic::RBFLogic(RBFLogic &&)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488173"></a>

## RBFLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 121 · prototype

```
RBFLogic<T> & RBFLogic::operator =(RBFLogic &&)
```

Явное объявление · строки 121–121

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488174"></a>

## RBFLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 124 · function

```
bool RBFLogic::Init(const dna::Reader * reader)
```

AST · строки 124–246

```
126 Объявляет — const auto jointCount = reader->getJointCount();
127 Объявляет — std::map<std::string, std::uint16_t> jointNameToIdx{};
128 Вызывает m->jointRepresentations.clear()
129 Вызывает m->jointRepresentations.reserve(jointCount)
130 Записывает в m->poseControlOffset значение reader->getRawControlCount() + reader->getPSDCount() + reader->getMLControlCount()
132 Цикл — for (std::uint16_t i = 0; i < jointCount; ++i)
134   Объявляет — std::string jointName = reader->getJointName(i).c_str();
135   Вызывает jointNameToIdx.insert({ jointName, i })
136   Вызывает m->jointRepresentations.push_back(JointRepresentation{ reader->getJointTranslationRepresentation(i), reader->getJointRotationRepresentation(i), reader->getJointScaleRepresentation(i) })
141 Цикл — for (int i = 0; i < reader->getRBFPoseCount(); ++i)
143   Вызывает m->poseNames.push_back(reader->getRBFPoseName(std::uint16_t(i)).c_str())
147 Вызывает m->driverJointControls.Init(reader)
148 Вызывает m->solvers.clear()
149 Вызывает m->poseInputControlIndices.clear()
150 Вызывает m->poseOutputControlIndices.clear()
151 Вызывает m->poseOutputControlWeights.clear()
152 Вызывает m->solverPoseIndices.clear()
153 Вызывает m->solverDriverJointIndices.clear()
154 Вызывает m->solverNames.clear()
155 Вызывает m->poseControlNames.clear()
156 Вызывает m->poseNames.clear()
157 Вызывает m->poseScales.clear()
158 Вызывает m->isAutomaticRadius.clear()
159 Вызывает m->rawTargetValues.clear()
160 Вызывает m->jointRepresentations.clear()
161 Объявляет — const auto solverCount = reader->getRBFSolverCount();
162 Объявляет — const auto poseCount = reader->getRBFPoseCount();
164 Вызывает m->solverPoseIndices.resize(solverCount)
165 Вызывает m->solverDriverJointIndices.resize(solverCount)
166 Вызывает m->poseInputControlIndices.resize(poseCount)
167 Вызывает m->poseOutputControlIndices.resize(poseCount)
168 Вызывает m->poseOutputControlWeights.resize(poseCount)
169 Вызывает m->solverNames.reserve(solverCount)
170 Вызывает m->poseNames.reserve(poseCount)
171 Вызывает m->poseScales.reserve(poseCount)
173 Записывает в m->poseControlCount значение reader->getRBFPoseControlCount()
174 Вызывает m->poseControlNames.reserve(m->poseControlNames.size())
175 Записывает в m->rawControlCount значение reader->getRawControlCount()
177 Цикл — for (std::uint16_t pi = 0u; pi < poseCount; ++pi)
179   Вызывает m->poseNames.push_back(reader->getRBFPoseName(pi).c_str())
180   Вызывает m->poseScales.push_back(reader->getRBFPoseScale(pi))
181   Объявляет — const auto inputIndices = reader->getRBFPoseInputControlIndices(pi);
182   Объявляет — const auto poseWeights = reader->getRBFPoseOutputControlWeights(pi);
183   Объявляет — const auto outputIndices = reader->getRBFPoseOutputControlIndices(pi);
184   Вызывает m->poseInputControlIndices[pi].assign(inputIndices.begin(), inputIndices.end())
185   Вызывает m->poseOutputControlWeights[pi].assign(poseWeights.begin(), poseWeights.end())
186   Вызывает m->poseOutputControlIndices[pi].assign(outputIndices.begin(), outputIndices.end())
189 Цикл — for (std::uint16_t pci = 0u; pci < m->poseControlCount; pci++)
191   Вызывает m->poseControlNames.push_back(reader->getRBFPoseControlName(pci).c_str())
194 Цикл — for (std::uint16_t si = 0u; si < solverCount; ++si)
196   Вызывает m->solverNames.push_back(reader->getRBFSolverName(si).c_str())
197   Если (reader->getRBFSolverDistanceMethod(si) == static_cast<dna::RBFDistanceMethod>(rbfs::RBFDistanceMethod::Euclidean))
199     Вызывает CARBON_CRITICAL("RBFLogic.cpp supports only quaternion based rbf solvers.")
202   Объявляет — auto solverRawControlIndices = reader->getRBFSolverRawControlIndices(si);
203   Цикл — for (std::size_t i = 0; i < solverRawControlIndices.size(); i += 4)
205     Объявляет — int drivingJointIndex = m->driverJointControls.JointIndexFromRawControl(solverRawControlIndices[i]);
206     Если (drivingJointIndex < 0)
208       Вызывает CARBON_CRITICAL("RBFLogic.cpp driving joint missing raw controls, solver index {}", si)
210     Вызывает m->solverDriverJointIndices[si].push_back(static_cast<std::uint16_t>(drivingJointIndex))
212   Объявляет — const std::uint16_t drivingJointCount = static_cast<std::uint16_t>(solverRawControlIndices.size() / 4u);
214   Если (drivingJointCount > m->maxDrivingJointsCount)
216     Записывает в m->maxDrivingJointsCount значение drivingJointCount
219   Объявляет — std::vector<float> targetScales;
220   Объявляет — auto poseIndices = reader->getRBFSolverPoseIndices(si);
221   Вызывает m->solverPoseIndices[si].assign(poseIndices.data(), poseIndices.data() + poseIndices.size())
222   Перебор — for (std::uint16_t pi : m->solverPoseIndices[si])
224     Вызывает targetScales.push_back(m->poseScales[pi])
227   Объявляет — rbfs::RBFSolverRecipe recipe;
228   Записывает в recipe.solverType значение static_cast<rbfs::RBFSolverType>(reader->getRBFSolverType(si))
229   Записывает в recipe.distanceMethod значение static_cast<rbfs::RBFDistanceMethod>(reader->getRBFSolverDistanceMethod(si))
230   Записывает в recipe.normalizeMethod значение static_cast<rbfs::RBFNormalizeMethod>(reader->getRBFSolverNormalizeMethod(si))
231   Записывает в recipe.isAutomaticRadius значение static_cast<rbfs::AutomaticRadius>(reader->getRBFSolverAutomaticRadius(si)) == rbfs::AutomaticRadius::On
232   Вызывает m->isAutomaticRadius.push_back(recipe.isAutomaticRadius)
233   Записывает в recipe.twistAxis значение static_cast<rbfs::TwistAxis>(reader->getRBFSolverTwistAxis(si))
234   Записывает в recipe.weightFunction значение static_cast<rbfs::RBFFunctionType>(reader->getRBFSolverFunctionType(si))
235   Объявляет — const auto radius = reader->getRBFSolverRadius(si);
236   Записывает в recipe.radius значение reader->getRotationUnit() == dna::RotationUnit::degrees ? tdm::radians(radius) : radius
237   Записывает в recipe.rawControlCount значение static_cast<std::uint16_t>(solverRawControlIndices.size())
238   Записывает в recipe.weightThreshold значение reader->getRBFSolverWeightThreshold(si)
239   Записывает в recipe.targetValues значение reader->getRBFSolverRawControlValues(si)
240   Вызывает m->rawTargetValues.push_back(std::vector<float>{ recipe.targetValues.begin(), recipe.targetValues.end() })
241   Записывает в recipe.targetScales значение targetScales
242   Вызывает m->solvers.push_back(pma::makeScoped<rbfs::RBFSolver>(recipe))
245 Возвращает true
```

<a id="sym-488175"></a>

## RBFLogic::Write

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 249 · function

```
void RBFLogic::Write(dna::Writer * writer)
```

AST · строки 249–280

```
251 Цикл — for (std::uint16_t pci = 0u; pci < m->poseControlNames.size(); ++pci)
253   Вызывает writer->setRBFPoseControlName(pci, m->poseControlNames[pci].c_str())
255 Цикл — for (std::uint16_t pi = 0u; pi < m->poseNames.size(); ++pi)
257   Вызывает writer->setRBFPoseName(pi, m->poseNames[pi].c_str())
258   Вызывает writer->setRBFPoseScale(pi, m->poseScales[pi])
259   Вызывает writer->setRBFPoseInputControlIndices(pi, m->poseInputControlIndices[pi].data(), static_cast<std::uint16_t>(m->poseInputControlIndices[pi].size()))
260   Вызывает writer->setRBFPoseOutputControlIndices(pi, m->poseOutputControlIndices[pi].data(), static_cast<std::uint16_t>(m->poseOutputControlIndices[pi].size()))
261   Вызывает writer->setRBFPoseOutputControlWeights(pi, m->poseOutputControlWeights[pi].data(), static_cast<std::uint16_t>(m->poseOutputControlWeights[pi].size()))
263 Цикл — for (std::uint16_t si = 0u; si < m->solverNames.size(); ++si)
265   Вызывает writer->setRBFSolverName(si, m->solverNames[si].c_str())
266   Объявляет — auto solverRawControlIndices = SolverRawControlIndices(si);
267   Вызывает writer->setRBFSolverRawControlIndices(si, solverRawControlIndices.data(), static_cast<std::uint16_t>(solverRawControlIndices.size()))
268   Вызывает writer->setRBFSolverPoseIndices(si, m->solverPoseIndices[si].data(), static_cast<std::uint16_t>(m->solverPoseIndices[si].size()))
269   Вызывает writer->setRBFSolverRawControlValues(si, m->rawTargetValues[si].data(), static_cast<std::uint16_t>(m->rawTargetValues[si].size()))
270   Вызывает writer->setRBFSolverType(si, static_cast<dna::RBFSolverType>(m->solvers[si]->getSolverType()))
271   Вызывает writer->setRBFSolverRadius(si, m->solvers[si]->getRadius())
272   Объявляет — dna::AutomaticRadius automaticRadius = m->isAutomaticRadius[si] ? dna::AutomaticRadius::On : dna::AutomaticRadius::Off;
273   Вызывает writer->setRBFSolverAutomaticRadius(si, automaticRadius)
274   Вызывает writer->setRBFSolverWeightThreshold(si, m->solvers[si]->getWeightThreshold())
275   Вызывает writer->setRBFSolverDistanceMethod(si, static_cast<dna::RBFDistanceMethod>(m->solvers[si]->getDistanceMethod()))
276   Вызывает writer->setRBFSolverNormalizeMethod(si, static_cast<dna::RBFNormalizeMethod>(m->solvers[si]->getNormalizeMethod()))
277   Вызывает writer->setRBFSolverFunctionType(si, static_cast<dna::RBFFunctionType>(m->solvers[si]->getWeightFunction()))
278   Вызывает writer->setRBFSolverTwistAxis(si, static_cast<dna::TwistAxis>(m->solvers[si]->getTwistAxis()))
```

<a id="sym-488176"></a>

## RBFLogic::EvaluatePoseControlsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 283 · function

```
DiffData<T> RBFLogic::EvaluatePoseControlsFromJoints(const DiffData<T> & joints,bool withJointScaling) const
```

AST · строки 283–332

```
285 Объявляет — std::vector<float> rbfInput(m->maxDrivingJointsCount * 4u);
286 Объявляет — const auto rbfSolverCount = m->poseNames.size();
287 Объявляет — std::vector<float> solverIntermediateBuffer(rbfSolverCount);
288 Объявляет — std::vector<float> solverOutputBuffer(rbfSolverCount);
290 Объявляет — Vector<T> poseControls = Vector<T>::Zero(PoseControlCount());
291 Объявляет — auto getJointQuaternion = [&](int index) -> tdm::quat<T> { const tdm::rad<T> x(joints.Value()[index * (withJointScaling ? 9 : 6) + 3u]); const tdm::rad<T> y(joints.Value()[index * (withJointScaling ? 9 : 6) + 4u]); const tdm::rad<T> z(joints.Value()[index * (withJointScaling ? 9 : 6) + 5u]); return tdm::quat<T>(tdm::rad3<T> { x, y, z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive}); };
298 Цикл — for (std::uint16_t si = 0u; si < m->solvers.size(); ++si)
300   Объявляет — const auto& solver = m->solvers[si];
301   Объявляет — const auto solverPoseCount = solver->getTargetCount();
303   Цикл — for(std::size_t i = 0; i < m->solverDriverJointIndices[si].size(); i+=4)
305     Объявляет — tdm::quat<T> q = getJointQuaternion(m->solverDriverJointIndices[si][i]);
306     Записывает в rbfInput[i + 0] значение static_cast<float>(q.x)
307     Записывает в rbfInput[i + 1] значение static_cast<float>(q.y)
308     Записывает в rbfInput[i + 2] значение static_cast<float>(q.z)
309     Записывает в rbfInput[i + 3] значение static_cast<float>(q.w)
312   Вызывает solver->solve(av::ArrayView<float>{ rbfInput.data(), m->solverDriverJointIndices[si].size()*4 }, av::ArrayView<float>{ solverIntermediateBuffer.data(), solverPoseCount }, av::ArrayView<float>{ solverOutputBuffer.data(), solverPoseCount })
316   Цикл — for (std::size_t i = 0u; i < m->solverPoseIndices[si].size(); ++i)
318     Объявляет — const float poseWeight = solverOutputBuffer[i];
319     Объявляет — const std::uint16_t pi = m->solverPoseIndices[si][i];
320     Объявляет — const auto& controlOutputIndices = m->poseOutputControlIndices[pi];
321     Объявляет — const auto& controlOutputWeights = m->poseOutputControlWeights[pi];
322     Цикл — for (std::size_t pci = 0u; pci < controlOutputWeights.size(); ++pci)
325       Объявляет — const std::uint16_t controlIndex = controlOutputIndices[pci] - m->poseControlOffset;
326       Обновляет poseControls[controlIndex] операцией += с poseWeight * controlOutputWeights[pci]
331 Возвращает DiffData<T>(std::move(poseControls))
```

<a id="sym-488177"></a>

## RBFLogic::EvaluatePoseControlsFromJoints::__anond8e320120202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 291 · function

```
tdm::quat<T> RBFLogic::EvaluatePoseControlsFromJoints::__anond8e320120202(int index)
```

Лямбда AST · строки 291–296

```
291 Захват лямбды — [&]
292 Объявляет — const tdm::rad<T> x(joints.Value()[index * (withJointScaling ? 9 : 6) + 3u]);
293 Объявляет — const tdm::rad<T> y(joints.Value()[index * (withJointScaling ? 9 : 6) + 4u]);
294 Объявляет — const tdm::rad<T> z(joints.Value()[index * (withJointScaling ? 9 : 6) + 5u]);
295 Возвращает tdm::quat<T>(tdm::rad3<T> { x, y, z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive})
```

<a id="sym-488178"></a>

## RBFLogic::EvaluatePoseControlsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 335 · function

```
DiffData<T> RBFLogic::EvaluatePoseControlsFromRawControls(const DiffData<T> & rawControls) const
```

AST · строки 335–382

```
337 Объявляет — std::vector<float> rbfInput(m->maxDrivingJointsCount * 4u);
338 Объявляет — const auto rbfSolverCount = m->poseNames.size();
339 Объявляет — std::vector<float> solverIntermediateBuffer(rbfSolverCount);
340 Объявляет — std::vector<float> solverOutputBuffer(rbfSolverCount);
342 Объявляет — Vector<T> poseControls = Vector<T>::Zero(PoseControlCount());
343 Цикл — for (std::uint16_t si = 0u; si < m->solvers.size(); ++si)
345   Объявляет — const auto& solver = m->solvers[si];
346   Объявляет — const auto solverPoseCount = solver->getTargetCount();
347   Объявляет — auto solverRawControlIndices = SolverRawControlIndices(si);
348   Цикл — for(std::size_t i = 0; i < solverRawControlIndices.size(); i+=4)
350     Записывает в rbfInput[i + 0] значение static_cast<float>(rawControls.Value()[solverRawControlIndices[i + 0]])
351     Записывает в rbfInput[i + 1] значение static_cast<float>(rawControls.Value()[solverRawControlIndices[i + 1]])
352     Записывает в rbfInput[i + 2] значение static_cast<float>(rawControls.Value()[solverRawControlIndices[i + 2]])
353     Записывает в rbfInput[i + 3] значение static_cast<float>(rawControls.Value()[solverRawControlIndices[i + 3]])
356   Вызывает solver->solve(av::ArrayView<float>{ rbfInput.data(), solverRawControlIndices.size() }, av::ArrayView<float>{ solverIntermediateBuffer.data(), solverPoseCount }, av::ArrayView<float>{ solverOutputBuffer.data(), solverPoseCount })
360   Цикл — for (std::size_t i = 0u; i < m->solverPoseIndices[si].size(); ++i)
362     Объявляет — const float poseWeight = solverOutputBuffer[i];
363     Объявляет — const std::uint16_t pi = m->solverPoseIndices[si][i];
364     Объявляет — const auto& controlOutputIndices = m->poseOutputControlIndices[pi];
365     Объявляет — const auto& controlOutputWeights = m->poseOutputControlWeights[pi];
366     Объявляет — const auto& controlInputIndices = m->poseInputControlIndices[pi];
367     Объявляет — float inputWeight = 1.0f;
368     Перебор — for (std::uint16_t inputIndex : controlInputIndices)
370       Обновляет inputWeight операцией *= с static_cast<float>(rawControls.Value()[inputIndex])
372     Цикл — for (std::size_t pci = 0u; pci < controlOutputWeights.size(); ++pci)
375       Объявляет — const std::uint16_t controlIndex = controlOutputIndices[pci] - m->poseControlOffset;
376       Обновляет poseControls[controlIndex] операцией += с poseWeight * controlOutputWeights[pci] * inputWeight
381 Возвращает DiffData<T>(std::move(poseControls))
```

<a id="sym-488179"></a>

## RBFLogic::GetSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 385 · function

```
const SolverPtr & RBFLogic::GetSolver(int solverIndex) const
```

Возвращает результат индексирования m->solvers значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->solvers.

Границы Ctags · строки 385–388

```
387 Возвращает m->solvers[solverIndex]
```

<a id="sym-488180"></a>

## RBFLogic::RBFSolvers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 391 · function

```
const std::vector<SolverPtr> & RBFLogic::RBFSolvers() const
```

Границы Ctags · строки 391–394

```
393 Возвращает m->solvers
```

<a id="sym-488181"></a>

## RBFLogic::SolverNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 397 · function

```
const std::vector<std::string> & RBFLogic::SolverNames() const
```

Границы Ctags · строки 397–400

```
399 Возвращает m->solverNames
```

<a id="sym-488182"></a>

## RBFLogic::SolverRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 403 · function

```
std::vector<std::uint16_t> RBFLogic::SolverRawControlIndices(int solverIndex) const
```

AST · строки 403–420

```
405 Если (solverIndex >= static_cast<int>(m->solverDriverJointIndices.size()))
407   Вызывает CARBON_CRITICAL("Solver index out of range: %s", solverIndex)
409 Объявляет — const auto& mappings = m->driverJointControls.Mappings();
410 Объявляет — const auto& driverJointIndices = m->solverDriverJointIndices[solverIndex];
411 Объявляет — std::vector<std::uint16_t> solverRawControlIndices;
412 Перебор — for(std::uint16_t driverJoint : driverJointIndices)
414   Вызывает solverRawControlIndices.push_back(mappings.at(driverJoint).rawX)
415   Вызывает solverRawControlIndices.push_back(mappings.at(driverJoint).rawY)
416   Вызывает solverRawControlIndices.push_back(mappings.at(driverJoint).rawZ)
417   Вызывает solverRawControlIndices.push_back(mappings.at(driverJoint).rawW)
419 Возвращает solverRawControlIndices
```

<a id="sym-488183"></a>

## RBFLogic::SolverPoseIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 423 · function

```
const std::vector<std::uint16_t> & RBFLogic::SolverPoseIndices(int solverIndex) const
```

Возвращает результат индексирования m->solverPoseIndices значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->solverPoseIndices.

Границы Ctags · строки 423–426

```
425 Возвращает m->solverPoseIndices[solverIndex]
```

<a id="sym-488184"></a>

## RBFLogic::PoseControlOffset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 429 · function

```
std::uint16_t RBFLogic::PoseControlOffset() const
```

AST · строки 429–432

```
431 Возвращает m->poseControlOffset
```

<a id="sym-488185"></a>

## RBFLogic::PoseOutputControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 435 · function

```
const std::vector<std::uint16_t> & RBFLogic::PoseOutputControlIndices(int poseIndex) const
```

Возвращает результат индексирования m->poseOutputControlIndices значением poseIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->poseOutputControlIndices.

Границы Ctags · строки 435–438

```
437 Возвращает m->poseOutputControlIndices[poseIndex]
```

<a id="sym-488186"></a>

## RBFLogic::PoseOutputControlName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 441 · function

```
const std::string & RBFLogic::PoseOutputControlName(int poseOutputControlIndex) const
```

Границы Ctags · строки 441–452

```
443 Объявляет — int actualIndex = poseOutputControlIndex - m->poseControlOffset;
444 Если (actualIndex < 0)
446   Вызывает CARBON_CRITICAL("RBFLogic poseOutputControl index out of bound of actual indices {}, index should be in range of {}-{}", poseOutputControlIndex, m->poseControlOffset, m->poseControlOffset + m->poseControlNames.size())
451 Возвращает m->poseControlNames[actualIndex]
```

<a id="sym-488187"></a>

## RBFLogic::PoseNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 455 · function

```
const std::vector<std::string> & RBFLogic::PoseNames() const
```

Границы Ctags · строки 455–458

```
457 Возвращает m->poseNames
```

<a id="sym-488188"></a>

## RBFLogic::PoseControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 461 · function

```
const std::vector<std::string> & RBFLogic::PoseControlNames() const
```

Границы Ctags · строки 461–464

```
463 Возвращает m->poseControlNames
```

<a id="sym-488189"></a>

## RBFLogic::SolverRawTargetValues

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 467 · function

```
const std::vector<float> & RBFLogic::SolverRawTargetValues(int solverIndex) const
```

Возвращает результат индексирования m->rawTargetValues значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->rawTargetValues.

Границы Ctags · строки 467–470

```
469 Возвращает m->rawTargetValues[solverIndex]
```

<a id="sym-488190"></a>

## RBFLogic::SolverAutomaticRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 473 · function

```
bool RBFLogic::SolverAutomaticRadius(int solverIndex) const
```

Возвращает результат индексирования m->isAutomaticRadius значением solverIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m->isAutomaticRadius.

AST · строки 473–476

```
475 Возвращает m->isAutomaticRadius[solverIndex]
```

<a id="sym-488191"></a>

## RBFLogic::GetDriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 479 · function

```
const DriverJointControls & RBFLogic::GetDriverJointControls() const
```

Границы Ctags · строки 479–482

```
481 Возвращает m->driverJointControls
```

<a id="sym-488192"></a>

## RBFLogic::SetSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 485 · function

```
void RBFLogic::SetSolver(int solverIndex,const std::string & solverName,const std::vector<std::uint16_t> & poseIndices,rbfs::RBFSolverRecipe recipe)
```

AST · строки 485–496

```
487 Если (solverIndex > static_cast<int>(m->solvers.size()))
489   Вызывает CARBON_CRITICAL("RBFLogic::SetSolver solverIndex={} out of bounds, solvers.size()={} ", solverIndex, m->solvers.size())
491 Записывает в m->solverNames[solverIndex] значение solverName
492 Вызывает m->solverPoseIndices[solverIndex].assign(poseIndices.data(), poseIndices.data() + poseIndices.size())
493 Записывает в m->isAutomaticRadius[solverIndex] значение recipe.isAutomaticRadius
494 Записывает в m->rawTargetValues[solverIndex] значение std::vector<float>{ recipe.targetValues.begin(), recipe.targetValues.end() }
495 Записывает в m->solvers[solverIndex] значение pma::makeScoped<rbfs::RBFSolver>(recipe)
```

<a id="sym-488193"></a>

## RBFLogic::PoseControlCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 499 · function

```
std::uint16_t RBFLogic::PoseControlCount() const
```

AST · строки 499–502

```
501 Возвращает m->poseControlCount
```

<a id="sym-488194"></a>

## RBFLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 505 · function

```
void RBFLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

AST · строки 505–550

```
507 Объявляет — std::vector<JointRepresentation> jointRepresentations;
508 Вызывает jointRepresentations.reserve(newToOldJointMapping.size())
509 Объявляет — const auto oldToNew = [&](int oldJointIndex) { for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx) { if (newToOldJointMapping[newIdx] == oldJointIndex) { return newIdx; } } return -1; };
520 Цикл — for (int newIdx = 0; newIdx < int(newToOldJointMapping.size()); ++newIdx)
522   Объявляет — const int oldIdx = newToOldJointMapping[newIdx];
523   Если (oldIdx < (int)m->jointRepresentations.size())
525     Вызывает jointRepresentations.push_back(m->jointRepresentations[oldIdx])
529 Цикл — for (std::size_t si = 0; si < m->solverDriverJointIndices.size(); ++si)
531   Цикл — for (std::size_t i = 0; i < m->solverDriverJointIndices[si].size(); ++i)
533     Объявляет — int oldIndex = static_cast<int>(m->solverDriverJointIndices[si][i]);
534     Объявляет — int newIndex = oldToNew(oldIndex);
535     Если (newIndex < 0)
537       Объявляет — const std::string jointName = m->driverJointControls.Mappings().at(oldIndex).jointName;
538       Вызывает CARBON_CRITICAL("Removing joint {} that is bound to solver {}", jointName, si)
540     Записывает в m->solverDriverJointIndices[si][i] значение static_cast<std::uint16_t>(newIndex)
544 Вызывает m->driverJointControls.RemoveJoints(newToOldJointMapping)
546 Вызывает LOG_VERBOSE("remove {} out of {} RBFLogic::jointRepresentations", m->jointRepresentations.size() - jointRepresentations.size(), m->jointRepresentations.size())
549 Записывает в m->jointRepresentations значение jointRepresentations
```

<a id="sym-488195"></a>

## RBFLogic::RemoveJoints::__anond8e320120302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RBFLogic.cpp, строка 509 · function

```
RBFLogic::RemoveJoints::__anond8e320120302(int oldJointIndex)
```

Лямбда AST · строки 509–518

```
509 Захват лямбды — [&]
510 Цикл — for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx)
512   Если (newToOldJointMapping[newIdx] == oldJointIndex)
514     Возвращает newIdx
517 Возвращает -1
```

<a id="sym-488196"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–16

```
16 Пустое тело функции.
```

<a id="sym-488197"></a>

## Rig::~Rig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 19 · function

```
Rig::~Rig()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-488198"></a>

## Rig::VerifyTopology

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 23 · function

```
bool Rig::VerifyTopology(const Mesh<T> & topology) const
```

AST · строки 23–99

```
25 Если (GetBaseMesh().NumVertices() != topology.NumVertices())
27   Вызывает LOG_ERROR("tracking rig mesh does not have same number of vertices as the requested topology: {} vs {}", GetBaseMesh().NumVertices(), topology.NumVertices())
30   Возвращает false
32 Если ((GetBaseMesh().NumQuads() != topology.NumQuads()) || (GetBaseMesh().Quads() != topology.Quads()))
34   Вызывает LOG_ERROR("tracking rig has different quad topology compared to the requested topology: {} vs {}", GetBaseMesh().NumQuads(), topology.NumQuads())
35   Возвращает false
37 Если ((GetBaseMesh().NumTriangles() != topology.NumTriangles()) || (GetBaseMesh().Triangles() != topology.Triangles()))
39   Вызывает LOG_ERROR("tracking rig has different triangle topology compared to the requested topology: {} vs {}", GetBaseMesh().NumTriangles(), topology.NumTriangles())
42   Возвращает false
44 Если (GetBaseMesh().NumTexQuads() != topology.NumTexQuads())
46   Вызывает LOG_ERROR("tracking rig has different texture quad topology compared to the requested topology: {} vs {}", GetBaseMesh().NumTexQuads(), topology.NumTexQuads())
49   Возвращает false
51 Если (GetBaseMesh().NumTexTriangles() != topology.NumTexTriangles())
53   Вызывает LOG_ERROR("tracking rig has different texture triangle topology compared to the requested topology: {} vs {}", GetBaseMesh().NumTexTriangles(), topology.NumTexTriangles())
56   Возвращает false
58 Если (GetBaseMesh().NumTexcoords() != topology.NumTexcoords())
60   Вызывает LOG_ERROR("tracking rig has different texcoordinates compared to the requested topology: {} vs {}", GetBaseMesh().NumTexcoords(), topology.NumTexcoords())
63   Возвращает false
66 Объявляет — T maxUVDiff = 0;
67 Цикл — for (int i = 0; i < GetBaseMesh().NumTexQuads(); ++i)
69   Объявляет — Eigen::Matrix<T, 2, 4> uvs1, uvs2;
70   Цикл — for (int k = 0; k < 4; ++k)
72     Записывает в uvs1.col(k) значение GetBaseMesh().Texcoords().col(GetBaseMesh().TexQuads()(k, i))
74   Цикл — for (int k = 0; k < 4; ++k)
76     Записывает в uvs2.col(k) значение topology.Texcoords().col(topology.TexQuads()(k, i))
78   Записывает в maxUVDiff значение std::max<T>(maxUVDiff, (uvs1 - uvs2).cwiseAbs().maxCoeff())
80 Цикл — for (int i = 0; i < GetBaseMesh().NumTexTriangles(); ++i)
82   Объявляет — Eigen::Matrix<T, 2, 3> uvs1, uvs2;
83   Цикл — for (int k = 0; k < 3; ++k)
85     Записывает в uvs1.col(k) значение GetBaseMesh().Texcoords().col(GetBaseMesh().TexTriangles()(k, i))
87   Цикл — for (int k = 0; k < 3; ++k)
89     Записывает в uvs2.col(k) значение topology.Texcoords().col(topology.TexTriangles()(k, i))
91   Записывает в maxUVDiff значение std::max<T>(maxUVDiff, (uvs1 - uvs2).cwiseAbs().maxCoeff())
93 Если (maxUVDiff > T(1e-6))
95   Вызывает LOG_ERROR("tracking rig has different texcoordinate values compared to the requested topology: difference {}", maxUVDiff)
96   Возвращает false
98 Возвращает true
```

<a id="sym-488199"></a>

## Rig::LoadRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 102 · function

```
bool Rig::LoadRig(const std::string & DNAFilename,bool withJointScaling,std::map<std::string,typename RigGeometry<T>::ErrorInfo> * errorInfo)
```

AST · строки 102–112

```
104 Объявляет — std::shared_ptr<const RigLogicDNAResource> dnaResource = RigLogicDNAResource::LoadDNA(DNAFilename, /*retain=*/false);
105 Если (!dnaResource)
107   Вызывает LOG_ERROR("failed to open dnafile {}", DNAFilename)
108   Возвращает false
111 Возвращает LoadRig(dnaResource->Stream(), withJointScaling, errorInfo)
```

<a id="sym-488200"></a>

## Rig::LoadRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 115 · function

```
bool Rig::LoadRig(const dna::Reader * DNAStream,bool withJointScaling,std::map<std::string,typename RigGeometry<T>::ErrorInfo> * errorInfo)
```

AST · строки 115–142

```
117 Объявляет — auto memoryResource = MEM_RESOURCE;
118 Объявляет — pma::PolyAllocator<RigLogic<T>> rlPolyAlloc{ memoryResource };
119 Объявляет — pma::PolyAllocator<RigGeometry<T>> rgPolyAlloc{ memoryResource };
120 Объявляет — std::shared_ptr<RigLogic<T>> rigLogic = std::allocate_shared<RigLogic<T>>(rlPolyAlloc);
121 Объявляет — std::shared_ptr<RigGeometry<T>> rigGeometry = std::allocate_shared<RigGeometry<T>>(rgPolyAlloc);
122 Если (!rigLogic->Init(DNAStream, withJointScaling))
124   Вызывает LOG_ERROR("failed to load riglogic from dnastream")
125   Возвращает false
127 Если (!rigGeometry->Init(DNAStream, rigLogic->WithJointScaling(), errorInfo))
129   Вызывает LOG_ERROR("failed to load riggeometry from dnastream")
130   Возвращает false
132 Записывает в m_rigLogic значение rigLogic
133 Записывает в m_rigGeometry значение rigGeometry
136 Записывает в m_baseMesh значение m_rigGeometry->GetMesh(0)
137 Записывает в m_baseMeshTriangulated значение m_baseMesh
138 Вызывает m_baseMeshTriangulated.Triangulate()
139 Вызывает m_baseMeshTriangulated.CalculateVertexNormals()
141 Возвращает true
```

<a id="sym-488201"></a>

## Rig::Rig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 145 · function

```
Rig::Rig(const std::shared_ptr<const RigLogic<T>> & rigLogic,const std::shared_ptr<const RigGeometry<T>> & rigGeometry)
```

AST · строки 145–154

```
145 Инициализирует — : m_rigLogic(rigLogic), m_rigGeometry(rigGeometry)
150 Записывает в m_baseMesh значение m_rigGeometry->GetMesh(0)
151 Записывает в m_baseMeshTriangulated значение m_baseMesh
152 Вызывает m_baseMeshTriangulated.Triangulate()
153 Вызывает m_baseMeshTriangulated.CalculateVertexNormals()
```

<a id="sym-488202"></a>

## Rig::UpdateBaseMeshTriangulation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 158 · function

```
void Rig::UpdateBaseMeshTriangulation(const Mesh<T> & triangulatedMesh)
```

AST · строки 158–168

```
160 Если ((triangulatedMesh.NumTriangles() != m_baseMeshTriangulated.NumTriangles()) || (triangulatedMesh.NumTexTriangles() != m_baseMeshTriangulated.NumTexTriangles()))
163   Вызывает CARBON_CRITICAL("triangulated mesh does not match base mesh")
166 Вызывает m_baseMeshTriangulated.SetTriangles(triangulatedMesh.Triangles())
167 Вызывает m_baseMeshTriangulated.SetTexTriangles(triangulatedMesh.TexTriangles())
```

<a id="sym-488203"></a>

## Rig::GetGuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 171 · function

```
const std::vector<std::string> & Rig::GetGuiControlNames() const
```

Границы Ctags · строки 171–178

```
173 Если (!m_rigLogic)
175   Вызывает CARBON_CRITICAL("rig is not valid")
177 Возвращает m_rigLogic->GuiControlNames()
```

<a id="sym-488204"></a>

## Rig::GetRawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 181 · function

```
const std::vector<std::string> & Rig::GetRawControlNames() const
```

Границы Ctags · строки 181–188

```
183 Если (!m_rigLogic)
185   Вызывает CARBON_CRITICAL("rig is not valid")
187 Возвращает m_rigLogic->RawControlNames()
```

<a id="sym-488205"></a>

## Rig::EvaluateVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 191 · function

```
void Rig::EvaluateVertices(const Eigen::VectorX<T> & controls,int lod,const std::vector<int> & meshIndices,typename RigGeometry<T>::State & state,ControlsType controlsType) const
```

AST · строки 191–202

```
197 Объявляет — const DiffData<T> rawControls = (controlsType == ControlsType::GuiControls) ? m_rigLogic->EvaluateRawControls(controls) : DiffData<T>(controls);
198 Объявляет — const DiffData<T> psd = m_rigLogic->EvaluatePSD(rawControls);
199 Объявляет — const DiffData<T> joints = m_rigLogic->EvaluateJoints(psd, lod);
200 Объявляет — const DiffDataAffine<T, 3, 3> rigid;
201 Вызывает m_rigGeometry->EvaluateRigGeometry(rigid, joints, psd, meshIndices, state)
```

<a id="sym-488206"></a>

## Rig::EvaluateVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 205 · function

```
std::vector<Eigen::Matrix<T,3,-1>> Rig::EvaluateVertices(const Eigen::VectorX<T> & controls,int lod,const std::vector<int> & meshIndices,ControlsType controlsType) const
```

AST · строки 205–219

```
210 Объявляет — typename RigGeometry<T>::State state;
211 Вызывает EvaluateVertices(controls, lod, meshIndices, state, controlsType)
213 Объявляет — std::vector<Eigen::Matrix<T, 3, -1>> vectorOfVertices;
214 Перебор — for (const auto& result : state.Vertices())
216   Вызывает vectorOfVertices.emplace_back(result.Matrix())
218 Возвращает vectorOfVertices
```

<a id="sym-488207"></a>

## Rig::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 222 · function

```
void Rig::ReduceToLOD0Only()
```

AST · строки 222–234

```
224 Объявляет — auto newRigLogic = m_rigLogic->Clone();
225 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
227 Вызывает newRigLogic->ReduceToLOD0Only()
228 Вызывает newRigGeometry->ReduceToLOD0Only()
230 Вызывает newRigGeometry->RemoveUnusedJoints(*newRigLogic)
232 Записывает в m_rigLogic значение newRigLogic
233 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488208"></a>

## Rig::MakeBlendshapeOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 237 · function

```
void Rig::MakeBlendshapeOnly()
```

AST · строки 237–245

```
239 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
240 Объявляет — auto newRigLogic = m_rigLogic->Clone();
241 Вызывает newRigGeometry->MakeBlendshapeOnly(*newRigLogic)
242 Вызывает newRigGeometry->RemoveUnusedJoints(*newRigLogic)
243 Записывает в m_rigGeometry значение newRigGeometry
244 Записывает в m_rigLogic значение newRigLogic
```

<a id="sym-488209"></a>

## Rig::ReduceToMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 248 · function

```
void Rig::ReduceToMeshes(const std::vector<int> & meshIndices)
```

AST · строки 248–256

```
250 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
251 Объявляет — auto newRigLogic = m_rigLogic->Clone();
252 Вызывает newRigGeometry->ReduceToMeshes(meshIndices)
253 Вызывает newRigGeometry->RemoveUnusedJoints(*newRigLogic)
254 Записывает в m_rigGeometry значение newRigGeometry
255 Записывает в m_rigLogic значение newRigLogic
```

<a id="sym-488210"></a>

## Rig::RemoveBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 259 · function

```
void Rig::RemoveBlendshapes(const std::vector<int> & meshIndices)
```

AST · строки 259–264

```
261 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
262 Вызывает newRigGeometry->RemoveBlendshapes(meshIndices)
263 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488211"></a>

## Rig::ReduceToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 267 · function

```
void Rig::ReduceToGuiControls(const std::vector<int> & guiControls)
```

AST · строки 267–272

```
269 Объявляет — auto newRigLogic = m_rigLogic->Clone();
270 Вызывает newRigLogic->ReduceToGuiControls(guiControls)
271 Записывает в m_rigLogic значение newRigLogic
```

<a id="sym-488212"></a>

## Rig::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 275 · function

```
void Rig::Resample(const std::map<int,std::vector<int>> & vertexIndicesMap)
```

AST · строки 275–290

```
277 Если (vertexIndicesMap.empty())
277   Завершает вызов без значения
279 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
280 Перебор — for (const auto& [meshIndex, vertexIndices] : vertexIndicesMap)
282   Вызывает newRigGeometry->Resample(meshIndex, vertexIndices)
283   Если (meshIndex == 0)
285     Вызывает m_baseMesh.Resample(vertexIndices)
286     Вызывает m_baseMeshTriangulated.Resample(vertexIndices)
289 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488213"></a>

## Rig::SetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 293 · function

```
void Rig::SetMesh(int meshIndex,const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 293–298

```
295 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
296 Вызывает newRigGeometry->SetMesh(meshIndex, vertices)
297 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488214"></a>

## Rig::Translate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 301 · function

```
void Rig::Translate(const Eigen::Vector3<T> & translation)
```

AST · строки 301–309

```
303 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
304 Вызывает newRigGeometry->Translate(translation)
305 Записывает в m_rigGeometry значение newRigGeometry
307 Вызывает m_baseMesh.SetVertices(m_baseMesh.Vertices().colwise() - translation)
308 Вызывает m_baseMeshTriangulated.SetVertices(m_baseMesh.Vertices())
```

<a id="sym-488215"></a>

## Rig::Mirror

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 312 · function

```
void Rig::Mirror(const std::map<std::string,std::vector<int>> & symmetries,const std::map<std::string,std::vector<std::pair<int,T>>> & meshRoots)
```

AST · строки 312–322

```
314 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
315 Объявляет — auto newRigLogic = m_rigLogic->Clone();
316 Вызывает newRigGeometry->Mirror(symmetries, meshRoots, *newRigLogic)
317 Записывает в m_rigGeometry значение newRigGeometry
318 Записывает в m_rigLogic значение newRigLogic
320 Вызывает m_baseMesh.SetVertices(m_rigGeometry->GetMesh(m_rigGeometry->HeadMeshIndex(/*lod=*/0)).Vertices())
321 Вызывает m_baseMeshTriangulated.SetVertices(m_baseMesh.Vertices())
```

<a id="sym-488216"></a>

## Rig::UpdateRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 325 · function

```
void Rig::UpdateRestOrientationEuler(const Eigen::Matrix<T,3,-1> & restOrientationEuler)
```

AST · строки 325–332

```
327 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
328 Объявляет — auto newRigLogic = m_rigLogic->Clone();
329 Вызывает newRigGeometry->UpdateRestOrientationEuler(restOrientationEuler, *newRigLogic)
330 Записывает в m_rigGeometry значение newRigGeometry
331 Записывает в m_rigLogic значение newRigLogic
```

<a id="sym-488217"></a>

## Rig::UpdateRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 335 · function

```
void Rig::UpdateRestPose(const Eigen::Matrix<T,3,-1> & restPose,CoordinateSystem coordinateSystem)
```

AST · строки 335–340

```
337 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
338 Вызывает newRigGeometry->SetRestPose(restPose, coordinateSystem)
339 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488218"></a>

## Rig::CreateSubdivision

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/Rig.cpp, строка 344 · function

```
void Rig::CreateSubdivision(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights,int meshIndex)
```

AST · строки 344–349

```
346 Объявляет — auto newRigGeometry = m_rigGeometry->Clone();
347 Вызывает newRigGeometry->CreateSubdivision(subdivisionTopology, stencilWeights, meshIndex)
348 Записывает в m_rigGeometry значение newRigGeometry
```

<a id="sym-488219"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 31 · prototype

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-488220"></a>

## RigGeometry::State::~State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 35 · prototype

```
RigGeometry::State::~State()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488221"></a>

## RigGeometry::State::State

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 36 · prototype

```
RigGeometry::State::State(State &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488222"></a>

## RigGeometry::State::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 38 · prototype

```
RigGeometry<T>::State & RigGeometry::State::operator =(State &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488223"></a>

## RigGeometry::State::Vertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 41 · function

```
const std::vector<DiffDataMatrix<T,3,-1>> & RigGeometry::State::Vertices() const
```

Границы Ctags · строки 41–44

```
43 Возвращает m_vertices
```

<a id="sym-488224"></a>

## RigGeometry::State::BlendshapeVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 47 · function

```
const Eigen::Matrix<T,3,-1> & RigGeometry::State::BlendshapeVertices(int meshIndex) const
```

Границы Ctags · строки 47–54

```
49 Если (meshIndex >= (int)m_meshJacobianData.size())
51   Вызывает CARBON_CRITICAL("mesh index {} is not valid", meshIndex)
53 Возвращает m_meshJacobianData[meshIndex].blendshapeVertices
```

<a id="sym-488225"></a>

## RigGeometry::State::MeshIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 57 · function

```
const std::vector<int> & RigGeometry::State::MeshIndices() const
```

Границы Ctags · строки 57–60

```
59 Возвращает m_meshIndices
```

<a id="sym-488226"></a>

## RigGeometry::State::GetWorldMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 63 · function

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetWorldMatrix(int jointIndex) const
```

Границы Ctags · строки 63–66

```
65 Возвращает m_worldMatrices[jointIndex].matrix()
```

<a id="sym-488227"></a>

## RigGeometry::State::GetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 69 · function

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetLocalMatrix(int jointIndex) const
```

Границы Ctags · строки 69–72

```
71 Возвращает m_localMatrices[jointIndex].matrix()
```

<a id="sym-488228"></a>

## RigGeometry::State::GetSkinningMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 76 · function

```
Eigen::Matrix<T,4,4> RigGeometry::State::GetSkinningMatrix(int jointIndex) const
```

Границы Ctags · строки 76–79

```
78 Возвращает m_skinningMatrices[jointIndex].matrix()
```

<a id="sym-488229"></a>

## RigGeometry::State::GetAllSkinningMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 83 · function

```
std::vector<Eigen::Matrix<T,4,4>> RigGeometry::State::GetAllSkinningMatrices() const
```

Границы Ctags · строки 83–93

```
85 Объявляет — std::vector<Eigen::Matrix<T, 4, 4>> skinningMatrices(m_skinningMatrices.size());
87 Цикл — for (int i = 0; i < (int)m_skinningMatrices.size(); ++i)
89   Записывает в skinningMatrices[i] значение m_skinningMatrices[i].matrix()
92 Возвращает skinningMatrices
```

<a id="sym-488230"></a>

## RigGeometry::State::SetLocalMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 96 · function

```
void RigGeometry::State::SetLocalMatrix(int jointIndex,const Eigen::Matrix<T,4,4> & jointTransform)
```

Границы Ctags · строки 96–96

```
96 Записывает в m_localMatrices[jointIndex] значение jointTransform
```

<a id="sym-488231"></a>

## RigGeometry::State::MoveVertices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 99 · function

```
std::vector<DiffDataMatrix<T,3,-1>> RigGeometry::State::MoveVertices()
```

Границы Ctags · строки 99–103

```
101 Вызывает m_meshIndices.clear()
102 Возвращает std::move(m_vertices)
```

<a id="sym-488232"></a>

## RigGeometry::State::SetupForMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 106 · function

```
void RigGeometry::State::SetupForMesh(int meshIndex)
```

Границы Ctags · строки 106–112

```
108 Если (meshIndex >= int(m_meshJacobianData.size()))
110   Вызывает m_meshJacobianData.resize(meshIndex + 1)
```

<a id="sym-488233"></a>

## BlendshapeInfo::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 120 · function

```
void BlendshapeInfo::Clear()
```

AST · строки 120–125

```
122 Вызывает blendshapeNames.clear()
123 Вызывает blendshapeInputIndices.clear()
124 Вызывает blendshapeOutputIndices.clear()
```

<a id="sym-488234"></a>

## BlendshapeInfo::NumBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 127 · function

```
int BlendshapeInfo::NumBlendshapes() const
```

AST · строки 127–127

```
127 Возвращает (int)blendshapeNames.size()
```

<a id="sym-488235"></a>

## RigGeometry::RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 179 · function

```
RigGeometry::RigGeometry(bool useMultithreading)
```

AST · строки 179–185

```
179 Инициализирует — : m(new Private)
181 Если (useMultithreading)
183   Записывает в m->taskThreadPool значение TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true)
```

<a id="sym-488236"></a>

## RigGeometry::~RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 187 · prototype

```
RigGeometry::~RigGeometry()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488237"></a>

## RigGeometry::RigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 188 · prototype

```
RigGeometry::RigGeometry(RigGeometry &&)
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488238"></a>

## RigGeometry::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 189 · prototype

```
RigGeometry<T> & RigGeometry::operator =(RigGeometry &&)
```

Явное объявление · строки 189–189

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488239"></a>

## RigGeometry::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 192 · function

```
std::shared_ptr<RigGeometry<T>> RigGeometry::Clone() const
```

AST · строки 192–197

```
194 Объявляет — std::shared_ptr<RigGeometry> clone = std::make_shared<RigGeometry>();
195 Записывает в *clone->m значение *m
196 Возвращает clone
```

<a id="sym-488240"></a>

## RigGeometry::GetBindMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 200 · function

```
Eigen::Matrix<T,4,4> RigGeometry::GetBindMatrix(int jointIndex) const
```

AST · строки 200–203

```
202 Возвращает m->jointRig2StateBindPoses[jointIndex].matrix()
```

<a id="sym-488241"></a>

## RigGeometry::GetRestMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 206 · function

```
Eigen::Matrix<T,4,4> RigGeometry::GetRestMatrix(int jointIndex) const
```

AST · строки 206–213

```
208 Объявляет — Eigen::Transform<T, 3, Eigen::Affine> transform;
209 Записывает в transform.linear() значение m->jointRestOrientation[jointIndex]
210 Записывает в transform.translation() значение m->jointRestPose.col(jointIndex)
212 Возвращает transform.matrix()
```

<a id="sym-488242"></a>

## RigGeometry::GetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 216 · function

```
Eigen::Transform<T,3,Eigen::Affine> RigGeometry::GetRestPose(int jointIndex) const
```

AST · строки 216–222

```
218 Объявляет — Eigen::Transform<T, 3, Eigen::Affine> transform = Eigen::Transform<T, 3, Eigen::Affine>::Identity();
219 Записывает в transform.linear() значение m->jointRestOrientation[jointIndex]
220 Записывает в transform.translation() значение m->jointRestPose.col(jointIndex)
221 Возвращает transform
```

<a id="sym-488243"></a>

## RigGeometry::GetRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 225 · function

```
const Eigen::Matrix<T,3,-1> & RigGeometry::GetRestOrientationEuler() const
```

Границы Ctags · строки 225–228

```
227 Возвращает m->jointRestOrientationEuler
```

<a id="sym-488244"></a>

## RigGeometry::GetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 231 · function

```
const Eigen::Matrix<T,3,-1> & RigGeometry::GetRestPose() const
```

Границы Ctags · строки 231–234

```
233 Возвращает m->jointRestPose
```

<a id="sym-488245"></a>

## RigGeometry::CalculateLocalJointTransformsFromWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 237 · function

```
void RigGeometry::CalculateLocalJointTransformsFromWorldTransforms(const std::vector<Affine<T,3,3>> & jointWorldTransforms,Eigen::Matrix<T,3,-1> & restPose,Eigen::Matrix<T,3,-1> & restOrientationEulers) const
```

AST · строки 237–262

```
240 Объявляет — const auto& jointRig = GetJointRig();
241 Записывает в restPose значение Eigen::Matrix<T, 3, -1>(3, jointRig.NumJoints())
242 Записывает в restOrientationEulers значение Eigen::Matrix<T, 3, -1>(3, jointRig.NumJoints())
243 Объявляет — const T convertToDegrees = static_cast<T>(180 / CARBON_PI);
245 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < jointRig.NumJoints(); jointIndex++)
247   Объявляет — Affine<T, 3, 3> localTransform;
248   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
249   Если (parentJointIndex >= 0)
251     Объявляет — auto parentTransform = jointWorldTransforms[parentJointIndex];
252     Записывает в localTransform значение parentTransform.Inverse() * jointWorldTransforms[jointIndex]
254   Иначе
256     Записывает в localTransform значение jointWorldTransforms[jointIndex]
259   Записывает в restPose.col(jointIndex) значение localTransform.Translation().template cast<T>()
260   Записывает в restOrientationEulers.col(jointIndex) значение RotationMatrixToEulerXYZ(localTransform.Linear().template cast<T>()) * convertToDegrees
```

<a id="sym-488246"></a>

## RigGeometry::SetRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 266 · function

```
void RigGeometry::SetRestPose(Eigen::Matrix<T,3,-1> restPose,CoordinateSystem coordSystem)
```

AST · строки 266–299

```
268 Если (restPose.cols() != m->jointRestPose.cols())
270   Вызывает CARBON_CRITICAL("rest pose matrix does not have correct size")
273 Выбор ветви — switch (coordSystem)
275   Ветка CoordinateSystem::Local
276     Выходит из ближайшего цикла или switch — break;
278   Ветка CoordinateSystem::World
281     Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms(GetJointRig().NumJoints());
282     Цикл — for (int i = 0; i < GetJointRig().NumJoints(); ++i)
284       Записывает в jointWorldTransforms[i] значение GetBindMatrix(i)
285       Вызывает jointWorldTransforms[i].SetTranslation(restPose.col(i))
287     Объявляет — Eigen::Matrix<T, 3, -1> restOrientationEulers;
288     Вызывает CalculateLocalJointTransformsFromWorldTransforms(jointWorldTransforms, restPose, restOrientationEulers)
289     Выходит из ближайшего цикла или switch — break;
292   Ветка default
293     Вызывает CARBON_CRITICAL("unsupported coordinate system")
294     Выходит из ближайшего цикла или switch — break;
297 Записывает в m->jointRestPose значение restPose
298 Вызывает UpdateBindPoses()
```

<a id="sym-488247"></a>

## RotationMatrixToEulerXYZOptions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 305 · function

```
std::vector<Eigen::Vector3<T>> RotationMatrixToEulerXYZOptions(const Eigen::Matrix<T,3,3> & R)
```

AST · строки 305–345

```
307 Объявляет — std::vector<Eigen::Vector3<T>> out;
308 Объявляет — Eigen::Vector3<T> angles = R.eulerAngles(2, 1, 0);
309 Вызывает out.push_back(angles)
310 Объявляет — auto clampAngle = [](T angle) { while (angle < -T(CARBON_PI)) { angle += T(2 * CARBON_PI); } while (angle > T(CARBON_PI)) { angle -= T(2 * CARBON_PI); } return angle; };
322 Если (angles[1] > 0)
324   Объявляет — Eigen::Vector3<T> altAngles = angles;
325   Записывает в altAngles[0] значение clampAngle(angles[0] - T(CARBON_PI))
326   Записывает в altAngles[1] значение T(CARBON_PI) - angles[1]
327   Записывает в altAngles[2] значение clampAngle(angles[2] - T(CARBON_PI))
328   Вызывает out.push_back(altAngles)
330 Иначе
330   Если (angles[1] < 0)
332     Объявляет — Eigen::Vector3<T> altAngles = angles;
333     Записывает в altAngles[0] значение clampAngle(angles[0]- T(CARBON_PI))
334     Записывает в altAngles[1] значение -T(CARBON_PI) - angles[1]
335     Записывает в altAngles[2] значение clampAngle(angles[2] - T(CARBON_PI))
336     Вызывает out.push_back(altAngles)
339 Перебор — for (auto& item : out)
342   Записывает в item значение Eigen::Vector3<T>(item[2], item[1], item[0])
344 Возвращает out
```

<a id="sym-488248"></a>

## RotationMatrixToEulerXYZOptions::__anon75f66d180102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 311 · function

```
RotationMatrixToEulerXYZOptions::__anon75f66d180102(T angle)
```

Лямбда AST · строки 311–321

```
310 Захват лямбды — []
312 Цикл с условием — while (angle < -T(CARBON_PI))
314   Обновляет angle операцией += с T(2 * CARBON_PI)
316 Цикл с условием — while (angle > T(CARBON_PI))
318   Обновляет angle операцией -= с T(2 * CARBON_PI)
320 Возвращает angle
```

<a id="sym-488249"></a>

## RigGeometry::GetPreviousBindPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 348 · function

```
std::vector<Eigen::Transform<T,3,Eigen::Affine>> RigGeometry::GetPreviousBindPose(const Eigen::Matrix<T,3,-1> & restOrientationEuler) const
```

AST · строки 348–366

```
350 Объявляет — std::vector<Eigen::Transform<T, 3, Eigen::Affine>> prevBindPoses = m->jointRig2StateBindPoses;
352 Цикл — for (int jointIndex = 0; jointIndex < (int)restOrientationEuler.cols(); ++jointIndex)
354   Объявляет — const T diff = (restOrientationEuler.col(jointIndex) - m->jointRestOrientationEuler.col(jointIndex)).norm();
355   Если (diff > T(1e-4))
357     Вызывает LOG_VERBOSE("rest orientation change for joint: \"{}\" ({}): {}° ({} => {})", m->jointRig2.GetJointNames()[jointIndex], jointIndex, diff, m->jointRestOrientationEuler.col(jointIndex).transpose(), restOrientationEuler.col(jointIndex).transpose())
365 Возвращает prevBindPoses
```

<a id="sym-488250"></a>

## RigGeometry::UpdateRestPose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 369 · function

```
void RigGeometry::UpdateRestPose(const std::vector<Eigen::Transform<T,3,Eigen::Affine>> & prevBindPoses)
```

AST · строки 369–399

```
372 Цикл — for (int jointIndex = 0; jointIndex < m->jointRig2.NumJoints(); ++jointIndex)
374   Объявляет — const int parentIndex = m->jointRig2.GetParentIndex(jointIndex);
375   Если (parentIndex >= 0)
377     Объявляет — const Eigen::Vector4<T> prevPosition = prevBindPoses[jointIndex].matrix().block(0, 3, 4, 1);
378     Объявляет — Eigen::Matrix<T, 4, 4> newParentBindPose = m->jointRig2StateBindPoses[parentIndex].matrix();
379     Записывает в newParentBindPose.matrix().block(0, 3, 3, 1) значение prevBindPoses[parentIndex].matrix().block(0, 3, 3, 1)
380     Записывает в m->jointRestPose.col(jointIndex) значение (newParentBindPose.inverse() * prevPosition).template head<3>()
384 Вызывает UpdateBindPoses()
386 Объявляет — const std::vector<Eigen::Transform<T, 3, Eigen::Affine>> newBindPoses = m->jointRig2StateBindPoses;
388 Объявляет — std::vector<bool> bindPoseChanged(newBindPoses.size(), false);
389 Цикл — for (int jointIndex = 0; jointIndex < (int)newBindPoses.size(); ++jointIndex)
392   Объявляет — const T poseRotationChange = Eigen::Quaternion<T>(prevBindPoses[jointIndex].linear()).angularDistance(Eigen::Quaternion<T>(newBindPoses[jointIndex].linear())) * rad2degreeScale<T>();
393   Записывает в bindPoseChanged[jointIndex] значение poseRotationChange > T(1e-4)
394   Если (bindPoseChanged[jointIndex])
396     Вызывает LOG_VERBOSE("bind pose orientation change for joint \"{}\" ({}): {}°", jointIndex, m->jointRig2.GetJointNames()[jointIndex], poseRotationChange)
```

<a id="sym-488251"></a>

## RigGeometry::SetRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 402 · function

```
void RigGeometry::SetRestOrientationEuler(Eigen::Matrix<T,3,-1> restOrientationEuler,CoordinateSystem coordSystem,bool bUpdateJointPositionsToPreviousValues)
```

AST · строки 402–457

```
404 Если (restOrientationEuler.cols() != m->jointRestOrientationEuler.cols())
406   Вызывает CARBON_CRITICAL("rest pose matrix does not have correct size")
409 Выбор ветви — switch (coordSystem)
411   Ветка CoordinateSystem::Local
412     Выходит из ближайшего цикла или switch — break;
414   Ветка CoordinateSystem::World
417     Объявляет — std::vector<Affine<T, 3, 3>> jointWorldTransforms(GetJointRig().NumJoints());
418     Цикл — for (int i = 0; i < GetJointRig().NumJoints(); ++i)
420       Записывает в jointWorldTransforms[i] значение GetBindMatrix(i)
421       Объявляет — Eigen::Matrix<T, 3, 3> restOrientation = EulerXYZ<T>(restOrientationEuler.col(i) * degree2radScale<T>());
422       Вызывает jointWorldTransforms[i].SetLinear(restOrientation)
424     Объявляет — Eigen::Matrix<T, 3, -1> restPose;
425     Вызывает CalculateLocalJointTransformsFromWorldTransforms(jointWorldTransforms, restPose, restOrientationEuler)
426     Выходит из ближайшего цикла или switch — break;
429   Ветка default
430     Вызывает CARBON_CRITICAL("unsupported coordinate system")
431     Выходит из ближайшего цикла или switch — break;
434 Объявляет — std::vector<Eigen::Transform<T, 3, Eigen::Affine>> prevBindPoses;
435 Если (bUpdateJointPositionsToPreviousValues)
438   Записывает в prevBindPoses значение GetPreviousBindPose(restOrientationEuler)
442 Записывает в m->jointRestOrientationEuler значение restOrientationEuler
445 Цикл — for (int jointIndex = 0; jointIndex < (int)m->jointRestOrientationEuler.cols(); ++jointIndex)
447   Записывает в m->jointRestOrientation[jointIndex] значение EulerXYZ<T>(m->jointRestOrientationEuler.col(jointIndex) * degree2radScale<T>())
450 Вызывает UpdateBindPoses()
453 Если (bUpdateJointPositionsToPreviousValues)
455   Вызывает UpdateRestPose(prevBindPoses)
```

<a id="sym-488252"></a>

## RigGeometry::UpdateRestOrientationEuler

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 460 · function

```
void RigGeometry::UpdateRestOrientationEuler(const Eigen::Matrix<T,3,-1> & restOrientationEuler,RigLogic<T> & rigLogic)
```

AST · строки 460–660

```
463 Объявляет — const std::vector<Eigen::Transform<T, 3, Eigen::Affine>> prevBindPoses = GetPreviousBindPose(restOrientationEuler);
466 Объявляет — std::vector<std::vector<std::vector<Eigen::Transform<T, 3, Eigen::Affine>>>> worldMatrices(rigLogic.NumLODs());
467 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
469   Объявляет — State state;
470   Объявляет — const SparseMatrix<T>& jointMatrix = rigLogic.JointMatrix(lod);
471   Цикл — for (int c = 0; c < (int)jointMatrix.cols(); ++c)
473     Объявляет — Eigen::VectorX<T> jointDeltas = jointMatrix.col(c);
474     Вызывает EvaluateJointDeltasWithoutJacobians(DiffDataAffine<T, 3, 3>(), DiffData<T>(jointDeltas), state)
475     Вызывает worldMatrices[lod].push_back(state.GetWorldMatrices())
481 Вызывает SetRestOrientationEuler(restOrientationEuler, CoordinateSystem::Local, /*bUpdateJointPositionsToPreviousValues*/ false)
484 Вызывает UpdateRestPose(prevBindPoses)
487 Объявляет — const std::vector<Eigen::Transform<T, 3, Eigen::Affine>> newBindPoses = m->jointRig2StateBindPoses;
489 Объявляет — std::vector<std::vector<std::vector<Eigen::Transform<T, 3, Eigen::Affine>>>> newWorldMatrices = worldMatrices;
490 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
492   Цикл — for (size_t i = 0; i < newWorldMatrices[lod].size(); ++i)
494     Цикл — for (size_t jointIndex = 0; jointIndex < newWorldMatrices[lod][i].size(); ++jointIndex)
496       Объявляет — const Eigen::Transform<T, 3, Eigen::Affine> skinning = worldMatrices[lod][i][jointIndex] * prevBindPoses[jointIndex].inverse();
497       Записывает в newWorldMatrices[lod][i][jointIndex] значение skinning * newBindPoses[jointIndex]
503 Объявляет — std::vector<std::vector<std::vector<Eigen::Transform<T, 3, Eigen::Affine>>>> newLocalMatrices = newWorldMatrices;
504 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
506   Цикл — for (size_t i = 0; i < newLocalMatrices[lod].size(); ++i)
508     Цикл — for (int jointIndex = 0; jointIndex < (int)newLocalMatrices[lod][i].size(); ++jointIndex)
510       Объявляет — const int parentIndex = m->jointRig2.GetParentIndex(jointIndex);
511       Если (parentIndex >= 0)
513         Записывает в newLocalMatrices[lod][i][jointIndex] значение newWorldMatrices[lod][i][parentIndex].inverse() * newWorldMatrices[lod][i][jointIndex]
520 Объявляет — std::vector<std::vector<std::vector<Eigen::Transform<T, 3, Eigen::Affine>>>> newDeltaTransforms = newWorldMatrices;
522 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
524   Цикл — for (size_t i = 0; i < newWorldMatrices[lod].size(); ++i)
526     Цикл — for (size_t jointIndex = 0; jointIndex < newLocalMatrices[lod][i].size(); ++jointIndex)
528       Объявляет — const auto& newLocalMatrix = newLocalMatrices[lod][i][jointIndex];
529       Объявляет — const Eigen::Matrix<T, 3, 3> jointRotation = m->jointRestOrientation[jointIndex];
530       Объявляет — const Eigen::Matrix<T, 3, 3> jointDeltaRotation = jointRotation.transpose() * newLocalMatrix.linear();
531       Записывает в newDeltaTransforms[lod][i][jointIndex].linear() значение jointDeltaRotation
533       Объявляет — const Eigen::Vector3<T> jointTranslation = m->jointRestPose.col(jointIndex);
534       Объявляет — Eigen::Vector3<T> jointDeltaTranslation = newLocalMatrix.translation() - jointTranslation;
536       Записывает в newDeltaTransforms[lod][i][jointIndex].translation() значение jointDeltaTranslation
541 Объявляет — std::vector<bool> translationUpdated(m->jointRig2.NumJoints(), false);
542 Объявляет — std::vector<bool> rotationUpdated(m->jointRig2.NumJoints(), false);
543 Объявляет — std::vector<bool> scaleUpdated(m->jointRig2.NumJoints(), false);
544 Объявляет — const T translationEps = T(1e-4);
545 Объявляет — const T rotationEps = T(1e-4);
546 Объявляет — const T scaleEps = T(1e-4);
547 Объявляет — const int entriesPerJoint = rigLogic.WithJointScaling() ? 9 : 6;
548 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
550   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
551   Объявляет — SparseMatrix<T> jointMatrix = rigLogic.JointMatrix(lod);
552   Объявляет — Eigen::SparseMatrix<T> jointMatrixCM = jointMatrix;
554   Цикл — for (int i = 0; i < (int)newDeltaTransforms[lod].size(); ++i)
556     Цикл — for (int jointIndex = 0; jointIndex < (int)newDeltaTransforms[lod][i].size(); ++jointIndex)
558       Объявляет — Eigen::Vector<T, 9> prevJointDelta;
559       Вызывает prevJointDelta.segment(6, 3).setOnes()
560       Записывает в prevJointDelta.segment(0, entriesPerJoint) значение jointMatrixCM.col(i).segment(entriesPerJoint * jointIndex, entriesPerJoint)
562       Объявляет — Eigen::Vector<T, 9> newJointDelta;
563       Записывает в newJointDelta.segment(0, 3) значение newDeltaTransforms[lod][i][jointIndex].translation()
564       Объявляет — Eigen::Matrix<T, 3, 3> deltaRotation = newDeltaTransforms[lod][i][jointIndex].linear();
565       Вызывает deltaRotation.colwise().normalize()
568       Объявляет — const std::vector<Eigen::Vector3<T>> rotEulerNewOptions = RotationMatrixToEulerXYZOptions(deltaRotation);
569       Объявляет — Eigen::Vector3<T> rotEulerNew = rotEulerNewOptions.front();
570       Объявляет — T bestEulerChange = (prevJointDelta.segment(3, 3) - rotEulerNew).norm();
571       Цикл — for (size_t j = 1; j < rotEulerNewOptions.size(); ++j)
573         Объявляет — const T eulerChange = (prevJointDelta.segment(3, 3) - rotEulerNewOptions[j]).norm();
574         Если (eulerChange < bestEulerChange)
576           Записывает в rotEulerNew значение rotEulerNewOptions[j]
577           Записывает в bestEulerChange значение eulerChange
580       Записывает в newJointDelta.segment(3, 3) значение rotEulerNew
581       Записывает в newJointDelta[6] значение newDeltaTransforms[lod][i][jointIndex].linear().col(0).norm() - T(1)
582       Записывает в newJointDelta[7] значение newDeltaTransforms[lod][i][jointIndex].linear().col(1).norm() - T(1)
583       Записывает в newJointDelta[8] значение newDeltaTransforms[lod][i][jointIndex].linear().col(2).norm() - T(1)
585       Объявляет — Eigen::Vector<T, 9> diffDelta = newJointDelta - prevJointDelta;
587       Объявляет — const T scaleX = newJointDelta[6];
588       Объявляет — const T scaleY = newJointDelta[7];
589       Объявляет — const T scaleZ = newJointDelta[8];
590       Объявляет — const Eigen::Vector3<T> deltaTranslation = newDeltaTransforms[lod][i][jointIndex].translation();
591       Записывает в translationUpdated[jointIndex] значение translationUpdated[jointIndex] || ((diffDelta.segment(0, 3)).norm() > translationEps)
592       Цикл — for (int k = 0; k < 3; ++k)
594         Если (fabs(deltaTranslation[k]) > translationEps)
596           Вызывает triplets.push_back(Eigen::Triplet<T>((int)entriesPerJoint * jointIndex + k, (int)i, deltaTranslation[k]))
599       Записывает в scaleUpdated[jointIndex] значение scaleUpdated[jointIndex] || (fabs(scaleX - prevJointDelta[6]) > scaleEps) || (fabs(scaleY - prevJointDelta[7]) > scaleEps) || (fabs(scaleZ - prevJointDelta[8]) > scaleEps)
600       Объявляет — const bool hasScaleX = (fabs(scaleX) > scaleEps);
601       Объявляет — const bool hasScaleY = (fabs(scaleY) > scaleEps);
602       Объявляет — const bool hasScaleZ = (fabs(scaleZ) > scaleEps);
603       Объявляет — const bool hasScale = hasScaleX || hasScaleY || hasScaleZ;
604       Если (hasScale)
606         Если ((newBindPoses[jointIndex].linear() - prevBindPoses[jointIndex].linear()).norm() > rotationEps)
608           Вызывает CARBON_CRITICAL("change of scale is only supported for joints that keep the same bind pose: {}\n{}\n{}", (newBindPoses[jointIndex].linear() - prevBindPoses[jointIndex].linear()).norm(), newBindPoses[jointIndex].matrix(), prevBindPoses[jointIndex].matrix())
613       Объявляет — const T poseRotationAngle = Eigen::Quaternion<T>::Identity().angularDistance(Eigen::Quaternion<T>(deltaRotation)) * rad2degreeScale<T>();
614       Объявляет — const T eulerDifference = (newJointDelta.segment(3, 3) - prevJointDelta.segment(3, 3)).norm() * rad2degreeScale<T>();
615       Объявляет — const bool hasRotationChanged = (eulerDifference > rotationEps);
616       Записывает в rotationUpdated[jointIndex] значение rotationUpdated[jointIndex] || hasRotationChanged
617       Если (poseRotationAngle > rotationEps)
623         Цикл — for (int k = 0; k < 3; ++k)
625           Если (fabs(rotEulerNew[k]) > rotationEps)
627             Вызывает triplets.push_back(Eigen::Triplet<T>(entriesPerJoint * jointIndex + 3 + k, i, rotEulerNew[k]))
631       Если (hasScale && entriesPerJoint > 6)
633         Если (hasScaleX)
635           Вызывает triplets.push_back(Eigen::Triplet<T>(entriesPerJoint * jointIndex + 6, i, scaleX))
637         Если (hasScaleY)
639           Вызывает triplets.push_back(Eigen::Triplet<T>(entriesPerJoint * jointIndex + 7, i, scaleY))
641         Если (hasScaleZ)
643           Вызывает triplets.push_back(Eigen::Triplet<T>(entriesPerJoint * jointIndex + 8, i, scaleZ))
649   Вызывает jointMatrix.setFromTriplets(triplets.begin(), triplets.end())
650   Вызывает rigLogic.SetJointMatrix(lod, jointMatrix)
653 Цикл — for (int jointIndex = 0; jointIndex < m->jointRig2.NumJoints(); ++jointIndex)
655   Если (translationUpdated[jointIndex] || rotationUpdated[jointIndex] || scaleUpdated[jointIndex])
657     Вызывает LOG_VERBOSE("joint delta update for joint {} - \"{}\": t-{} r-{} s-{}", jointIndex, m->jointRig2.GetJointNames()[jointIndex], translationUpdated[jointIndex], rotationUpdated[jointIndex], scaleUpdated[jointIndex])
```

<a id="sym-488253"></a>

## RigGeometry::GetBlendshapeMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 663 · function

```
const Eigen::Matrix<T,-1,-1> & RigGeometry::GetBlendshapeMatrix(int meshIndex) const
```

Границы Ctags · строки 663–666

```
665 Возвращает m->meshData[meshIndex]->blendshapeMatrixDense
```

<a id="sym-488254"></a>

## RigGeometry::GetBlendshapePsdControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 669 · function

```
const Eigen::VectorXi RigGeometry::GetBlendshapePsdControls(int meshIndex) const
```

AST · строки 669–672

```
671 Возвращает m->meshData[meshIndex]->blendshapeControlsToMeshBlendshapeControls
```

<a id="sym-488255"></a>

## RigGeometry::JointIndicesForLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 675 · function

```
const std::vector<int> & RigGeometry::JointIndicesForLOD(int lod) const
```

Границы Ctags · строки 675–682

```
677 Если (lod >= (int)m->jointIndicesForLOD.size())
679   Вызывает LOG_ERROR("ask out of bounds")
681 Возвращает m->jointIndicesForLOD[lod]
```

<a id="sym-488256"></a>

## RigGeometry::GetJointRig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 685 · function

```
const JointRig2<T> & RigGeometry::GetJointRig() const
```

Границы Ctags · строки 685–688

```
687 Возвращает m->jointRig2
```

<a id="sym-488257"></a>

## RigGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 691 · function

```
const Mesh<T> & RigGeometry::GetMesh(int meshIndex) const
```

Границы Ctags · строки 691–698

```
693 Если (!IsValid(meshIndex))
695   Вызывает CARBON_CRITICAL("mesh index {} is not valid", meshIndex)
697 Возвращает m->meshData[meshIndex]->mesh
```

<a id="sym-488258"></a>

## RigGeometry::GetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 701 · function

```
const Mesh<T> & RigGeometry::GetMesh(const std::string & meshName) const
```

Границы Ctags · строки 701–704

```
703 Возвращает GetMesh(GetMeshIndex(meshName))
```

<a id="sym-488259"></a>

## RigGeometry::SetMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 707 · function

```
void RigGeometry::SetMesh(int meshIndex,const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 707–723

```
709 Если (!IsValid(meshIndex))
711   Вызывает CARBON_CRITICAL("mesh index {} is not valid", meshIndex)
713 Если (int(vertices.cols()) != m->meshData[meshIndex]->mesh.NumVertices())
715   Вызывает CARBON_CRITICAL("mesh {} has a different number of vertices: {} vs {}", meshIndex, vertices.cols(), m->meshData[meshIndex]->mesh.NumVertices())
720 Объявляет — auto newMeshData = std::make_shared<MeshData<T>>(*m->meshData[meshIndex]);
721 Вызывает newMeshData->mesh.SetVertices(vertices)
722 Записывает в m->meshData[meshIndex] значение newMeshData
```

<a id="sym-488260"></a>

## RigGeometry::GetMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 726 · function

```
const std::string & RigGeometry::GetMeshName(int meshIndex) const
```

Границы Ctags · строки 726–733

```
728 Если (!IsValid(meshIndex))
730   Вызывает CARBON_CRITICAL("mesh index {} is not valid", meshIndex)
732 Возвращает m->meshData[meshIndex]->meshName
```

<a id="sym-488261"></a>

## RigGeometry::GetMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 736 · function

```
int RigGeometry::GetMeshIndex(const std::string & meshName) const
```

AST · строки 736–746

```
738 Цикл — for (size_t i = 0; i < m->meshData.size(); ++i)
740   Если (m->meshData[i] && (m->meshData[i]->meshName == meshName))
742     Возвращает int(i)
745 Возвращает -1
```

<a id="sym-488262"></a>

## RigGeometry::IsValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 749 · function

```
bool RigGeometry::IsValid(int meshIndex) const
```

AST · строки 749–756

```
751 Если ((meshIndex < 0) || (meshIndex >= NumMeshes()))
753   Возвращает false
755 Возвращает bool(m->meshData[meshIndex].get())
```

<a id="sym-488263"></a>

## RigGeometry::NumMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 759 · function

```
int RigGeometry::NumMeshes() const
```

AST · строки 759–762

```
761 Возвращает int(m->meshData.size())
```

<a id="sym-488264"></a>

## RigGeometry::GetMeshIndicesForLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 765 · function

```
const std::vector<int> & RigGeometry::GetMeshIndicesForLOD(int lod) const
```

Возвращает результат индексирования m->meshIndicesForLOD значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа m->meshIndicesForLOD.

Границы Ctags · строки 765–768

```
767 Возвращает m->meshIndicesForLOD[lod]
```

<a id="sym-488265"></a>

## RigGeometry::GetBlendshapeMeshIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 771 · function

```
const std::vector<int> & RigGeometry::GetBlendshapeMeshIndices() const
```

Границы Ctags · строки 771–774

```
773 Возвращает m->blendshapeMeshIndices
```

<a id="sym-488266"></a>

## RigGeometry::ReadMesh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 777 · function

```
Mesh<T> RigGeometry::ReadMesh(const dna::Reader * reader,int meshIndex,bool triangulate)
```

AST · строки 777–899

```
779 Объявляет — Mesh<T> mesh;
781 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, reader->getVertexPositionCount(std::uint16_t(meshIndex)));
782 Объявляет — Eigen::Matrix<T, 2, -1> texcoords(2, reader->getVertexTextureCoordinateCount(std::uint16_t(meshIndex)));
784 Цикл — for (std::uint32_t j = 0; j < reader->getVertexPositionCount(std::uint16_t(meshIndex)); j++)
786   Записывает в vertices(0, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).x
787   Записывает в vertices(1, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).y
788   Записывает в vertices(2, j) значение reader->getVertexPosition(std::uint16_t(meshIndex), j).z
790 Вызывает mesh.SetVertices(vertices)
792 Цикл — for (std::uint32_t j = 0; j < reader->getVertexTextureCoordinateCount(std::uint16_t(meshIndex)); j++)
794   Записывает в texcoords(0, j) значение reader->getVertexTextureCoordinate(std::uint16_t(meshIndex), j).u
797   Записывает в texcoords(1, j) значение T(1) - reader->getVertexTextureCoordinate(std::uint16_t(meshIndex), j).v
799 Вызывает mesh.SetTexcoords(texcoords)
801 Объявляет — const int numFaces = reader->getFaceCount(std::uint16_t(meshIndex));
802 Объявляет — int numQuads = 0;
803 Объявляет — int numTris = 0;
804 Объявляет — std::map<size_t, int> numOthers;
805 Цикл — for (int faceIndex = 0; faceIndex < numFaces; faceIndex++)
807   Объявляет — rl4::ConstArrayView<std::uint32_t> faceLayoutIndices = reader->getFaceVertexLayoutIndices(std::uint16_t(meshIndex), faceIndex);
809   Если (faceLayoutIndices.size() == 3)
811     Операция — numTris++
813   Иначе
813     Если (faceLayoutIndices.size() == 4)
815       Если (triangulate)
815         Обновляет numTris операцией += с 2
816       Иначе
816         Операция — numQuads++
818     Иначе
820       Если (triangulate)
820         Обновляет numTris операцией += с (int)faceLayoutIndices.size() - 2
821       Иначе
821         Операция — numOthers[faceLayoutIndices.size()]++
824 Перебор — for (const auto& [vertexCount, numFacesWithThatCount] : numOthers)
826   Вызывает LOG_WARNING("mesh {} contains {} faces with {} vertices, but we only support triangles and quads", reader->getMeshName(std::uint16_t(meshIndex)).c_str(), numFacesWithThatCount, vertexCount)
831 Объявляет — rl4::ConstArrayView<std::uint32_t> vertexLayoutPositions = reader->getVertexLayoutPositionIndices(std::uint16_t(meshIndex));
832 Объявляет — rl4::ConstArrayView<std::uint32_t> texLayoutPositons = reader->getVertexLayoutTextureCoordinateIndices(std::uint16_t( meshIndex));
834 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
835 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
836 Объявляет — Eigen::Matrix<int, 4, -1> texQuads(4, numQuads);
837 Объявляет — Eigen::Matrix<int, 3, -1> texTris(3, numTris);
839 Объявляет — int quadsIter = 0;
840 Объявляет — int trisIter = 0;
841 Цикл — for (int faceIndex = 0; faceIndex < numFaces; faceIndex++)
843   Объявляет — rl4::ConstArrayView<std::uint32_t> faceLayoutIndices = reader->getFaceVertexLayoutIndices(std::uint16_t(meshIndex), faceIndex);
846   Если (triangulate)
849     Цикл — for (int k = 2; k < (int)faceLayoutIndices.size(); ++k)
851       Записывает в tris(0, trisIter) значение vertexLayoutPositions[faceLayoutIndices[0]]
852       Записывает в tris(1, trisIter) значение vertexLayoutPositions[faceLayoutIndices[k - 1]]
853       Записывает в tris(2, trisIter) значение vertexLayoutPositions[faceLayoutIndices[k]]
855       Записывает в texTris(0, trisIter) значение texLayoutPositons[faceLayoutIndices[0]]
856       Записывает в texTris(1, trisIter) значение texLayoutPositons[faceLayoutIndices[k - 1]]
857       Записывает в texTris(2, trisIter) значение texLayoutPositons[faceLayoutIndices[k]]
859       Операция — trisIter++
862   Иначе
864     Если (faceLayoutIndices.size() == 3)
866       Записывает в tris(0, trisIter) значение vertexLayoutPositions[faceLayoutIndices[0]]
867       Записывает в tris(1, trisIter) значение vertexLayoutPositions[faceLayoutIndices[1]]
868       Записывает в tris(2, trisIter) значение vertexLayoutPositions[faceLayoutIndices[2]]
870       Записывает в texTris(0, trisIter) значение texLayoutPositons[faceLayoutIndices[0]]
871       Записывает в texTris(1, trisIter) значение texLayoutPositons[faceLayoutIndices[1]]
872       Записывает в texTris(2, trisIter) значение texLayoutPositons[faceLayoutIndices[2]]
874       Операция — trisIter++
876     Иначе
876       Если (faceLayoutIndices.size() == 4)
878         Записывает в quads(0, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[0]]
879         Записывает в quads(1, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[1]]
880         Записывает в quads(2, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[2]]
881         Записывает в quads(3, quadsIter) значение vertexLayoutPositions[faceLayoutIndices[3]]
883         Записывает в texQuads(0, quadsIter) значение texLayoutPositons[faceLayoutIndices[0]]
884         Записывает в texQuads(1, quadsIter) значение texLayoutPositons[faceLayoutIndices[1]]
885         Записывает в texQuads(2, quadsIter) значение texLayoutPositons[faceLayoutIndices[2]]
886         Записывает в texQuads(3, quadsIter) значение texLayoutPositons[faceLayoutIndices[3]]
887         Операция — quadsIter++
891 Вызывает mesh.SetTriangles(tris)
892 Вызывает mesh.SetQuads(quads)
893 Вызывает mesh.SetTexQuads(texQuads)
894 Вызывает mesh.SetTexTriangles(texTris)
896 Вызывает mesh.Validate(true)
898 Возвращает mesh
```

<a id="sym-488267"></a>

## RigGeometry::NumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 902 · function

```
std::uint16_t RigGeometry::NumLODs() const
```

AST · строки 902–905

```
904 Возвращает static_cast<std::uint16_t>(m->jointIndicesForLOD.size())
```

<a id="sym-488268"></a>

## RigGeometry::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 909 · function

```
bool RigGeometry::Init(const dna::Reader * reader,bool withJointScaling,std::map<std::string,ErrorInfo> * errorInfo)
```

AST · строки 909–1170

```
911 Записывает в m->withJointScaling значение withJointScaling
913 Объявляет — const std::uint16_t numMeshes = reader->getMeshCount();
914 Вызывает m->meshData.resize(numMeshes)
915 Вызывает m->blendshapeMeshIndices.clear()
917 Объявляет — std::vector<std::vector<std::pair<std::string, std::vector<int>>>> duplicateBlendshapes(numMeshes);
918 Объявляет — std::vector<std::vector<std::pair<std::string, std::vector<int>>>> zeroBlendshapes(numMeshes);
919 Объявляет — std::vector<typename JointRig2<T>::ErrorInfo> skinningWeightsErrors(numMeshes);
921 Записывает в m->blendshapeInfo.blendshapeNames значение std::vector<std::string>(reader->getBlendShapeChannelCount())
922 Записывает в m->blendshapeInfo.blendshapeInputIndices значение std::vector<uint16_t>(reader->getBlendShapeChannelCount())
923 Записывает в m->blendshapeInfo.blendshapeOutputIndices значение std::vector<uint16_t>(reader->getBlendShapeChannelCount())
924 Цикл — for (uint16_t channelIndex = 0; channelIndex < reader->getBlendShapeChannelCount(); ++channelIndex)
926   Записывает в m->blendshapeInfo.blendshapeNames[channelIndex] значение reader->getBlendShapeChannelName(channelIndex)
927   Записывает в m->blendshapeInfo.blendshapeInputIndices[channelIndex] значение reader->getBlendShapeChannelInputIndices()[channelIndex]
928   Записывает в m->blendshapeInfo.blendshapeOutputIndices[channelIndex] значение reader->getBlendShapeChannelOutputIndices()[channelIndex]
929   Объявляет — const int bsOutputIndex = m->blendshapeInfo.blendshapeOutputIndices[channelIndex];
930   Если (channelIndex != bsOutputIndex)
932     Вызывает LOG_WARNING("unexpected blendshape channel data: {} vs {}", channelIndex, bsOutputIndex)
937 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < numMeshes; meshIndex++)
939   Объявляет — auto meshDataPtr = std::make_shared<MeshData<T>>();
940   Записывает в m->meshData[meshIndex] значение meshDataPtr
941   Объявляет — auto& meshData = *meshDataPtr;
944   Записывает в meshData.mesh значение ReadMesh(reader, meshIndex, /*triangulate=*/false)
945   Записывает в meshData.meshName значение reader->getMeshName(meshIndex).c_str()
946   Вызывает meshData.blendshapeChannels.clear()
948   Объявляет — const int numVertices = meshData.mesh.NumVertices();
952   Объявляет — const std::uint16_t numBlendshapeTargets = reader->getBlendShapeTargetCount(meshIndex);
953   Если (numBlendshapeTargets > std::uint16_t(0))
955     Вызывает m->blendshapeMeshIndices.push_back(meshIndex)
957   Записывает в meshData.blendshapeMatrixDense значение Eigen::Matrix<T, -1, -1>::Zero(3 * meshData.mesh.NumVertices(), numBlendshapeTargets)
958   Вызывает meshData.blendshapeControlsToMeshBlendshapeControls.resize(numBlendshapeTargets)
959   Цикл — for (std::uint16_t blendShapeTargetIndex = 0; blendShapeTargetIndex < numBlendshapeTargets; blendShapeTargetIndex++)
961     Объявляет — std::vector<int> entryCount(numVertices, 0);
962     Объявляет — std::vector<int> zeroCount(numVertices, 0);
964     Объявляет — const std::uint16_t channelIndex = reader->getBlendShapeChannelIndex(meshIndex, blendShapeTargetIndex);
965     Вызывает meshData.blendshapeChannels.push_back(channelIndex)
966     Объявляет — const std::string& blendshapeName = m->blendshapeInfo.blendshapeNames[channelIndex];
967     Объявляет — const int psdIndex = m->blendshapeInfo.blendshapeInputIndices[channelIndex];
968     Записывает в meshData.blendshapeControlsToMeshBlendshapeControls[blendShapeTargetIndex] значение static_cast<int>(psdIndex)
969     Объявляет — const std::uint32_t numDeltas = reader->getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex);
970     Объявляет — rl4::ConstArrayView<std::uint32_t> vertexIndices = reader->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex);
971     Цикл — for (int deltaIndex = 0; deltaIndex < int(numDeltas); deltaIndex++)
973       Объявляет — const dna::Delta delta = reader->getBlendShapeTargetDelta(meshIndex, blendShapeTargetIndex, deltaIndex);
974       Объявляет — const int vID = (int)vertexIndices[deltaIndex];
975       Если (Eigen::Map<const Eigen::Vector3f>(&delta.x).norm() == 0)
977         Операция — zeroCount[vID]++
979       Операция — entryCount[vID]++
980       Обновляет meshData.blendshapeMatrixDense(3 * vertexIndices[deltaIndex] + 0, blendShapeTargetIndex) операцией += с delta.x
981       Обновляет meshData.blendshapeMatrixDense(3 * vertexIndices[deltaIndex] + 1, blendShapeTargetIndex) операцией += с delta.y
982       Обновляет meshData.blendshapeMatrixDense(3 * vertexIndices[deltaIndex] + 2, blendShapeTargetIndex) операцией += с delta.z
984     Если (meshData.blendshapeMatrixDense.col(blendShapeTargetIndex).norm() == T(0) && numDeltas > 0)
986       Вызывает LOG_WARNING("blendshape {} ({}, psd {}) does not have any data, but {} deltas", blendshapeName, channelIndex, psdIndex, numDeltas)
994     Объявляет — std::vector<int> duplicateVertices;
995     Объявляет — std::vector<int> zeroVertices;
996     Цикл — for (int vID = 0; vID < meshData.mesh.NumVertices(); ++vID)
998       Если (zeroCount[vID] > 0)
998         Вызывает zeroVertices.push_back(vID)
999       Если (entryCount[vID] > 1)
999         Вызывает duplicateVertices.push_back(vID)
1001     Если (duplicateVertices.size() > 0)
1003       Вызывает duplicateBlendshapes[meshIndex].push_back({blendshapeName, duplicateVertices})
1004       Вызывает LOG_WARNING("mesh {} and blendshape {} has {} duplicate deltas", meshData.meshName, blendshapeName, duplicateVertices.size())
1006     Если (zeroVertices.size() > 0)
1008       Вызывает zeroBlendshapes[meshIndex].push_back({blendshapeName, zeroVertices})
1010       Вызывает LOG_VERBOSE("mesh {} and blendshape {} has {} zero deltas", meshData.meshName, blendshapeName, zeroVertices.size())
1013   Записывает в meshData.blendshapeMatrixDenseRM значение meshData.blendshapeMatrixDense
1016 Объявляет — const std::uint16_t numLODs = reader->getLODCount();
1018 Вызывает m->meshIndicesForLOD.clear()
1019 Вызывает m->meshIndicesForLOD.resize(numLODs)
1020 Цикл — for (std::uint16_t lod = 0; lod < numLODs; lod++)
1022   Объявляет — rl4::ConstArrayView<std::uint16_t> meshIndicesForLOD = reader->getMeshIndicesForLOD(lod);
1023   Перебор — for (std::uint16_t meshIndex : meshIndicesForLOD)
1025     Вызывает m->meshIndicesForLOD[lod].push_back(meshIndex)
1030 Объявляет — const std::uint16_t numJoints = reader->getJointCount();
1031 Вызывает m->jointRig2.Clear()
1033 Если (numJoints > 0)
1035   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1037     Объявляет — const std::string jointName = reader->getJointName(jointIndex).c_str();
1038     Вызывает m->jointRig2.AddJoint(jointName)
1042   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1044     Объявляет — std::uint16_t parentIndex = reader->getJointParentIndex(jointIndex);
1045     Если (parentIndex != jointIndex)
1047       Объявляет — const std::string childJointName = reader->getJointName(jointIndex).c_str();
1048       Объявляет — const std::string parentJointName = reader->getJointName(parentIndex).c_str();
1049       Вызывает m->jointRig2.AttachJointToParent(childJointName, parentJointName)
1053   Записывает в m->jointIndicesPerHierarchyLevel значение m->jointRig2.GetJointsPerHierarchyLevel()
1055   Записывает в m->jointRestPose значение Eigen::Matrix<T, 3, -1>(3, numJoints)
1056   Записывает в m->jointRestOrientationEuler значение Eigen::Matrix<T, 3, -1>(3, numJoints)
1057   Вызывает m->jointRestOrientation.resize(numJoints)
1058   Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1060     Объявляет — rl4::Vector3 t = reader->getNeutralJointTranslation(jointIndex);
1061     Объявляет — rl4::Vector3 rot = reader->getNeutralJointRotation(jointIndex);
1062     Записывает в m->jointRestPose(0, jointIndex) значение t.x
1063     Записывает в m->jointRestPose(1, jointIndex) значение t.y
1064     Записывает в m->jointRestPose(2, jointIndex) значение t.z
1065     Записывает в m->jointRestOrientationEuler(0, jointIndex) значение (T)rot.x
1066     Записывает в m->jointRestOrientationEuler(1, jointIndex) значение (T)rot.y
1067     Записывает в m->jointRestOrientationEuler(2, jointIndex) значение (T)rot.z
1068     Записывает в m->jointRestOrientation[jointIndex] значение EulerXYZ<T>(m->jointRestOrientationEuler.col(jointIndex) * degree2radScale<T>())
1071   Вызывает UpdateBindPoses()
1074   Вызывает m->jointIndicesForLOD.clear()
1075   Вызывает m->jointIndicesForLOD.resize(numLODs)
1076   Цикл — for (std::uint16_t lod = 0; lod < numLODs; lod++)
1078     Объявляет — const rl4::ConstArrayView<std::uint16_t> jointIndices = reader->getJointIndicesForLOD(lod);
1079     Объявляет — std::vector<bool> used(m->jointRig2.NumJoints(), false);
1080     Перебор — for (const std::uint16_t& jointIndex : jointIndices)
1082       Записывает в used[jointIndex] значение true
1084       Объявляет — int currIdx = m->jointRig2.GetParentIndex(jointIndex);
1085       Цикл с условием — while (currIdx >= 0)
1087         Записывает в used[currIdx] значение true
1088         Записывает в currIdx значение m->jointRig2.GetParentIndex(currIdx)
1091     Цикл — for (int i = 0; i < m->jointRig2.NumJoints(); ++i)
1093       Если (used[i])
1095         Вызывает m->jointIndicesForLOD[lod].push_back(i)
1101   Цикл — for (std::uint16_t meshIndex = 0; meshIndex < numMeshes; meshIndex++)
1103     Объявляет — std::vector<std::vector<std::pair<int, T>>> jointInfluences(numJoints);
1104     Цикл — for (int vertexIndex = 0; vertexIndex < m->meshData[meshIndex]->mesh.NumVertices(); vertexIndex++)
1106       Объявляет — rl4::ConstArrayView<float> influenceWeights = reader->getSkinWeightsValues(meshIndex, vertexIndex);
1107       Объявляет — rl4::ConstArrayView<std::uint16_t> jointIndices = reader->getSkinWeightsJointIndices(meshIndex, vertexIndex);
1108       Цикл — for (int k = 0; k < int(influenceWeights.size()); k++)
1110         Вызывает jointInfluences[jointIndices[k]].push_back(std::pair<int, T>(vertexIndex, influenceWeights[k]))
1113     Объявляет — std::map<std::string, InfluenceWeights<T>> allInfluenceWeights;
1114     Цикл — for (int jointIndex = 0; jointIndex < numJoints; jointIndex++)
1116       Объявляет — InfluenceWeights<T> influenceWeights;
1117       Объявляет — const int numInfluences = int(jointInfluences[jointIndex].size());
1118       Если (numInfluences > 0)
1120         Вызывает influenceWeights.indices.resize(numInfluences)
1121         Вызывает influenceWeights.weights.resize(numInfluences)
1122         Цикл — for (int k = 0; k < numInfluences; k++)
1124           Записывает в influenceWeights.indices[k] значение jointInfluences[jointIndex][k].first
1125           Записывает в influenceWeights.weights[k] значение jointInfluences[jointIndex][k].second
1127         Объявляет — const std::string jointName = m->jointRig2.GetJointNames()[jointIndex];
1128         Записывает в allInfluenceWeights[jointName] значение influenceWeights
1131     Объявляет — const std::string& meshName = m->meshData[meshIndex]->meshName;
1132     Вызывает m->jointRig2.SetSkinningWeights(meshName, allInfluenceWeights, m->meshData[meshIndex]->mesh.NumVertices(), /*normalizeWeights=*/true, /*allowNegativeWeights=*/false, (errorInfo ? &skinningWeightsErrors[meshIndex] : nullptr))
1141   Вызывает m->jointRig2.CheckValidity()
1144 Если (errorInfo)
1146   Вызывает errorInfo->clear()
1147   Цикл — for (int meshIndex = 0; meshIndex < numMeshes; ++meshIndex)
1149     Объявляет — ErrorInfo info;
1150     Записывает в info.skinningWeightsErrors значение std::move(skinningWeightsErrors[meshIndex])
1151     Записывает в info.duplicateBlendshapes значение std::move(duplicateBlendshapes[meshIndex])
1152     Записывает в info.zeroBlendshapes значение std::move(zeroBlendshapes[meshIndex])
1154     Объявляет — std::vector<int> unskinnedVertices;
1155     Объявляет — std::vector<int> unnormalizedVertices;
1156     Объявляет — std::vector<int> negativeWeightsVertices;
1158     Если (info.duplicateBlendshapes.size() > 0 || info.zeroBlendshapes.size() > 0 || info.skinningWeightsErrors.unskinnedVertices.size() > 0 || info.skinningWeightsErrors.unnormalizedVertices.size() > 0 || info.skinningWeightsErrors.negativeWeightsVertices.size() > 0)
1164       Вызывает (*errorInfo).insert({GetMeshName(meshIndex), std::move(info)})
1169 Возвращает true
```

<a id="sym-488269"></a>

## RigGeometry::UpdateBindPoses

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1173 · function

```
void RigGeometry::UpdateBindPoses()
```

AST · строки 1173–1210

```
1176 Объявляет — State state;
1178 Объявляет — const int numJoints = m->jointRig2.NumJoints();
1180 Вызывает m->jointRig2StateBindPoses.resize(numJoints)
1181 Вызывает m->jointRig2StateInverseBindPoses.resize(numJoints)
1183 Вызывает state.m_localMatrices.resize(numJoints)
1184 Вызывает state.m_worldMatrices.resize(numJoints)
1186 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
1188   Записывает в state.m_localMatrices[jointIndex].linear() значение m->jointRestOrientation[jointIndex]
1189   Записывает в state.m_localMatrices[jointIndex].translation() значение m->jointRestPose.col(jointIndex)
1192 Цикл — for (size_t hierarchyLevel = 0; hierarchyLevel < m->jointIndicesPerHierarchyLevel.size(); ++hierarchyLevel)
1194   Объявляет — const std::vector<int>& jointsPerLevel = m->jointIndicesPerHierarchyLevel[hierarchyLevel];
1195   Перебор — for (int jointIndex : jointsPerLevel)
1197     Объявляет — const int parentIndex = m->jointRig2.GetParentIndex(jointIndex);
1198     Если (parentIndex >= 0)
1200       Записывает в state.m_worldMatrices[jointIndex] значение state.m_worldMatrices[parentIndex] * state.m_localMatrices[jointIndex]
1202     Иначе
1204       Записывает в state.m_worldMatrices[jointIndex] значение state.m_localMatrices[jointIndex]
1206     Записывает в m->jointRig2StateBindPoses[jointIndex] значение state.m_worldMatrices[jointIndex]
1207     Записывает в m->jointRig2StateInverseBindPoses[jointIndex] значение m->jointRig2StateBindPoses[jointIndex].inverse()
```

<a id="sym-488270"></a>

## AffineJacobianMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1214 · function

```
void AffineJacobianMultiply(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> outJacobian,const Eigen::Matrix<T,4,4> & aff1,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac1,const Eigen::Matrix<T,4,4> & aff2,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac2)
```

AST · строки 1214–1243

```
1221 Цикл — for (int c = 0; c < 3; ++c)
1223   Цикл — for (int r = 0; r < 3; ++r)
1226     Записывает в outJacobian.row(3 * c + r) значение aff1.matrix()(r, 0) * jac2.row(3 * c + 0) + aff2.matrix()(0, c) * jac1.row(3 * 0 + r)
1227     Цикл — for (int k = 1; k < 3; ++k)
1229       Обновляет outJacobian.row(3 * c + r) операцией += с aff1(r, k) * jac2.row(3 * c + k)
1230       Обновляет outJacobian.row(3 * c + r) операцией += с aff2(k, c) * jac1.row(3 * k + r)
1234 Цикл — for (int r = 0; r < 3; ++r)
1236   Записывает в outJacobian.row(9 + r) значение jac1.row(9 + r)
1237   Цикл — for (int k = 0; k < 3; ++k)
1239     Обновляет outJacobian.row(9 + r) операцией += с aff1(r, k) * jac2.row(9 + k)
1240     Обновляет outJacobian.row(9 + r) операцией += с aff2(k, 3) * jac1.row(3 * k + r)
```

<a id="sym-488271"></a>

## AffineJacobianMultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1247 · function

```
void AffineJacobianMultiply(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> outJacobian,const Eigen::Matrix<T,4,4> &,Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> jac1,const Eigen::Matrix<T,4,4> & aff2)
```

AST · строки 1247–1273

```
1253 Цикл — for (int c = 0; c < 3; ++c)
1255   Цикл — for (int r = 0; r < 3; ++r)
1258     Записывает в outJacobian.row(3 * c + r) значение aff2.matrix()(0, c) * jac1.row(3 * 0 + r)
1259     Цикл — for (int k = 1; k < 3; ++k)
1261       Обновляет outJacobian.row(3 * c + r) операцией += с aff2(k, c) * jac1.row(3 * k + r)
1265 Цикл — for (int r = 0; r < 3; ++r)
1267   Записывает в outJacobian.row(9 + r) значение jac1.row(9 + r)
1268   Цикл — for (int k = 0; k < 3; ++k)
1270     Обновляет outJacobian.row(9 + r) операцией += с aff2(k, 3) * jac1.row(3 * k + r)
```

<a id="sym-488272"></a>

## RigGeometry::EvaluateJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1276 · function

```
void RigGeometry::EvaluateJointDeltas(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,State & state) const
```

AST · строки 1276–1558

```
1279 Объявляет — Eigen::Ref<const Eigen::VectorX<T>> jointState = diffJoints.Value();
1281 Записывает в state.m_withJacobians значение true
1283 Объявляет — const int numJoints = m->jointRig2.NumJoints();
1284 Вызывает state.m_localMatrices.resize(numJoints)
1285 Вызывает state.m_worldMatrices.resize(numJoints)
1286 Вызывает state.m_skinningMatrices.resize(numJoints)
1289 Объявляет — int startCol = std::numeric_limits<int>::max();
1290 Объявляет — int endCol = 0;
1291 Объявляет — auto getColumnBounds = [&](const DiffData<T>& diffData) { if (diffData.HasJacobian()) { startCol = std::min<int>(startCol, diffData.Jacobian().StartCol()); endCol = std::max<int>(endCol, diffData.Jacobian().Cols()); } };
1298 Вызывает getColumnBounds(diffRigid.Linear())
1299 Вызывает getColumnBounds(diffRigid.Translation())
1300 Вызывает getColumnBounds(diffJoints)
1302 Вызывает state.m_jointDeltasJacobian.resize(diffJoints.Size(), endCol - startCol)
1303 Вызывает state.m_jointDeltasJacobian.setZero()
1304 Если (diffJoints.HasJacobian())
1306   Вызывает diffJoints.Jacobian().CopyToDenseMatrix(state.m_jointDeltasJacobian.block(0, diffJoints.Jacobian().StartCol() - startCol, diffJoints.Size(), diffJoints.Jacobian().Cols() - diffJoints.Jacobian().StartCol()))
1311 Вызывает state.m_localMatricesJacobian.resize(numJoints * 12 + 12, state.m_jointDeltasJacobian.cols())
1312 Вызывает state.m_worldMatricesJacobian.resize(numJoints * 12, state.m_jointDeltasJacobian.cols())
1313 Вызывает state.m_skinningMatricesJacobian.resize(numJoints * 12, state.m_jointDeltasJacobian.cols())
1318 Объявляет — auto updateLocalMatricesNoScale = [&](int start, int end) { constexpr int dofPerJoint = 6; Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint); for (int jointIndex = start; jointIndex < end; ++jointIndex) { const T& drx = jointState[dofPerJoint * jointIndex + 3]; const T& dry = jointState[dofPerJoint * jointIndex + 4]; const T& drz = jointState[dofPerJoint * jointIndex + 5]; state.m_localMatrices[jointIndex].linear() = m->jointRestOrientation[jointIndex] * EulerXYZ(drx, dry, drz); state.m_localMatrices[jointIndex].translation() = jointState.segment(dofPerJoint * jointIndex + 0, 3) + m->jointRestPose.col(jointIndex); if (diffJoints.HasJacobian()) { // gather jacobian of drx, dry, drz and combine with euler jacobian auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(m->jointRestOrientation[jointIndex]); auto eulerJacobian = EulerXYZJacobianDense<T>(drx, dry, drz); dmat.block(0, 3, 9, 3) = jacobianOfPreMultiply * eulerJacobian; // translation jacobian is just the copy of the respective rows of the joint jacobians dmat(9, 0) = T(1); dmat(10, 1) = T(1); dmat(11, 2) = T(1); } state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_jointDeltasJacobian.cols()) = dmat * state.m_jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.m_jointDeltasJacobian.cols()); } };
1359 Объявляет — auto updateLocalMatrices = [&](int start, int end) { constexpr int dofPerJoint = 9; Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint); for (int jointIndex = start; jointIndex < end; ++jointIndex) { const T& drx = jointState[dofPerJoint * jointIndex + 3]; const T& dry = jointState[dofPerJoint * jointIndex + 4]; const T& drz = jointState[dofPerJoint * jointIndex + 5]; const T& dsx = jointState[dofPerJoint * jointIndex + 6]; const T& dsy = jointState[dofPerJoint * jointIndex + 7]; const T& dsz = jointState[dofPerJoint * jointIndex + 8]; state.m_localMatrices[jointIndex].linear() = m->jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T( 1) + dsx, T( 1) + dsy, T(1) + dsz); state.m_localMatrices[jointIndex].translation() = jointState.segment(dofPerJoint * jointIndex + 0, 3) + m->jointRestPose.col(jointIndex); if (diffJoints.HasJacobian()) { // gather jacobian of drx, dry, drz, dsx, dsy, dsz, and combine with euler jacobian and scale jacobian auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(m->jointRestOrientation[jointIndex]); auto eulerAndScaleJacobian = EulerXYZAndScaleJacobianDense<T>(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz); dmat.block(0, 3, 9, 6) = jacobianOfPreMultiply * eulerAndScaleJacobian; // translation jacobian is just the copy of the respective rows of the joint jacobians dmat(9, 0) = T(1); dmat(10, 1) = T(1); dmat(11, 2) = T(1); } state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_jointDeltasJacobian.cols()) = dmat * state.m_jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.m_jointDeltasJacobian.cols()); } };
1416 Объявляет — const int numTasks = int(m->jointRestPose.cols());
1417 Если (diffJoints.HasJacobian() && (state.m_localMatricesJacobian.size() > 1000) && m->taskThreadPool)
1419   Если (m->withJointScaling)
1421     Вызывает m->taskThreadPool->AddTaskRangeAndWait(numTasks, updateLocalMatrices)
1423   Иначе
1425     Вызывает m->taskThreadPool->AddTaskRangeAndWait(numTasks, updateLocalMatricesNoScale)
1428 Иначе
1430   Если (m->withJointScaling)
1432     Вызывает updateLocalMatrices(0, numTasks)
1434   Иначе
1436     Вызывает updateLocalMatricesNoScale(0, numTasks)
1440 Вызывает state.m_localMatricesJacobian.block(numJoints * 12, 0, 12, state.m_localMatricesJacobian.cols()).setZero()
1442 Если (diffRigid.Linear().HasJacobian())
1445   Вызывает diffRigid.Linear().Jacobian().CopyToDenseMatrix(state.m_localMatricesJacobian.block(numJoints * 12, diffRigid.Linear().Jacobian(). StartCol() - startCol, 9, diffRigid.Linear().Jacobian().Cols() - diffRigid.Linear().Jacobian(). StartCol()))
1453 Если (diffRigid.Translation().HasJacobian())
1456   Вызывает diffRigid.Translation().Jacobian().CopyToDenseMatrix(state.m_localMatricesJacobian.block(numJoints * 12 + 9, diffRigid.Translation(). Jacobian().StartCol() - startCol, 3, diffRigid.Translation(). Jacobian().Cols() - diffRigid.Translation(). Jacobian().StartCol()))
1470 Цикл — for (size_t hierarchyLevel = 0; hierarchyLevel < m->jointIndicesPerHierarchyLevel.size(); ++hierarchyLevel)
1472   Объявляет — const std::vector<int>& jointsPerLevel = m->jointIndicesPerHierarchyLevel[hierarchyLevel];
1473   Объявляет — const int numTasks = static_cast<int>(jointsPerLevel.size());
1474   Объявляет — auto updateWorldAndSkinningMatrices = [&](int start, int end) { for (int taskId = start; taskId < end; ++taskId) { const int jointIndex = jointsPerLevel[taskId]; const int parentIndex = m->jointRig2.GetParentIndex(jointIndex); if (parentIndex >= 0) { state.m_worldMatrices[jointIndex] = state.m_worldMatrices[parentIndex] * state.m_localMatrices[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_worldMatrices[parentIndex].matrix(), state.m_worldMatricesJacobian.block(parentIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_localMatrices[jointIndex].matrix(), state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols())); } else { // root node state.m_worldMatrices[jointIndex] = Eigen::Transform<T, 3, Eigen::Affine>(diffRigid.Matrix()) * state.m_localMatrices[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), diffRigid.Matrix(), state.m_localMatricesJacobian.block(numJoints * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_localMatrices[jointIndex].matrix(), state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols())); } } };
1510   Если (diffJoints.HasJacobian() && (state.m_localMatricesJacobian.size() > 1000) && m->taskThreadPool)
1512     Вызывает m->taskThreadPool->AddTaskRangeAndWait(numTasks, updateWorldAndSkinningMatrices)
1514   Иначе
1516     Вызывает updateWorldAndSkinningMatrices(0, numTasks)
1522 Объявляет — const int numTasks = static_cast<int>(state.m_worldMatrices.size());
1523 Объявляет — auto updateWorldAndSkinningMatrices = [&](int start, int end) { for (int taskId = start; taskId < end; ++taskId) { const int jointIndex = taskId; state.m_skinningMatrices[jointIndex] = state.m_worldMatrices[jointIndex] * m->jointRig2StateInverseBindPoses[jointIndex]; // dense jacobian multiply AffineJacobianMultiply<T>(state.m_skinningMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_worldMatrices[jointIndex].matrix(), state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), m->jointRig2StateInverseBindPoses[jointIndex].matrix()); } };
1538 Если (diffJoints.HasJacobian() && (state.m_localMatricesJacobian.size() > 1000) && m->taskThreadPool)
1540   Вызывает m->taskThreadPool->AddTaskRangeAndWait(numTasks, updateWorldAndSkinningMatrices)
1542 Иначе
1544   Вызывает updateWorldAndSkinningMatrices(0, numTasks)
1550 Если (diffRigid.HasJacobian() || diffJoints.HasJacobian())
1552   Записывает в state.m_jointJacobianColOffset значение startCol
1554 Иначе
1556   Записывает в state.m_jointJacobianColOffset значение -1
```

<a id="sym-488273"></a>

## RigGeometry::EvaluateJointDeltas::__anon75f66d180202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1291 · function

```
RigGeometry::EvaluateJointDeltas::__anon75f66d180202(const DiffData<T>& diffData)
```

Лямбда AST · строки 1291–1297

```
1291 Захват лямбды — [&]
1292 Если (diffData.HasJacobian())
1294   Записывает в startCol значение std::min<int>(startCol, diffData.Jacobian().StartCol())
1295   Записывает в endCol значение std::max<int>(endCol, diffData.Jacobian().Cols())
```

<a id="sym-488274"></a>

## RigGeometry::EvaluateJointDeltas::__anon75f66d180302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1318 · function

```
RigGeometry::EvaluateJointDeltas::__anon75f66d180302(int start, int end)
```

Лямбда AST · строки 1318–1357

```
1318 Захват лямбды — [&]
1319 Объявляет — constexpr int dofPerJoint = 6;
1321 Объявляет — Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint);
1324 Цикл — for (int jointIndex = start; jointIndex < end; ++jointIndex)
1326   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
1327   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
1328   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
1330   Записывает в state.m_localMatrices[jointIndex].linear() значение m->jointRestOrientation[jointIndex] * EulerXYZ(drx, dry, drz)
1331   Записывает в state.m_localMatrices[jointIndex].translation() значение jointState.segment(dofPerJoint * jointIndex + 0, 3) + m->jointRestPose.col(jointIndex)
1334   Если (diffJoints.HasJacobian())
1337     Объявляет — auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(m->jointRestOrientation[jointIndex]);
1339     Объявляет — auto eulerJacobian = EulerXYZJacobianDense<T>(drx, dry, drz);
1341     Записывает в dmat.block(0, 3, 9, 3) значение jacobianOfPreMultiply * eulerJacobian
1344     Записывает в dmat(9, 0) значение T(1)
1345     Записывает в dmat(10, 1) значение T(1)
1346     Записывает в dmat(11, 2) значение T(1)
1349   Записывает в state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_jointDeltasJacobian.cols()) значение dmat * state.m_jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.m_jointDeltasJacobian.cols())
```

<a id="sym-488275"></a>

## RigGeometry::EvaluateJointDeltas::__anon75f66d180402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1359 · function

```
RigGeometry::EvaluateJointDeltas::__anon75f66d180402(int start, int end)
```

Лямбда AST · строки 1359–1414

```
1359 Захват лямбды — [&]
1360 Объявляет — constexpr int dofPerJoint = 9;
1362 Объявляет — Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor> dmat = Eigen::Matrix<T, 12, dofPerJoint, Eigen::RowMajor>::Zero(12, dofPerJoint);
1365 Цикл — for (int jointIndex = start; jointIndex < end; ++jointIndex)
1367   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
1368   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
1369   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
1371   Объявляет — const T& dsx = jointState[dofPerJoint * jointIndex + 6];
1372   Объявляет — const T& dsy = jointState[dofPerJoint * jointIndex + 7];
1373   Объявляет — const T& dsz = jointState[dofPerJoint * jointIndex + 8];
1375   Записывает в state.m_localMatrices[jointIndex].linear() значение m->jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T( 1) + dsx, T( 1) + dsy, T(1) + dsz)
1384   Записывает в state.m_localMatrices[jointIndex].translation() значение jointState.segment(dofPerJoint * jointIndex + 0, 3) + m->jointRestPose.col(jointIndex)
1387   Если (diffJoints.HasJacobian())
1390     Объявляет — auto jacobianOfPreMultiply = JacobianOfPremultipliedMatrixDense<T, 3, 3, 3>(m->jointRestOrientation[jointIndex]);
1392     Объявляет — auto eulerAndScaleJacobian = EulerXYZAndScaleJacobianDense<T>(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz);
1398     Записывает в dmat.block(0, 3, 9, 6) значение jacobianOfPreMultiply * eulerAndScaleJacobian
1401     Записывает в dmat(9, 0) значение T(1)
1402     Записывает в dmat(10, 1) значение T(1)
1403     Записывает в dmat(11, 2) значение T(1)
1406   Записывает в state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_jointDeltasJacobian.cols()) значение dmat * state.m_jointDeltasJacobian.block( jointIndex * dofPerJoint, 0, dofPerJoint, state.m_jointDeltasJacobian.cols())
```

<a id="sym-488276"></a>

## RigGeometry::EvaluateJointDeltas::__anon75f66d180502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1474 · function

```
RigGeometry::EvaluateJointDeltas::__anon75f66d180502(int start, int end)
```

Лямбда AST · строки 1474–1509

```
1474 Захват лямбды — [&]
1475 Цикл — for (int taskId = start; taskId < end; ++taskId)
1477   Объявляет — const int jointIndex = jointsPerLevel[taskId];
1478   Объявляет — const int parentIndex = m->jointRig2.GetParentIndex(jointIndex);
1479   Если (parentIndex >= 0)
1481     Записывает в state.m_worldMatrices[jointIndex] значение state.m_worldMatrices[parentIndex] * state.m_localMatrices[jointIndex]
1484     Вызывает AffineJacobianMultiply<T>(state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_worldMatrices[parentIndex].matrix(), state.m_worldMatricesJacobian.block(parentIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_localMatrices[jointIndex].matrix(), state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()))
1493   Иначе
1496     Записывает в state.m_worldMatrices[jointIndex] значение Eigen::Transform<T, 3, Eigen::Affine>(diffRigid.Matrix()) * state.m_localMatrices[jointIndex]
1499     Вызывает AffineJacobianMultiply<T>(state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), diffRigid.Matrix(), state.m_localMatricesJacobian.block(numJoints * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_localMatrices[jointIndex].matrix(), state.m_localMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()))
```

<a id="sym-488277"></a>

## RigGeometry::EvaluateJointDeltas::__anon75f66d180602

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1523 · function

```
RigGeometry::EvaluateJointDeltas::__anon75f66d180602(int start, int end)
```

Лямбда AST · строки 1523–1537

```
1523 Захват лямбды — [&]
1524 Цикл — for (int taskId = start; taskId < end; ++taskId)
1526   Объявляет — const int jointIndex = taskId;
1527   Записывает в state.m_skinningMatrices[jointIndex] значение state.m_worldMatrices[jointIndex] * m->jointRig2StateInverseBindPoses[jointIndex]
1530   Вызывает AffineJacobianMultiply<T>(state.m_skinningMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), state.m_worldMatrices[jointIndex].matrix(), state.m_worldMatricesJacobian.block(jointIndex * 12, 0, 12, state.m_localMatricesJacobian.cols()), m->jointRig2StateInverseBindPoses[jointIndex].matrix())
```

<a id="sym-488278"></a>

## RigGeometry::EvaluateJointDeltasWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1561 · function

```
void RigGeometry::EvaluateJointDeltasWithoutJacobians(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,State & state) const
```

AST · строки 1561–1625

```
1563 Объявляет — Eigen::Ref<const Eigen::VectorX<T>> jointState = diffJoints.Value();
1565 Объявляет — const int numJoints = m->jointRig2.NumJoints();
1566 Записывает в state.m_withJacobians значение false
1567 Вызывает state.m_localMatrices.resize(numJoints)
1568 Вызывает state.m_worldMatrices.resize(numJoints)
1569 Вызывает state.m_skinningMatrices.resize(numJoints)
1570 Записывает в state.m_jointJacobianColOffset значение -1
1573 Объявляет — const int dofPerJoint = m->withJointScaling ? 9 : 6;
1574 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
1576   Объявляет — const T& drx = jointState[dofPerJoint * jointIndex + 3];
1577   Объявляет — const T& dry = jointState[dofPerJoint * jointIndex + 4];
1578   Объявляет — const T& drz = jointState[dofPerJoint * jointIndex + 5];
1580   Объявляет — Eigen::Matrix<T, 3, 3> R;
1582   Если (m->withJointScaling && (jointState.segment(dofPerJoint * jointIndex + 6, 3).squaredNorm() > 0))
1584     Объявляет — const T& dsx = jointState[dofPerJoint * jointIndex + 6];
1585     Объявляет — const T& dsy = jointState[dofPerJoint * jointIndex + 7];
1586     Объявляет — const T& dsz = jointState[dofPerJoint * jointIndex + 8];
1588     Записывает в R значение m->jointRestOrientation[jointIndex] * EulerXYZAndScale(drx, dry, drz, T(1) + dsx, T(1) + dsy, T(1) + dsz)
1590   Иначе
1592     Записывает в R значение m->jointRestOrientation[jointIndex] * EulerXYZ(drx, dry, drz)
1595   Записывает в state.m_localMatrices[jointIndex].linear() значение R
1596   Записывает в state.m_localMatrices[jointIndex].translation() значение jointState.segment(dofPerJoint * jointIndex + 0, 3) + m->jointRestPose.col(jointIndex)
1601 Цикл — for (size_t hierarchyLevel = 0; hierarchyLevel < m->jointIndicesPerHierarchyLevel.size(); ++hierarchyLevel)
1603   Объявляет — const std::vector<int>& jointsPerLevel = m->jointIndicesPerHierarchyLevel[hierarchyLevel];
1604   Перебор — for (const int jointIndex : jointsPerLevel)
1606     Объявляет — const int parentIndex = m->jointRig2.GetParentIndex(jointIndex);
1607     Если (parentIndex >= 0)
1609       Записывает в state.m_worldMatrices[jointIndex] значение state.m_worldMatrices[parentIndex] * state.m_localMatrices[jointIndex]
1611     Иначе
1614       Записывает в state.m_worldMatrices[jointIndex] значение Eigen::Transform<T, 3, Eigen::Affine>(diffRigid.Matrix()) * state.m_localMatrices[jointIndex]
1621 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
1623   Записывает в state.m_skinningMatrices[jointIndex] значение state.m_worldMatrices[jointIndex] * m->jointRig2StateInverseBindPoses[jointIndex]
```

<a id="sym-488279"></a>

## Flatten

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1628 · function

```
Eigen::Ref<Eigen::Vector<T,-1>> Flatten(Eigen::Matrix<T,R,C> & matrix)
```

AST · строки 1628–1630

```
1629 Возвращает Eigen::Map<Eigen::Vector<T, -1>>(matrix.data(), matrix.rows() * matrix.cols())
```

<a id="sym-488280"></a>

## Flatten

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1633 · function

```
Eigen::Ref<const Eigen::Vector<T,-1>> Flatten(const Eigen::Matrix<T,R,C> & matrix)
```

AST · строки 1633–1635

```
1634 Возвращает Eigen::Map<const Eigen::Vector<T, -1>>(matrix.data(), matrix.rows() * matrix.cols())
```

<a id="sym-488281"></a>

## RigGeometry::EvaluateBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1638 · function

```
void RigGeometry::EvaluateBlendshapes(const DiffData<T> & diffPsd,int meshIndex,State & state) const
```

AST · строки 1638–1726

```
1640 Вызывает state.SetupForMesh(meshIndex)
1641 Объявляет — auto& meshData = *m->meshData[meshIndex];
1644 Записывает в state.m_meshJacobianData[meshIndex].blendshapeVertices значение meshData.mesh.Vertices()
1645 Записывает в state.m_meshJacobianData[meshIndex].blendshapeJacobianColOffset значение -1
1648 Если (meshData.blendshapeControlsToMeshBlendshapeControls.size() == 0)
1650   Завершает вызов без значения
1653 Объявляет — auto blendshapeVerticesFlattened = Flatten(state.m_meshJacobianData[meshIndex].blendshapeVertices);
1656 Объявляет — const DiffData<T> diffMeshBlendshapes = GatherFunction<T>::Gather(diffPsd, meshData.blendshapeControlsToMeshBlendshapeControls);
1660 Ветка препроцессора — #ifdef EIGEN_USE_BLAS
1661   Обновляет blendshapeVerticesFlattened.noalias() операцией += с meshData.blendshapeMatrixDenseRM * diffMeshBlendshapes.Value()
1662   Ветка препроцессора — #else
1664     Объявляет — const int numVertices = int(state.m_meshJacobianData[meshIndex].blendshapeVertices.cols());
1665     Если ((meshData.blendshapeMatrixDenseRM.size() > 30000) && m->taskThreadPool)
1671       Объявляет — auto parallelMatrixMultiply = [&](int start, int end) { blendshapeVerticesFlattened.segment(start, end - start).noalias() += meshData.blendshapeMatrixDenseRM.block( start, 0, end - start, diffMeshBlendshapes.Size()) * diffMeshBlendshapes.Value(); };
1681       Вызывает m->taskThreadPool->AddTaskRangeAndWait(3 * numVertices, parallelMatrixMultiply)
1683     Иначе
1685       Обновляет blendshapeVerticesFlattened операцией += с meshData.blendshapeMatrixDenseRM * diffMeshBlendshapes.Value()
1690 Если (diffMeshBlendshapes.HasJacobian())
1692   Объявляет — const int blendshapeJacobianColOffset = diffMeshBlendshapes.Jacobian().StartCol();
1693   Объявляет — SparseMatrix<T> diffBlendshapesSparseMatrixTransposed = diffMeshBlendshapes.Jacobian().AsSparseMatrix()->transpose();
1694   Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& jacobianMatrix = *(state.m_meshJacobianData[meshIndex].blendshapeJacobianRM);
1695   Вызывает jacobianMatrix.resize(meshData.blendshapeMatrixDenseRM.rows(), diffMeshBlendshapes.Jacobian().Cols() - diffMeshBlendshapes.Jacobian().StartCol())
1698   Объявляет — auto calculate_dVertex_dBlendshapes_rm = [&](int start, int end) { for (int r = start; r < end; ++r) { for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl) { T acc = 0; for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it) { acc += it.value() * meshData.blendshapeMatrixDenseRM(r, it.col()); } jacobianMatrix(r, ctrl - blendshapeJacobianColOffset) = acc; } } };
1714   Если ((jacobianMatrix.size() > 10000) && m->taskThreadPool)
1716     Вызывает m->taskThreadPool->AddTaskRangeAndWait(int(state.m_meshJacobianData[meshIndex].blendshapeVertices.size()), calculate_dVertex_dBlendshapes_rm)
1719   Иначе
1721     Вызывает calculate_dVertex_dBlendshapes_rm(0, int(state.m_meshJacobianData[meshIndex].blendshapeVertices.size()))
1724   Записывает в state.m_meshJacobianData[meshIndex].blendshapeJacobianColOffset значение blendshapeJacobianColOffset
```

<a id="sym-488282"></a>

## RigGeometry::EvaluateBlendshapes::__anon75f66d180702

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1672 · function

```
RigGeometry::EvaluateBlendshapes::__anon75f66d180702(int start, int end)
```

Лямбда AST · строки 1672–1680

```
1671 Захват лямбды — [&]
1673 Обновляет blendshapeVerticesFlattened.segment(start, end - start).noalias() операцией += с meshData.blendshapeMatrixDenseRM.block( start, 0, end - start, diffMeshBlendshapes.Size()) * diffMeshBlendshapes.Value()
```

<a id="sym-488283"></a>

## RigGeometry::EvaluateBlendshapes::__anon75f66d180802

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1699 · function

```
RigGeometry::EvaluateBlendshapes::__anon75f66d180802(int start, int end)
```

Лямбда AST · строки 1699–1713

```
1698 Захват лямбды — [&]
1700 Цикл — for (int r = start; r < end; ++r)
1702   Цикл — for (int ctrl = blendshapeJacobianColOffset; ctrl < int(diffBlendshapesSparseMatrixTransposed.rows()); ++ctrl)
1705     Объявляет — T acc = 0;
1706     Цикл — for (typename SparseMatrix<T>::InnerIterator it(diffBlendshapesSparseMatrixTransposed, ctrl); it; ++it)
1708       Обновляет acc операцией += с it.value() * meshData.blendshapeMatrixDenseRM(r, it.col())
1710     Записывает в jacobianMatrix(r, ctrl - blendshapeJacobianColOffset) значение acc
```

<a id="sym-488284"></a>

## CreateDiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1729 · function

```
DiffDataMatrix<T,3,-1> CreateDiffDataMatrix(const Eigen::Matrix<T,3,-1> & matrix,const std::shared_ptr<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseJacobian,int colOffset)
```

AST · строки 1729–1743

```
1735 Если (denseJacobian && (denseJacobian->size() > 0))
1737   Возвращает DiffDataMatrix<T, 3, -1>(matrix, std::make_shared<DenseJacobian<T>>(denseJacobian, colOffset))
1739 Иначе
1741   Возвращает DiffDataMatrix<T, 3, -1>(matrix)
```

<a id="sym-488285"></a>

## RigGeometry::EvaluateRigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1746 · function

```
RigGeometry<T>::State & RigGeometry::EvaluateRigGeometry(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const DiffData<T> & diffPsd,const std::vector<int> & meshIndices,State & state) const
```

Границы Ctags · строки 1746–1855

```
1752 Объявляет — const bool requiresJacobians = diffRigid.HasJacobian() || diffJoints.HasJacobian() || diffPsd.HasJacobian();
1754 Объявляет — const bool hasRigid = diffRigid.HasJacobian() || ((diffRigid.Matrix() - Eigen::Matrix<T, 4, 4>::Identity()).norm() > T(1e-10));
1758 Перебор — for (const int meshIndex : meshIndices)
1760   Если ((meshIndex >= 0) && m->meshData[meshIndex])
1762     Вызывает EvaluateBlendshapes(diffPsd, meshIndex, state)
1769 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> deformedVertices;
1771 Если (m->jointRig2.NumJoints() > 0)
1773   Если (requiresJacobians)
1775     Вызывает EvaluateJointDeltas(diffRigid, diffJoints, state)
1777   Иначе
1779     Вызывает EvaluateJointDeltasWithoutJacobians(diffRigid, diffJoints, state)
1785 Иначе
1787   Если (diffJoints.Size() > 0)
1789     Вызывает LOG_WARNING("RigGeometry does not contain joints, but RigGeometry is called with deltas on joints")
1793 Цикл — for (size_t i = 0; i < meshIndices.size(); ++i)
1795   Объявляет — const int meshIndex = meshIndices[i];
1796   Если ((meshIndex >= 0) && m->meshData[meshIndex])
1798     Объявляет — const auto& meshData = *m->meshData[meshIndex];
1799     Объявляет — const auto& jacData = state.m_meshJacobianData[meshIndex];
1800     Если (m->jointRig2.HasSkinningWeights(meshData.meshName))
1802       Если (requiresJacobians)
1804         Вызывает EvaluateSkinningWithJacobians(meshIndex, state)
1806       Иначе
1808         Вызывает EvaluateSkinningWithoutJacobians(meshIndex, state)
1813       Если (state.m_meshJacobianData[meshIndices[i]].finalJacobianColOffset >= 0)
1815         Вызывает deformedVertices.emplace_back(CreateDiffDataMatrix(jacData.finalVertices, jacData.finalJacobianRM, jacData.finalJacobianColOffset))
1818       Иначе
1820         Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(jacData.finalVertices))
1826     Иначе
1829       Если (state.m_meshJacobianData[meshIndices[i]].blendshapeJacobianColOffset >= 0)
1831         Вызывает deformedVertices.emplace_back(CreateDiffDataMatrix(jacData.blendshapeVertices, jacData.blendshapeJacobianRM, jacData.blendshapeJacobianColOffset))
1834       Иначе
1836         Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(jacData.blendshapeVertices))
1838       Если (hasRigid)
1841         Записывает в deformedVertices[i] значение diffRigid.Transform(deformedVertices[i])
1845   Иначе
1847     Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(3, 0, DiffData<T>(Vector<T>())))
1851 Записывает в state.m_vertices значение std::move(deformedVertices)
1852 Записывает в state.m_meshIndices значение meshIndices
1854 Возвращает state
```

<a id="sym-488286"></a>

## RigGeometry::EvaluateRigGeometry

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1858 · function

```
RigGeometry<T>::State RigGeometry::EvaluateRigGeometry(const DiffDataAffine<T,3,3> & rigid,const DiffData<T> & joints,const DiffData<T> & blendshapes,const std::vector<int> & meshIndices) const
```

AST · строки 1858–1866

```
1863 Объявляет — State state;
1864 Вызывает EvaluateRigGeometry(rigid, joints, blendshapes, meshIndices, state)
1865 Возвращает state
```

<a id="sym-488287"></a>

## RigGeometry::EvaluateSkinningWithJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1869 · function

```
void RigGeometry::EvaluateSkinningWithJacobians(int meshIndex,State & state) const
```

AST · строки 1869–1969

```
1873 Объявляет — const auto& meshData = *m->meshData[meshIndex];
1874 Объявляет — auto& stateData = state.m_meshJacobianData[meshIndex];
1877 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = stateData.blendshapeVertices;
1878 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = stateData.finalVertices;
1879 Вызывает deformedVertices.resize(3, restVertices.cols())
1881 Объявляет — const SparseMatrix<T>& vertexInfluenceWeights = m->jointRig2.GetSkinningWeights(meshData.meshName);
1882 Объявляет — const int numVertices = int(vertexInfluenceWeights.outerSize());
1884 Если (int(vertexInfluenceWeights.outerSize()) != int(restVertices.cols()))
1886   Вызывает CARBON_CRITICAL("all vertices need to be influenced by a node")
1890 Объявляет — int maxCols = -1;
1891 Объявляет — int startCol = std::numeric_limits<int>::max();
1893 Если (state.m_jointJacobianColOffset >= 0)
1895   Записывает в maxCols значение std::max<int>(int(state.m_skinningMatricesJacobian.cols()) + state.m_jointJacobianColOffset, maxCols)
1896   Записывает в startCol значение std::min<int>(state.m_jointJacobianColOffset, startCol)
1899 Если (stateData.blendshapeJacobianColOffset >= 0)
1901   Записывает в maxCols значение std::max<int>(int(stateData.blendshapeJacobianRM->cols()) + stateData.blendshapeJacobianColOffset, maxCols)
1902   Записывает в startCol значение std::min<int>(stateData.blendshapeJacobianColOffset, startCol)
1904 Записывает в startCol значение std::max<int>(0, startCol)
1906 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor>& denseJacobian = *(stateData.finalJacobianRM);
1907 Вызывает denseJacobian.resize(3 * numVertices, maxCols - startCol)
1909 Объявляет — auto evaluateVertexSkinning = [&](int start, int end) { for (int vID = start; vID < end; ++vID) { if (denseJacobian.cols() > 0) { denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero(); } Eigen::Vector3<T> result(0, 0, 0); for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights, vID); it; ++it) { const int64_t& jointIndex = it.col(); const T& weight = it.value(); result += weight * (state.m_skinningMatrices[jointIndex] * restVertices.col(vID)); if (state.m_jointJacobianColOffset >= 0) { const int colOffset = state.m_jointJacobianColOffset - startCol; const int jacCols = int(state.m_skinningMatricesJacobian.cols()); for (int j = 0; j < 3; j++) { denseJacobian.block(3 * vID, colOffset, 3, jacCols) += (weight * restVertices(j, vID)) * state.m_skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols); } denseJacobian.block(3 * vID, colOffset, 3, jacCols) += weight * state.m_skinningMatricesJacobian.block( 12 * jointIndex + 9, 0, 3, jacCols); } if (stateData.blendshapeJacobianColOffset >= 0) { const int colOffset = stateData.blendshapeJacobianColOffset - startCol; denseJacobian.block(3 * vID, colOffset, 3, stateData.blendshapeJacobianRM->cols()) += (weight * state.m_skinningMatrices[jointIndex].linear()) * stateData.blendshapeJacobianRM->block(3 * vID, 0, 3, stateData.blendshapeJacobianRM->cols()); } } deformedVertices.col(vID) = result; } };
1957 Если ((denseJacobian.size() > 5000) && m->taskThreadPool)
1959   Вызывает m->taskThreadPool->AddTaskRangeAndWait(int(vertexInfluenceWeights.outerSize()), evaluateVertexSkinning)
1961 Иначе
1963   Вызывает evaluateVertexSkinning(0, int(vertexInfluenceWeights.outerSize()))
1966 Записывает в stateData.finalJacobianColOffset значение (maxCols > 0) ? startCol : -1
```

<a id="sym-488288"></a>

## RigGeometry::EvaluateSkinningWithJacobians::__anon75f66d180902

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1909 · function

```
RigGeometry::EvaluateSkinningWithJacobians::__anon75f66d180902(int start, int end)
```

Лямбда AST · строки 1909–1955

```
1909 Захват лямбды — [&]
1910 Цикл — for (int vID = start; vID < end; ++vID)
1912   Если (denseJacobian.cols() > 0)
1914     Вызывает denseJacobian.block(3 * vID, 0, 3, denseJacobian.cols()).setZero()
1916   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
1917   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights, vID); it; ++it)
1919     Объявляет — const int64_t& jointIndex = it.col();
1920     Объявляет — const T& weight = it.value();
1921     Обновляет result операцией += с weight * (state.m_skinningMatrices[jointIndex] * restVertices.col(vID))
1923     Если (state.m_jointJacobianColOffset >= 0)
1925       Объявляет — const int colOffset = state.m_jointJacobianColOffset - startCol;
1926       Объявляет — const int jacCols = int(state.m_skinningMatricesJacobian.cols());
1927       Цикл — for (int j = 0; j < 3; j++)
1929         Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols) операцией += с (weight * restVertices(j, vID)) * state.m_skinningMatricesJacobian.block( 12 * jointIndex + 3 * j, 0, 3, jacCols)
1937       Обновляет denseJacobian.block(3 * vID, colOffset, 3, jacCols) операцией += с weight * state.m_skinningMatricesJacobian.block( 12 * jointIndex + 9, 0, 3, jacCols)
1944     Если (stateData.blendshapeJacobianColOffset >= 0)
1946       Объявляет — const int colOffset = stateData.blendshapeJacobianColOffset - startCol;
1947       Обновляет denseJacobian.block(3 * vID, colOffset, 3, stateData.blendshapeJacobianRM->cols()) операцией += с (weight * state.m_skinningMatrices[jointIndex].linear()) * stateData.blendshapeJacobianRM->block(3 * vID, 0, 3, stateData.blendshapeJacobianRM->cols())
1953   Записывает в deformedVertices.col(vID) значение result
```

<a id="sym-488289"></a>

## RigGeometry::EvaluateSkinningWithoutJacobians

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1972 · function

```
void RigGeometry::EvaluateSkinningWithoutJacobians(int meshIndex,State & state) const
```

AST · строки 1972–1995

```
1974 Объявляет — const auto& meshData = *m->meshData[meshIndex];
1975 Объявляет — auto& stateData = state.m_meshJacobianData[meshIndex];
1977 Объявляет — const Eigen::Matrix<T, 3, -1>& restVertices = stateData.blendshapeVertices;
1978 Объявляет — Eigen::Matrix<T, 3, -1>& deformedVertices = stateData.finalVertices;
1979 Вызывает deformedVertices.resize(3, restVertices.cols())
1981 Объявляет — const SparseMatrix<T>& vertexInfluenceWeights = m->jointRig2.GetSkinningWeights(meshData.meshName);
1982 Объявляет — const int numVertices = int(vertexInfluenceWeights.outerSize());
1984 Цикл — for (int vID = 0; vID < numVertices; ++vID)
1986   Объявляет — Eigen::Vector3<T> result(0, 0, 0);
1987   Цикл — for (typename SparseMatrix<T>::InnerIterator it(vertexInfluenceWeights, vID); it; ++it)
1989     Обновляет result операцией += с it.value() * (state.m_skinningMatrices[it.col()] * restVertices.col(vID))
1991   Записывает в deformedVertices.col(vID) значение result
1994 Записывает в stateData.finalJacobianColOffset значение -1
```

<a id="sym-488290"></a>

## RigGeometry::MakeBlendshapeOnly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 1998 · function

```
void RigGeometry::MakeBlendshapeOnly(const RigLogic<T> & rigLogic)
```

AST · строки 1998–2188

```
2000 Вызывает m->blendshapeInfo.Clear()
2003 Объявляет — std::set<int> meshesToExclude;
2004 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
2006   Вызывает meshesToExclude.insert(EyeLeftMeshIndex(lod))
2007   Вызывает meshesToExclude.insert(EyeRightMeshIndex(lod))
2010 Объявляет — const int totalControls = rigLogic.NumTotalControls();
2012 Объявляет — Timer timer;
2014 Объявляет — const std::vector<std::tuple<int, int, Eigen::VectorX<T>>> allExpressionPSDs = rigLogic.GetAllExpressions();
2015 Если (int(allExpressionPSDs.size()) != totalControls)
2017   Вызывает CARBON_CRITICAL("number of expressions should match the total number of controls (raw + psd)")
2019 Вызывает LOG_INFO("time to get expressions: {}", timer.Current())
2020 Вызывает timer.Restart()
2023 Объявляет — std::vector<std::vector<Eigen::Matrix<T, 3, -1>>> allExpressions(m->meshData.size(), std::vector<Eigen::Matrix<T, 3, -1>>(totalControls));
2025 Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
2027   Если (GetMeshIndicesForLOD(lod).empty())
2029     Переходит к следующей итерации — continue;
2032   Объявляет — auto evaluateExpressions = [&](int start, int end) { State state; for (int i = start; i < end; ++i) { const auto& [numAffected, psdIndex, psdControls] = allExpressionPSDs[i]; const DiffData<T> psdValues(psdControls); const DiffData<T> diffJoints = rigLogic.EvaluateJoints(psdValues, lod); EvaluateRigGeometry(DiffDataAffine<T, 3, 3>(), diffJoints, psdValues, GetMeshIndicesForLOD(lod), state); for (size_t j = 0; j < GetMeshIndicesForLOD(lod).size(); ++j) { allExpressions[GetMeshIndicesForLOD(lod)[j]][psdIndex] = state.Vertices()[j].Matrix(); } } };
2047   Если (m->taskThreadPool)
2049     Вызывает m->taskThreadPool->AddTaskRangeAndWait(int(allExpressionPSDs.size()), evaluateExpressions)
2051   Иначе
2053     Вызывает evaluateExpressions(0, int(allExpressionPSDs.size()))
2057 Вызывает LOG_INFO("time to evalute {} expressions: {}", totalControls, timer.Current())
2058 Вызывает timer.Restart()
2060 Вызывает m->blendshapeInfo.Clear()
2061 Объявляет — std::vector<int> allBlendshapeChannels(totalControls, -1);
2064 Цикл — for (int meshIndex = 0; meshIndex < NumMeshes(); ++meshIndex)
2066   Если (!IsValid(meshIndex))
2068     Переходит к следующей итерации — continue;
2070   Если (meshesToExclude.find(meshIndex) != meshesToExclude.end())
2072     Переходит к следующей итерации — continue;
2075   Объявляет — auto meshDataPtr = std::make_shared<MeshData<T>>(*m->meshData[meshIndex]);
2076   Записывает в m->meshData[meshIndex] значение meshDataPtr
2077   Объявляет — MeshData<T>& meshData = *meshDataPtr;
2079   Вызывает meshData.blendshapeChannels.clear()
2080   Записывает в meshData.blendshapeMatrixDense значение Eigen::Matrix<T, -1, -1>::Zero(meshData.blendshapeMatrixDense.rows(), totalControls)
2081   Вызывает meshData.blendshapeControlsToMeshBlendshapeControls.resize(totalControls)
2083   Объявляет — std::vector<bool> blendshapeCreated(totalControls, false);
2084   Перебор — for (const auto& [numAffected, psdControlIndex, psdControls] : allExpressionPSDs)
2086     Объявляет — Eigen::Matrix<T, 3, -1> existingExpression = meshData.mesh.Vertices();
2087     Цикл — for (int psdIndex = 0; psdIndex < int(psdControls.size()); ++psdIndex)
2089       Если ((psdControls[psdIndex] > 0) && (psdIndex != psdControlIndex))
2091         Если (!blendshapeCreated[psdIndex])
2093           Вызывает CARBON_CRITICAL("using psd blendshape {} for psd control {}, but it has not been created yet", psdIndex, psdControlIndex)
2097         Обновляет Eigen::Map<Eigen::VectorX<T>>(existingExpression.data(), existingExpression.size()) операцией += с psdControls[psdIndex] * meshData.blendshapeMatrixDense.col(psdIndex)
2102     Записывает в Eigen::Map<Eigen::Matrix<T, 3, -1>>(meshData.blendshapeMatrixDense.col(psdControlIndex).data(), 3, meshData.mesh.NumVertices()) значение allExpressions[meshIndex][psdControlIndex] - existingExpression
2105     Записывает в meshData.blendshapeControlsToMeshBlendshapeControls[psdControlIndex] значение psdControlIndex
2106     Записывает в blendshapeCreated[psdControlIndex] значение true
2108     Если (allBlendshapeChannels[psdControlIndex] < 0)
2110       Объявляет — const int currBlendshapeChannel = m->blendshapeInfo.NumBlendshapes();
2111       Записывает в allBlendshapeChannels[psdControlIndex] значение currBlendshapeChannel
2112       Вызывает m->blendshapeInfo.blendshapeNames.push_back(TITAN_NAMESPACE::fmt::format("control_{}", currBlendshapeChannel))
2113       Вызывает m->blendshapeInfo.blendshapeInputIndices.push_back((uint16_t)psdControlIndex)
2114       Вызывает m->blendshapeInfo.blendshapeOutputIndices.push_back((uint16_t)currBlendshapeChannel)
2116     Вызывает meshData.blendshapeChannels.push_back((uint16_t)allBlendshapeChannels[psdControlIndex])
2119   Объявляет — int currControl = 0;
2120   Объявляет — const T eps = T(0.05);
2121   Цикл — for (int k = 0; k < totalControls; ++k)
2123     Объявляет — const T blendshapeLength = meshData.blendshapeMatrixDense.col(k).norm();
2124     Если (blendshapeLength > eps)
2126       Записывает в meshData.blendshapeMatrixDense.col(currControl) значение meshData.blendshapeMatrixDense.col(k)
2127       Записывает в meshData.blendshapeControlsToMeshBlendshapeControls[currControl] значение k
2128       Операция — currControl++
2131   Вызывает meshData.blendshapeMatrixDense.conservativeResize(meshData.blendshapeMatrixDense.rows(), currControl)
2132   Записывает в meshData.blendshapeMatrixDenseRM значение meshData.blendshapeMatrixDense
2133   Вызывает meshData.blendshapeControlsToMeshBlendshapeControls.conservativeResize(currControl)
2134   Вызывает LOG_INFO("{} blendshapes for mesh {}", currControl, meshData.meshName)
2136 Вызывает LOG_INFO("time to create blendshapes: {}", timer.Current())
2137 Вызывает timer.Restart()
2140 Цикл — for (int meshIndex = 0; meshIndex < NumMeshes(); ++meshIndex)
2142   Если (!IsValid(meshIndex))
2144     Переходит к следующей итерации — continue;
2146   Если (meshesToExclude.find(meshIndex) != meshesToExclude.end())
2148     Переходит к следующей итерации — continue;
2150   Вызывает m->jointRig2.RemoveSkinningWeights(m->meshData[meshIndex]->meshName)
2152 Вызывает LOG_INFO("time to remove joints: {}", timer.Current())
2153 Вызывает timer.Restart()
2156 Объявляет — const T errorEps = T(1e-3);
2157 Объявляет — State state;
2158 Цикл — for (int i = 0; i < int(allExpressionPSDs.size()); ++i)
2160   Объявляет — const int psdIndex = std::get<1>(allExpressionPSDs[i]);
2161   Объявляет — const DiffData<T> psdValues(std::get<2>(allExpressionPSDs[i]));
2162   Цикл — for (int lod = 0; lod < rigLogic.NumLODs(); ++lod)
2164     Объявляет — const DiffData<T> diffJoints = rigLogic.EvaluateJoints(psdValues, lod);
2165     Вызывает EvaluateRigGeometry(DiffDataAffine<T, 3, 3>(), diffJoints, psdValues, GetMeshIndicesForLOD(lod), state)
2166     Цикл — for (size_t j = 0; j < GetMeshIndicesForLOD(lod).size(); ++j)
2168       Объявляет — const int meshIndex = GetMeshIndicesForLOD(lod)[j];
2169       Если (!IsValid(meshIndex))
2171         Переходит к следующей итерации — continue;
2173       Объявляет — const Eigen::Matrix<T, 3, -1> vertexDelta = allExpressions[meshIndex][psdIndex] - state.Vertices()[j].Matrix();
2174       Объявляет — const T error = vertexDelta.colwise().norm().mean();
2175       Если (error > errorEps)
2177         Вызывает LOG_WARNING("expression error for mesh {} and psd control {}: {} (max: {})", meshIndex, psdIndex, error, vertexDelta.rowwise().maxCoeff().transpose())
2186 Вызывает LOG_INFO("time to verify psd expressions: {}", timer.Current())
2187 Вызывает timer.Restart()
```

<a id="sym-488291"></a>

## RigGeometry::MakeBlendshapeOnly::__anon75f66d180a02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2032 · function

```
RigGeometry::MakeBlendshapeOnly::__anon75f66d180a02(int start, int end)
```

Лямбда AST · строки 2032–2046

```
2032 Захват лямбды — [&]
2033 Объявляет — State state;
2035 Цикл — for (int i = start; i < end; ++i)
2037   Объявляет — const auto& [numAffected, psdIndex, psdControls] = allExpressionPSDs[i];
2038   Объявляет — const DiffData<T> psdValues(psdControls);
2039   Объявляет — const DiffData<T> diffJoints = rigLogic.EvaluateJoints(psdValues, lod);
2040   Вызывает EvaluateRigGeometry(DiffDataAffine<T, 3, 3>(), diffJoints, psdValues, GetMeshIndicesForLOD(lod), state)
2041   Цикл — for (size_t j = 0; j < GetMeshIndicesForLOD(lod).size(); ++j)
2043     Записывает в allExpressions[GetMeshIndicesForLOD(lod)[j]][psdIndex] значение state.Vertices()[j].Matrix()
```

<a id="sym-488292"></a>

## RigGeometry::RemoveUnusedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2191 · function

```
void RigGeometry::RemoveUnusedJoints(RigLogic<T> & rigLogic)
```

AST · строки 2191–2243

```
2193 Объявляет — const int numJointsBefore = m->jointRig2.NumJoints();
2194 Объявляет — const std::vector<int> newToOldJointMapping = m->jointRig2.RemoveUnusedJoints();
2195 Объявляет — const int numJointsAfter = int(newToOldJointMapping.size());
2196 Объявляет — std::vector<int> oldToNew(numJointsBefore, -1);
2197 Цикл — for (int newIdx = 0; newIdx < int(newToOldJointMapping.size()); ++newIdx)
2199   Объявляет — const int oldIdx = newToOldJointMapping[newIdx];
2200   Записывает в oldToNew[oldIdx] значение newIdx
2204 Объявляет — std::vector<std::vector<int>> newJointIndicesForLOD;
2205 Перебор — for (const auto& jointIndices : m->jointIndicesForLOD)
2207   Объявляет — std::vector<int> newJointIndices;
2208   Перебор — for (const auto& jointIdx : jointIndices)
2210     Если (oldToNew[jointIdx] >= 0)
2212       Вызывает newJointIndices.push_back(oldToNew[jointIdx])
2215   Вызывает newJointIndicesForLOD.push_back(newJointIndices)
2217 Записывает в m->jointIndicesForLOD значение newJointIndicesForLOD
2219 Объявляет — Eigen::Matrix<T, 3, -1> jointRestPose(3, numJointsAfter);
2220 Объявляет — Eigen::Matrix<T, 3, -1> jointRestOrientationEuler(3, numJointsAfter);
2221 Объявляет — std::vector<Eigen::Matrix<T, 3, 3>> jointRestOrientation(numJointsAfter);
2222 Объявляет — std::vector<Eigen::Transform<T, 3, Eigen::Affine>> jointRig2StateBindPoses(numJointsAfter);
2223 Объявляет — std::vector<Eigen::Transform<T, 3, Eigen::Affine>> jointRig2StateInverseBindPoses(numJointsAfter);
2224 Цикл — for (int newIdx = 0; newIdx < numJointsAfter; ++newIdx)
2226   Объявляет — const int oldIdx = newToOldJointMapping[newIdx];
2227   Записывает в jointRestPose.col(newIdx) значение m->jointRestPose.col(oldIdx)
2228   Записывает в jointRestOrientationEuler.col(newIdx) значение m->jointRestOrientationEuler.col(oldIdx)
2229   Записывает в jointRestOrientation[newIdx] значение m->jointRestOrientation[oldIdx]
2230   Записывает в jointRig2StateBindPoses[newIdx] значение m->jointRig2StateBindPoses[oldIdx]
2231   Записывает в jointRig2StateInverseBindPoses[newIdx] значение m->jointRig2StateInverseBindPoses[oldIdx]
2233 Записывает в m->jointRestPose значение jointRestPose
2234 Записывает в m->jointRestOrientationEuler значение jointRestOrientationEuler
2235 Записывает в m->jointRestOrientation значение jointRestOrientation
2236 Записывает в m->jointRig2StateBindPoses значение jointRig2StateBindPoses
2237 Записывает в m->jointRig2StateInverseBindPoses значение jointRig2StateInverseBindPoses
2239 Записывает в m->jointIndicesPerHierarchyLevel значение m->jointRig2.GetJointsPerHierarchyLevel()
2242 Вызывает rigLogic.RemoveJoints(newToOldJointMapping)
```

<a id="sym-488293"></a>

## RigGeometry::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2246 · function

```
void RigGeometry::ReduceToLOD0Only()
```

AST · строки 2246–2263

```
2248 Цикл — for (size_t lod = 1; lod < m->meshIndicesForLOD.size(); ++lod)
2250   Цикл — for (size_t j = 0; j < m->meshIndicesForLOD[lod].size(); ++j)
2252     Объявляет — const int meshIndex = m->meshIndicesForLOD[lod][j];
2253     Если (m->meshData[meshIndex])
2255       Вызывает m->jointRig2.RemoveSkinningWeights(m->meshData[meshIndex]->meshName)
2256       Вызывает m->meshData[meshIndex].reset()
2261 Вызывает m->meshIndicesForLOD.resize(1)
2262 Вызывает m->jointIndicesForLOD.resize(1)
```

<a id="sym-488294"></a>

## RigGeometry::ReduceToMeshes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2266 · function

```
void RigGeometry::ReduceToMeshes(const std::vector<int> & meshIndices)
```

AST · строки 2266–2290

```
2268 Объявляет — std::set<int> meshesToKeep(meshIndices.begin(), meshIndices.end());
2269 Цикл — for (size_t lod = 0; lod < m->meshIndicesForLOD.size(); ++lod)
2271   Объявляет — std::vector<int> newMeshIndicesForLOD;
2272   Цикл — for (size_t j = 0; j < m->meshIndicesForLOD[lod].size(); ++j)
2274     Объявляет — const int meshIndex = m->meshIndicesForLOD[lod][j];
2275     Если (m->meshData[meshIndex])
2277       Если (meshesToKeep.find(meshIndex) != meshesToKeep.end())
2279         Вызывает newMeshIndicesForLOD.push_back(meshIndex)
2281       Иначе
2283         Вызывает m->jointRig2.RemoveSkinningWeights(m->meshData[meshIndex]->meshName)
2284         Вызывает m->meshData[meshIndex].reset()
2288   Записывает в m->meshIndicesForLOD[lod] значение newMeshIndicesForLOD
```

<a id="sym-488295"></a>

## RigGeometry::RemoveBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2293 · function

```
void RigGeometry::RemoveBlendshapes(const std::vector<int> & meshIndices)
```

AST · строки 2293–2307

```
2295 Перебор — for (int meshIndex : meshIndices)
2297   Если (IsValid(meshIndex) && (m->meshData[meshIndex]->blendshapeControlsToMeshBlendshapeControls.size() > 0))
2299     Объявляет — auto newMeshData = std::make_shared<MeshData<T>>(*m->meshData[meshIndex]);
2300     Записывает в newMeshData->blendshapeControlsToMeshBlendshapeControls значение Eigen::VectorXi()
2301     Записывает в newMeshData->blendshapeMatrixDense значение Eigen::Matrix<T, -1, -1>()
2302     Записывает в newMeshData->blendshapeMatrixDenseRM значение newMeshData->blendshapeMatrixDense
2303     Вызывает newMeshData->blendshapeChannels.clear()
2304     Записывает в m->meshData[meshIndex] значение newMeshData
```

<a id="sym-488296"></a>

## RigGeometry::Resample

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2310 · function

```
void RigGeometry::Resample(int meshIndex,const std::vector<int> & newToOldMap)
```

AST · строки 2310–2334

```
2312 Если (!IsValid(meshIndex))
2314   Вызывает CARBON_CRITICAL("mesh index {} is not valid", meshIndex)
2316 Вызывает m->jointRig2.Resample(m->meshData[meshIndex]->meshName, newToOldMap)
2317 Объявляет — auto newMeshData = std::make_shared<MeshData<T>>(*m->meshData[meshIndex]);
2318 Записывает в m->meshData[meshIndex] значение newMeshData
2319 Вызывает newMeshData->mesh.Resample(newToOldMap)
2320 Объявляет — const int numBlendshapes = int(newMeshData->blendshapeMatrixDense.cols());
2321 Объявляет — Eigen::Matrix<T, -1, -1> blendshapeMatrix(newToOldMap.size() * 3, numBlendshapes);
2322 Если (numBlendshapes > 0)
2324   Цикл — for (int i = 0; i < int(newToOldMap.size()); ++i)
2326     Записывает в blendshapeMatrix.block(3 * i, 0, 3, numBlendshapes) значение newMeshData->blendshapeMatrixDense.block(3 * newToOldMap[i], 0, 3, numBlendshapes)
2332 Записывает в newMeshData->blendshapeMatrixDense значение blendshapeMatrix
2333 Записывает в newMeshData->blendshapeMatrixDenseRM значение newMeshData->blendshapeMatrixDense
```

<a id="sym-488297"></a>

## RigGeometry::HeadMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2337 · function

```
std::string RigGeometry::HeadMeshName(int lod) const
```

AST · строки 2337–2340

```
2339 Возвращает "head_lod" + std::to_string(lod) + "_mesh"
```

<a id="sym-488298"></a>

## RigGeometry::TeethMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2343 · function

```
std::string RigGeometry::TeethMeshName(int lod) const
```

AST · строки 2343–2346

```
2345 Возвращает "teeth_lod" + std::to_string(lod) + "_mesh"
```

<a id="sym-488299"></a>

## RigGeometry::EyeLeftMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2349 · function

```
std::string RigGeometry::EyeLeftMeshName(int lod) const
```

AST · строки 2349–2352

```
2351 Возвращает "eyeLeft_lod" + std::to_string(lod) + "_mesh"
```

<a id="sym-488300"></a>

## RigGeometry::EyeRightMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2355 · function

```
std::string RigGeometry::EyeRightMeshName(int lod) const
```

AST · строки 2355–2358

```
2357 Возвращает "eyeRight_lod" + std::to_string(lod) + "_mesh"
```

<a id="sym-488301"></a>

## RigGeometry::HeadMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2361 · function

```
int RigGeometry::HeadMeshIndex(int lod) const
```

AST · строки 2361–2364

```
2363 Возвращает GetMeshIndex(HeadMeshName(lod))
```

<a id="sym-488302"></a>

## RigGeometry::TeethMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2367 · function

```
int RigGeometry::TeethMeshIndex(int lod) const
```

AST · строки 2367–2370

```
2369 Возвращает GetMeshIndex(TeethMeshName(lod))
```

<a id="sym-488303"></a>

## RigGeometry::EyeLeftMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2373 · function

```
int RigGeometry::EyeLeftMeshIndex(int lod) const
```

AST · строки 2373–2376

```
2375 Возвращает GetMeshIndex(EyeLeftMeshName(lod))
```

<a id="sym-488304"></a>

## RigGeometry::EyeRightMeshIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2379 · function

```
int RigGeometry::EyeRightMeshIndex(int lod) const
```

AST · строки 2379–2382

```
2381 Возвращает GetMeshIndex(EyeRightMeshName(lod))
```

<a id="sym-488305"></a>

## RigGeometry::CorrespondingMeshIndexAtLod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2385 · function

```
int RigGeometry::CorrespondingMeshIndexAtLod(int meshIndex,int lod) const
```

AST · строки 2385–2422

```
2387 Объявляет — std::string meshName = GetMeshName(meshIndex);
2388 Объявляет — int currLod = -1;
2389 Цикл — for (size_t i = 0; i < m->meshIndicesForLOD.size(); ++i)
2391   Перебор — for (int idx : m->meshIndicesForLOD[i])
2393     Если (idx == meshIndex)
2395       Записывает в currLod значение int(i)
2396       Выходит из ближайшего цикла или switch — break;
2400 Если (currLod == -1)
2402   Возвращает currLod
2405 Объявляет — const std::string lodName = "lod" + std::to_string(currLod);
2406 Если (meshName.find(lodName) == meshName.npos)
2408   Возвращает -1
2410 Объявляет — std::string newMeshName = TITAN_NAMESPACE::ReplaceSubstring(meshName, "lod" + std::to_string(currLod), "lod" + std::to_string(lod));
2413 Цикл — for (size_t i = 0; i < m->meshData.size(); ++i)
2415   Если (m->meshData[i] && (m->meshData[i]->meshName == newMeshName))
2417     Возвращает int(i)
2421 Возвращает -1
```

<a id="sym-488306"></a>

## RigGeometry::VertexInfluenceWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2426 · function

```
SparseMatrix<T> RigGeometry::VertexInfluenceWeights(const std::string & meshName) const
```

Возвращает результат m->jointRig2.GetSkinningWeights с аргументами meshName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2426–2429

```
2428 Возвращает m->jointRig2.GetSkinningWeights(meshName)
```

<a id="sym-488307"></a>

## RigGeometry::GetSymmetricMeshName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2432 · function

```
std::string RigGeometry::GetSymmetricMeshName(const std::string & meshName) const
```

AST · строки 2432–2445

```
2434 Если (TITAN_NAMESPACE::StringStartsWith(meshName, "eyeLeft") || TITAN_NAMESPACE::StringStartsWith(meshName, "eyeRight"))
2437   Возвращает TITAN_NAMESPACE::StringStartsWith(meshName, "eyeLeft") ? TITAN_NAMESPACE::ReplaceSubstring(meshName, "eyeLeft", "eyeRight") : TITAN_NAMESPACE::ReplaceSubstring(meshName, "eyeRight", "eyeLeft")
2441 Иначе
2443   Возвращает meshName
```

<a id="sym-488308"></a>

## RigGeometry::Translate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2448 · function

```
void RigGeometry::Translate(const Eigen::Vector3<T> & translation)
```

AST · строки 2448–2467

```
2450 Цикл — for (int i = 0; i < (int)m->jointRestPose.cols(); ++i)
2452   Если (m->jointRig2.GetParentIndex(i) < 0)
2454     Обновляет m->jointRestPose.col(i) операцией += с translation
2457 Цикл — for (size_t i = 0; i < m->meshData.size(); ++i)
2459   Если (m->meshData[i])
2461     Объявляет — Eigen::Matrix<T, 3, -1> vertices = m->meshData[i]->mesh.Vertices();
2462     Обновляет vertices.colwise() операцией += с translation
2463     Вызывает SetMesh((int)i, vertices)
2466 Вызывает UpdateBindPoses()
```

<a id="sym-488309"></a>

## RigGeometry::EyesMidpoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2470 · function

```
Eigen::Vector3<T> RigGeometry::EyesMidpoint() const
```

AST · строки 2470–2475

```
2472 Объявляет — const Eigen::Vector3<T> eyeLeftCenter = GetMesh(EyeLeftMeshIndex(/*lod=*/0)).Vertices().rowwise().mean();
2473 Объявляет — const Eigen::Vector3<T> eyeRightCenter = GetMesh(EyeRightMeshIndex(/*lod=*/0)).Vertices().rowwise().mean();
2474 Возвращает T(0.5) * (eyeLeftCenter + eyeRightCenter)
```

<a id="sym-488310"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2478 · function

```
RigGeometry<T>::State & RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices,const std::vector<Eigen::Ref<const Eigen::Matrix<T,3,-1>>> & meshNeutrals,State & state) const
```

Границы Ctags · строки 2478–2612

```
2485 Объявляет — const bool hasBlendshapes = (int)diffBlendshapes.size() > 0 ? true : false;
2487 Если (hasBlendshapes)
2489   Если (diffBlendshapes.size() != meshIndices.size())
2491     Вызывает CARBON_CRITICAL("Input blendshapes vs mesh indices size mismatch.")
2495 Объявляет — const bool requiresJacobians = diffRigid.HasJacobian() || diffJoints.HasJacobian();
2496 Объявляет — const bool hasRigid = diffRigid.HasJacobian() || ((diffRigid.Matrix() - Eigen::Matrix<T, 4, 4>::Identity()).norm() > T(1e-10));
2499 Цикл — for (int i = 0; i < (int)meshIndices.size(); ++i)
2501   Объявляет — const int meshIndex = meshIndices[i];
2502   Если ((meshIndex >= 0) && m->meshData[meshIndex])
2504     Вызывает state.SetupForMesh(meshIndex)
2505     Объявляет — auto& meshData = *m->meshData[meshIndex];
2507     Если (i < (int)meshNeutrals.size() && meshNeutrals[i].cols() == meshData.mesh.NumVertices())
2509       Записывает в state.m_meshJacobianData[meshIndex].blendshapeVertices значение meshNeutrals[i]
2511     Иначе
2513       Записывает в state.m_meshJacobianData[meshIndex].blendshapeVertices значение meshData.mesh.Vertices()
2515     Если (hasBlendshapes)
2517       Если ((int)diffBlendshapes[i].Value().size() > 0)
2519         Обновляет state.m_meshJacobianData[meshIndex].blendshapeVertices операцией += с diffBlendshapes[i].Matrix()
2522     Записывает в state.m_meshJacobianData[meshIndex].blendshapeJacobianColOffset значение -1
2526 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> deformedVertices;
2528 Если (m->jointRig2.NumJoints() > 0)
2530   Если (requiresJacobians)
2532     Вызывает EvaluateJointDeltas(diffRigid, diffJoints, state)
2534   Иначе
2536     Вызывает EvaluateJointDeltasWithoutJacobians(diffRigid, diffJoints, state)
2541 Иначе
2543   Если (diffJoints.Size() > 0)
2545     Вызывает LOG_WARNING("RigGeometry does not contain joints, but RigGeometry is called with deltas on joints")
2549 Цикл — for (size_t i = 0; i < meshIndices.size(); ++i)
2551   Объявляет — const int meshIndex = meshIndices[i];
2552   Если ((meshIndex >= 0) && m->meshData[meshIndex])
2554     Объявляет — const auto& meshData = *m->meshData[meshIndex];
2555     Объявляет — const auto& jacData = state.m_meshJacobianData[meshIndex];
2556     Если (m->jointRig2.HasSkinningWeights(meshData.meshName))
2558       Если (requiresJacobians)
2560         Вызывает EvaluateSkinningWithJacobians(meshIndex, state)
2562       Иначе
2564         Вызывает EvaluateSkinningWithoutJacobians(meshIndex, state)
2569       Если (state.m_meshJacobianData[meshIndices[i]].finalJacobianColOffset >= 0)
2571         Вызывает deformedVertices.emplace_back(CreateDiffDataMatrix(jacData.finalVertices, jacData.finalJacobianRM, jacData.finalJacobianColOffset))
2574       Иначе
2576         Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(jacData.finalVertices))
2582     Иначе
2585       Если (state.m_meshJacobianData[meshIndices[i]].blendshapeJacobianColOffset >= 0)
2587         Вызывает deformedVertices.emplace_back(CreateDiffDataMatrix(jacData.blendshapeVertices, jacData.blendshapeJacobianRM, jacData.blendshapeJacobianColOffset))
2590       Иначе
2592         Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(jacData.blendshapeVertices))
2595       Если (hasRigid)
2598         Записывает в deformedVertices[i] значение diffRigid.Transform(deformedVertices[i])
2602   Иначе
2604     Вызывает deformedVertices.emplace_back(DiffDataMatrix<T, 3, -1>(3, 0, DiffData<T>(Vector<T>())))
2608 Записывает в state.m_vertices значение std::move(deformedVertices)
2609 Записывает в state.m_meshIndices значение meshIndices
2611 Возвращает state
```

<a id="sym-488311"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2615 · function

```
RigGeometry<T>::State & RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices,State & state) const
```

Возвращает результат EvaluateWithPerMeshBlendshapes с аргументами diffRigid, diffJoints, diffBlendshapes, meshIndices, {}, state. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2615–2622

```
2621 Возвращает EvaluateWithPerMeshBlendshapes(diffRigid, diffJoints, diffBlendshapes, meshIndices, {}, state)
```

<a id="sym-488312"></a>

## RigGeometry::EvaluateWithPerMeshBlendshapes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2625 · function

```
RigGeometry<T>::State RigGeometry::EvaluateWithPerMeshBlendshapes(const DiffDataAffine<T,3,3> & diffRigid,const DiffData<T> & diffJoints,const std::vector<DiffDataMatrix<T,3,-1>> & diffBlendshapes,const std::vector<int> & meshIndices) const
```

AST · строки 2625–2634

```
2631 Объявляет — State state;
2632 Вызывает EvaluateWithPerMeshBlendshapes(diffRigid, diffJoints, diffBlendshapes, meshIndices, {}, state)
2633 Возвращает state
```

<a id="sym-488313"></a>

## RigGeometry::Mirror

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2637 · function

```
void RigGeometry::Mirror(const std::map<std::string,std::vector<int>> & symmetries,const std::map<std::string,std::vector<std::pair<int,T>>> & meshRoots,RigLogic<T> & rigLogic)
```

AST · строки 2637–2860

```
2641 Объявляет — const std::vector<int> symmetricPsdIndices = rigLogic.GetSymmetricPsdIndices();
2649 Объявляет — std::vector<std::shared_ptr<const MeshData<T>>> newMeshDataVec;
2650 Цикл — for (size_t idx = 0; idx < m->meshData.size(); ++idx)
2652   Объявляет — const auto& meshData = m->meshData[idx];
2654   Объявляет — auto sIt = symmetries.find(meshData->meshName);
2655   Если (sIt == symmetries.end())
2657     Вызывает newMeshDataVec.push_back(meshData)
2658     Переходит к следующей итерации — continue;
2661   Объявляет — std::shared_ptr<const MeshData<T>> symmetricMeshData = meshData;
2662   Объявляет — const std::string symmetricMeshName = GetSymmetricMeshName(meshData->meshName);
2663   Если (meshData->meshName != symmetricMeshName)
2665     Если (GetMesh(meshData->meshName).NumVertices() != GetMesh(symmetricMeshName).NumVertices())
2667       Вызывает CARBON_CRITICAL("mesh \"{}\" and \"{}\" do not match", meshData->meshName, symmetricMeshName)
2670     Объявляет — auto sIt2 = symmetries.find(symmetricMeshName);
2671     Если (sIt2 != symmetries.end())
2673       Если (sIt->second != sIt2->second)
2675         Вызывает CARBON_CRITICAL("mesh \"{}\" and \"{}\" do not have matching symmetries", meshData->meshName, symmetricMeshName)
2681     Цикл — for (size_t i = 0; i < m->meshData.size(); ++i)
2683       Если (m->meshData[i]->meshName == symmetricMeshName)
2685         Записывает в symmetricMeshData значение m->meshData[i]
2689     Если (meshData->blendshapeMatrixDense.cols() != symmetricMeshData->blendshapeMatrixDense.cols())
2691       Вызывает CARBON_CRITICAL("mesh \"{}\" and \"{}\" do not have matching blendshape sizes", meshData->meshName, symmetricMeshName)
2697   Объявляет — const std::vector<int>& meshSymmetry = sIt->second;
2698   Объявляет — Eigen::Matrix<T, -1, -1> blendshapeMatrixDense = meshData->blendshapeMatrixDense;
2699   Вызывает LOG_VERBOSE("updating mesh {} for \"{}\"", ((blendshapeMatrixDense.size() > 0) ? "and blendshapes " : ""), meshData->meshName)
2700   Объявляет — Eigen::Matrix<T, 3, -1> vertices = symmetricMeshData->mesh.Vertices();
2701   Цикл — for (int i = 0; i < (int)meshSymmetry.size(); ++i)
2703     Записывает в vertices.col(i) значение symmetricMeshData->mesh.Vertices().col(meshSymmetry[i])
2704     Записывает в vertices(0, i) значение -vertices(0, i)
2707   Цикл — for (int c = 0; c < (int)blendshapeMatrixDense.cols(); ++c)
2709     Объявляет — const int blendshapeChannel = meshData->blendshapeChannels[c];
2710     Объявляет — const int psdIndex = m->blendshapeInfo.blendshapeInputIndices[blendshapeChannel];
2711     Объявляет — const int symmetricPsdIndex = symmetricPsdIndices[psdIndex];
2712     Объявляет — const int symmetricBlendshapeChannel = TITAN_NAMESPACE::GetItemIndex<uint16_t>(m->blendshapeInfo.blendshapeInputIndices, (uint16_t)symmetricPsdIndex);
2713     Если (symmetricBlendshapeChannel < 0)
2715       Вызывает CARBON_CRITICAL("no blendshape channel for psd index {} (symmetric psd index of psd index {} and channel {})", symmetricPsdIndex, blendshapeChannel, psdIndex)
2717     Объявляет — const int symmetricIndex = TITAN_NAMESPACE::GetItemIndex<uint16_t>(symmetricMeshData->blendshapeChannels, (uint16_t)symmetricBlendshapeChannel);
2718     Если (symmetricIndex < 0)
2720       Вызывает CARBON_CRITICAL("blendshape for psd index {} ({}, {}) is not a blendshape for the symmetric mesh {}", psdIndex, meshData->meshName, m->blendshapeInfo.blendshapeNames[blendshapeChannel], symmetricMeshName)
2722     Цикл — for (int i = 0; i < (int)meshSymmetry.size(); ++i)
2724       Записывает в blendshapeMatrixDense.col(c).segment(3 * i, 3) значение symmetricMeshData->blendshapeMatrixDense.col(symmetricIndex).segment( 3 * meshSymmetry[i], 3)
2727       Записывает в blendshapeMatrixDense(3 * i, c) значение -blendshapeMatrixDense(3 * i, c)
2731   Объявляет — std::shared_ptr<MeshData<T>> newMeshData = std::make_shared<MeshData<T>>(*meshData);
2732   Вызывает newMeshData->mesh.SetVertices(vertices)
2733   Записывает в newMeshData->blendshapeMatrixDense значение blendshapeMatrixDense
2734   Записывает в newMeshData->blendshapeMatrixDenseRM значение blendshapeMatrixDense
2735   Вызывает newMeshDataVec.push_back(newMeshData)
2739 Объявляет — const JointRig2<T>& jointRig2 = GetJointRig();
2740 Объявляет — const std::vector<int> symmetricJointIndices = jointRig2.GetSymmetricJointIndices();
2743 Объявляет — std::vector<Eigen::Matrix3<T>> restOrientation = m->jointRestOrientation;
2744 Объявляет — Eigen::Matrix<T, 3, -1> restOrientationEuler = m->jointRestOrientationEuler;
2745 Объявляет — Eigen::Matrix<T, 3, -1> restPose = m->jointRestPose;
2746 Цикл — for (int jointIndex = 0; jointIndex < jointRig2.NumJoints(); ++jointIndex)
2748   Объявляет — const int mirroredIndex = symmetricJointIndices[jointIndex];
2749   Записывает в restPose.col(jointIndex) значение m->jointRestPose.col(mirroredIndex)
2750   Записывает в restPose(0, jointIndex) значение -restPose(0, jointIndex)
2752   Записывает в restOrientationEuler.col(jointIndex) значение m->jointRestOrientationEuler.col(mirroredIndex)
2753   Записывает в restOrientationEuler(1, jointIndex) значение - restOrientationEuler(1, jointIndex)
2754   Записывает в restOrientationEuler(2, jointIndex) значение - restOrientationEuler(2, jointIndex)
2755   Записывает в restOrientation[jointIndex] значение EulerXYZ<T>(degree2radScale<T>() * restOrientationEuler.col(jointIndex))
2756   Объявляет — T diff = (m->jointRestOrientationEuler.col(jointIndex).transpose() - restOrientationEuler.col(jointIndex).transpose()).norm();
2757   Если (diff > T(1e-6))
2759     Вызывает LOG_VERBOSE("{} {} before: {} {} after: {}", m->jointRig2.GetJointNames()[jointIndex], m->jointRig2.GetJointNames()[mirroredIndex], diff, m->jointRestOrientationEuler.col(jointIndex).transpose(), restOrientationEuler.col(jointIndex).transpose())
2762 Записывает в m->jointRestOrientation значение restOrientation
2763 Записывает в m->jointRestOrientationEuler значение restOrientationEuler
2764 Записывает в m->jointRestPose значение restPose
2768 Перебор — for (auto& meshData : newMeshDataVec)
2770   Объявляет — auto sIt = symmetries.find(meshData->meshName);
2771   Если (sIt == symmetries.end())
2773     Переходит к следующей итерации — continue;
2775   Объявляет — const std::vector<int>& meshSymmetry = sIt->second;
2776   Вызывает LOG_INFO("updating skinning weights for \"{}\"", meshData->meshName)
2777   Объявляет — const std::string symmetricMeshName = GetSymmetricMeshName(meshData->meshName);
2779   Объявляет — SparseMatrix<T> smat = m->jointRig2.GetSkinningWeights(symmetricMeshName);
2780   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
2781   Цикл — for (int vID = 0; vID < (int)smat.rows(); ++vID)
2784     Объявляет — const int symmetricVID = meshSymmetry[vID];
2785     Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, vID); it; ++it)
2787       Объявляет — const int jointIndex = (int)it.col();
2788       Объявляет — const int symmetricJointIndex = symmetricJointIndices[jointIndex];
2789       Вызывает triplets.push_back(Eigen::Triplet<T>(symmetricVID, symmetricJointIndex, it.value()))
2792   Вызывает smat.setFromTriplets(triplets.begin(), triplets.end())
2793   Вызывает m->jointRig2.SetSkinningWeights(meshData->meshName, smat)
2797 Вызывает rigLogic.MirrorJoints(symmetricJointIndices)
2801 Перебор — for (const auto& [name, roots] : meshRoots)
2803   Если (!TITAN_NAMESPACE::StringEndsWith(name, "_roots"))
2805     Вызывает CARBON_CRITICAL("\"{}\" should end with \"_roots\"", name)
2807   Если (!TITAN_NAMESPACE::StringStartsWith(name, "eyelashes"))
2809     Вызывает CARBON_CRITICAL("\"{}\" should be a symmetric mesh", name)
2811   Объявляет — const std::string name2 = name.substr(0, name.size() - 6);
2813   Объявляет — int lod = -1;
2815   Объявляет — size_t pos = name2.find("lod");
2816   Если (pos != std::string::npos)
2818     Обновляет pos операцией += с 3
2819     Объявляет — size_t end = pos;
2820     Цикл с условием — while (end < name2.size() && std::isdigit(name2[end]))
2822       Операция — end++
2824     Записывает в lod значение std::stoi(name.substr(pos, end - pos))
2826   Иначе
2828     Вызывает CARBON_CRITICAL("mesh \"{}\" does not contain lod", name)
2831   Объявляет — const int headMeshIndex = HeadMeshIndex(lod);
2832   Объявляет — const Mesh<T>& srcHeadMesh = m->meshData[headMeshIndex]->mesh;
2834   Объявляет — const int meshIndex = GetMeshIndex(name2);
2835   Объявляет — const Mesh<T>& srcEyelashesMesh = m->meshData[meshIndex]->mesh;
2837   Объявляет — std::vector<std::shared_ptr<EyelashConnectedVertices<T>>> connectedVertices;
2838   Объявляет — bool bInitializedEyelashMapping = EyelashConnectedVertices<T>::InitializeEyelashMapping(srcHeadMesh, srcEyelashesMesh, roots, connectedVertices);
2839   Если (!bInitializedEyelashMapping)
2841     Вызывает CARBON_CRITICAL("failed to initialize eyelash mapping")
2844   Объявляет — std::shared_ptr<MeshData<T>> newMeshData = std::make_shared<MeshData<T>>(*newMeshDataVec[meshIndex]);
2847   Объявляет — const Mesh<T>& targetHeadMesh = newMeshDataVec[HeadMeshIndex(lod)]->mesh;
2849   Объявляет — Eigen::Matrix<T, 3, -1> newEyelashVertices;
2850   Вызывает EyelashConnectedVertices<T>::ApplyEyelashMapping(srcHeadMesh, targetHeadMesh.Vertices(), srcEyelashesMesh, connectedVertices, newEyelashVertices)
2852   Вызывает newMeshData->mesh.SetVertices(newEyelashVertices)
2853   Записывает в newMeshDataVec[meshIndex] значение newMeshData
2856 Записывает в m->meshData значение newMeshDataVec
2859 Вызывает UpdateBindPoses()
```

<a id="sym-488314"></a>

## RigGeometry::CreateSubdivision

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2863 · function

```
void RigGeometry::CreateSubdivision(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights,int meshIndex)
```

AST · строки 2863–2906

```
2865 Объявляет — std::shared_ptr<MeshData<T>> newMeshData = std::make_shared<MeshData<T>>(*m->meshData[meshIndex]);
2866 Записывает в m->meshData[meshIndex] значение newMeshData
2868 Объявляет — SubdivisionMesh<T> subdivMesh;
2869 Вызывает subdivMesh.Create(subdivisionTopology, stencilWeights)
2870 Вызывает subdivMesh.SetBaseMesh(newMeshData->mesh)
2871 Записывает в newMeshData->mesh значение subdivMesh.EvaluateMesh()
2874 Объявляет — Eigen::Matrix<T, -1, -1> blendshapeMatrixDense = Eigen::Matrix<T, -1, -1>::Zero(newMeshData->mesh.NumVertices() * 3, newMeshData->blendshapeMatrixDense.cols());
2876 Цикл — for (int c = 0; c < (int)newMeshData->blendshapeMatrixDense.cols(); ++c)
2878   Перебор — for (const auto& [subdiv_vID, base_vID, weight] : stencilWeights)
2880     Обновляет blendshapeMatrixDense.block(3 * subdiv_vID, c, 3, 1) операцией += с weight * newMeshData->blendshapeMatrixDense.block( 3 * base_vID, c, 3, 1)
2887 Записывает в newMeshData->blendshapeMatrixDense значение blendshapeMatrixDense
2888 Записывает в newMeshData->blendshapeMatrixDenseRM значение newMeshData->blendshapeMatrixDense
2890 Если (m->jointRig2.HasSkinningWeights(newMeshData->meshName))
2893   Объявляет — const SparseMatrix<T>& skinningMatrix = m->jointRig2.GetSkinningWeights(newMeshData->meshName);
2894   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
2895   Перебор — for (const auto& [subdiv_vID, base_vID, weight] : stencilWeights)
2897     Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningMatrix, base_vID); it; ++it)
2899       Вызывает triplets.emplace_back(Eigen::Triplet<T>(subdiv_vID, (int)it.col(), weight * it.value()))
2902   Объявляет — SparseMatrix<T> newSkinningMatrix(newMeshData->mesh.NumVertices(), skinningMatrix.cols());
2903   Вызывает newSkinningMatrix.setFromTriplets(triplets.begin(), triplets.end())
2904   Вызывает m->jointRig2.SetSkinningWeights(newMeshData->meshName, newSkinningMatrix)
```

<a id="sym-488315"></a>

## RigGeometry::Transfer

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2909 · function

```
void RigGeometry::Transfer(int meshIndex,const RigGeometry<T> & otherRig,int otherMeshIndex)
```

AST · строки 2909–2976

```
2911 Объявляет — std::shared_ptr<const MeshData<T>> currMeshData = m->meshData[meshIndex];
2912 Объявляет — std::shared_ptr<const MeshData<T>> otherMeshData = otherRig.m->meshData[otherMeshIndex];
2913 Если (!otherMeshData)
2915   Вызывает CARBON_CRITICAL("invalid other mesh data")
2918 Объявляет — std::shared_ptr<MeshData<T>> newMeshData = std::make_shared<MeshData<T>>(*otherMeshData);
2919 Записывает в m->meshData[meshIndex] значение newMeshData
2921 Вызывает m->jointRig2.RemoveSkinningWeights(currMeshData->meshName)
2922 Вызывает m->jointRig2.SetSkinningWeights(newMeshData->meshName, otherRig.m->jointRig2.GetSkinningWeights(newMeshData->meshName))
2924 Объявляет — Eigen::Matrix<T, -1, -1> blendshapeMatrixDense;
2925 Если (otherMeshData->blendshapeMatrixDense.size() > 0)
2927   Записывает в blendshapeMatrixDense значение Eigen::Matrix<T, -1, -1>::Zero(newMeshData->mesh.NumVertices() * 3, currMeshData->blendshapeMatrixDense.cols())
2928   Объявляет — Mesh<T> currMesh = currMeshData->mesh;
2929   Вызывает currMesh.Triangulate()
2931   Вызывает newMeshData->blendshapeChannels.clear()
2932   Перебор — for (auto blendshapeChannelIndex : currMeshData->blendshapeChannels)
2933     Вызывает newMeshData->blendshapeChannels.push_back(blendshapeChannelIndex)
2936   Объявляет — const Mesh<T>& newMesh = newMeshData->mesh;
2937   Если (newMesh.NumTriangles() > 0)
2939     Вызывает CARBON_CRITICAL("no support for triangle meshes")
2942   Объявляет — Eigen::Matrix<T, 3, -1> texcoords3d = Eigen::Matrix<T, 3, -1>::Zero(3, currMesh.Texcoords().cols());
2943   Записывает в texcoords3d.topRows(2) значение currMesh.Texcoords()
2945   Объявляет — TITAN_NAMESPACE::AABBTree<T, 8, TITAN_NAMESPACE::AABBTreeDefaultEPS<T>, TITAN_NAMESPACE::NoCompatibility<T>> aabbTree(texcoords3d.transpose(), currMesh.TexTriangles().transpose());
2948   Цикл — for (int face = 0; face < newMesh.NumQuads(); ++face)
2950     Цикл — for (int vtx = 0; vtx < 4; ++vtx)
2952       Объявляет — const int vID = newMesh.Quads()(vtx, face);
2953       Объявляет — const Eigen::Vector2<T> uv = newMesh.Texcoords().col(newMesh.TexQuads()(vtx, face));
2954       Объявляет — const Eigen::Vector3<T> query = Eigen::Vector3<T>(uv[0], uv[1], 0.0f);
2955       Объявляет — auto [tID, barycentric, dist] = aabbTree.getClosestPoint(query.transpose(), T(1e9));
2956       Если (tID < 0 || dist > std::numeric_limits<T>::epsilon())
2958         Вызывает CARBON_CRITICAL("failed to transfer blendshapes for face {} {}: {} {}", face, vtx, tID, dist)
2960       Если (tID >= 0)
2962         Объявляет — const Eigen::Vector3i vIDs = currMesh.Triangles().col(tID);
2963         Цикл — for (int c = 0; c < blendshapeMatrixDense.cols(); ++c)
2965           Объявляет — Eigen::Vector3<T> delta = barycentric[0] * currMeshData->blendshapeMatrixDense.col(c).segment(3 * vIDs[0], 3);
2966           Обновляет delta операцией += с barycentric[1] * currMeshData->blendshapeMatrixDense.col(c).segment(3 * vIDs[1], 3)
2967           Обновляет delta операцией += с barycentric[2] * currMeshData->blendshapeMatrixDense.col(c).segment(3 * vIDs[2], 3)
2968           Записывает в blendshapeMatrixDense.col(c).segment(3 * vID, 3) значение delta
2974 Записывает в newMeshData->blendshapeMatrixDense значение blendshapeMatrixDense
2975 Записывает в newMeshData->blendshapeMatrixDenseRM значение newMeshData->blendshapeMatrixDense
```

<a id="sym-488316"></a>

## RigGeometry::SaveBindPoseToDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2979 · function

```
void RigGeometry::SaveBindPoseToDna(dna::Writer * writer) const
```

AST · строки 2979–2985

```
2981 Объявляет — const Eigen::Matrix<float, 3, -1> poses = m->jointRestPose.template cast<float>();
2982 Объявляет — const Eigen::Matrix<float, 3, -1> angles = m->jointRestOrientationEuler.template cast<float>();
2983 Вызывает writer->setNeutralJointTranslations((const dna::Vector3*)poses.data(), (uint16_t)poses.cols())
2984 Вызывает writer->setNeutralJointRotations((const dna::Vector3*)angles.data(), (uint16_t)angles.cols())
```

<a id="sym-488317"></a>

## RigGeometry::SaveDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 2988 · function

```
void RigGeometry::SaveDna(dna::Writer * writer,int meshIndexIn) const
```

AST · строки 2988–3098

```
2990 Объявляет — const std::vector<std::uint16_t> meshIndices = { (std::uint16_t)meshIndexIn };
2992 Перебор — for (std::uint16_t meshIndex : meshIndices)
2994   Объявляет — const MeshData<T>& meshData = *m->meshData[meshIndex];
2995   Объявляет — const std::uint32_t numVertices = (std::uint32_t)meshData.mesh.NumVertices();
2996   Объявляет — Mesh<float> quadMesh = meshData.mesh.template Cast<float>();
2997   Объявляет — Mesh<float> triMesh = quadMesh;
2998   Вызывает triMesh.Triangulate()
2999   Вызывает triMesh.CalculateVertexNormals()
3002   Вызывает writer->clearFaceVertexLayoutIndices((std::uint16_t)meshIndex)
3003   Вызывает writer->setVertexPositions((std::uint16_t)meshIndex, (const dna::Position*)triMesh.Vertices().data(), numVertices)
3004   Вызывает writer->setVertexNormals((std::uint16_t)meshIndex, (const dna::Normal*)triMesh.VertexNormals().data(), numVertices)
3005   Объявляет — Eigen::Matrix<float, 2, -1> texcoords = quadMesh.Texcoords();
3006   Записывает в texcoords.row(1) значение Eigen::RowVectorXf::Ones(texcoords.cols()) - texcoords.row(1)
3007   Вызывает writer->setVertexTextureCoordinates(meshIndex, (const dna::TextureCoordinate*)texcoords.data(), uint32_t(texcoords.cols()))
3010   Объявляет — int totalFaces = quadMesh.NumQuads() + quadMesh.NumTriangles();
3011   Вызывает writer->setFaceVertexLayoutIndices(uint16_t(meshIndex), totalFaces - 1, nullptr, 0)
3013   Объявляет — int faceCount = 0;
3014   Объявляет — std::vector<dna::VertexLayout> vertexLayouts;
3015   Цикл — for (int quadIndex = 0; quadIndex < quadMesh.NumQuads(); ++quadIndex)
3017     Объявляет — std::vector<uint32_t> layoutIndices;
3018     Цикл — for (int k = 0; k < 4; ++k)
3020       Объявляет — dna::VertexLayout vertexLayout;
3021       Записывает в vertexLayout.position значение quadMesh.Quads()(k, quadIndex)
3022       Записывает в vertexLayout.normal значение quadMesh.Quads()(k, quadIndex)
3023       Записывает в vertexLayout.textureCoordinate значение quadMesh.TexQuads()(k, quadIndex)
3024       Вызывает layoutIndices.push_back(uint32_t(vertexLayouts.size()))
3025       Вызывает vertexLayouts.push_back(vertexLayout)
3027     Вызывает writer->setFaceVertexLayoutIndices(meshIndex, faceCount, layoutIndices.data(), uint32_t(layoutIndices.size()))
3028     Операция — faceCount++
3030   Цикл — for (int triIndex = 0; triIndex < quadMesh.NumTriangles(); ++triIndex)
3032     Объявляет — std::vector<uint32_t> layoutIndices;
3033     Цикл — for (int k = 0; k < 3; ++k)
3035       Объявляет — dna::VertexLayout vertexLayout;
3036       Записывает в vertexLayout.position значение quadMesh.Triangles()(k, triIndex)
3037       Записывает в vertexLayout.normal значение quadMesh.Triangles()(k, triIndex)
3038       Записывает в vertexLayout.textureCoordinate значение quadMesh.TexTriangles()(k, triIndex)
3039       Вызывает layoutIndices.push_back(uint32_t(vertexLayouts.size()))
3040       Вызывает vertexLayouts.push_back(vertexLayout)
3042     Вызывает writer->setFaceVertexLayoutIndices(meshIndex, faceCount, layoutIndices.data(), uint32_t(layoutIndices.size()))
3043     Операция — faceCount++
3045   Вызывает writer->setVertexLayouts(meshIndex, vertexLayouts.data(), uint32_t(vertexLayouts.size()))
3049   Вызывает writer->clearSkinWeights((std::uint16_t)meshIndex)
3050   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> smat = m->jointRig2.GetSkinningWeights(meshData.meshName);
3051   Объявляет — std::vector<std::uint16_t> jointIndices;
3052   Объявляет — std::vector<float> weights;
3053   Цикл — for (int vID = numVertices - 1; vID >= 0; --vID)
3055     Вызывает jointIndices.clear()
3056     Вызывает weights.clear()
3057     Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, vID); it; ++it)
3059       Вызывает jointIndices.push_back((std::uint16_t)it.col())
3060       Вызывает weights.push_back((float)it.value())
3062     Вызывает writer->setSkinWeightsValues((std::uint16_t)meshIndex, (std::uint32_t)vID, weights.data(), (std::uint16_t)weights.size())
3066     Вызывает writer->setSkinWeightsJointIndices((std::uint16_t)meshIndex, (std::uint32_t)vID, jointIndices.data(), (std::uint16_t)jointIndices.size())
3073   Объявляет — std::vector<Eigen::Vector3f> vertices;
3074   Объявляет — std::vector<uint32_t> vertexIndices;
3075   Вызывает writer->clearBlendShapeTargets(meshIndex)
3076   Цикл — for (std::uint16_t bsIndex = 0; bsIndex < (std::uint16_t)meshData.blendshapeMatrixDense.cols(); ++bsIndex)
3078     Вызывает vertices.clear()
3079     Вызывает vertexIndices.clear()
3080     Цикл — for (std::uint32_t k = 0; k < numVertices; ++k)
3082       Объявляет — const Eigen::Vector3f delta = meshData.blendshapeMatrixDense.block(3 * k, bsIndex, 3, 1).template cast<float>();
3083       Если (delta.squaredNorm() > 0)
3085         Вызывает vertices.push_back(delta)
3086         Вызывает vertexIndices.push_back(k)
3089     Вызывает writer->setBlendShapeChannelIndex(meshIndex, bsIndex, m->meshData[meshIndex]->blendshapeChannels[bsIndex])
3090     Вызывает writer->setBlendShapeTargetDeltas(meshIndex, bsIndex, (const dna::Delta*)vertices.data(), (std::uint32_t)vertices.size())
3094     Вызывает writer->setBlendShapeTargetVertexIndices(meshIndex, bsIndex, vertexIndices.data(), (std::uint32_t)vertexIndices.size())
```

<a id="sym-488318"></a>

## RigGeometry::SaveBlendshapeMappingToDna

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigGeometry.cpp, строка 3101 · function

```
void RigGeometry::SaveBlendshapeMappingToDna(dna::Writer * writer) const
```

AST · строки 3101–3158

```
3103 Вызывает writer->clearMeshBlendShapeChannelMappings()
3104 Вызывает writer->clearLODBlendShapeChannelMappings()
3105 Вызывает writer->clearBlendShapeChannelNames()
3107 Цикл — for (uint16_t channelIndex = 0; channelIndex < (uint16_t)m->blendshapeInfo.NumBlendshapes(); ++channelIndex)
3109   Вызывает writer->setBlendShapeChannelName(channelIndex, m->blendshapeInfo.blendshapeNames[channelIndex].c_str())
3111 Вызывает writer->setBlendShapeChannelInputIndices(m->blendshapeInfo.blendshapeInputIndices.data(), (std::uint16_t)m->blendshapeInfo.blendshapeInputIndices.size())
3112 Вызывает writer->setBlendShapeChannelOutputIndices(m->blendshapeInfo.blendshapeOutputIndices.data(), (std::uint16_t)m->blendshapeInfo.blendshapeOutputIndices.size())
3115 Объявляет — std::map<std::uint16_t, std::uint16_t> mesh2lodMapping;
3116 Объявляет — const std::uint16_t numLODs = (std::uint16_t)m->meshIndicesForLOD.size();
3117 Цикл — for (std::uint16_t lod = 0; lod < numLODs; ++lod)
3119   Перебор — for (const auto& meshIndex : m->meshIndicesForLOD[lod])
3121     Записывает в mesh2lodMapping[(std::uint16_t)meshIndex] значение lod
3124 Объявляет — std::vector<std::set<std::uint16_t>> blendshapeChannelsPerLOD(numLODs);
3126 Объявляет — std::set<std::pair<uint16_t, uint16_t>> blendshapeChannelMappings;
3127 Цикл — for (std::uint16_t meshIndex = 0; meshIndex < (std::uint16_t)NumMeshes(); ++meshIndex)
3129   Объявляет — int numBlendshapes = (int)m->meshData[meshIndex]->blendshapeControlsToMeshBlendshapeControls.size();
3130   Если (numBlendshapes > 0)
3132     Цикл — for (std::uint16_t i = 0; i < (std::uint16_t)numBlendshapes; ++i)
3134       Объявляет — std::uint16_t blendshapeChannel = m->meshData[meshIndex]->blendshapeChannels[i];
3135       Вызывает writer->setBlendShapeChannelIndex(meshIndex, i, blendshapeChannel)
3136       Вызывает blendshapeChannelMappings.insert({blendshapeChannel, meshIndex})
3137       Объявляет — const std::uint16_t lod = mesh2lodMapping[meshIndex];
3138       Вызывает blendshapeChannelsPerLOD[lod].insert(blendshapeChannel)
3143 Объявляет — std::uint16_t meshBlendshapeChannelCount = 0;
3144 Перебор — for (const auto& [blendshapeChannel, meshIndex] : blendshapeChannelMappings)
3146   Вызывает writer->setMeshBlendShapeChannelMapping(meshBlendshapeChannelCount++, meshIndex, blendshapeChannel)
3149 Объявляет — std::vector<std::uint16_t> numBlendshapesPerLOD(numLODs, 0);
3150 Цикл — for (std::uint16_t lod = 0; lod < (std::uint16_t)blendshapeChannelsPerLOD.size(); ++lod)
3152   Объявляет — std::vector<std::uint16_t> indices(blendshapeChannelsPerLOD[lod].begin(), blendshapeChannelsPerLOD[lod].end());
3153   Вызывает writer->setBlendShapeChannelIndices(lod, indices.data(), (std::uint16_t)indices.size())
3154   Вызывает writer->setLODBlendShapeChannelMapping(lod, lod)
3155   Обновляет numBlendshapesPerLOD[lod] операцией += с (std::uint16_t)indices.size()
3157 Вызывает writer->setBlendShapeChannelLODs(numBlendshapesPerLOD.data(), (std::uint16_t)numBlendshapesPerLOD.size())
```

<a id="sym-488319"></a>

## RigLogic::RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 122 · function

```
RigLogic::RigLogic()
```

AST · строки 122–125

```
123 Инициализирует — : m(new Private)
124 Пустое тело функции.
```

<a id="sym-488320"></a>

## RigLogic::~RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 128 · prototype

```
RigLogic::~RigLogic()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488321"></a>

## RigLogic::RigLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 130 · prototype

```
RigLogic::RigLogic(RigLogic &&)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488322"></a>

## RigLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 132 · prototype

```
RigLogic<T> & RigLogic::operator =(RigLogic &&)
```

Явное объявление · строки 132–132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488323"></a>

## RigLogic::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 135 · function

```
std::shared_ptr<RigLogic<T>> RigLogic::Clone() const
```

AST · строки 135–140

```
137 Объявляет — std::shared_ptr<RigLogic<T>> clone = std::make_shared<RigLogic>();
138 Записывает в *clone->m значение *m
139 Возвращает clone
```

<a id="sym-488324"></a>

## RigLogic::WithJointScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 143 · function

```
bool RigLogic::WithJointScaling() const
```

AST · строки 143–146

```
145 Возвращает m->withJointScaling
```

<a id="sym-488325"></a>

## rlToVec

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 149 · function

```
std::vector<T> rlToVec(const rl4::ConstArrayView<T> & view)
```

AST · строки 149–149

```
149 Возвращает std::vector<T>(view.begin(), view.end())
```

<a id="sym-488326"></a>

## rlToEigen

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 152 · function

```
Eigen::VectorX<T> rlToEigen(const rl4::ConstArrayView<T> & view)
```

AST · строки 152–152

```
152 Возвращает Eigen::Map<const Eigen::VectorX<T>>(view.data(), view.size())
```

<a id="sym-488327"></a>

## RigLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 155 · function

```
bool RigLogic::Init(const dna::Reader * reader,bool withJointScaling)
```

AST · строки 155–532

```
157 Записывает в m->numLODs значение reader->getLODCount()
158 Записывает в m->withJointScaling значение withJointScaling
159 Вызывает m->driverJointControls.Init(reader)
161 Записывает в m->guiControlCount значение reader->getGUIControlCount()
162 Записывает в m->rawControlCount значение reader->getRawControlCount()
163 Записывает в m->psdControlCount значение reader->getPSDCount()
164 Записывает в m->rbfPoseControlCount значение reader->getRBFPoseControlCount()
165 Записывает в m->mlControlCount значение reader->getMLControlCount()
167 Записывает в m->totalControlCount значение m->rawControlCount + m->psdControlCount + m->mlControlCount + m->rbfPoseControlCount
168 Вызывает LOG_VERBOSE("num controls: [gui {}] [raw {}] [psd {}] [ml {}] [rbf {}] => {}", m->guiControlCount, m->rawControlCount, m->psdControlCount, m->mlControlCount, m->rbfPoseControlCount, m->totalControlCount)
176 Вызывает m->guiControlNames.clear()
177 Цикл — for (int i = 0; i < m->guiControlCount; ++i)
179   Вызывает m->guiControlNames.push_back(reader->getGUIControlName(std::uint16_t(i)).c_str())
182 Вызывает m->rawControlNames.clear()
183 Цикл — for (int i = 0; i < m->rawControlCount; ++i)
185   Вызывает m->rawControlNames.push_back(reader->getRawControlName(std::uint16_t(i)).c_str())
188 Вызывает m->mlControlNames.clear()
189 Цикл — for (int i = 0; i < m->mlControlCount; ++i)
191   Вызывает m->mlControlNames.push_back(reader->getMLControlName(std::uint16_t(i)).c_str())
193 Вызывает m->rbfLogic.Init(reader)
194 Вызывает m->twistSwingLogic.Init(reader, withJointScaling)
197 Объявляет — const int numGuiToRawAssignments = int(reader->getGUIToRawInputIndices().size());
198 Вызывает m->guiToRawMapping.resize(numGuiToRawAssignments)
199 Записывает в m->guiControlRanges значение Eigen::Matrix<T, 2, -1>(2, m->guiControlCount)
200 Вызывает m->guiControlRanges.row(0).setConstant(1e6f)
201 Вызывает m->guiControlRanges.row(1).setConstant(-1e6f)
203 Записывает в m->guiControlUseCount значение std::vector<int>(m->guiControlCount, 0)
204 Объявляет — std::vector<int> rawControlUseCount(m->rawControlCount, 0);
206 Цикл — for (int i = 0; i < numGuiToRawAssignments; i++)
208   Объявляет — const int inputIndex = reader->getGUIToRawInputIndices()[i];
209   Объявляет — const int outputIndex = reader->getGUIToRawOutputIndices()[i];
210   Если ((inputIndex < 0) || (inputIndex >= m->guiControlCount))
212     Вызывает CARBON_CRITICAL("gui control input index is invalid")
214   Если ((outputIndex < 0) || (outputIndex >= m->rawControlCount))
216     Вызывает CARBON_CRITICAL("gui control output index is invalid")
218   Объявляет — T from = reader->getGUIToRawFromValues()[i];
219   Объявляет — T to = reader->getGUIToRawToValues()[i];
220   Если (from > to)
222     Вызывает std::swap(from, to)
224   Записывает в m->guiToRawMapping[i].inputIndex значение inputIndex
225   Записывает в m->guiToRawMapping[i].outputIndex значение outputIndex
226   Записывает в m->guiToRawMapping[i].from значение from
227   Записывает в m->guiToRawMapping[i].to значение to
228   Записывает в m->guiToRawMapping[i].slope значение reader->getGUIToRawSlopeValues()[i]
229   Записывает в m->guiToRawMapping[i].cut значение reader->getGUIToRawCutValues()[i]
230   Записывает в m->guiControlRanges(0, inputIndex) значение std::min<T>(m->guiControlRanges(0, inputIndex), from)
231   Записывает в m->guiControlRanges(1, inputIndex) значение std::max<T>(m->guiControlRanges(1, inputIndex), to)
232   Операция — m->guiControlUseCount[inputIndex]++
233   Операция — rawControlUseCount[outputIndex]++
237 Вызывает SortGuiControlMapping()
239 Цикл — for (int i = 0; i < m->guiControlCount; ++i)
241   Если (!m->guiControlUseCount[i])
243     Вызывает CARBON_CRITICAL("not all gui controls are being used")
246 Если (m->guiControlCount > 0)
248   Объявляет — int numUnusedRawControls = 0;
249   Цикл — for (int i = 0; i < m->rawControlCount; ++i)
251     Если (!rawControlUseCount[i])
253       Операция — numUnusedRawControls++
254       Вызывает LOG_VERBOSE("raw control {} {} is not mapped by gui controls", RawControlNames()[i], i)
257   Если (numUnusedRawControls > 0)
259     Вызывает LOG_VERBOSE("{} out of {} raw controls are not used", numUnusedRawControls, m->rawControlCount)
264 Записывает в m->psdToRawMap значение SparseMatrix<T>(m->totalControlCount, m->totalControlCount)
265 Записывает в m->psdDependsOnMLorRBF значение false
267 Объявляет — std::vector<Eigen::Triplet<T>> psdToRawMapTriplets;
268 Цикл — for (int i = 0; i < m->totalControlCount; ++i)
270   Если (i < m->rawControlCount || i >= (m->rawControlCount + m->psdControlCount))
272     Вызывает psdToRawMapTriplets.push_back(Eigen::Triplet<T>(i, i, T(1)))
275 Цикл — for (int j = 0; j < int(reader->getPSDColumnIndices().size()); j++)
277   Объявляет — int row = reader->getPSDRowIndices()[j];
278   Если ((row < m->rawControlCount) || (row >= m->psdControlCount + m->rawControlCount))
280     Вызывает CARBON_CRITICAL("psd control mapping invalid")
282   Объявляет — int col = reader->getPSDColumnIndices()[j];
283   Объявляет — const bool psdDependsRaw = (col >= 0) && (col < m->rawControlCount);
284   Объявляет — const bool psdDependsOnMLorRBF = (col >= (m->rawControlCount + m->psdControlCount)) && (col < m->totalControlCount);
285   Обновляет m->psdDependsOnMLorRBF операцией |= с psdDependsOnMLorRBF
286   Если (!psdDependsRaw && !psdDependsOnMLorRBF)
288     Вызывает CARBON_CRITICAL("psd control mapping invalid: psd {} uses {} as input, but max {} raw controls", row, col, m->rawControlCount)
291   Вызывает psdToRawMapTriplets.push_back(Eigen::Triplet<T>(row, col, reader->getPSDValues()[j]))
294 Вызывает m->psdToRawMap.setFromTriplets(psdToRawMapTriplets.begin(), psdToRawMapTriplets.end())
311 Записывает в m->numJoints значение reader->getJointCount()
312 Если (reader->getJointCount() * 9 != reader->getJointRowCount())
314   Вызывает LOG_WARNING("number of joints and joint rows not matching: {} vs {}", reader->getJointCount() * 9, reader->getJointRowCount())
316 Если ((m->numJoints > 0) && (m->totalControlCount != reader->getJointColumnCount()))
318   Если (reader->getJointColumnCount() == (m->rawControlCount + m->psdControlCount + m->mlControlCount + m->rbfPoseControlCount))
322   Иначе
324     Вызывает LOG_VERBOSE("number of total controls and joint columns not matching: {} vs {}", m->totalControlCount, reader->getJointColumnCount())
328 Объявляет — int numScalingDiscarded = 0;
329 Вызывает m->jointMatrixPerLOD.resize(m->numLODs)
330 Записывает в m->jointGroupIndexPerJoint значение std::vector<int>(m->numJoints, -1)
331 Объявляет — const std::uint16_t numJointGroups = reader->getJointGroupCount();
332 Вызывает m->jointGroupOutputRowsPerLOD.resize(numJointGroups)
333 Вызывает m->jointGroupInputIndices.resize(numJointGroups)
334 Вызывает m->jointGroupOutputIndices.resize(numJointGroups)
335 Вызывает m->jointGroupJointIndices.resize(numJointGroups)
336 Цикл — for (int lod = 0; lod < m->numLODs; lod++)
338   Объявляет — std::vector<Eigen::Triplet<T>> jointMatrixPerLODTriplets;
339   Цикл — for (std::uint16_t jointGroupIndex = 0; jointGroupIndex < numJointGroups; ++jointGroupIndex)
341     Записывает в m->jointGroupOutputRowsPerLOD[jointGroupIndex] значение rlToEigen(reader->getJointGroupLODs(jointGroupIndex))
342     Записывает в m->jointGroupInputIndices[jointGroupIndex] значение rlToEigen(reader->getJointGroupInputIndices(jointGroupIndex))
343     Записывает в m->jointGroupOutputIndices[jointGroupIndex] значение rlToEigen(reader->getJointGroupOutputIndices(jointGroupIndex))
344     Записывает в m->jointGroupJointIndices[jointGroupIndex] значение rlToEigen(reader->getJointGroupJointIndices(jointGroupIndex))
346     Объявляет — const int numInputIndices = (int)m->jointGroupInputIndices[jointGroupIndex].size();
347     Объявляет — rl4::ConstArrayView<float> jointGroupValues = reader->getJointGroupValues(jointGroupIndex);
348     Цикл — for (int j = 0; j < m->jointGroupOutputRowsPerLOD[jointGroupIndex][lod]; j++)
350       Если (j >= m->jointGroupOutputIndices[jointGroupIndex].size())
352         Вызывает CARBON_CRITICAL("invalid rows per lod value")
354       Объявляет — std::uint16_t jointIndexAndDof = m->jointGroupOutputIndices[jointGroupIndex][j];
355       Объявляет — const std::uint16_t jointIndex = jointIndexAndDof / 9;
356       Объявляет — const std::uint16_t dof = jointIndexAndDof % 9;
357       Если (m->jointGroupIndexPerJoint[jointIndex] < 0)
359         Записывает в m->jointGroupIndexPerJoint[jointIndex] значение jointGroupIndex
361       Иначе
361         Если (m->jointGroupIndexPerJoint[jointIndex] != jointGroupIndex)
363           Вызывает LOG_WARNING("joint \"{}\" is part of more than one joint group ({} vs {})", reader->getJointName(jointIndex).c_str(), m->jointGroupIndexPerJoint[jointIndex], jointGroupIndex)
368       Если (!m->withJointScaling)
370         Если (dof >= 6)
373           Операция — numScalingDiscarded++
374           Переходит к следующей итерации — continue;
376         Записывает в jointIndexAndDof значение 6 * jointIndex + dof
378       Объявляет — const T scaling = (dof >= 3 && dof < 6) ? degree2radScale<T>() : T(1);
379       Цикл — for (int k = 0; k < numInputIndices; k++)
381         Объявляет — const int valueIndex = j * numInputIndices + k;
382         Объявляет — const T value = scaling * T(jointGroupValues[valueIndex]);
383         Если (fabs(value) > 1e-20)
385           Вызывает jointMatrixPerLODTriplets.push_back(Eigen::Triplet<T>(jointIndexAndDof, m->jointGroupInputIndices[jointGroupIndex][k], value))
391   Вызывает m->jointMatrixPerLOD[lod].resize(m->numJoints * (m->withJointScaling ? 9 : 6), m->totalControlCount)
392   Вызывает m->jointMatrixPerLOD[lod].setFromTriplets(jointMatrixPerLODTriplets.begin(), jointMatrixPerLODTriplets.end())
394 Если (numScalingDiscarded > 0)
396   Вызывает LOG_VERBOSE("discarding scaling for {} parameters", numScalingDiscarded)
400 Записывает в m->numAnimatedMaps значение reader->getAnimatedMapCount()
402 Записывает в m->animatedMapsPerLOD значение Eigen::VectorX<int>::Zero(m->numLODs)
403 Если (m->numAnimatedMaps > 0)
405   Объявляет — rl4::ConstArrayView<std::uint16_t> animatedMapLODs = reader->getAnimatedMapLODs();
406   Если (int(animatedMapLODs.size()) != int(m->animatedMapsPerLOD.size()))
408     Вызывает CARBON_CRITICAL("animated map lods incorrect")
410   Цикл — for (int i = 0; i < m->numLODs; i++)
412     Записывает в m->animatedMapsPerLOD[i] значение animatedMapLODs[i]
414   Объявляет — const int numAnimatedMapAssignments = int(reader->getAnimatedMapInputIndices().size());
415   Вызывает m->animatedMapsMapping.resize(2, numAnimatedMapAssignments)
416   Вызывает m->animatedMapsValues.resize(4, numAnimatedMapAssignments)
418   Цикл — for (int i = 0; i < numAnimatedMapAssignments; i++)
420     Объявляет — const int inputIndex = reader->getAnimatedMapInputIndices()[i];
421     Объявляет — const int outputIndex = reader->getAnimatedMapOutputIndices()[i];
422     Если ((inputIndex < 0) || (inputIndex >= m->totalControlCount))
424       Вызывает CARBON_CRITICAL("animated map input index is invalid")
426     Если ((outputIndex < 0) || (outputIndex >= m->numAnimatedMaps))
428       Вызывает CARBON_CRITICAL("animated map output index is invalid")
430     Записывает в m->animatedMapsMapping(0, i) значение inputIndex
431     Записывает в m->animatedMapsMapping(1, i) значение outputIndex
432     Записывает в m->animatedMapsValues(0, i) значение reader->getAnimatedMapFromValues()[i]
433     Записывает в m->animatedMapsValues(1, i) значение reader->getAnimatedMapToValues()[i]
434     Записывает в m->animatedMapsValues(2, i) значение reader->getAnimatedMapSlopeValues()[i]
435     Записывает в m->animatedMapsValues(3, i) значение reader->getAnimatedMapCutValues()[i]
436     Если (m->animatedMapsValues(0, i) > m->animatedMapsValues(1, i))
438       Вызывает CARBON_CRITICAL("animated maps mapping needs to have smaller from-value than to-value")
443 Вызывает m->neuralNets.clear()
444 Вызывает m->neuralNetOutputOrderedByOutputIndex.clear()
445 Вызывает m->neuralNetControlInputIndexAndNetInputIndex.clear()
446 Вызывает LOG_VERBOSE("Number of neural networks in rig: {}", reader->getNeuralNetworkCount())
447 Цикл — for (std::uint16_t netIndex = 0; netIndex < reader->getNeuralNetworkCount(); ++netIndex)
449   Объявляет — RigLogicMLNetwork<T> net;
450   Цикл — for (std::uint16_t layerIndex = 0; layerIndex < reader->getNeuralNetworkLayerCount(netIndex); ++layerIndex)
452     Объявляет — dna::ConstArrayView<float> biases = reader->getNeuralNetworkLayerBiases(netIndex, layerIndex);
453     Объявляет — dna::ConstArrayView<float> weights = reader->getNeuralNetworkLayerWeights(netIndex, layerIndex);
454     Объявляет — dna::ConstArrayView<float> activationFunctionParameters = reader->getNeuralNetworkLayerActivationFunctionParameters(netIndex, layerIndex);
455     Объявляет — const int outputSize = (int)biases.size();
456     Объявляет — const int inputSize = (int)weights.size() / outputSize;
457     Объявляет — auto weightsMap = Eigen::Map<const Eigen::MatrixXf>(weights.data(), inputSize, outputSize).transpose();
458     Объявляет — auto biasesMap = Eigen::Map<const Eigen::VectorXf>(biases.data(), outputSize);
459     Объявляет — auto paramsMap = Eigen::Map<const Eigen::VectorXf>(activationFunctionParameters.data(), activationFunctionParameters.size());
460     Вызывает net.m_layerWeights.push_back(weightsMap.template cast<T>())
461     Вызывает net.m_layerBiases.push_back(biasesMap.template cast<T>())
462     Вызывает net.m_layerActivationFunctionParameters.push_back(paramsMap.template cast<T>())
463     Вызывает net.m_layerActivationFunctions.push_back(reader->getNeuralNetworkLayerActivationFunction(netIndex, layerIndex))
465   Объявляет — const std::vector<std::uint16_t> inputIndices = rlToVec(reader->getNeuralNetworkInputIndices(netIndex));
466   Объявляет — const std::vector<std::uint16_t> outputIndices = rlToVec(reader->getNeuralNetworkOutputIndices(netIndex));
467   Записывает в net.m_inputIndices значение std::vector<int>(inputIndices.begin(), inputIndices.end())
468   Записывает в net.m_outputIndices значение std::vector<int>(outputIndices.begin(), outputIndices.end())
470   Объявляет — std::vector<std::pair<int, int>> vecOfControlInputAndNetInput;
471   Цикл — for (int netInputIndex = 0; netInputIndex < (int)net.m_inputIndices.size(); ++netInputIndex)
473     Вызывает vecOfControlInputAndNetInput.push_back({ net.m_inputIndices[netInputIndex], netInputIndex })
476   Вызывает std::sort(vecOfControlInputAndNetInput.begin(), vecOfControlInputAndNetInput.end())
478   Цикл — for (int netOutputIndex = 0; netOutputIndex < (int)net.m_outputIndices.size(); ++netOutputIndex)
480     Вызывает m->neuralNetOutputOrderedByOutputIndex.push_back({ net.m_outputIndices[netOutputIndex], (int)netIndex, netOutputIndex })
483   Вызывает m->neuralNets.emplace_back(std::move(net))
484   Вызывает m->neuralNetControlInputIndexAndNetInputIndex.push_back(vecOfControlInputAndNetInput)
487 Вызывает std::sort(m->neuralNetOutputOrderedByOutputIndex.begin(), m->neuralNetOutputOrderedByOutputIndex.end())
489 Записывает в m->mlNetworkNames значение std::vector<std::string>(m->neuralNets.size(), "Unknown")
490 Цикл — for (uint16_t meshIndex = 0; meshIndex < reader->getMeshCount(); ++meshIndex)
492   Объявляет — std::uint16_t meshRegionCount = reader->getMeshRegionCount(meshIndex);
493   Если (meshRegionCount > 0)
496     Цикл — for (std::uint16_t regionIndex = 0; regionIndex < meshRegionCount; ++regionIndex)
499       Объявляет — auto view = reader->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex);
500       Цикл — for (int i = 0; i < (int)view.size(); ++i)
503         Если (view[i] != regionIndex)
505           Вызывает LOG_WARNING("ml network for mesh {}, region {} points to neural net {}", reader->getMeshName(meshIndex).c_str(), reader->getMeshRegionName(meshIndex, regionIndex).c_str(), view[i])
510         Записывает в m->mlNetworkNames[view[i]] значение reader->getMeshRegionName(meshIndex, regionIndex).c_str()
516 Вызывает m->allControlNames.insert(m->allControlNames.end(), m->rawControlNames.begin(), m->rawControlNames.end())
517 Цикл — for (int i = 0; i < NumPsdControls(); ++i)
519   Объявляет — int affected = 0;
520   Объявляет — std::string tooltip;
521   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, m->rawControlCount + i); it; ++it)
523     Операция — affected++
525   Объявляет — std::string name = "psd_" + std::to_string(i) + "_" + std::to_string(affected);
526   Вызывает m->allControlNames.push_back(name)
528 Вызывает m->allControlNames.insert(m->allControlNames.end(), m->mlControlNames.begin(), m->mlControlNames.end())
529 Вызывает m->allControlNames.insert(m->allControlNames.end(), m->rbfLogic.PoseControlNames().begin(), m->rbfLogic.PoseControlNames().end())
531 Возвращает true
```

<a id="sym-488328"></a>

## RigLogic::SortGuiControlMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 535 · function

```
void RigLogic::SortGuiControlMapping()
```

AST · строки 535–550

```
537 Объявляет — std::vector<int> order(m->guiToRawMapping.size());
538 Вызывает std::iota(order.begin(), order.end(), 0)
539 Вызывает std::sort(order.begin(), order.end(), [&](int a, int b) { if (m->guiToRawMapping[a].outputIndex < m->guiToRawMapping[b].outputIndex) { return true; } if (m->guiToRawMapping[a].outputIndex > m->guiToRawMapping[b].outputIndex) { return false; } return (m->guiToRawMapping[a].inputIndex < m->guiToRawMapping[b].inputIndex); })
544 Объявляет — std::vector<typename Private::GuiToRawInfo> guiToRawMapping = m->guiToRawMapping;
545 Цикл — for (size_t i = 0; i < order.size(); ++i)
547   Записывает в guiToRawMapping[i] значение m->guiToRawMapping[order[i]]
549 Записывает в m->guiToRawMapping значение std::move(guiToRawMapping)
```

<a id="sym-488329"></a>

## RigLogic::SortGuiControlMapping::__anonaf5f723a0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 540 · function

```
RigLogic::SortGuiControlMapping::__anonaf5f723a0102(int a, int b)
```

Лямбда AST · строки 540–543

```
539 Захват лямбды — [&]
541 Если (m->guiToRawMapping[a].outputIndex < m->guiToRawMapping[b].outputIndex)
541   Возвращает true
542 Если (m->guiToRawMapping[a].outputIndex > m->guiToRawMapping[b].outputIndex)
542   Возвращает false
543 Возвращает (m->guiToRawMapping[a].inputIndex < m->guiToRawMapping[b].inputIndex)
```

<a id="sym-488330"></a>

## RigLogic::NumGUIControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 553 · function

```
int RigLogic::NumGUIControls() const
```

AST · строки 553–556

```
555 Возвращает m->guiControlCount
```

<a id="sym-488331"></a>

## RigLogic::NumRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 559 · function

```
int RigLogic::NumRawControls() const
```

AST · строки 559–562

```
561 Возвращает m->rawControlCount
```

<a id="sym-488332"></a>

## RigLogic::NumPsdControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 565 · function

```
int RigLogic::NumPsdControls() const
```

AST · строки 565–568

```
567 Возвращает m->psdControlCount
```

<a id="sym-488333"></a>

## RigLogic::NumMLControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 571 · function

```
int RigLogic::NumMLControls() const
```

AST · строки 571–574

```
573 Возвращает m->mlControlCount
```

<a id="sym-488334"></a>

## RigLogic::NumRBFControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 577 · function

```
int RigLogic::NumRBFControls() const
```

AST · строки 577–580

```
579 Возвращает m->rbfPoseControlCount
```

<a id="sym-488335"></a>

## RigLogic::NumTotalControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 583 · function

```
int RigLogic::NumTotalControls() const
```

AST · строки 583–586

```
585 Возвращает m->totalControlCount
```

<a id="sym-488336"></a>

## RigLogic::NumNeuralNetworks

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 589 · function

```
int RigLogic::NumNeuralNetworks() const
```

AST · строки 589–592

```
591 Возвращает (int)m->neuralNets.size()
```

<a id="sym-488337"></a>

## RigLogic::GuiControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 595 · function

```
const std::vector<std::string> & RigLogic::GuiControlNames() const
```

Границы Ctags · строки 595–598

```
597 Возвращает m->guiControlNames
```

<a id="sym-488338"></a>

## RigLogic::RawControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 601 · function

```
const std::vector<std::string> & RigLogic::RawControlNames() const
```

Границы Ctags · строки 601–604

```
603 Возвращает m->rawControlNames
```

<a id="sym-488339"></a>

## RigLogic::GetDriverJointControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 607 · function

```
const DriverJointControls & RigLogic::GetDriverJointControls() const
```

Границы Ctags · строки 607–610

```
609 Возвращает m->driverJointControls
```

<a id="sym-488340"></a>

## RigLogic::MLControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 614 · function

```
const std::vector<std::string> & RigLogic::MLControlNames() const
```

Границы Ctags · строки 614–617

```
616 Возвращает m->mlControlNames
```

<a id="sym-488341"></a>

## RigLogic::RBFPoseNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 621 · function

```
const std::vector<std::string> & RigLogic::RBFPoseNames() const
```

Возвращает результат m->rbfLogic.PoseNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 621–624

```
623 Возвращает m->rbfLogic.PoseNames()
```

<a id="sym-488342"></a>

## RigLogic::RBFPoseControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 627 · function

```
const std::vector<std::string> & RigLogic::RBFPoseControlNames() const
```

Возвращает результат m->rbfLogic.PoseControlNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 627–630

```
629 Возвращает m->rbfLogic.PoseControlNames()
```

<a id="sym-488343"></a>

## RigLogic::MLNetworkNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 633 · function

```
const std::vector<std::string> & RigLogic::MLNetworkNames() const
```

Границы Ctags · строки 633–636

```
635 Возвращает m->mlNetworkNames
```

<a id="sym-488344"></a>

## RigLogic::GetAllControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 639 · function

```
const std::vector<std::string> & RigLogic::GetAllControlNames() const
```

Границы Ctags · строки 639–642

```
641 Возвращает m->allControlNames
```

<a id="sym-488345"></a>

## RigLogic::GuiControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 645 · function

```
const Eigen::Matrix<T,2,-1> & RigLogic::GuiControlRanges() const
```

Границы Ctags · строки 645–648

```
647 Возвращает m->guiControlRanges
```

<a id="sym-488346"></a>

## RigLogic::EvaluateRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 651 · function

```
DiffData<T> RigLogic::EvaluateRawControls(const DiffData<T> & guiControls) const
```

AST · строки 651–736

```
653 Если (guiControls.Size() != m->guiControlCount)
655   Вызывает CARBON_CRITICAL("RigLogic::EvaluateRawControls(): guiControls control count incorrect: {} instead of {}", guiControls.Size(), m->guiControlCount)
658 Объявляет — Vector<T> output = Vector<T>::Zero(m->rawControlCount);
661 Объявляет — const int numGuiToRawMappings = int(m->guiToRawMapping.size());
662 Цикл — for (int i = 0; i < numGuiToRawMappings; i++)
664   Объявляет — const int inputIndex = m->guiToRawMapping[i].inputIndex;
665   Объявляет — const int outputIndex = m->guiToRawMapping[i].outputIndex;
666   Объявляет — const T from = m->guiToRawMapping[i].from;
667   Объявляет — const T to = m->guiToRawMapping[i].to;
668   Объявляет — const T slope = m->guiToRawMapping[i].slope;
669   Объявляет — const T cut = m->guiToRawMapping[i].cut;
670   Объявляет — const T value = guiControls.Value()[inputIndex];
671   Объявляет — const T rangeStart = m->guiControlRanges(0, inputIndex);
672   Объявляет — const T rangeEnd = m->guiControlRanges(1, inputIndex);
673   Объявляет — const bool belowRange = (from == rangeStart && value < from);
674   Объявляет — const bool aboveRange = (to == rangeEnd && value >= to);
675   Если ((from <= value) && (value < to))
680     Обновляет output[outputIndex] операцией += с slope * value + cut
682   Иначе
682     Если (belowRange)
684       Обновляет output[outputIndex] операцией += с slope * from + cut
686     Иначе
686       Если (aboveRange)
688         Обновляет output[outputIndex] операцией += с slope * to + cut
692 Объявляет — JacobianConstPtr<T> Jacobian;
694 Если (guiControls.HasJacobian())
697   Объявляет — SparseMatrix<T> localJacobian(m->rawControlCount, guiControls.Size());
698   Вызывает localJacobian.reserve(numGuiToRawMappings)
699   Объявляет — int prevRowIndex = -1;
700   Цикл — for (int i = 0; i < numGuiToRawMappings; i++)
702     Объявляет — const int inputIndex = m->guiToRawMapping[i].inputIndex;
703     Объявляет — const int outputIndex = m->guiToRawMapping[i].outputIndex;
704     Объявляет — const T from = m->guiToRawMapping[i].from;
705     Объявляет — const T to = m->guiToRawMapping[i].to;
706     Объявляет — const T slope = m->guiToRawMapping[i].slope;
707     Объявляет — const T value = guiControls.Value()[inputIndex];
708     Объявляет — const T rangeStart = m->guiControlRanges(0, inputIndex);
709     Объявляет — const T rangeEnd = m->guiControlRanges(1, inputIndex);
710     Объявляет — const bool belowRange = (from == rangeStart && value < from);
711     Объявляет — const bool aboveRange = (to == rangeEnd && value >= to);
712     Цикл с условием — while (prevRowIndex < outputIndex)
714       Вызывает localJacobian.startVec(++prevRowIndex)
716     Если ((from <= value) && (value < to))
718       Записывает в localJacobian.insertBackByOuterInner(outputIndex, inputIndex) значение slope
720     Иначе
720       Если (belowRange || aboveRange)
728         Записывает в localJacobian.insertBackByOuterInner(outputIndex, inputIndex) значение slope
731   Вызывает localJacobian.finalize()
732   Записывает в Jacobian значение guiControls.Jacobian().Premultiply(localJacobian)
735 Возвращает DiffData<T>(std::move(output), std::move(Jacobian))
```

<a id="sym-488347"></a>

## RigLogic::EvaluatePSD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 739 · function

```
DiffData<T> RigLogic::EvaluatePSD(const DiffData<T> & rawControls,const Eigen::VectorX<T> & maskWeights) const
```

AST · строки 739–941

```
741 Если (rawControls.Size() != m->rawControlCount)
743   Вызывает CARBON_CRITICAL("raw control count incorrect {} instead of {}", rawControls.Size(), m->rawControlCount)
746 Объявляет — Vector<T> output(m->totalControlCount);
748 Объявляет — JacobianConstPtr<T> Jacobian;
749 Объявляет — const bool hasJacobian = rawControls.HasJacobian();
752 Записывает в output.head(m->rawControlCount) значение rawControls.Value().head(m->rawControlCount)
755 Объявляет — const auto rbfPoseControls = m->rbfLogic.EvaluatePoseControlsFromRawControls(rawControls);
756 Если (rbfPoseControls.Size() == m->rbfPoseControlCount)
758   Записывает в output.segment(m->totalControlCount - m->rbfPoseControlCount, m->rbfPoseControlCount) значение rbfPoseControls.Value()
760 Иначе
762   Если (rbfPoseControls.Size() != 0)
764     Вызывает LOG_ERROR("invalid rbf pose controls size: {}, expected {}", rbfPoseControls.Size(), m->rbfPoseControlCount)
766   Вызывает output.segment(m->totalControlCount - m->rbfPoseControlCount, m->rbfPoseControlCount).setZero()
770 Объявляет — std::vector<Eigen::Matrix<T, -1, -1>> neuralNetJacobians(m->neuralNets.size());
771 Вызывает output.segment(m->totalControlCount - m->mlControlCount - m->rbfPoseControlCount, m->mlControlCount).setZero()
772 Цикл — for (int netIndex = 0; netIndex < (int)m->neuralNets.size(); ++netIndex)
774   Объявляет — Eigen::Matrix<T, -1, -1> neuralNetJacobian;
775   Объявляет — const T maskWeight = (netIndex < (int)maskWeights.size()) ? maskWeights[netIndex] : T(1);
776   Если (maskWeight > 0)
778     Объявляет — const auto& net = m->neuralNets[netIndex];
779     Объявляет — const Eigen::VectorX<T> input = output(net.m_inputIndices);
780     Объявляет — Eigen::VectorX<T> layerInput = input;
781     Объявляет — Eigen::VectorX<T> layerOutput;
782     Если (hasJacobian)
784       Записывает в neuralNetJacobian значение Eigen::Matrix<T, -1, -1>::Identity(layerInput.size(), layerInput.size())
786     Цикл — for (int layerIndex = 0; layerIndex < (int)net.m_layerWeights.size(); ++layerIndex)
788       Записывает в layerOutput значение net.m_layerWeights[layerIndex] * layerInput + net.m_layerBiases[layerIndex]
789       Если (hasJacobian)
791         Записывает в neuralNetJacobian значение net.m_layerWeights[layerIndex] * neuralNetJacobian
793       Если (net.m_layerActivationFunctions[layerIndex] == dna::ActivationFunction::linear)
796       Иначе
796         Если (net.m_layerActivationFunctions[layerIndex] == dna::ActivationFunction::relu)
798           Если (hasJacobian)
800             Цикл — for (int k = 0; k < layerOutput.size(); ++k)
802               Если (layerOutput[k] < 0)
804                 Вызывает neuralNetJacobian.row(k).setZero()
808           Записывает в layerOutput значение layerOutput.array().max(T(0))
810         Иначе
812           Вызывает CARBON_CRITICAL("unsupported activation net {} and layer {}: {}", netIndex, layerIndex, net.m_layerActivationFunctions[layerIndex])
814       Вызывает std::swap(layerInput, layerOutput)
817     Записывает в output(net.m_outputIndices) значение maskWeight * layerInput
818     Если (hasJacobian)
820       Записывает в neuralNetJacobians[netIndex] значение neuralNetJacobian * maskWeight
826 Цикл — for (int k = m->rawControlCount; k < int(m->psdToRawMap.outerSize()); ++k)
828   Если (NumNonzerosForRow(m->psdToRawMap, k) > 0)
830     Объявляет — T weight = T(1);
831     Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, k); it; ++it)
834       Обновляет weight операцией *= с std::clamp<T>(output[it.col()], 0, T(1)) * it.value()
836     Записывает в output[k] значение weight
838   Иначе
840     Записывает в output[k] значение T(0)
845 Если (hasJacobian)
847   Объявляет — SparseMatrix<T> localJacobian(m->totalControlCount, m->rawControlCount);
848   Вызывает localJacobian.reserve(m->psdToRawMap.nonZeros())
850   Объявляет — int rowIndex = 0;
851   Объявляет — const int mlControlStart = m->rawControlCount + m->psdControlCount;
855   Цикл — for (int k = 0; k < mlControlStart; ++k)
857     Вызывает localJacobian.startVec(rowIndex)
858     Объявляет — const T weight = output[k];
859     Если ((NumNonzerosForRow(m->psdToRawMap, k) > 0) && (weight >= 0) && (weight <= T(1)))
863       Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, k); it; ++it)
865         Если (it.col() > m->rawControlCount)
867           Переходит к следующей итерации — continue;
869         Объявляет — T accValue = T(1);
870         Цикл — for (typename SparseMatrix<T>::InnerIterator it2(m->psdToRawMap, k); it2; ++it2)
872           Если (it.col() != it2.col())
874             Обновляет accValue операцией *= с std::clamp<T>(output[it2.col()], 0, T(1)) * it2.value()
876           Иначе
878             Обновляет accValue операцией *= с it2.value()
881         Если (accValue > 0)
883           Записывает в localJacobian.insertBackByOuterInner(rowIndex, it.col()) значение accValue
887     Иначе
894     Операция — rowIndex++
899   Перебор — for (const auto& [outputIndex, netIndex, indexOfNetOutput] : m->neuralNetOutputOrderedByOutputIndex)
901     Если (outputIndex < rowIndex)
903       Вызывает CARBON_CRITICAL("invalid output index: {} < rowIndex {}", outputIndex, rowIndex)
905     Цикл с условием — while (rowIndex < outputIndex)
907       Вызывает localJacobian.startVec(rowIndex)
908       Операция — rowIndex++
910     Вызывает localJacobian.startVec(rowIndex)
911     Если (neuralNetJacobians[netIndex].size() > 0)
913       Перебор — for (auto&& [controlInputIndex, indexOfNetInput] : m->neuralNetControlInputIndexAndNetInputIndex[netIndex])
915         Записывает в localJacobian.insertBackByOuterInner(rowIndex, controlInputIndex) значение neuralNetJacobians[netIndex](indexOfNetOutput, indexOfNetInput)
918     Операция — rowIndex++
924   Цикл с условием — while (rowIndex < m->totalControlCount)
926     Вызывает localJacobian.startVec(rowIndex)
927     Операция — rowIndex++
930   Вызывает localJacobian.finalize()
931   Записывает в Jacobian значение std::move(rawControls.Jacobian().Premultiply(localJacobian))
935 Цикл — for (int k = m->rawControlCount; k < int(m->psdToRawMap.outerSize()); ++k)
937   Записывает в output[k] значение clamp<T>(output[k], 0, 1)
940 Возвращает DiffData<T>(std::move(output), std::move(Jacobian))
```

<a id="sym-488348"></a>

## RigLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 975 · function

```
DiffData<T> RigLogic::EvaluateJoints(const DiffData<T> & psdControls,int lod) const
```

AST · строки 975–1047

```
977 Если (psdControls.Size() != m->totalControlCount)
979   Вызывает CARBON_CRITICAL("RigLogic::EvaluateJoints(): psd control count incorrect")
981 Если ((lod < 0) || (lod >= m->numLODs))
983   Вызывает CARBON_CRITICAL("RigLogic::EvaluateJoints(): invalid lod")
986 Объявляет — Eigen::VectorX<T> output = m->jointMatrixPerLOD[lod] * psdControls.Value();
987 Объявляет — JacobianConstPtr<T> Jacobian;
990 Объявляет — const int stride = m->withJointScaling ? 9 : 6;
991 Перебор — for (const auto& [drivingJointIndex, mapping] : m->driverJointControls.Mappings())
993   Объявляет — const int rotBase = drivingJointIndex * stride + 3;
994   Если (rotBase + 2 >= output.size())
996     Вызывает CARBON_CRITICAL("RigLogic::EvaluateJoints(): driver joint index {} out of bounds (output size {})", drivingJointIndex, output.size())
998   Объявляет — const float x = static_cast<float>(psdControls.Value()[mapping.rawX]);
999   Объявляет — const float y = static_cast<float>(psdControls.Value()[mapping.rawY]);
1000   Объявляет — const float z = static_cast<float>(psdControls.Value()[mapping.rawZ]);
1001   Объявляет — float w = static_cast<float>(psdControls.Value()[mapping.rawW]);
1003   Если (x == 0.0f && y == 0.0f && z == 0.0f && w == 0.0f)
1005     Записывает в w значение 1.0f
1007   Объявляет — const auto euler = tdm::quat<float>(x, y, z, w).normalize().euler<tdm::rot_seq::xyz>(tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive});
1008   Записывает в output[rotBase + 0] значение euler[0].value
1009   Записывает в output[rotBase + 1] значение euler[1].value
1010   Записывает в output[rotBase + 2] значение euler[2].value
1013 Если (psdControls.HasJacobian())
1015   Объявляет — auto jointMatrix = m->jointMatrixPerLOD[lod];
1016   Перебор — for (const auto& [drivingJointIndex, mapping] : m->driverJointControls.Mappings())
1018     Объявляет — const float x = static_cast<float>(psdControls.Value()[mapping.rawX]);
1019     Объявляет — const float y = static_cast<float>(psdControls.Value()[mapping.rawY]);
1020     Объявляет — const float z = static_cast<float>(psdControls.Value()[mapping.rawZ]);
1021     Объявляет — float w = static_cast<float>(psdControls.Value()[mapping.rawW]);
1023     Если (x == 0.0f && y == 0.0f && z == 0.0f && w == 0.0f)
1025       Записывает в w значение 1.0f
1027     Объявляет — std::vector<int> mappingQ = { mapping.rawX, mapping.rawY, mapping.rawZ, mapping.rawW };
1028     Объявляет — tdm::quat<T> q = { x, y, z, w };
1029     Объявляет — Eigen::Matrix<T, 3, 4> quaternionJ = epic::nls::QuaternionToEulerXYZJacobian(q.normalize()) * epic::nls::QuaternionNormalizationJacobian(q);
1031     Цикл — for (auto i = 0; i < 3; i++)
1033       Цикл — for (auto j = 0; j < 4; j++)
1035         Объявляет — auto row = drivingJointIndex * stride + 3 + i;
1036         Объявляет — auto col = mappingQ[j];
1037         Записывает в jointMatrix.coeffRef(row, col) значение quaternionJ(i, j)
1041   Записывает в Jacobian значение psdControls.Jacobian().Premultiply(jointMatrix)
1044 Объявляет — DiffData<T> joints = m->twistSwingLogic.EvaluateJointsFromJoints({ std::move(output), std::move(Jacobian) });
1046 Возвращает joints
```

<a id="sym-488349"></a>

## RigLogic::EvaluateJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1050 · function

```
DiffData<T> RigLogic::EvaluateJoints(const DiffData<T> & psdControls,const DiffDataSparseMatrix<T> & jointMatrix) const
```

AST · строки 1050–1061

```
1052 Если (psdControls.Size() != jointMatrix.Cols())
1054   Вызывает CARBON_CRITICAL("RigLogic::EvaluateJoints(): psd control count incorrect")
1056 Если (jointMatrix.Cols() != psdControls.Size())
1058   Вызывает CARBON_CRITICAL("RigLogic::EvaluateJoints(): jointMatrix cols != psdControls size")
1060 Возвращает jointMatrix.Multiply(psdControls)
```

<a id="sym-488350"></a>

## RigLogic::EvaluateAnimatedMaps

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1064 · function

```
DiffData<T> RigLogic::EvaluateAnimatedMaps(const DiffData<T> & psdControls,int lod) const
```

AST · строки 1064–1126

```
1066 Если (psdControls.Size() != m->totalControlCount)
1068   Вызывает CARBON_CRITICAL("RigLogic::EvaluateAnimatedMaps(): psd control count incorrect")
1070 Если ((lod < 0) || (lod >= m->numLODs))
1072   Вызывает CARBON_CRITICAL("RigLogic::EvaluateAnimatedMaps(): invalid lod")
1075 Объявляет — Vector<T> output = Vector<T>::Zero(m->numAnimatedMaps);
1078 Цикл — for (int i = 0; i < m->animatedMapsPerLOD[lod]; i++)
1080   Объявляет — const int inputIndex = m->animatedMapsMapping(0, i);
1081   Объявляет — const int outputIndex = m->animatedMapsMapping(1, i);
1082   Объявляет — const T from = m->animatedMapsValues(0, i);
1083   Объявляет — const T to = m->animatedMapsValues(1, i);
1084   Объявляет — const T slope = m->animatedMapsValues(2, i);
1085   Объявляет — const T cut = m->animatedMapsValues(3, i);
1086   Объявляет — const T value = psdControls.Value()[inputIndex];
1087   Если ((from < value) && (value <= to))
1089     Записывает в output[outputIndex] значение output[outputIndex] + slope * value + cut
1093 Цикл — for (int i = 0; i < m->numAnimatedMaps; i++)
1095   Записывает в output[i] значение clamp<T>(output[i], T(0), T(1))
1098 Объявляет — JacobianConstPtr<T> Jacobian;
1099 Если (psdControls.HasJacobian())
1101   Объявляет — SparseMatrix<T> localJacobian(m->numAnimatedMaps, psdControls.Size());
1102   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1103   Цикл — for (int i = 0; i < m->animatedMapsPerLOD[lod]; i++)
1105     Объявляет — const int inputIndex = m->animatedMapsMapping(0, i);
1106     Объявляет — const int outputIndex = m->animatedMapsMapping(1, i);
1107     Объявляет — const T from = m->animatedMapsValues(0, i);
1108     Объявляет — const T to = m->animatedMapsValues(1, i);
1109     Объявляет — const T slope = m->animatedMapsValues(2, i);
1110     Объявляет — const T value = psdControls.Value()[inputIndex];
1111     Если ((from < value) && (value <= to))
1117       Вызывает triplets.push_back(Eigen::Triplet<T>(outputIndex, inputIndex, slope))
1121   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
1122   Записывает в Jacobian значение psdControls.Jacobian().Premultiply(localJacobian)
1125 Возвращает DiffData<T>(std::move(output), Jacobian)
```

<a id="sym-488351"></a>

## RigLogic::NumLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1129 · function

```
int RigLogic::NumLODs() const
```

AST · строки 1129–1132

```
1131 Возвращает m->numLODs
```

<a id="sym-488352"></a>

## RigLogic::NumJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1135 · function

```
int RigLogic::NumJoints() const
```

AST · строки 1135–1138

```
1137 Возвращает m->numJoints
```

<a id="sym-488353"></a>

## RigLogic::PsdToRawMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1141 · function

```
const SparseMatrix<T> & RigLogic::PsdToRawMap() const
```

Границы Ctags · строки 1141–1144

```
1143 Возвращает m->psdToRawMap
```

<a id="sym-488354"></a>

## RigLogic::JointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1147 · function

```
const SparseMatrix<T> & RigLogic::JointMatrix(int lod) const
```

Возвращает результат индексирования m->jointMatrixPerLOD значением lod. Проверка допустимости индекса внутри оператора [] зависит от типа m->jointMatrixPerLOD.

Границы Ctags · строки 1147–1150

```
1149 Возвращает m->jointMatrixPerLOD[lod]
```

<a id="sym-488355"></a>

## RigLogic::SetJointMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1153 · function

```
void RigLogic::SetJointMatrix(int lod,const SparseMatrix<T> & mat)
```

AST · строки 1153–1153

```
1153 Записывает в m->jointMatrixPerLOD[lod] значение mat
```

<a id="sym-488356"></a>

## RigLogic::ReduceToLOD0Only

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1156 · function

```
void RigLogic::ReduceToLOD0Only()
```

AST · строки 1156–1162

```
1158 Записывает в m->numLODs значение 1
1160 Вызывает m->jointMatrixPerLOD.resize(1)
1161 Вызывает m->animatedMapsPerLOD.conservativeResize(1)
```

<a id="sym-488357"></a>

## RigLogic::GetAllExpressions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1165 · function

```
std::vector<std::tuple<int,int,Eigen::VectorX<T>>> RigLogic::GetAllExpressions() const
```

AST · строки 1165–1207

```
1167 Объявляет — std::vector<std::tuple<int, int, Eigen::VectorX<T>>> psds;
1170 Цикл — for (int k = 0; k < int(m->psdToRawMap.outerSize()); ++k)
1174   Объявляет — Eigen::VectorX<T> rawControls = Eigen::Vector<T, -1>::Zero(m->totalControlCount);
1175   Объявляет — int controlCount = 0;
1176   Объявляет — bool valid = true;
1177   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, k); it; ++it)
1179     Если (it.col() < m->rawControlCount)
1181       Если (it.value() == T(0))
1183         Записывает в valid значение false
1185       Иначе
1187         Записывает в rawControls[it.col()] значение T(1) / it.value()
1188         Операция — controlCount++
1191     Иначе
1193       Записывает в valid значение false
1196   Если (valid)
1198     Вызывает psds.push_back({ controlCount, k, rawControls })
1203 Вызывает std::sort(psds.begin(), psds.end(), [](const auto& a, const auto& b) { return (std::get<0>(a) < std::get<0>(b)) || (std::get<0>(a) == std::get<0>(b) && (std::get<1>(a) < std::get<1>(b))); })
1206 Возвращает psds
```

<a id="sym-488358"></a>

## RigLogic::GetAllExpressions::__anonaf5f723a0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1204 · function

```
RigLogic::GetAllExpressions::__anonaf5f723a0202(const auto& a, const auto& b)
```

Лямбда AST · строки 1204–1204

```
1203 Захват лямбды — []
1204 Возвращает (std::get<0>(a) < std::get<0>(b)) || (std::get<0>(a) == std::get<0>(b) && (std::get<1>(a) < std::get<1>(b)))
```

<a id="sym-488359"></a>

## RigLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1210 · function

```
void RigLogic::RemoveJoints(const std::vector<int> & newToOldJointMapping)
```

AST · строки 1210–1234

```
1212 Вызывает LOG_VERBOSE("remove {} out of {} joints", m->numJoints - int(newToOldJointMapping.size()), m->numJoints)
1213 Записывает в m->numJoints значение int(newToOldJointMapping.size())
1214 Объявляет — const int dofPerJoint = (m->withJointScaling ? 9 : 6);
1215 Перебор — for (auto& smat : m->jointMatrixPerLOD)
1217   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1218   Цикл — for (int newIdx = 0; newIdx < int(newToOldJointMapping.size()); ++newIdx)
1220     Объявляет — const int oldIdx = newToOldJointMapping[newIdx];
1221     Цикл — for (int k = 0; k < dofPerJoint; ++k)
1223       Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, oldIdx * dofPerJoint + k); it; ++it)
1225         Вызывает triplets.push_back(Eigen::Triplet<T>(newIdx * dofPerJoint + k, int(it.col()), it.value()))
1229   Вызывает smat.resize(m->numJoints * dofPerJoint, smat.cols())
1230   Вызывает smat.setFromTriplets(triplets.begin(), triplets.end())
1232 Вызывает m->rbfLogic.RemoveJoints(newToOldJointMapping)
1233 Вызывает m->driverJointControls.RemoveJoints(newToOldJointMapping)
```

<a id="sym-488360"></a>

## RigLogic::GuiControlsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1237 · function

```
Eigen::VectorX<T> RigLogic::GuiControlsFromRawControls(const Eigen::VectorX<T> & rawControls,std::vector<int> & inconsistentGuiControls) const
```

AST · строки 1237–1401

```
1239 Вызывает inconsistentGuiControls.clear()
1241 Объявляет — std::vector<std::vector<T>> candidatesPerControl(m->guiControlCount);
1242 Объявляет — std::vector<std::vector<Eigen::Vector2<T>>> candidateRangesPerControl(m->guiControlCount);
1243 Объявляет — std::vector<bool> usedGuiControl(m->guiControlCount, false);
1244 Цикл — for (int i = 0; i < int(m->guiToRawMapping.size()); i++)
1246   Объявляет — const int inputIndex = m->guiToRawMapping[i].inputIndex;
1247   Записывает в usedGuiControl[inputIndex] значение true
1248   Объявляет — const int outputIndex = m->guiToRawMapping[i].outputIndex;
1249   Объявляет — const T from = m->guiToRawMapping[i].from;
1250   Объявляет — const T to = m->guiToRawMapping[i].to;
1251   Объявляет — const T slope = m->guiToRawMapping[i].slope;
1252   Объявляет — const T cut = m->guiToRawMapping[i].cut;
1253   Объявляет — const T outputValue = rawControls[outputIndex];
1254   Объявляет — const T outputValueFrom = slope * from + cut;
1255   Объявляет — const T outputValueTo = slope * to + cut;
1256   Объявляет — const T outputValueMin = std::min<T>(outputValueFrom, outputValueTo);
1257   Объявляет — const T outputValueMax = std::max<T>(outputValueFrom, outputValueTo);
1258   Если (slope != 0)
1260     Если ((outputValueMin < outputValue) && (outputValue < outputValueMax))
1262       Объявляет — const T inputValue = clamp((outputValue - cut) / slope, from, to);
1263       Вызывает candidatesPerControl[inputIndex].push_back(inputValue)
1265     Иначе
1265       Если (fabs(outputValueFrom - outputValue) < T(1e-6))
1267         Вызывает candidateRangesPerControl[inputIndex].push_back(Eigen::Vector2<T>(m->guiControlRanges(0, inputIndex), from))
1269       Иначе
1269         Если (fabs(outputValueTo - outputValue) < T(1e-6))
1271           Вызывает candidateRangesPerControl[inputIndex].push_back(Eigen::Vector2<T>(to, m->guiControlRanges(1, inputIndex)))
1276 Объявляет — Eigen::VectorX<T> guiControls = Eigen::VectorX<T>::Zero(m->guiControlCount);
1277 Цикл — for (int i = 0; i < m->guiControlCount; ++i)
1279   Объявляет — const int guiControlIndex = int(i);
1280   Объявляет — const std::vector<T>& candidates = candidatesPerControl[i];
1281   Объявляет — const std::vector<Eigen::Vector2<T>>& candidateRanges = candidateRangesPerControl[i];
1283   Если (candidates.empty() && candidateRanges.empty())
1285     Если (usedGuiControl[i])
1287       Вызывает inconsistentGuiControls.push_back(guiControlIndex)
1288       Вызывает LOG_WARNING("gui control {} ({}) is not mapped by any raw control", m->guiControlNames[i], i)
1291   Иначе
1291     Если ((candidates.size() == 1) && candidateRanges.empty())
1293       Записывает в guiControls[guiControlIndex] значение candidates.front()
1295     Иначе
1295       Если (candidates.empty() && (candidateRanges.size() == 1))
1297         Если (candidateRanges.front()[1] - candidateRanges.front()[0] > T(1e-6))
1299           Вызывает inconsistentGuiControls.push_back(guiControlIndex)
1300           Вызывает LOG_WARNING("gui control {} ({}) is not mapped uniquely", m->guiControlNames[i], i)
1302         Записывает в guiControls[guiControlIndex] значение candidateRanges.front().mean()
1304       Иначе
1307         Объявляет — std::vector<T> candidateValues;
1308         Объявляет — std::vector<int> scores;
1310         Объявляет — auto indexForCandidateValue = [&](T value) { for (size_t j = 0; j < candidateValues.size(); ++j) { if (candidateValues[j] == value) { return (int)j; } } return -1; };
1323         Цикл — for (size_t k = 0; k < candidates.size(); ++k)
1325           Объявляет — const T candidateValue = candidates[k];
1326           Объявляет — const int currIndex = indexForCandidateValue(candidateValue);
1327           Если (currIndex >= 0)
1329             Операция — scores[currIndex]++
1331           Иначе
1333             Вызывает candidateValues.push_back(candidateValue)
1334             Вызывает scores.push_back(1)
1339         Цикл — for (size_t k = 0; k < candidateRanges.size(); ++k)
1341           Цикл — for (int j = 0; j < 2; ++j)
1343             Если (indexForCandidateValue(candidateRanges[k][j]) < 0)
1345               Вызывает candidateValues.push_back(candidateRanges[k][j])
1346               Вызывает scores.push_back(0)
1352         Цикл — for (size_t j = 0; j < candidateValues.size(); ++j)
1354           Цикл — for (size_t k = 0; k < candidateRanges.size(); ++k)
1356             Если ((candidateValues[j] >= candidateRanges[k][0]) && (candidateValues[j] <= candidateRanges[k][1]))
1358               Операция — scores[j]++
1363         Если (candidateValues.size() > 1)
1366           Объявляет — std::vector<int> indices(scores.size());
1367           Вызывает std::iota(indices.begin(), indices.end(), 0)
1368           Вызывает std::sort(indices.begin(), indices.end(), [&](int i1, int i2) { if (scores[i1] == scores[i2]) { return fabs(candidateValues[i1]) < fabs(candidateValues[i2]); } else { return scores[i1] > scores[i2]; } })
1372           Записывает в guiControls[i] значение candidateValues[indices[0]]
1373           Если (scores[indices[0]] == scores[indices[1]])
1375             Если ((m->guiControlUseCount[guiControlIndex] < 2) || (candidateValues[indices[0]] != 0))
1378               Вызывает inconsistentGuiControls.push_back(guiControlIndex)
1379               Вызывает LOG_WARNING("gui control {} ({}) is not uniquely determined ({} score, values: {} {})", m->guiControlNames[i], i, scores[indices[0]], candidateValues[indices[0]], candidateValues[indices[1]])
1388         Иначе
1388           Если (candidateValues.size() == 1)
1390             Вызывает LOG_WARNING("single candidate for control {} ({})", m->guiControlNames[i], i)
1391             Записывает в guiControls[guiControlIndex] значение candidateValues.front()
1393           Иначе
1395             Вызывает inconsistentGuiControls.push_back(guiControlIndex)
1396             Вызывает LOG_WARNING("no candidate for control {} ({})", m->guiControlNames[i], i)
1400 Возвращает guiControls
```

<a id="sym-488361"></a>

## RigLogic::GuiControlsFromRawControls::__anonaf5f723a0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1311 · function

```
RigLogic::GuiControlsFromRawControls::__anonaf5f723a0302(T value)
```

Лямбда AST · строки 1311–1320

```
1310 Захват лямбды — [&]
1312 Цикл — for (size_t j = 0; j < candidateValues.size(); ++j)
1314   Если (candidateValues[j] == value)
1316     Возвращает (int)j
1319 Возвращает -1
```

<a id="sym-488362"></a>

## RigLogic::GuiControlsFromRawControls::__anonaf5f723a0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1369 · function

```
RigLogic::GuiControlsFromRawControls::__anonaf5f723a0402(int i1, int i2)
```

Лямбда AST · строки 1369–1371

```
1368 Захват лямбды — [&]
1370 Если (scores[i1] == scores[i2])
1370   Возвращает fabs(candidateValues[i1]) < fabs(candidateValues[i2])
1371 Иначе
1371   Возвращает scores[i1] > scores[i2]
```

<a id="sym-488363"></a>

## RigLogic::UnusedGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1404 · function

```
std::vector<int> RigLogic::UnusedGuiControls() const
```

AST · строки 1404–1421

```
1406 Объявляет — std::vector<bool> guiControlUsed(m->guiControlCount, false);
1408 Цикл — for (int i = 0; i < int(m->guiToRawMapping.size()); i++)
1410   Записывает в guiControlUsed[m->guiToRawMapping[i].inputIndex] значение true
1412 Объявляет — std::vector<int> controls;
1413 Цикл — for (int i = 0; i < m->guiControlCount; ++i)
1415   Если (!guiControlUsed[i])
1417     Вызывает controls.push_back(i)
1420 Возвращает controls
```

<a id="sym-488364"></a>

## RigLogic::UnusedRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1424 · function

```
std::vector<int> RigLogic::UnusedRawControls() const
```

AST · строки 1424–1442

```
1426 Объявляет — std::vector<bool> rawControlUsed(m->rawControlCount, false);
1428 Цикл — for (int i = 0; i < int(m->guiToRawMapping.size()); i++)
1430   Записывает в rawControlUsed[m->guiToRawMapping[i].outputIndex] значение true
1433 Объявляет — std::vector<int> controls;
1434 Цикл — for (int i = 0; i < m->rawControlCount; ++i)
1436   Если (!rawControlUsed[i])
1438     Вызывает controls.push_back(i)
1441 Возвращает controls
```

<a id="sym-488365"></a>

## RigLogic::ReduceToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1445 · function

```
void RigLogic::ReduceToGuiControls(const std::vector<int> & guiControls)
```

AST · строки 1445–1534

```
1447 Объявляет — std::vector<typename Private::GuiToRawInfo> guiToRawMapping;
1448 Объявляет — std::set<int> guiControlsToKeep(guiControls.begin(), guiControls.end());
1449 Перебор — for (const typename Private::GuiToRawInfo& guiToRawInfo : m->guiToRawMapping)
1451   Если (guiControlsToKeep.find(guiToRawInfo.inputIndex) != guiControlsToKeep.end())
1453     Вызывает guiToRawMapping.push_back(guiToRawInfo)
1456 Вызывает LOG_VERBOSE("reducing gui to raw control mapping from {} to {} mappings", m->guiToRawMapping.size(), guiToRawMapping.size())
1457 Записывает в m->guiToRawMapping значение std::move(guiToRawMapping)
1459 Записывает в m->guiControlUseCount значение std::vector<int>(m->guiControlCount, 0)
1460 Объявляет — std::vector<int> rawControlUseCount(m->rawControlCount, 0);
1462 Цикл — for (int i = 0; i < int(m->guiToRawMapping.size()); i++)
1464   Операция — m->guiControlUseCount[m->guiToRawMapping[i].inputIndex]++
1465   Операция — rawControlUseCount[m->guiToRawMapping[i].outputIndex]++
1469 Объявляет — std::vector<bool> psdsUsed(m->psdToRawMap.outerSize(), false);
1471 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1472 Объявляет — int unusedPsd = 0;
1473 Цикл — for (int k = 0; k < int(m->psdToRawMap.outerSize()); ++k)
1475   Объявляет — bool psdUsed = true;
1476   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, k); it; ++it)
1479     Если ((it.col() >= (int)rawControlUseCount.size()) || !rawControlUseCount[it.col()])
1481       Записывает в psdUsed значение false
1484   Если (psdUsed)
1486     Записывает в psdsUsed[k] значение true
1487     Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, k); it; ++it)
1489       Вызывает triplets.push_back(Eigen::Triplet<T>(k, int(it.col()), it.value()))
1492   Иначе
1494     Операция — unusedPsd++
1497 Объявляет — SparseMatrix<T> psdToRawMap(m->psdToRawMap.rows(), m->psdToRawMap.cols());
1498 Вызывает psdToRawMap.setFromTriplets(triplets.begin(), triplets.end())
1499 Вызывает LOG_VERBOSE("reduced psd matrix from {} to {} non-zero rows", psdToRawMap.rows(), int(psdToRawMap.rows()) - unusedPsd)
1500 Записывает в m->psdToRawMap значение std::move(psdToRawMap)
1505 Цикл — for (size_t lod = 0; lod < m->jointMatrixPerLOD.size(); ++lod)
1507   Если (m->jointMatrixPerLOD[lod].nonZeros() > 0)
1509     Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1510     Цикл — for (int row = 0; row < int(m->jointMatrixPerLOD[lod].rows()); ++row)
1512       Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->jointMatrixPerLOD[lod], row); it; ++it)
1514         Если (psdsUsed[it.col()])
1516           Вызывает triplets.push_back(Eigen::Triplet<T>(row, int(it.col()), it.value()))
1520     Объявляет — SparseMatrix<T> smat(m->jointMatrixPerLOD[lod].rows(), m->jointMatrixPerLOD[lod].cols());
1521     Вызывает smat.setFromTriplets(triplets.begin(), triplets.end())
1522     Вызывает LOG_VERBOSE("reduced number of nonzeros for lod{} joint matrix matrix from {} to {} entries", lod, m->jointMatrixPerLOD[lod].nonZeros(), smat.nonZeros())
1526     Записывает в m->jointMatrixPerLOD[lod] значение std::move(smat)
1532 Записывает в m->rbfLogic значение RBFLogic<T>()
1533 Записывает в m->twistSwingLogic значение TwistSwingLogic<T>()
```

<a id="sym-488366"></a>

## RigLogic::UnmappedJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1537 · function

```
std::vector<int> RigLogic::UnmappedJoints() const
```

AST · строки 1537–1560

```
1539 Объявляет — std::vector<bool> jointUsed(m->numJoints, false);
1540 Цикл — for (size_t lod = 0; lod < m->jointMatrixPerLOD.size(); ++lod)
1542   Цикл — for (int row = 0; row < int(m->jointMatrixPerLOD[lod].rows()); ++row)
1544     Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->jointMatrixPerLOD[lod], row); it; ++it)
1546       Записывает в jointUsed[row / (m->withJointScaling ? 9 : 6)] значение true
1551 Объявляет — std::vector<int> unmappedJoints;
1552 Цикл — for (int jointIndex = 0; jointIndex < (int)jointUsed.size(); ++jointIndex)
1554   Если (!jointUsed[jointIndex])
1556     Вызывает unmappedJoints.push_back(jointIndex)
1559 Возвращает unmappedJoints
```

<a id="sym-488367"></a>

## RigLogic::GuiControlIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1563 · function

```
int RigLogic::GuiControlIndex(const char * name) const
```

AST · строки 1563–1573

```
1565 Цикл — for (int i = 0; i < (int)NumGUIControls(); ++i)
1567   Если (GuiControlNames()[i] == name)
1569     Возвращает i
1572 Возвращает -1
```

<a id="sym-488368"></a>

## RigLogic::RawControlIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1576 · function

```
int RigLogic::RawControlIndex(const char * name) const
```

AST · строки 1576–1586

```
1578 Цикл — for (int i = 0; i < (int)NumRawControls(); ++i)
1580   Если (RawControlNames()[i] == name)
1582     Возвращает i
1585 Возвращает -1
```

<a id="sym-488369"></a>

## RigLogic::MirrorJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1589 · function

```
void RigLogic::MirrorJoints(const std::vector<int> & symmetricJointIndices)
```

AST · строки 1589–1642

```
1591 Объявляет — const int dofPerJoint = (m->withJointScaling ? 9 : 6);
1592 Объявляет — const std::vector<int> symmetricPsdIndices = GetSymmetricPsdIndices();
1594 Перебор — for (auto& smat : m->jointMatrixPerLOD)
1596   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1597   Цикл — for (int jointIndex = 0; jointIndex < m->numJoints; ++jointIndex)
1599     Объявляет — const int mirroredJointIndex = symmetricJointIndices[jointIndex];
1600     Цикл — for (int dof = 0; dof < dofPerJoint; ++dof)
1602       Если (dof == 0)
1605         Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, jointIndex * dofPerJoint + dof); it; ++it)
1607           Объявляет — const int symmetricIndex = symmetricPsdIndices[it.col()];
1608           Вызывает triplets.push_back(Eigen::Triplet<T>(mirroredJointIndex * dofPerJoint + dof, symmetricIndex, -it.value()))
1611       Иначе
1611         Если (dof == 4)
1614           Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, jointIndex * dofPerJoint + dof); it; ++it)
1616             Объявляет — const int symmetricIndex = symmetricPsdIndices[it.col()];
1617             Вызывает triplets.push_back(Eigen::Triplet<T>(mirroredJointIndex * dofPerJoint + dof, symmetricIndex, -it.value()))
1620         Иначе
1620           Если (dof == 5)
1623             Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, jointIndex * dofPerJoint + dof); it; ++it)
1625               Объявляет — const int symmetricIndex = symmetricPsdIndices[it.col()];
1626               Вызывает triplets.push_back(Eigen::Triplet<T>(mirroredJointIndex * dofPerJoint + dof, symmetricIndex, -it.value()))
1629           Иначе
1631             Цикл — for (typename SparseMatrix<T>::InnerIterator it(smat, jointIndex * dofPerJoint + dof); it; ++it)
1633               Объявляет — const int symmetricIndex = symmetricPsdIndices[it.col()];
1634               Вызывает triplets.push_back(Eigen::Triplet<T>(mirroredJointIndex * dofPerJoint + dof, symmetricIndex, it.value()))
1639   Вызывает smat.resize(m->numJoints * dofPerJoint, smat.cols())
1640   Вызывает smat.setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-488370"></a>

## RigLogic::GetSymmetricGuiControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1645 · function

```
std::vector<std::pair<int,T>> RigLogic::GetSymmetricGuiControlIndices() const
```

AST · строки 1645–1760

```
1647 Объявляет — const std::vector<int> symmetricRawControls = GetSymmetricRawControlIndices();
1648 Объявляет — const std::vector<std::vector<int>> usedRawControls = GetUsedRawControls();
1650 Объявляет — std::vector<std::pair<int, T>> symmetricIndicesAndMultipliers;
1651 Цикл — for (int i = 0; i < NumGUIControls(); ++i)
1653   Объявляет — const std::string name = GuiControlNames()[i];
1654   Объявляет — const std::vector<std::string> tokens = TITAN_NAMESPACE::Split(name, "_");
1655   Объявляет — std::vector<std::string> mirroredTokens;
1656   Перебор — for (const std::string& token : tokens)
1658     Если (token == "R")
1660       Вызывает mirroredTokens.push_back("L")
1662     Иначе
1662       Если (token == "r")
1664         Вызывает mirroredTokens.push_back("l")
1666       Иначе
1666         Если (token == "L")
1668           Вызывает mirroredTokens.push_back("R")
1670         Иначе
1670           Если (token == "l")
1672             Вызывает mirroredTokens.push_back("r")
1674           Иначе
1676             Вызывает mirroredTokens.push_back(token)
1679   Объявляет — std::string mirrorName;
1680   Цикл — for (size_t k = 0; k < mirroredTokens.size(); ++k)
1682     Если (k > 0)
1684       Вызывает mirrorName.append("_")
1686     Вызывает mirrorName.append(mirroredTokens[k])
1688   Если (mirrorName != name)
1690     Объявляет — const int mirrorIndex = TITAN_NAMESPACE::GetItemIndex<std::string>(GuiControlNames(), mirrorName);
1691     Если (mirrorIndex >= 0)
1693       Объявляет — T multiplier = T(1);
1694       Если ((name == "CTRL_L_eye.tx") || (name == "CTRL_R_eye.tx"))
1697         Записывает в multiplier значение T(-1)
1699       Вызывает symmetricIndicesAndMultipliers.push_back({ mirrorIndex, multiplier })
1702       Перебор — for (int rawControlIdx : usedRawControls[i])
1704         Если (symmetricRawControls[rawControlIdx] == rawControlIdx)
1706           Вызывает CARBON_CRITICAL("symmetric \"{}\" uses raw control \"{}\" that is not symmetric", name, RawControlNames()[rawControlIdx])
1710     Иначе
1712       Вызывает CARBON_CRITICAL("no symmetry for \"{}\" (searched \"{}\")", name, mirrorName)
1715   Иначе
1718     Объявляет — std::set<int> usedSymmetricRawControls;
1719     Объявляет — size_t count = 0;
1720     Перебор — for (int rawControlIdx : usedRawControls[i])
1722       Если (symmetricRawControls[rawControlIdx] != rawControlIdx)
1724         Операция — count++
1725         Вызывает usedSymmetricRawControls.insert(rawControlIdx)
1726         Вызывает usedSymmetricRawControls.insert(symmetricRawControls[rawControlIdx])
1729     Если (count > 0)
1731       Если (usedSymmetricRawControls.size() == count)
1733         Если ((m->guiControlRanges(0, i) < 0) && (m->guiControlRanges(1, i) > 0))
1736           Вызывает symmetricIndicesAndMultipliers.push_back({ i, T(-1) })
1738         Иначе
1740           Вызывает CARBON_CRITICAL("self-symmetric \"{}\" uses raw control \"{1}\" that is not self symmetric", name)
1743       Иначе
1745         Вызывает CARBON_CRITICAL("self-symmetric \"{}\" uses raw controls that are not self symmetric", name)
1748     Иначе
1750       Вызывает symmetricIndicesAndMultipliers.push_back({ i, T(1) })
1755 Если ((int)symmetricIndicesAndMultipliers.size() != NumGUIControls())
1757   Вызывает CARBON_CRITICAL("logical error")
1759 Возвращает symmetricIndicesAndMultipliers
```

<a id="sym-488371"></a>

## RigLogic::GetSymmetricRawControlIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1763 · function

```
std::vector<int> RigLogic::GetSymmetricRawControlIndices() const
```

AST · строки 1763–1815

```
1765 Объявляет — std::vector<int> symmetricIndices(NumRawControls(), -1);
1766 Цикл — for (int i = 0; i < NumRawControls(); ++i)
1768   Объявляет — const std::string name = RawControlNames()[i];
1769   Объявляет — const std::vector<std::pair<std::string, std::string>> suffixPairs = { { "L", "R" }, { "Left", "Right" }, { "LeftU", "RightU" }, { "LeftD", "RightD" }, { "LPh1", "RPh1" }, { "LPh2", "RPh2" }, { "LPh3", "RPh3" }, { "R", "L" }, { "RPh1", "LPh1" }, { "RPh2", "LPh2" }, { "RPh3", "LPh3" }, { "Right", "Left" }, { "RightU", "LeftU" }, { "RightD", "LeftD" }, // special handling for eye left/right { "LookLeftL", "LookRightR" }, { "LookRightR", "LookLeftL" }, { "LookLeftR", "LookRightL" }, { "LookRightL", "LookLeftR" } };
1790   Объявляет — int mirrorIndex = -1;
1791   Перебор — for (const auto& [suffix1, suffix2] : suffixPairs)
1793     Если (TITAN_NAMESPACE::StringEndsWith(name, suffix1))
1795       Объявляет — const std::string mirrorName = name.substr(0, name.size() - suffix1.size()) + suffix2;
1796       Записывает в mirrorIndex значение TITAN_NAMESPACE::GetItemIndex<std::string>(RawControlNames(), mirrorName)
1797       Если (mirrorIndex >= 0)
1799         Записывает в symmetricIndices[i] значение mirrorIndex
1802       Иначе
1804         Вызывает CARBON_CRITICAL("no symmetry for {} (searched {})", name, mirrorName)
1808   Если (mirrorIndex < 0)
1810     Записывает в symmetricIndices[i] значение (int)i
1814 Возвращает symmetricIndices
```

<a id="sym-488372"></a>

## RigLogic::GetUsedRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1818 · function

```
std::vector<std::vector<int>> RigLogic::GetUsedRawControls() const
```

AST · строки 1818–1831

```
1820 Объявляет — std::vector<std::set<int>> usedRawControls(NumGUIControls());
1821 Перебор — for (const auto& info : m->guiToRawMapping)
1823   Вызывает usedRawControls[info.inputIndex].insert(info.outputIndex)
1825 Объявляет — std::vector<std::vector<int>> usedRawControlsVec(NumGUIControls());
1826 Цикл — for (int i = 0; i < NumGUIControls(); ++i)
1828   Записывает в usedRawControlsVec[i] значение std::vector<int>(usedRawControls[i].begin(), usedRawControls[i].end())
1830 Возвращает usedRawControlsVec
```

<a id="sym-488373"></a>

## RigLogic::GetSymmetricPsdIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1834 · function

```
std::vector<int> RigLogic::GetSymmetricPsdIndices() const
```

AST · строки 1834–1893

```
1836 Если (m->psdDependsOnMLorRBF)
1838   Вызывает CARBON_CRITICAL("symmetric psd indices for psds that depend on ML or RBF controls has not been implemented yet")
1841 Объявляет — const std::vector<int> symmetricRawControls = GetSymmetricRawControlIndices();
1842 Если ((int)symmetricRawControls.size() != NumRawControls())
1844   Вызывает CARBON_CRITICAL("invalid size of vector")
1846 Объявляет — Eigen::Matrix<bool, -1, -1> psdToRawOccupancy = Eigen::Matrix<bool, -1, -1>::Constant(m->psdToRawMap.rows(), m->psdToRawMap.cols(), false);
1847 Объявляет — std::vector<int> symmetricPsdIndices(m->psdToRawMap.rows(), -1);
1848 Цикл — for (int r = 0; r < m->psdToRawMap.rows(); ++r)
1850   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, r); it; ++it)
1852     Записывает в psdToRawOccupancy(r, it.col()) значение true
1856 Цикл — for (int r = 0; r < psdToRawOccupancy.rows(); ++r)
1858   Объявляет — Eigen::RowVector<bool, -1> symmetricOccupancy = Eigen::RowVector<bool, -1>::Constant(psdToRawOccupancy.cols(), false);
1859   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->psdToRawMap, r); it; ++it)
1861     Записывает в symmetricOccupancy[symmetricRawControls[it.col()]] значение true
1863   Цикл — for (int k = 0; k < psdToRawOccupancy.rows(); ++k)
1865     Если (symmetricOccupancy == psdToRawOccupancy.row(k))
1867       Записывает в symmetricPsdIndices[r] значение k
1872 Цикл — for (int r = 0; r < psdToRawOccupancy.rows(); ++r)
1874   Если (symmetricPsdIndices[r] == r)
1878   Иначе
1878     Если (symmetricPsdIndices[r] < 0)
1880       Вызывает CARBON_CRITICAL("psd control {} is neither self-symmetric and does have a symmetric match", r)
1882     Иначе
1884       Если (symmetricPsdIndices[symmetricPsdIndices[r]] != r)
1886         Вызывает CARBON_CRITICAL("inconsistent symmetry for psd control {}", r)
1892 Возвращает symmetricPsdIndices
```

<a id="sym-488374"></a>

## RigLogic::GetJointGroupIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1896 · function

```
const std::vector<int> & RigLogic::GetJointGroupIndices() const
```

Границы Ctags · строки 1896–1899

```
1898 Возвращает m->jointGroupIndexPerJoint
```

<a id="sym-488375"></a>

## RigLogic::GetJointGroupJointIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1902 · function

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupJointIndices() const
```

Границы Ctags · строки 1902–1905

```
1904 Возвращает m->jointGroupJointIndices
```

<a id="sym-488376"></a>

## RigLogic::GetJointGroupInputIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1908 · function

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupInputIndices() const
```

Границы Ctags · строки 1908–1911

```
1910 Возвращает m->jointGroupInputIndices
```

<a id="sym-488377"></a>

## RigLogic::GetJointGroupOutputIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1914 · function

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupOutputIndices() const
```

Границы Ctags · строки 1914–1917

```
1916 Возвращает m->jointGroupOutputIndices
```

<a id="sym-488378"></a>

## RigLogic::GetJointGroupLODs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1920 · function

```
const std::vector<Eigen::VectorX<std::uint16_t>> & RigLogic::GetJointGroupLODs() const
```

Границы Ctags · строки 1920–1923

```
1922 Возвращает m->jointGroupOutputRowsPerLOD
```

<a id="sym-488379"></a>

## RigLogic::SaveJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1926 · function

```
void RigLogic::SaveJointDeltas(dna::Writer * writer) const
```

AST · строки 1926–2050

```
1928 Если (!writer)
1930   Завершает вызов без значения
1932 Если (!m->withJointScaling)
1934   Вызывает CARBON_CRITICAL("only rigs with joint scaling can be saved")
1937 Объявляет — const int entriesPerJoint = m->withJointScaling ? 9 : 6;
1938 Объявляет — auto GetItemIndex = [](const Eigen::VectorX<std::uint16_t>& vec, int item) { for (int i = 0; i < (int)vec.size(); ++i) { if ((int)vec[i] == item) { return i; } } return -1; };
1953 Объявляет — std::vector<std::vector<std::uint16_t>> jointGroupOutputIndices(m->jointGroupInputIndices.size());
1954 Объявляет — std::vector<std::set<std::uint16_t>> jointGroupOutputIndicesSets(m->jointGroupInputIndices.size());
1955 Объявляет — std::vector<std::vector<std::uint16_t>> jointGroupOutputRowsPerLOD(m->jointGroupInputIndices.size());
1956 Цикл — for (int lod = m->numLODs - 1; lod >= 0; --lod)
1958   Цикл — for (int jointIndexAndDof = 0; jointIndexAndDof < (int)m->jointMatrixPerLOD[lod].rows(); ++jointIndexAndDof)
1960     Если (m->jointMatrixPerLOD[lod].row(jointIndexAndDof).nonZeros() == 0)
1962       Переходит к следующей итерации — continue;
1965     Объявляет — const int jointIndex = jointIndexAndDof / entriesPerJoint;
1966     Объявляет — const int jointGroupIndex = m->jointGroupIndexPerJoint[jointIndex];
1967     Если (jointGroupIndex < 0)
1969       Вызывает CARBON_CRITICAL("joint {} is not part of any joint group", jointIndex)
1971     Объявляет — const std::uint16_t outputIndex = (std::uint16_t)(jointIndexAndDof * 9 / entriesPerJoint);
1972     Если (jointGroupOutputIndicesSets[jointGroupIndex].find(outputIndex) == jointGroupOutputIndicesSets[jointGroupIndex].end())
1974       Вызывает jointGroupOutputIndicesSets[jointGroupIndex].insert(outputIndex)
1975       Вызывает jointGroupOutputIndices[jointGroupIndex].push_back(outputIndex)
1978   Цикл — for (int jointGroupIndex = 0; jointGroupIndex < (int)m->jointGroupInputIndices.size(); ++jointGroupIndex)
1980     Вызывает jointGroupOutputRowsPerLOD[jointGroupIndex].push_back((std::uint16_t)jointGroupOutputIndices[jointGroupIndex].size())
1983 Цикл — for (int jointGroupIndex = 0; jointGroupIndex < (int)jointGroupOutputRowsPerLOD.size(); ++jointGroupIndex)
1985   Вызывает std::reverse(jointGroupOutputRowsPerLOD[jointGroupIndex].begin(), jointGroupOutputRowsPerLOD[jointGroupIndex].end())
1989 Объявляет — std::vector<Eigen::Matrix<float, -1, -1, Eigen::RowMajor>> jointGroupValueBlocks;
1990 Цикл — for (size_t i = 0; i < m->jointGroupInputIndices.size(); ++i)
1992   Объявляет — const int inputSize = (int)m->jointGroupInputIndices[i].size();
1993   Объявляет — const int outputSize = (int)jointGroupOutputIndices[i].size();
1994   Вызывает jointGroupValueBlocks.push_back(Eigen::Matrix<float, -1, -1, Eigen::RowMajor>::Zero(outputSize, inputSize))
1996 Цикл — for (int jointIndexAndDof = 0; jointIndexAndDof < (int)m->jointMatrixPerLOD[0].rows(); ++jointIndexAndDof)
1998   Если (m->jointMatrixPerLOD[0].row(jointIndexAndDof).nonZeros() == 0)
2000     Переходит к следующей итерации — continue;
2003   Объявляет — const int jointIndex = jointIndexAndDof / entriesPerJoint;
2004   Объявляет — const int dof = jointIndexAndDof % entriesPerJoint;
2005   Объявляет — const int jointGroupIndex = m->jointGroupIndexPerJoint[jointIndex];
2006   Если (jointGroupIndex < 0)
2008     Вызывает CARBON_CRITICAL("joint {} is not part of any joint group", jointIndex)
2010   Объявляет — const int tmpIdx = GetItemIndex(m->jointGroupJointIndices[jointGroupIndex], jointIndex);
2011   Если (tmpIdx < 0)
2013     Вызывает CARBON_CRITICAL("joint group {} does not contain joint {}", jointGroupIndex, jointIndex)
2015   Объявляет — const int blockOutputIndex = TITAN_NAMESPACE::GetItemIndex(jointGroupOutputIndices[jointGroupIndex], (std::uint16_t)jointIndexAndDof);
2016   Если (blockOutputIndex < 0)
2018     Вызывает CARBON_CRITICAL("joint group {} does not contain joint/dof {}/{}", jointGroupIndex, jointIndex, dof)
2020   Цикл — for (typename SparseMatrix<T>::InnerIterator it(m->jointMatrixPerLOD[0], jointIndexAndDof); it; ++it)
2022     Объявляет — const int blockInputIndex = GetItemIndex(m->jointGroupInputIndices[jointGroupIndex], (int)it.col());
2023     Если (blockInputIndex < 0)
2025       Вызывает CARBON_CRITICAL("joint group {} does not contain input index {}", jointGroupIndex, it.col())
2027     Объявляет — const T scaling = (dof >= 3 && dof < 6) ? rad2degreeScale<T>() : T(1);
2028     Объявляет — const float output = (float)(scaling * it.value());
2029     Записывает в jointGroupValueBlocks[jointGroupIndex](blockOutputIndex, blockInputIndex) значение output
2033 Вызывает writer->setJointRowCount((std::uint16_t)m->numJoints * 9)
2034 Вызывает writer->setJointColumnCount((std::uint16_t)m->jointMatrixPerLOD[0].cols())
2035 Вызывает writer->clearJointGroups()
2036 Цикл — for (std::uint16_t jointGroupIndex = 0; jointGroupIndex < (std::uint16_t)jointGroupValueBlocks.size(); ++jointGroupIndex)
2038   Вызывает writer->setJointGroupJointIndices(jointGroupIndex, m->jointGroupJointIndices[jointGroupIndex].data(), (std::uint16_t)m->jointGroupJointIndices[jointGroupIndex].size())
2040   Вызывает writer->setJointGroupLODs(jointGroupIndex, jointGroupOutputRowsPerLOD[jointGroupIndex].data(), (std::uint16_t)jointGroupOutputRowsPerLOD[jointGroupIndex].size())
2043   Вызывает writer->setJointGroupInputIndices(jointGroupIndex, m->jointGroupInputIndices[jointGroupIndex].data(), (std::uint16_t)m->jointGroupInputIndices[jointGroupIndex].size())
2045   Вызывает writer->setJointGroupOutputIndices(jointGroupIndex, jointGroupOutputIndices[jointGroupIndex].data(), (std::uint16_t)jointGroupOutputIndices[jointGroupIndex].size())
2047   Вызывает writer->setJointGroupValues(jointGroupIndex, jointGroupValueBlocks[jointGroupIndex].data(), (std::uint16_t)jointGroupValueBlocks[jointGroupIndex].size())
```

<a id="sym-488380"></a>

## RigLogic::SaveJointDeltas::__anonaf5f723a0502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogic.cpp, строка 1939 · function

```
RigLogic::SaveJointDeltas::__anonaf5f723a0502(const Eigen::VectorX<std::uint16_t>& vec, int item)
```

Лямбда AST · строки 1939–1948

```
1938 Захват лямбды — []
1940 Цикл — for (int i = 0; i < (int)vec.size(); ++i)
1942   Если ((int)vec[i] == item)
1944     Возвращает i
1947 Возвращает -1
```

<a id="sym-488381"></a>

## RigLogicDNAResource::RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 25 · function

```
RigLogicDNAResource::RigLogicDNAResource()
```

AST · строки 25–26

```
25 Инициализирует — : m(new Private)
26 Пустое тело функции.
```

<a id="sym-488382"></a>

## RigLogicDNAResource::~RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 28 · prototype

```
RigLogicDNAResource::~RigLogicDNAResource()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488383"></a>

## RigLogicDNAResource::RigLogicDNAResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 29 · prototype

```
RigLogicDNAResource::RigLogicDNAResource(RigLogicDNAResource &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488384"></a>

## RigLogicDNAResource::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 30 · prototype

```
RigLogicDNAResource & RigLogicDNAResource::operator =(RigLogicDNAResource &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488385"></a>

## RigLogicDNAResource::LoadDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 32 · function

```
std::shared_ptr<const RigLogicDNAResource> RigLogicDNAResource::LoadDNA(const std::string & dnaFile,bool retain)
```

AST · строки 32–70

```
34 Объявляет — std::u8string u8str(dnaFile.begin(), dnaFile.end());
35 Объявляет — auto dnaFileUtf8 = std::filesystem::path(u8str);
37 Если (!std::filesystem::exists(dnaFileUtf8))
39   Вызывает CARBON_CRITICAL("dna file \"{}\" does not exist", dnaFileUtf8)
42 Объявляет — static std::mutex mutex;
43 Объявляет — std::lock_guard<std::mutex> lock(mutex);
45 Объявляет — static std::map<std::string, std::shared_ptr<const RigLogicDNAResource>> allStreams;
47 Объявляет — auto it = allStreams.find(dnaFile);
48 Если (it != allStreams.end())
50   Возвращает it->second
52 Иначе
54   Объявляет — pma::ScopedPtr<dna::FileStream> stream = pma::makeScoped<dna::FileStream>(dnaFile.c_str(), dna::FileStream::AccessMode::Read, dna::FileStream::OpenMode::Binary);
56   Объявляет — pma::ScopedPtr<dna::BinaryStreamReader> reader = pma::makeScoped<dna::BinaryStreamReader>(stream.get(), dna::DataLayer::All);
57   Вызывает reader->read()
59   Объявляет — PolyAllocator<RigLogicDNAResource> polyAllocatorRigLogicDNA{ MEM_RESOURCE };
60   Объявляет — std::shared_ptr<RigLogicDNAResource> newStream = std::allocate_shared<RigLogicDNAResource>(polyAllocatorRigLogicDNA);
61   Записывает в newStream->m->stream значение std::move(reader)
63   Если (retain)
65     Записывает в allStreams[dnaFile] значение newStream
68   Возвращает newStream
```

<a id="sym-488386"></a>

## RigLogicDNAResource::Stream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicDNAResource.cpp, строка 72 · function

```
dna::Reader * RigLogicDNAResource::Stream() const
```

Возвращает результат m->stream.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает m->stream.get()
```

<a id="sym-488387"></a>

## RigLogicSolveControls::RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 58 · function

```
RigLogicSolveControls::RigLogicSolveControls()
```

AST · строки 58–59

```
58 Инициализирует — : m(new Private)
59 Пустое тело функции.
```

<a id="sym-488388"></a>

## RigLogicSolveControls::~RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 61 · prototype

```
RigLogicSolveControls::~RigLogicSolveControls()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488389"></a>

## RigLogicSolveControls::RigLogicSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 62 · prototype

```
RigLogicSolveControls::RigLogicSolveControls(RigLogicSolveControls &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488390"></a>

## RigLogicSolveControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 63 · prototype

```
RigLogicSolveControls<T> & RigLogicSolveControls::operator =(RigLogicSolveControls &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488391"></a>

## RigLogicSolveControls::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 66 · function

```
bool RigLogicSolveControls::Init(const RigLogic<T> & rigLogicReference,const JsonElement & rigLogicSolveControlJson)
```

AST · строки 66–328

```
68 Если (!rigLogicSolveControlJson.IsObject())
70   Вызывает CARBON_CRITICAL("json does not describe solve controls")
72 Записывает в m->guiControlCount значение rigLogicReference.NumGUIControls()
73 Объявляет — const std::vector<std::string>& guiControlNames = rigLogicReference.GuiControlNames();
75 Записывает в m->name значение rigLogicSolveControlJson["Name"].String()
76 Объявляет — const JsonElement& solveControlJson = rigLogicSolveControlJson["Controls"];
78 Объявляет — const int solveControlCount = int(solveControlJson.Size());
79 Операция — struct Segment { int guiControlIndex; T from_input; T to_input; T from_output; T to_output; }
87 Объявляет — std::map<std::string, std::vector<Segment>> solveControlSegments;
88 Объявляет — std::vector<std::string> solveControNameVector;
89 Объявляет — std::vector<T> regularizationScaling;
90 Объявляет — int numSolveToGuiAssignments = 0;
91 Если (solveControlJson.IsArray())
93   Перебор — for (const auto& entry : solveControlJson.Array())
95     Если (entry.IsString())
97       Объявляет — const std::string solveControlName = entry.String();
98       Если (solveControlSegments.find(solveControlName) != solveControlSegments.end())
100         Вызывает CARBON_CRITICAL("control with name {} already defined", solveControlName)
102       Вызывает solveControNameVector.push_back(solveControlName)
103       Вызывает regularizationScaling.push_back(T(1))
104       Объявляет — const std::string guiControlName = solveControlName;
105       Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), guiControlName);
106       Если (it == guiControlNames.end())
108         Вызывает CARBON_CRITICAL("no gui control {}", guiControlName)
110       Объявляет — const int guiControlIndex = int(std::distance(guiControlNames.begin(), it));
111       Объявляет — T from_input = rigLogicReference.GuiControlRanges()(0, guiControlIndex);
112       Объявляет — T to_input = rigLogicReference.GuiControlRanges()(1, guiControlIndex);
113       Если (from_input > to_input)
115         Вызывает std::swap(from_input, to_input)
117       Вызывает solveControlSegments[guiControlName].push_back(Segment{ guiControlIndex, from_input, to_input, from_input, to_input })
118       Операция — numSolveToGuiAssignments++
120     Иначе
120       Если (entry.IsObject())
122         Объявляет — const std::string solveControlName = entry["Name"].String();
123         Если (solveControlSegments.find(solveControlName) != solveControlSegments.end())
125           Вызывает CARBON_CRITICAL("control with name {} already defined", solveControlName)
127         Вызывает solveControNameVector.push_back(solveControlName)
128         Если (entry.Contains("Regularization"))
130           Вызывает regularizationScaling.push_back(entry["Regularization"].Get<T>())
132         Иначе
134           Вызывает regularizationScaling.push_back(T(1))
136         Если (entry.Contains("Map"))
138           Перебор — for (const auto& [guiControlName, mapping] : entry["Map"].Map())
140             Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), guiControlName);
141             Если (it == guiControlNames.end())
143               Вызывает CARBON_CRITICAL("no gui control {}", guiControlName)
146             Объявляет — const int guiControlIndex = int(std::distance(guiControlNames.begin(), it));
147             Объявляет — auto [from_input, from_output] = mapping["from"].template Get<std::pair<T, T>>();
148             Объявляет — auto [to_input, to_output] = mapping["to"].template Get<std::pair<T, T>>();
149             Если (from_input > to_input)
151               Вызывает std::swap(from_input, to_input)
152               Вызывает std::swap(from_output, to_output)
154             Вызывает solveControlSegments[solveControlName].push_back(Segment{ guiControlIndex, from_input, to_input, from_output, to_output })
155             Операция — numSolveToGuiAssignments++
158         Иначе
160           Объявляет — const std::string guiControlName = solveControlName;
161           Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), guiControlName);
162           Если (it == guiControlNames.end())
164             Вызывает CARBON_CRITICAL("no gui control {}", guiControlName)
166           Объявляет — const int guiControlIndex = int(std::distance(guiControlNames.begin(), it));
167           Объявляет — T from_input = rigLogicReference.GuiControlRanges()(0, guiControlIndex);
168           Объявляет — T to_input = rigLogicReference.GuiControlRanges()(1, guiControlIndex);
169           Если (from_input > to_input)
171             Вызывает std::swap(from_input, to_input)
173           Вызывает solveControlSegments[guiControlName].push_back(Segment{ guiControlIndex, from_input, to_input, from_input, to_input })
174           Операция — numSolveToGuiAssignments++
177       Иначе
179         Вызывает CARBON_CRITICAL("mapping needs to be a string or a dictionary")
183 Иначе
183   Если (solveControlJson.IsObject())
185     Перебор — for (const auto& [solveControlName, guiControlMappings] : solveControlJson.Map())
187       Если (solveControlSegments.find(solveControlName) != solveControlSegments.end())
189         Вызывает CARBON_CRITICAL("control with name {} already defined", solveControlName)
191       Вызывает solveControNameVector.push_back(solveControlName)
192       Вызывает regularizationScaling.push_back(T(1))
193       Если (guiControlMappings.IsString())
195         Объявляет — const std::string guiControlName = guiControlMappings.String();
196         Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), guiControlName);
197         Если (it == guiControlNames.end())
199           Вызывает CARBON_CRITICAL("no gui control {}", guiControlName)
201         Объявляет — const int guiControlIndex = int(std::distance(guiControlNames.begin(), it));
202         Объявляет — T from_input = rigLogicReference.GuiControlRanges()(0, guiControlIndex);
203         Объявляет — T to_input = rigLogicReference.GuiControlRanges()(1, guiControlIndex);
204         Если (from_input > to_input)
206           Вызывает std::swap(from_input, to_input)
208         Вызывает solveControlSegments[solveControlName].push_back(Segment{ guiControlIndex, from_input, to_input, from_input, to_input })
209         Операция — numSolveToGuiAssignments++
211       Иначе
211         Если (guiControlMappings.IsObject())
213           Перебор — for (const auto& [guiControlName, mapping] : guiControlMappings.Map())
215             Объявляет — auto it = std::find(guiControlNames.begin(), guiControlNames.end(), guiControlName);
216             Если (it == guiControlNames.end())
218               Вызывает CARBON_CRITICAL("no gui control {}", guiControlName)
221             Объявляет — const int guiControlIndex = int(std::distance(guiControlNames.begin(), it));
222             Объявляет — auto [from_input, from_output] = mapping["from"].template Get<std::pair<T, T>>();
223             Объявляет — auto [to_input, to_output] = mapping["to"].template Get<std::pair<T, T>>();
224             Если (from_input > to_input)
226               Вызывает std::swap(from_input, to_input)
227               Вызывает std::swap(from_output, to_output)
229             Вызывает solveControlSegments[solveControlName].push_back(Segment{ guiControlIndex, from_input, to_input, from_output, to_output })
230             Операция — numSolveToGuiAssignments++
233         Иначе
235           Вызывает CARBON_CRITICAL("mapping needs to be a string or a dictionary")
239   Иначе
241     Вызывает CARBON_CRITICAL("invalid solve control mapping")
245 Записывает в m->solveControlCount значение solveControlCount
246 Записывает в m->solveControlNames значение solveControNameVector
247 Записывает в m->solveControlRegularizationScaling значение Eigen::Map<const Eigen::VectorX<T>>(regularizationScaling.data(), (int)regularizationScaling.size())
249 Записывает в m->solveControlRanges значение Eigen::Matrix<T, 2, -1>(2, solveControlCount)
250 Вызывает m->solveControlRanges.row(0).setConstant(1e6f)
251 Вызывает m->solveControlRanges.row(1).setConstant(-1e6f)
252 Записывает в m->guiControlMappingRanges значение rigLogicReference.GuiControlRanges()
253 Вызывает m->guiControlMappingRanges.row(0).setConstant(1e6f)
254 Вызывает m->guiControlMappingRanges.row(1).setConstant(-1e6f)
256 Вызывает m->solveToGuiControlMapping.resize(2, numSolveToGuiAssignments)
257 Вызывает m->solveToGuiControlValues.resize(6, numSolveToGuiAssignments)
259 Объявляет — int segmentIndex = 0;
260 Перебор — for (const auto& [controlName, segments] : solveControlSegments)
262   Объявляет — const int controlIndex = static_cast<int>(std::distance(solveControNameVector.begin(), std::find(solveControNameVector.begin(), solveControNameVector.end(), controlName)));
265   Перебор — for (const auto& segment : segments)
267     Записывает в m->solveControlRanges(0, controlIndex) значение std::min(m->solveControlRanges(0, controlIndex), segment.from_input)
268     Записывает в m->solveControlRanges(1, controlIndex) значение std::max(m->solveControlRanges(1, controlIndex), segment.to_input)
269     Записывает в m->guiControlMappingRanges(0, segment.guiControlIndex) значение std::min(m->guiControlMappingRanges(0, segment.guiControlIndex), segment.from_output)
270     Записывает в m->guiControlMappingRanges(0, segment.guiControlIndex) значение std::min(m->guiControlMappingRanges(0, segment.guiControlIndex), segment.to_output)
271     Записывает в m->guiControlMappingRanges(1, segment.guiControlIndex) значение std::max(m->guiControlMappingRanges(1, segment.guiControlIndex), segment.from_output)
272     Записывает в m->guiControlMappingRanges(1, segment.guiControlIndex) значение std::max(m->guiControlMappingRanges(1, segment.guiControlIndex), segment.to_output)
273     Записывает в m->solveToGuiControlMapping(0, segmentIndex) значение controlIndex
274     Записывает в m->solveToGuiControlMapping(1, segmentIndex) значение segment.guiControlIndex
275     Записывает в m->solveToGuiControlValues(0, segmentIndex) значение segment.from_input
276     Записывает в m->solveToGuiControlValues(1, segmentIndex) значение segment.to_input
277     Объявляет — const T slope = (segment.to_output - segment.from_output) / (segment.to_input - segment.from_input);
278     Объявляет — const T cut = segment.from_output - slope * segment.from_input;
279     Записывает в m->solveToGuiControlValues(2, segmentIndex) значение slope
280     Записывает в m->solveToGuiControlValues(3, segmentIndex) значение cut
281     Записывает в m->solveToGuiControlValues(4, segmentIndex) значение segment.from_output
282     Записывает в m->solveToGuiControlValues(5, segmentIndex) значение segment.to_output
284     Операция — segmentIndex++
288 Объявляет — std::set<int> usedGuiControls;
291 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.cols()); i++)
293   Вызывает usedGuiControls.emplace(m->solveToGuiControlMapping(1, i))
297 Если (rigLogicSolveControlJson.Contains("Procedural Controls"))
299   Объявляет — const auto& proceduralControlsJson = rigLogicSolveControlJson["Procedural Controls"];
300   Записывает в m->jawOpen значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_C_jaw.ty")))
301   Если (proceduralControlsJson.Contains("CTRL_L_jaw_ChinRaiseU.ty"))
303     Записывает в m->L_chinRaiseD значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_L_jaw_ChinRaiseD.ty")))
305     Записывает в m->L_chinRaiseU значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_L_jaw_ChinRaiseU.ty")))
307     Записывает в m->L_upperLipRaise значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_L_mouth_upperLipRaise.ty")))
310     Вызывает usedGuiControls.emplace(m->L_chinRaiseU)
312   Если (proceduralControlsJson.Contains("CTRL_R_jaw_ChinRaiseU.ty"))
314     Записывает в m->R_chinRaiseD значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_R_jaw_ChinRaiseD.ty")))
316     Записывает в m->R_chinRaiseU значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_R_jaw_ChinRaiseU.ty")))
318     Записывает в m->R_upperLipRaise значение static_cast<int>(std::distance(guiControlNames.begin(), std::find(guiControlNames.begin(), guiControlNames.end(), "CTRL_R_mouth_upperLipRaise.ty")))
321     Вызывает usedGuiControls.emplace(m->R_chinRaiseU)
325 Записывает в m->usedGuiControls значение std::vector<int>(usedGuiControls.begin(), usedGuiControls.end())
327 Возвращает true
```

<a id="sym-488392"></a>

## RigLogicSolveControls::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 331 · function

```
const std::string & RigLogicSolveControls::Name() const
```

Границы Ctags · строки 331–334

```
333 Возвращает m->name
```

<a id="sym-488393"></a>

## RigLogicSolveControls::NumSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 337 · function

```
int RigLogicSolveControls::NumSolveControls() const
```

AST · строки 337–340

```
339 Возвращает m->solveControlCount
```

<a id="sym-488394"></a>

## RigLogicSolveControls::SolveControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 343 · function

```
const std::vector<std::string> & RigLogicSolveControls::SolveControlNames() const
```

Границы Ctags · строки 343–346

```
345 Возвращает m->solveControlNames
```

<a id="sym-488395"></a>

## RigLogicSolveControls::SolveControlRanges

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 349 · function

```
const Eigen::Matrix<T,2,-1> & RigLogicSolveControls::SolveControlRanges() const
```

Границы Ctags · строки 349–352

```
351 Возвращает m->solveControlRanges
```

<a id="sym-488396"></a>

## RigLogicSolveControls::EvaluateGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 355 · function

```
DiffData<T> RigLogicSolveControls::EvaluateGuiControls(const DiffData<T> & solveControls) const
```

AST · строки 355–458

```
357 Если (solveControls.Size() != m->solveControlCount)
359   Вызывает CARBON_CRITICAL("solveControl control count incorrect")
362 Объявляет — Eigen::VectorX<T> output = Eigen::VectorX<T>::Zero(m->guiControlCount);
365 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.cols()); i++)
367   Объявляет — const int inputIndex = m->solveToGuiControlMapping(0, i);
368   Объявляет — const int outputIndex = m->solveToGuiControlMapping(1, i);
369   Объявляет — const T from = m->solveToGuiControlValues(0, i);
370   Объявляет — const T to = m->solveToGuiControlValues(1, i);
371   Объявляет — const T slope = m->solveToGuiControlValues(2, i);
372   Объявляет — const T cut = m->solveToGuiControlValues(3, i);
373   Объявляет — const T value = solveControls.Value()[inputIndex];
374   Объявляет — const bool belowRange = (value <= from);
375   Объявляет — const bool aboveRange = (value >= to);
376   Если ((from <= value) && (value < to))
378     Обновляет output[outputIndex] операцией += с slope * value + cut
380   Иначе
380     Если (belowRange)
382       Обновляет output[outputIndex] операцией += с slope * from + cut
384     Иначе
384       Если (aboveRange)
386         Обновляет output[outputIndex] операцией += с slope * to + cut
390 Объявляет — JacobianConstPtr<T> Jacobian;
392 Если (solveControls.HasJacobian())
394   Объявляет — SparseMatrix<T> localJacobian(m->guiControlCount, solveControls.Size());
395   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
396   Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.cols()); i++)
398     Объявляет — const int inputIndex = m->solveToGuiControlMapping(0, i);
399     Объявляет — const int outputIndex = m->solveToGuiControlMapping(1, i);
400     Объявляет — const T rangeStart = m->solveControlRanges(0, inputIndex);
401     Объявляет — const T rangeEnd = m->solveControlRanges(1, inputIndex);
402     Объявляет — const T from = m->solveToGuiControlValues(0, i);
403     Объявляет — const T to = m->solveToGuiControlValues(1, i);
404     Объявляет — const T slope = m->solveToGuiControlValues(2, i);
405     Объявляет — const T value = solveControls.Value()[inputIndex];
406     Объявляет — const bool belowRange = (from == rangeStart && value < from);
407     Объявляет — const bool aboveRange = (to == rangeEnd && value >= to);
408     Если (((from <= value) && (value < to)) || belowRange || aboveRange)
410       Если (slope != 0)
413         Вызывает triplets.push_back(Eigen::Triplet<T>(outputIndex, inputIndex, slope))
417   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
418   Записывает в Jacobian значение solveControls.Jacobian().Premultiply(localJacobian)
422 Объявляет — std::vector<DiffScalar<T>> proceduralResults;
423 Объявляет — const int numOutputs = int(output.size());
424 Объявляет — SparseMatrix<T> ident = Eigen::Matrix<T, -1, -1>::Identity(numOutputs, numOutputs).sparseView();
425 Объявляет — SparseMatrix<T> proceduralTransform = ident;
426 Объявляет — bool proceduralOutput = false;
427 Если ((m->L_chinRaiseU >= 0) && (m->jawOpen >= 0) && (m->L_chinRaiseD >= 0) && (m->L_upperLipRaise >= 0))
429   Объявляет — DiffScalar<T> jawOpenValue(output[m->jawOpen], ident.row(m->jawOpen));
430   Объявляет — DiffScalar<T> L_chinRaiseDValue(output[m->L_chinRaiseD], ident.row(m->L_chinRaiseD));
431   Объявляет — DiffScalar<T> L_upperLipRaiseValue(output[m->L_upperLipRaise], ident.row(m->L_upperLipRaise));
432   Объявляет — DiffScalar<T> L_chinRaiseUValue = max<T>(0, L_chinRaiseDValue * clamp<T>(T(3.33) * (T(0.3) - jawOpenValue), T(0), T(1)) - L_upperLipRaiseValue);
433   Записывает в output[m->L_chinRaiseU] значение L_chinRaiseUValue.Value()
434   Записывает в proceduralTransform.row(m->L_chinRaiseU) значение L_chinRaiseUValue.Jacobian()
435   Записывает в proceduralOutput значение true
438 Если ((m->R_chinRaiseU >= 0) && (m->jawOpen >= 0) && (m->R_chinRaiseD >= 0) && (m->R_upperLipRaise >= 0))
440   Объявляет — DiffScalar<T> jawOpenValue(output[m->jawOpen], ident.row(m->jawOpen));
441   Объявляет — DiffScalar<T> R_chinRaiseDValue(output[m->R_chinRaiseD], ident.row(m->R_chinRaiseD));
442   Объявляет — DiffScalar<T> R_upperLipRaiseValue(output[m->R_upperLipRaise], ident.row(m->R_upperLipRaise));
443   Объявляет — DiffScalar<T> R_chinRaiseUValue = max<T>(0, R_chinRaiseDValue * clamp<T>(T(3.33) * (T(0.3) - jawOpenValue), T(0), T(1)) - R_upperLipRaiseValue);
444   Записывает в output[m->R_chinRaiseU] значение R_chinRaiseUValue.Value()
445   Записывает в proceduralTransform.row(m->R_chinRaiseU) значение R_chinRaiseUValue.Jacobian()
446   Записывает в proceduralOutput значение true
449 Если (proceduralOutput)
451   Если (Jacobian)
453     Записывает в Jacobian значение Jacobian->Premultiply(proceduralTransform)
457 Возвращает DiffData<T>(std::move(output), Jacobian)
```

<a id="sym-488397"></a>

## RigLogicSolveControls::SolveControlsFromGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 461 · function

```
Eigen::VectorX<T> RigLogicSolveControls::SolveControlsFromGuiControls(const Eigen::VectorX<T> & guiControls,std::vector<int> & inconsistentSolveControls) const
```

AST · строки 461–524

```
464 Объявляет — Eigen::Matrix<T, 2, -1> solveValuesInterval = m->solveControlRanges;
465 Вызывает inconsistentSolveControls.clear()
468 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.cols()); i++)
470   Объявляет — const int inputIndex = m->solveToGuiControlMapping(0, i);
471   Объявляет — const int outputIndex = m->solveToGuiControlMapping(1, i);
472   Объявляет — const T from = m->solveToGuiControlValues(0, i);
473   Объявляет — const T to = m->solveToGuiControlValues(1, i);
474   Объявляет — const T slope = m->solveToGuiControlValues(2, i);
475   Объявляет — const T cut = m->solveToGuiControlValues(3, i);
476   Объявляет — const T outputValue = std::clamp<T>(guiControls[outputIndex], m->guiControlMappingRanges(0, outputIndex), m->guiControlMappingRanges(1, outputIndex));
477   Объявляет — const T outputValueFrom = m->solveToGuiControlValues(4, i);
478   Объявляет — const T outputValueTo = m->solveToGuiControlValues(5, i);
479   Объявляет — const T outputValueMin = std::min<T>(outputValueFrom, outputValueTo);
480   Объявляет — const T outputValueMax = std::max<T>(outputValueFrom, outputValueTo);
481   Объявляет — bool hasInconsistency = false;
482   Если (slope != 0)
484     Если ((outputValueMin < outputValue) && (outputValue < outputValueMax))
486       Объявляет — const T inputValue = (outputValue - cut) / slope;
487       Если ((inputValue < (solveValuesInterval(0, inputIndex) - 1e-4)) || (inputValue > (solveValuesInterval(1, inputIndex) + 1e-4)))
489         Записывает в hasInconsistency значение true
490         Вызывает LOG_INFO("map {} to {}, but current valid interval is {}/{}", m->solveControlNames[inputIndex], inputValue, solveValuesInterval(0, inputIndex), solveValuesInterval(1, inputIndex))
493       Записывает в solveValuesInterval(0, inputIndex) значение inputValue
494       Записывает в solveValuesInterval(1, inputIndex) значение inputValue
496     Иначе
496       Если (outputValueFrom == outputValue)
498         Если (from < solveValuesInterval(0, inputIndex))
500           Записывает в hasInconsistency значение true
501           Вызывает LOG_INFO("limit {} to have max {}, but current valid interval is {}/{}", m->solveControlNames[inputIndex], from, solveValuesInterval(0, inputIndex), solveValuesInterval(1, inputIndex))
504         Записывает в solveValuesInterval(1, inputIndex) значение std::min<T>(from, solveValuesInterval(1, inputIndex))
506       Иначе
506         Если (outputValueTo == outputValue)
508           Если (to > solveValuesInterval(1, inputIndex))
510             Записывает в hasInconsistency значение true
511             Вызывает LOG_INFO("limit {} to have min {}, but current valid interval is {}/{}", m->solveControlNames[inputIndex], to, solveValuesInterval(0, inputIndex), solveValuesInterval(1, inputIndex))
514           Записывает в solveValuesInterval(0, inputIndex) значение std::max<T>(to, solveValuesInterval(0, inputIndex))
517   Если (hasInconsistency)
519     Вызывает inconsistentSolveControls.push_back(inputIndex)
523 Возвращает solveValuesInterval.colwise().mean()
```

<a id="sym-488398"></a>

## RigLogicSolveControls::UsedGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 527 · function

```
const std::vector<int> & RigLogicSolveControls::UsedGuiControls() const
```

Границы Ctags · строки 527–530

```
529 Возвращает m->usedGuiControls
```

<a id="sym-488399"></a>

## RigLogicSolveControls::UsedGuiControlsPerSolveControl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 533 · function

```
std::vector<std::vector<int>> RigLogicSolveControls::UsedGuiControlsPerSolveControl() const
```

AST · строки 533–543

```
535 Объявляет — std::vector<std::vector<int>> usedControls(NumSolveControls());
536 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.cols()); i++)
538   Объявляет — const int inputIndex = m->solveToGuiControlMapping(0, i);
539   Объявляет — const int outputIndex = m->solveToGuiControlMapping(1, i);
540   Вызывает usedControls[inputIndex].push_back(outputIndex)
542 Возвращает usedControls
```

<a id="sym-488400"></a>

## RigLogicSolveControls::SolveControlRegularizationScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigLogicSolveControls.cpp, строка 546 · function

```
const Eigen::VectorX<T> & RigLogicSolveControls::SolveControlRegularizationScaling() const
```

Границы Ctags · строки 546–549

```
548 Возвращает m->solveControlRegularizationScaling
```

<a id="sym-488401"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 6 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rigutils) const
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-488402"></a>

## JointNameToIndexMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 33 · function

```
std::map<std::string,int> JointNameToIndexMap(const dna::Reader * reader)
```

AST · строки 33–39

```
35 Объявляет — RigGeometry<float> rigGeometry;
36 Вызывает rigGeometry.Init(reader)
38 Возвращает JointNameToIndexMap(rigGeometry)
```

<a id="sym-488403"></a>

## JointNameToIndexMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 42 · function

```
std::map<std::string,int> JointNameToIndexMap(const RigGeometry<T> & rigGeometry)
```

AST · строки 42–54

```
44 Объявляет — std::map<std::string, int> jointNameToIndex;
46 Объявляет — const JointRig2<T>& jointRig = rigGeometry.GetJointRig();
48 Перебор — for (const std::string& jointName : jointRig.GetJointNames())
50   Записывает в jointNameToIndex[jointName] значение jointRig.GetJointIndex(jointName)
53 Возвращает jointNameToIndex
```

<a id="sym-488404"></a>

## JointNameToIndexMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 56 · prototype

```
std::map JointNameToIndexMap(const RigGeometry<float> & rigGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488405"></a>

## JointNameToIndexMap

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 57 · prototype

```
std::map JointNameToIndexMap(const RigGeometry<double> & rigGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488406"></a>

## GetJointsWithVariableSkinning

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 59 · function

```
std::vector<int> GetJointsWithVariableSkinning(const dna::Reader * reader,const std::string & regionName)
```

AST · строки 59–87

```
61 Объявляет — RigGeometry<float> rigGeo;
62 Вызывает rigGeo.Init(reader)
64 Объявляет — std::vector<std::string> jointNames;
65 Если (regionName == "eye_L")
67   Записывает в jointNames значение jointsWithVarSkinLeft
69 Иначе
69   Если (regionName == "eye_R")
71     Записывает в jointNames значение jointsWithVarSkinRight
73   Иначе
75     Вызывает CARBON_CRITICAL("GetJointsWithVariableSkinning failed: supported region names are eye_L and eye_R.")
78 Объявляет — auto jointNameToIndexMap = JointNameToIndexMap(rigGeo);
80 Объявляет — std::vector<int> output;
81 Цикл — for (int i = 0; i < (int)jointNames.size(); ++i)
83   Вызывает output.push_back(jointNameToIndexMap.at(jointNames[i]))
86 Возвращает output
```

<a id="sym-488407"></a>

## JointWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 90 · function

```
std::vector<Affine<T,3,3>> JointWorldTransforms(const RigGeometry<T> & rigGeometry)
```

AST · строки 90–102

```
92 Объявляет — const std::uint16_t numJoints = std::uint16_t(rigGeometry.GetJointRig().NumJoints());
94 Объявляет — std::vector<Affine<T, 3, 3>> jointsTransformMatrices(numJoints);
95 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
97   Объявляет — Affine<T, 3, 3> jointWorldTransform(rigGeometry.GetBindMatrix(jointIndex));
98   Записывает в jointsTransformMatrices[jointIndex] значение jointWorldTransform
101 Возвращает jointsTransformMatrices
```

<a id="sym-488408"></a>

## JointWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 104 · prototype

```
std::vector JointWorldTransforms(const RigGeometry<float> & rigGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488409"></a>

## JointWorldTransforms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 105 · prototype

```
std::vector JointWorldTransforms(const RigGeometry<double> & rigGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488410"></a>

## CalculateLocalJointRotationAndTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 109 · function

```
std::pair<Eigen::Matrix<T,3,-1>,Eigen::Matrix<T,3,-1>> CalculateLocalJointRotationAndTranslation(const RigGeometry<T> & rigGeometry,const std::vector<Affine<T,3,3>> & worldTransforms)
```

AST · строки 109–138

```
112 Объявляет — const JointRig2<T>& jointRig = rigGeometry.GetJointRig();
113 Объявляет — const std::uint16_t numJoints = std::uint16_t(jointRig.NumJoints());
115 Объявляет — Eigen::Matrix<T, 3, -1> jointTranslations(3, numJoints);
116 Объявляет — Eigen::Matrix<T, 3, -1> jointRotations(3, numJoints);
117 Цикл — for (std::uint16_t jointIndex = 0; jointIndex < numJoints; jointIndex++)
119   Объявляет — Affine<T, 3, 3> localTransform;
120   Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
121   Если (parentJointIndex >= 0)
123     Объявляет — Affine<T, 3, 3> parentTransform = worldTransforms[parentJointIndex];
124     Записывает в localTransform значение parentTransform.Inverse() * worldTransforms[jointIndex]
126   Иначе
128     Записывает в localTransform значение worldTransforms[jointIndex]
131   Записывает в jointTranslations.col(jointIndex) значение localTransform.Translation()
133   Объявляет — constexpr T rad2deg = T(180.0 / CARBON_PI);
134   Записывает в jointRotations.col(jointIndex) значение rad2deg * RotationMatrixToEulerXYZ<T>(localTransform.Linear())
137 Возвращает std::pair<Eigen::Matrix<T, 3, -1>, Eigen::Matrix<T, 3, -1>>(jointRotations, jointTranslations)
```

<a id="sym-488411"></a>

## CalculateLocalJointRotationAndTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 140 · prototype

```
std::pair CalculateLocalJointRotationAndTranslation(const RigGeometry<float> & rigGeometry,const std::vector<Affine<float,3,3>> & worldTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-488412"></a>

## CalculateLocalJointRotationAndTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 143 · prototype

```
std::pair CalculateLocalJointRotationAndTranslation(const RigGeometry<double> & rigGeometry,const std::vector<Affine<double,3,3>> & worldTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-488413"></a>

## WorldToLocalJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 148 · function

```
std::vector<Affine<T,3,3>> WorldToLocalJointDeltas(const RigGeometry<T> & rigGeometry,const std::vector<Affine<T,3,3>> & worldJointDeltas)
```

AST · строки 148–190

```
150 Объявляет — const int numJoints = (int)worldJointDeltas.size();
151 Если (numJoints != rigGeometry.GetJointRig().NumJoints())
153   Вызывает CARBON_CRITICAL("Input joint delta number {} but rig contains {}", numJoints, rigGeometry.GetJointRig().NumJoints())
156 Объявляет — const JointRig2<T>& jointRig = rigGeometry.GetJointRig();
157 Объявляет — const int jointHiearchyLevels = (int)jointRig.GetJointsPerHierarchyLevel().size();
158 Объявляет — std::vector<Affine<T, 3, 3>> worldJointAbsolute(numJoints);
159 Объявляет — std::vector<Affine<T, 3, 3>> localJointDeltas(numJoints);
161 Цикл — for (int jointIndex = 0; jointIndex < numJoints; ++jointIndex)
163   Записывает в worldJointAbsolute[jointIndex] значение Affine<T, 3, 3>(rigGeometry.GetBindMatrix(jointIndex)) * worldJointDeltas[jointIndex]
166 Цикл — for (int h = 0; h < jointHiearchyLevels; ++h)
168   Объявляет — auto jointIndicesForLevel = jointRig.GetJointsPerHierarchyLevel()[h];
169   Цикл — for (int j = 0; j < (int)jointIndicesForLevel.size(); j++)
171     Объявляет — auto jointIndex = jointIndicesForLevel[j];
172     Объявляет — const int parentJointIndex = jointRig.GetParentIndex(jointIndex);
173     Если (parentJointIndex >= 0)
175       Объявляет — const auto parentTransform = worldJointAbsolute[parentJointIndex];
176       Записывает в localJointDeltas[jointIndex] значение parentTransform.Inverse() * worldJointAbsolute[jointIndex]
178     Иначе
180       Записывает в localJointDeltas[jointIndex] значение worldJointAbsolute[jointIndex]
183     Объявляет — const auto restAffine = Affine<T, 3, 3>(rigGeometry.GetRestMatrix(jointIndex));
184     Вызывает localJointDeltas[jointIndex].SetLinear(restAffine.Linear().transpose() * localJointDeltas[jointIndex].Linear())
185     Вызывает localJointDeltas[jointIndex].SetTranslation(localJointDeltas[jointIndex].Translation() - restAffine.Translation())
189 Возвращает localJointDeltas
```

<a id="sym-488414"></a>

## WorldToLocalJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 192 · prototype

```
std::vector WorldToLocalJointDeltas(const RigGeometry<float> & rigGeometry,const std::vector<Affine<float,3,3>> & worldTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-488415"></a>

## WorldToLocalJointDeltas

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 194 · prototype

```
std::vector WorldToLocalJointDeltas(const RigGeometry<double> & rigGeometry,const std::vector<Affine<double,3,3>> & worldTransforms)
```

Реализация для этой записи пока не установлена.

<a id="sym-488416"></a>

## ReindexControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 197 · function

```
void ReindexControls(dna::Reader * reader,dna::Writer * writer,const std::map<int,int> & mapping,const std::vector<std::string> & newControlNames)
```

AST · строки 197–267

```
199 Вызывает writer->setFileFormatVersion(5)
202 Вызывает writer->clearRawControlNames()
203 Цикл — for (int index = 0; index < (int)newControlNames.size(); ++index)
205   Вызывает writer->setRawControlName(uint16_t(index), newControlNames[index].c_str())
208 Объявляет — auto oldIndices = reader->getGUIToRawOutputIndices();
209 Объявляет — std::vector<uint16_t> newIndices;
210 Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
212   Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
213   Вызывает newIndices.push_back((uint16_t)newIndex)
215 Вызывает writer->setGUIToRawOutputIndices(newIndices.data(), (uint16_t)newIndices.size())
218 Записывает в oldIndices значение reader->getPSDColumnIndices()
219 Вызывает newIndices.clear()
220 Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
222   Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
223   Вызывает newIndices.push_back((uint16_t)newIndex)
225 Вызывает writer->setPSDColumnIndices(newIndices.data(), (uint16_t)newIndices.size())
227 Записывает в oldIndices значение reader->getPSDRowIndices()
228 Вызывает newIndices.clear()
229 Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
231   Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
232   Вызывает newIndices.push_back((uint16_t)newIndex)
234 Вызывает writer->setPSDRowIndices(newIndices.data(), (uint16_t)newIndices.size())
236 Записывает в oldIndices значение reader->getBlendShapeChannelInputIndices()
237 Вызывает newIndices.clear()
238 Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
240   Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
241   Вызывает newIndices.push_back((uint16_t)newIndex)
243 Вызывает writer->setBlendShapeChannelInputIndices(newIndices.data(), (uint16_t)newIndices.size())
245 Записывает в oldIndices значение reader->getAnimatedMapInputIndices()
246 Вызывает newIndices.clear()
247 Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
249   Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
250   Вызывает newIndices.push_back((uint16_t)newIndex)
252 Вызывает writer->setAnimatedMapInputIndices(newIndices.data(), (uint16_t)newIndices.size())
254 Объявляет — const auto jointGroups = reader->getJointGroupCount();
256 Цикл — for (uint16_t jointGroup = 0; jointGroup < jointGroups; ++jointGroup)
258   Записывает в oldIndices значение reader->getJointGroupInputIndices(jointGroup)
259   Вызывает newIndices.clear()
260   Цикл — for (int i = 0; i < (int)oldIndices.size(); ++i)
262     Объявляет — auto newIndex = mapping.at((int)oldIndices[i]);
263     Вызывает newIndices.push_back((uint16_t)newIndex)
265   Вызывает writer->setJointGroupInputIndices(jointGroup, newIndices.data(), (uint16_t)newIndices.size())
```

<a id="sym-488417"></a>

## WriteFacePoseBehavior

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 269 · function

```
void WriteFacePoseBehavior(dna::Writer * writer,dna::Reader * rbfReader)
```

AST · строки 269–289

```
271 Объявляет — const auto rbfPoseControlCount = rbfReader->getRBFPoseControlCount();
272 Цикл — for (uint16_t ctrl = 0; ctrl < rbfPoseControlCount; ++ctrl)
274   Вызывает writer->setRBFPoseControlName(ctrl, rbfReader->getRBFPoseControlName(ctrl))
277 Объявляет — const auto rbfPoseCount = rbfReader->getRBFPoseCount();
278 Цикл — for (uint16_t pose = 0; pose < rbfPoseCount; ++pose)
280   Вызывает writer->setRBFPoseName(pose, rbfReader->getRBFPoseName(pose))
281   Вызывает writer->setRBFPoseScale(pose, rbfReader->getRBFPoseScale(pose))
282   Вызывает writer->setRBFPoseOutputControlIndices(pose, rbfReader->getRBFPoseOutputControlIndices(pose).data(), (uint16_t)rbfReader->getRBFPoseOutputControlIndices(pose).size())
285   Вызывает writer->setRBFPoseOutputControlWeights(pose, rbfReader->getRBFPoseOutputControlWeights(pose).data(), (uint16_t)rbfReader->getRBFPoseOutputControlWeights(pose).size())
```

<a id="sym-488418"></a>

## WriteRbfBehavior

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 291 · function

```
void WriteRbfBehavior(dna::Writer * writer,dna::Reader * rbfReader)
```

AST · строки 291–333

```
293 Объявляет — const auto lodCount = rbfReader->getLODCount();
294 Цикл — for (uint16_t lod = 0; lod < lodCount; ++lod)
296   Вызывает writer->setRBFSolverIndices(0, rbfReader->getRBFSolverIndicesForLOD(lod).data(), (uint16_t)rbfReader->getRBFSolverIndicesForLOD(lod).size())
297   Вызывает writer->setLODRBFSolverMapping(lod, 0)
300 Объявляет — const auto rbfPoseCount = rbfReader->getRBFPoseCount();
301 Цикл — for (uint16_t pose = 0; pose < rbfPoseCount; ++pose)
303   Вызывает writer->setRBFPoseName(pose, rbfReader->getRBFPoseName(pose))
304   Вызывает writer->setRBFPoseScale(pose, rbfReader->getRBFPoseScale(pose))
305   Вызывает writer->setRBFPoseOutputControlIndices(pose, rbfReader->getRBFPoseOutputControlIndices(pose).data(), (uint16_t)rbfReader->getRBFPoseOutputControlIndices(pose).size())
308   Вызывает writer->setRBFPoseOutputControlWeights(pose, rbfReader->getRBFPoseOutputControlWeights(pose).data(), (uint16_t)rbfReader->getRBFPoseOutputControlWeights(pose).size())
313 Объявляет — const auto rbfSolverCount = rbfReader->getRBFSolverCount();
314 Цикл — for (uint16_t solver = 0; solver < rbfSolverCount; ++solver)
316   Вызывает writer->setRBFSolverName(solver, rbfReader->getRBFSolverName(solver))
317   Вызывает writer->setRBFSolverType(solver, rbfReader->getRBFSolverType(solver))
318   Вызывает writer->setRBFSolverRadius(solver, rbfReader->getRBFSolverRadius(solver))
319   Вызывает writer->setRBFSolverAutomaticRadius(solver, rbfReader->getRBFSolverAutomaticRadius(solver))
320   Вызывает writer->setRBFSolverWeightThreshold(solver, rbfReader->getRBFSolverWeightThreshold(solver))
321   Вызывает writer->setRBFSolverDistanceMethod(solver, rbfReader->getRBFSolverDistanceMethod(solver))
322   Вызывает writer->setRBFSolverNormalizeMethod(solver, rbfReader->getRBFSolverNormalizeMethod(solver))
323   Вызывает writer->setRBFSolverFunctionType(solver, rbfReader->getRBFSolverFunctionType(solver))
324   Вызывает writer->setRBFSolverTwistAxis(solver, rbfReader->getRBFSolverTwistAxis(solver))
326   Вызывает writer->setRBFSolverPoseIndices(solver, rbfReader->getRBFSolverPoseIndices(solver).data(), (uint16_t)rbfReader->getRBFSolverPoseIndices(solver).size())
327   Вызывает writer->setRBFSolverRawControlValues(solver, rbfReader->getRBFSolverRawControlValues(solver).data(), (uint16_t)rbfReader->getRBFSolverRawControlValues(solver).size())
329   Вызывает writer->setRBFSolverRawControlIndices(solver, rbfReader->getRBFSolverRawControlIndices(solver).data(), (uint16_t)rbfReader->getRBFSolverRawControlIndices(solver).size())
```

<a id="sym-488419"></a>

## AddRBFLayerToDnaStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/RigUtils.cpp, строка 335 · function

```
void AddRBFLayerToDnaStream(dna::Reader * reader,dna::Reader * rbfReader,dna::Writer * writer)
```

AST · строки 335–406

```
337 Объявляет — const auto numJoints = reader->getJointCount();
339 Цикл — for (uint16_t jnt = 0; jnt < numJoints; ++jnt)
341   Вызывает writer->setJointTranslationRepresentation(jnt, dna::TranslationRepresentation::Vector)
342   Вызывает writer->setJointRotationRepresentation(jnt, dna::RotationRepresentation::EulerAngles)
343   Вызывает writer->setJointScaleRepresentation(jnt, dna::ScaleRepresentation::Vector)
346 Объявляет — auto oldControlCount = reader->getRawControlCount();
348 Объявляет — std::vector<std::string> oldControlNames;
349 Цикл — for (uint16_t index = 0; index < oldControlCount; ++index)
351   Вызывает oldControlNames.push_back(std::string(reader->getRawControlName(index)))
354 Объявляет — const auto rbfDnaControlCount = rbfReader->getRawControlCount();
356 Объявляет — std::vector<std::string> rbfDnaControlNames;
357 Цикл — for (uint16_t index = 0; index < rbfDnaControlCount; ++index)
359   Вызывает rbfDnaControlNames.push_back(std::string(rbfReader->getRawControlName(index)))
363 Объявляет — std::map<int, int> mapping;
364 Объявляет — std::vector<int> missingOldRawControls;
365 Цикл — for (auto i = 0; i < (int)oldControlNames.size(); ++i)
367   Объявляет — const auto& oldCtrlName = oldControlNames[i];
368   Объявляет — bool matchFound = false;
369   Цикл — for (auto j = 0; j < (int)rbfDnaControlNames.size(); ++j)
371     Объявляет — const auto& currCtrlName = rbfDnaControlNames[j];
372     Если (oldCtrlName == currCtrlName)
374       Записывает в mapping[i] значение j
375       Записывает в matchFound значение true
376       Выходит из ближайшего цикла или switch — break;
380   Если (!matchFound)
382     Вызывает missingOldRawControls.push_back(i)
386 Объявляет — const auto psdCount = reader->getPSDCount();
387 Цикл — for (uint16_t psd = 0; psd < psdCount; ++psd)
389   Записывает в mapping[oldControlCount + psd] значение rbfDnaControlCount + psd
391 Объявляет — const auto mlCount = reader->getMLControlCount();
392 Цикл — for (uint16_t ml = 0; ml < mlCount; ++ml)
394   Записывает в mapping[oldControlCount + psdCount + ml] значение rbfDnaControlCount + psdCount + ml
397 Объявляет — const auto rbfStartIndex = rbfDnaControlCount + psdCount + mlCount;
398 Цикл — for (uint16_t rbf = 0; rbf < (uint16_t)missingOldRawControls.size(); ++rbf)
400   Записывает в mapping[missingOldRawControls[rbf]] значение rbfStartIndex + rbf
403 Вызывает ReindexControls(reader, writer, mapping, rbfDnaControlNames)
404 Вызывает WriteFacePoseBehavior(writer, rbfReader)
405 Вызывает WriteRbfBehavior(writer, rbfReader)
```

<a id="sym-488420"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::skinningweightutils)
```

Границы Ctags · строки 8–51

```
14 Если (int(faceBodyJointMapping.size()) != updatedHeadSkinningWeightsDense.cols())
16   Вызывает CARBON_CRITICAL("Face body joint mapping contains the incorrect number of joints")
19 Объявляет — Eigen::Matrix<T, -1, -1> skinningWeightsCombinedBodyDense = Eigen::Matrix<T, -1, -1>(skinningWeightsCombinedBody);
21 Цикл — for (size_t v = 0; v < snapConfig.sourceVertexIndices.size(); ++v)
23   Объявляет — std::set<int> nonZeroBodyJoints;
25   Цикл — for (typename SparseMatrix<T>::InnerIterator it(skinningWeightsCombinedBody, snapConfig.sourceVertexIndices[v]); it; ++it)
27     Если (std::fabs(it.value()) > 0)
29       Вызывает nonZeroBodyJoints.insert(int(it.col()))
33   Цикл — for (int j = 0; j < updatedHeadSkinningWeightsDense.cols(); ++j)
35     Объявляет — auto [bodyOrParentIndex, isBodyJointIndex] = faceBodyJointMapping[j];
36     Записывает в updatedHeadSkinningWeightsDense(snapConfig.targetVertexIndices[v], j) значение 0
38     Если (isBodyJointIndex)
41       Записывает в updatedHeadSkinningWeightsDense(snapConfig.targetVertexIndices[v], j) значение skinningWeightsCombinedBodyDense(snapConfig.sourceVertexIndices[v], bodyOrParentIndex)
42       Вызывает nonZeroBodyJoints.erase(bodyOrParentIndex)
46   Если (!nonZeroBodyJoints.empty())
48     Вызывает LOG_WARNING("Vertex {} on combined body neck seam is influenced by joints not present in the face rig", snapConfig.sourceVertexIndices[v])
```

<a id="sym-488421"></a>

## GetAllDescendants

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 61 · function

```
void GetAllDescendants(int parent,const std::vector<int> & parentIndices,const JointRig2<T> & jointRig,std::vector<int> & descendants,const std::string & mustContainStr={})
```

AST · строки 61–75

```
63 Цикл — for (size_t i = 0; i < parentIndices.size(); ++i)
66   Объявляет — const std::string jointName = jointRig.GetJointNames()[i];
68   Если ((mustContainStr.empty() || jointName.find(mustContainStr) != std::string::npos) && parentIndices[i] == parent)
71     Вызывает descendants.push_back(int(i))
72     Вызывает GetAllDescendants(int(i), parentIndices, jointRig, descendants, mustContainStr)
```

<a id="sym-488422"></a>

## GetJointChildrenRecursive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 78 · function

```
std::map<int,std::vector<int>> GetJointChildrenRecursive(const JointRig2<T> & jointRig,const std::string & mustContainStr)
```

AST · строки 78–96

```
80 Объявляет — std::map<int, std::vector<int>> children;
81 Объявляет — std::vector<int> parentIndices(jointRig.NumJoints());
83 Цикл — for (int jointIndex = 0; jointIndex < jointRig.NumJoints(); ++jointIndex)
85   Записывает в parentIndices[jointIndex] значение jointRig.GetParentIndex(jointIndex)
88 Цикл — for (int jointIndex = 0; jointIndex < jointRig.NumJoints(); ++jointIndex)
90   Объявляет — std::vector<int> descendants;
91   Вызывает GetAllDescendants(jointIndex, parentIndices, jointRig, descendants, mustContainStr)
92   Записывает в children[jointIndex] значение descendants
95 Возвращает children
```

<a id="sym-488423"></a>

## GetJointChildrenRecursive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 99 · prototype

```
std::map GetJointChildrenRecursive(const JointRig2<float> & jointRig,const std::string & mustContainStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-488424"></a>

## GetJointChildrenRecursive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 100 · prototype

```
std::map GetJointChildrenRecursive(const JointRig2<double> & jointRig,const std::string & mustContainStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-488425"></a>

## CalculateBodyFaceJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 103 · function

```
std::vector<std::pair<int,bool>> CalculateBodyFaceJointMapping(const JointRig2<T> & faceJointRig,const JointRig2<T> & bodyJointRig)
```

AST · строки 103–123

```
105 Объявляет — std::vector<std::pair<int, bool>> bodyFaceJointMapping;
108 Цикл — for (int jointIndex = 0; jointIndex < bodyJointRig.NumJoints(); ++jointIndex)
110   Объявляет — const std::string jointName = bodyJointRig.GetJointNames()[jointIndex];
111   Объявляет — const int faceJointIndex = GetItemIndex(faceJointRig.GetJointNames(), jointName);
112   Если (faceJointIndex >= 0)
114     Вызывает bodyFaceJointMapping.push_back({ faceJointIndex, true })
116   Иначе
118     Вызывает bodyFaceJointMapping.push_back({ -1, false })
122 Возвращает bodyFaceJointMapping
```

<a id="sym-488426"></a>

## CalculateBodyFaceJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 125 · prototype

```
std::vector CalculateBodyFaceJointMapping(const JointRig2<float> & faceJointRig,const JointRig2<float> & bodyJointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488427"></a>

## CalculateBodyFaceJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 126 · prototype

```
std::vector CalculateBodyFaceJointMapping(const JointRig2<double> & faceJointRig,const JointRig2<double> & bodyJointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488428"></a>

## CalculateFaceBodyJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 130 · function

```
std::vector<std::pair<int,bool>> CalculateFaceBodyJointMapping(const JointRig2<T> & faceJointRig,const JointRig2<T> & bodyJointRig)
```

AST · строки 130–172

```
132 Объявляет — std::vector<std::pair<int, bool>> faceBodyJointMapping;
135 Цикл — for (int jointIndex = 0; jointIndex < faceJointRig.NumJoints(); ++jointIndex)
137   Объявляет — const std::string jointName = faceJointRig.GetJointNames()[jointIndex];
138   Объявляет — const int bodyJointIndex = GetItemIndex(bodyJointRig.GetJointNames(), jointName);
139   Если (bodyJointIndex >= 0)
141     Вызывает faceBodyJointMapping.push_back({ bodyJointIndex, true })
143   Иначе
145     Вызывает faceBodyJointMapping.push_back({ -1, false })
150 Цикл — for (int jointIndex = 0; jointIndex < faceJointRig.NumJoints(); ++jointIndex)
152   Если (!faceBodyJointMapping[jointIndex].second)
154     Объявляет — int parentIndex = faceJointRig.GetParentIndex(jointIndex);
155     Цикл с условием — while (parentIndex >= 0)
157       Если (faceBodyJointMapping[parentIndex].second)
159         Записывает в faceBodyJointMapping[jointIndex].first значение parentIndex
160         Выходит из ближайшего цикла или switch — break;
162       Записывает в parentIndex значение faceJointRig.GetParentIndex(parentIndex)
164     Если (parentIndex < 0)
166       Вызывает LOG_ERROR("face joint does not have a valid parent joint that has a mapping to the body")
171 Возвращает faceBodyJointMapping
```

<a id="sym-488429"></a>

## CalculateFaceBodyJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 174 · prototype

```
std::vector CalculateFaceBodyJointMapping(const JointRig2<float> & faceJointRig,const JointRig2<float> & bodyJointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488430"></a>

## CalculateFaceBodyJointMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 175 · prototype

```
std::vector CalculateFaceBodyJointMapping(const JointRig2<double> & faceJointRig,const JointRig2<double> & bodyJointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488431"></a>

## CalculateSkinningWeightsForBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 179 · function

```
void CalculateSkinningWeightsForBarycentricCoordinates(const std::vector<BarycentricCoordinates<T>> & barycentricCoordinates,const Eigen::Matrix<T,3,-1> & vertices,const SparseMatrix<T> & skinningWeights,SparseMatrix<T> & outputSkinningWeights)
```

AST · строки 179–216

```
182 Если (skinningWeights.rows() != vertices.cols())
184   Вызывает CARBON_CRITICAL("Skinning weights matrix must contain the same number of rows as the number of columns in vertices")
187 Записывает в outputSkinningWeights значение SparseMatrix<T>(int(barycentricCoordinates.size()), skinningWeights.cols())
190 Объявляет — Eigen::Matrix<T, -1, -1> denseSkinningWeights = Eigen::Matrix<T, -1, -1>(skinningWeights);
191 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
193 Цикл — for (size_t v = 0; v < barycentricCoordinates.size(); ++v)
195   Если (barycentricCoordinates[v].Index(0) < 0 || barycentricCoordinates[v].Index(0) >= denseSkinningWeights.rows() || barycentricCoordinates[v].Index(1) < 0 || barycentricCoordinates[v].Index(1) >= denseSkinningWeights.rows() || barycentricCoordinates[v].Index(2) < 0 || barycentricCoordinates[v].Index(2) >= denseSkinningWeights.rows() )
199     Вызывает CARBON_CRITICAL("barycentric coordinate index is out of range for supplied skinning weights")
201   Объявляет — Eigen::Vector<T, -1> weights = denseSkinningWeights.row(barycentricCoordinates[v].Index(0)) * barycentricCoordinates[v].Weight(0) + denseSkinningWeights.row(barycentricCoordinates[v].Index(1)) * barycentricCoordinates[v].Weight(1) + denseSkinningWeights.row(barycentricCoordinates[v].Index(2)) * barycentricCoordinates[v].Weight(2);
206   Цикл — for (int j = 0; j < weights.size(); ++j)
208     Если (fabs(weights(j)) > std::numeric_limits<T>::min())
210       Вызывает triplets.emplace_back(Eigen::Triplet<T>(int(v), j, weights(j)))
215 Вызывает outputSkinningWeights.setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-488432"></a>

## CalculateAncestorsForAllJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 224 · function

```
std::vector<std::vector<int>> CalculateAncestorsForAllJoints(const R & jointRig)
```

AST · строки 224–248

```
226 Объявляет — std::vector<std::vector<int>> ancestors(jointRig.NumJoints());
228 Цикл — for (int j = 0; j < jointRig.NumJoints(); ++j)
230   Объявляет — bool bHasParent = true;
231   Объявляет — int curJoint = j;
232   Цикл с условием — while (bHasParent)
234     Объявляет — int parent = jointRig.GetParentIndex(curJoint);
235     Если (parent == -1)
237       Записывает в bHasParent значение false
239     Иначе
241       Вызывает ancestors[j].push_back(parent)
242       Записывает в curJoint значение parent
247 Возвращает ancestors
```

<a id="sym-488433"></a>

## CalculateAncestorsForAllJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 250 · prototype

```
std::vector CalculateAncestorsForAllJoints(const JointRig2<float> & jointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488434"></a>

## CalculateAncestorsForAllJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 251 · prototype

```
std::vector CalculateAncestorsForAllJoints(const JointRig2<double> & jointRig)
```

Реализация для этой записи пока не установлена.

<a id="sym-488435"></a>

## CalculateAncestorsForAllJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 252 · prototype

```
std::vector CalculateAncestorsForAllJoints(const BodyGeometry<float> & bodyGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488436"></a>

## CalculateAncestorsForAllJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 253 · prototype

```
std::vector CalculateAncestorsForAllJoints(const BodyGeometry<double> & bodyGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-488437"></a>

## PropagateSkinningWeightsToHigherLOD

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 257 · function

```
void PropagateSkinningWeightsToHigherLOD(const std::vector<BarycentricCoordinates<T>> & higherLodBarycentricCoordinates,const Eigen::Matrix<T,3,-1> & lowerLodVertices,const SparseMatrix<T> & lowerLodSkinningWeights,const std::map<std::string,std::map<std::string,T>> & jointMappingFromLod0,const SnapConfig<T> & lowerLodSnapConfig,const R & jointRig,int maxNumWeightsForLod,SparseMatrix<T> & outputHighLodSkinningWeights)
```

AST · строки 257–345

```
260 Если (lowerLodSkinningWeights.rows() != lowerLodVertices.cols())
262   Вызывает CARBON_CRITICAL("Lower lod skinning weights matrix must contain the same number of rows as the number of columns in lowerLodvertices")
265 Если (jointRig.NumJoints() != lowerLodSkinningWeights.cols())
267   Вызывает CARBON_CRITICAL("jointRig must contain the same number of joints as the number of columns in lowerLodSkinningWeights")
270 Перебор — for (const auto& map : jointMappingFromLod0)
272   Если (jointRig.GetJointIndex(map.first) == -1)
274     Вызывает LOG_ERROR("joint {} is not present in jointRig", map.first)
275     Перебор — for (const auto & mapInner : map.second)
277       Если (jointRig.GetJointIndex(mapInner.first) == -1)
279         Вызывает CARBON_CRITICAL("joint {} is not present in jointRig", mapInner.first)
285 Объявляет — SparseMatrix<T> initialOutputSkinningWeights;
286 Вызывает CalculateSkinningWeightsForBarycentricCoordinates(higherLodBarycentricCoordinates, lowerLodVertices, lowerLodSkinningWeights, initialOutputSkinningWeights)
289 Объявляет — Eigen::Matrix<T, -1, -1> initialOutputSkinningWeightsDense(initialOutputSkinningWeights);
291 Записывает в outputHighLodSkinningWeights значение SparseMatrix<T>(initialOutputSkinningWeights.rows(), initialOutputSkinningWeights.cols())
292 Цикл — for (int v = 0; v < initialOutputSkinningWeights.rows(); ++v)
294   Цикл — for (typename SparseMatrix<T>::InnerIterator it(initialOutputSkinningWeights, v); it; ++it)
296     Объявляет — T curWeight = it.value();
297     Объявляет — const std::string jointName = jointRig.GetJointNames()[size_t(it.col())];
298     Если (jointMappingFromLod0.contains(jointName))
300       Перебор — for (const auto& mapPair : jointMappingFromLod0.at(jointName))
302         Объявляет — int newJointIndex = jointRig.GetJointIndex(mapPair.first);
303         Записывает в outputHighLodSkinningWeights.coeffRef(v, newJointIndex) значение outputHighLodSkinningWeights.coeff(v, newJointIndex) + curWeight * mapPair.second
306     Иначе
308       Вызывает LOG_ERROR("Joint {} was not expected to have an influence in LOD0 for vertex {}", jointName, v)
315 Цикл — for (size_t vInd = 0; vInd < lowerLodSnapConfig.targetVertexIndices.size(); ++vInd)
317   Объявляет — int targetV = lowerLodSnapConfig.targetVertexIndices[vInd];
318   Объявляет — int srcLowerLodV = lowerLodSnapConfig.sourceVertexIndices[vInd];
320   Цикл — for (typename SparseMatrix<T>::InnerIterator it(outputHighLodSkinningWeights, targetV); it; ++it)
322     Записывает в it.valueRef() значение 0
324   Цикл — for (typename SparseMatrix<T>::InnerIterator it(lowerLodSkinningWeights, srcLowerLodV); it; ++it)
326     Объявляет — T curWeight = it.value();
327     Объявляет — const std::string jointName = jointRig.GetJointNames()[size_t(it.col())];
328     Если (jointMappingFromLod0.contains(jointName))
330       Перебор — for (const auto& mapPair : jointMappingFromLod0.at(jointName))
332         Объявляет — int newJointIndex = jointRig.GetJointIndex(mapPair.first);
333         Записывает в outputHighLodSkinningWeights.coeffRef(targetV, newJointIndex) значение outputHighLodSkinningWeights.coeff(targetV, newJointIndex) + curWeight * mapPair.second
336     Иначе
338       Вызывает LOG_ERROR("Joint {} was not expected to have an influence in LOD0 for vertex {}", jointName, srcLowerLodV)
344 Вызывает SortPruneAndRenormalizeSkinningWeights(outputHighLodSkinningWeights, maxNumWeightsForLod)
```

<a id="sym-488438"></a>

## SortPruneAndRenormalizeSkinningWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 363 · function

```
void SortPruneAndRenormalizeSkinningWeights(SparseMatrix<T> & skin,int maxSkinWeights)
```

AST · строки 363–412

```
365 Цикл — for (int vID = 0; vID < skin.outerSize(); ++vID)
367   Объявляет — std::vector<typename SparseMatrix<T>::InnerIterator> its;
368   Цикл — for (typename SparseMatrix<T>::InnerIterator it(skin, vID); it; ++it)
370     Если (it.value() > T(0))
372       Вызывает its.push_back(it)
373     Иначе
375       Записывает в it.valueRef() значение T(0)
379   Если ((int)its.size() > maxSkinWeights)
381     Объявляет — std::vector<size_t> idx(its.size());
382     Вызывает std::iota(idx.begin(), idx.end(), 0)
383     Вызывает std::sort(idx.begin(), idx.end(), [&its](size_t i, size_t j) { return its[i].value() > its[j].value(); })
388     Цикл — for (size_t j = maxSkinWeights; j < its.size(); j++)
390       Записывает в skin.coeffRef(its[idx[j]].row(), its[idx[j]].col()) значение T(0)
392     Цикл — for (size_t j = 0; j < size_t(maxSkinWeights); j++)
394       Записывает в skin.coeffRef(its[idx[j]].row(), its[idx[j]].col()) значение its[idx[j]].value()
399   Объявляет — T sum = T(0);
400   Цикл — for (size_t j = 0; j < its.size(); j++)
402     Обновляет sum операцией += с its[j].value()
404   Если (sum != T(0))
406     Цикл — for (size_t j = 0; j < its.size(); j++)
408       Обновляет skin.coeffRef(its[j].row(), its[j].col()) операцией /= с sum
```

<a id="sym-488439"></a>

## SortPruneAndRenormalizeSkinningWeights::__anon212a66c40102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SkinningWeightUtils.cpp, строка 385 · function

```
SortPruneAndRenormalizeSkinningWeights::__anon212a66c40102(size_t i, size_t j)
```

Лямбда AST · строки 385–385

```
384 Захват лямбды — [&its]
385 Возвращает its[i].value() > its[j].value()
```

<a id="sym-488440"></a>

## SymmetricControls::SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 27 · function

```
SymmetricControls::SymmetricControls(const BodyLogic<T> & refBodyLogic)
```

AST · строки 27–108

```
27 Инициализирует — : m(new Private)
29 Объявляет — const auto controls = refBodyLogic.GuiControlNames();
30 Записывает в m->guiControlCount значение static_cast<int>(controls.size())
31 Записывает в m->solveCount значение 0
32 Вызывает m->symmetryMapping.resize(controls.size())
33 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
35 Цикл — for (size_t i = 0; i < controls.size(); i++)
36   Объявляет — std::string name = controls[i];
38   Если (name.substr(0, 5) == "local")
39     Объявляет — const auto pos = name.find("_l_");
40     Если (pos != std::string::npos)
42       Вызывает name.replace(pos, 3, "_r_")
43       Объявляет — const auto symIt = std::find(controls.begin(), controls.end(), name);
44       Если (symIt != controls.end())
45         Объявляет — const auto symIndex = static_cast<int>(symIt - controls.begin());
46         Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, i })
47         Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, symIndex })
48         Записывает в m->symmetryMapping[i] значение m->solveCount
49         Записывает в m->symmetryMapping[symIndex] значение m->solveCount
50         Вызывает m->controlNames.push_back(name.erase(pos, 3))
52         Вызывает triplets.push_back(Eigen::Triplet<T>((int)i, m->solveCount, T(1)))
53         Вызывает triplets.push_back(Eigen::Triplet<T>(symIndex, m->solveCount, T(1)))
54         Операция — m->solveCount++
57     Иначе
57       Если (name.find("_r_") == std::string::npos)
59         Записывает в m->symmetryMapping[i] значение m->solveCount
60         Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, i })
61         Вызывает m->controlNames.push_back(name)
62         Вызывает triplets.push_back(Eigen::Triplet<T>((int)i, m->solveCount, T(1)))
64         Операция — m->solveCount++
67   Иначе
67     Если (name.substr(0, 6) == "global")
68       Записывает в m->symmetryMapping[i] значение m->solveCount
69       Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, i })
70       Вызывает m->controlNames.push_back(name)
71       Вызывает triplets.push_back(Eigen::Triplet<T>((int)i, m->solveCount, T(1)))
72       Операция — m->solveCount++
74     Иначе
74       Если (name.find("pose_") != name.npos)
75         Объявляет — const auto pos = name.find("_l.");
76         Если (pos != std::string::npos)
77           Объявляет — std::string rightName = name;
78           Вызывает rightName.replace(pos, 3, "_r.")
79           Объявляет — const auto symIt = std::find(controls.begin(), controls.end(), rightName);
80           Если (symIt != controls.end())
81             Объявляет — const auto symIndex = static_cast<int>(symIt - controls.begin());
82             Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, i })
83             Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, symIndex })
84             Записывает в m->symmetryMapping[i] значение m->solveCount
85             Записывает в m->symmetryMapping[symIndex] значение m->solveCount
86             Объявляет — std::string symName = name;
87             Вызывает symName.erase(pos, 3)
88             Вызывает m->controlNames.push_back(symName)
90             Вызывает triplets.push_back(Eigen::Triplet<T>((int)i, m->solveCount, T(1)))
91             Вызывает triplets.push_back(Eigen::Triplet<T>(symIndex, m->solveCount, T(1)))
92             Операция — m->solveCount++
95         Иначе
95           Если (name.find("_r.") == std::string::npos)
97             Записывает в m->symmetryMapping[i] значение m->solveCount
98             Вызывает m->solveToGuiControlMapping.push_back({ m->solveCount, i })
99             Вызывает m->controlNames.push_back(name)
100             Вызывает triplets.push_back(Eigen::Triplet<T>((int)i, m->solveCount, T(1)))
101             Операция — m->solveCount++
106 Записывает в m->solveToGuiControlMatrix значение Eigen::SparseMatrix<T>(m->guiControlCount, m->solveCount)
107 Вызывает m->solveToGuiControlMatrix.setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-488441"></a>

## SymmetricControls::~SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 110 · prototype

```
SymmetricControls::~SymmetricControls()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488442"></a>

## SymmetricControls::SymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 111 · prototype

```
SymmetricControls::SymmetricControls(SymmetricControls &&)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488443"></a>

## SymmetricControls::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 112 · prototype

```
SymmetricControls<T> & SymmetricControls::operator =(SymmetricControls &&)
```

Явное объявление · строки 112–112

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488444"></a>

## SymmetricControls::NumSolveControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 116 · function

```
int SymmetricControls::NumSolveControls() const
```

AST · строки 116–118

```
117 Возвращает m->solveCount
```

<a id="sym-488445"></a>

## SymmetricControls::GetSymmetryMapping

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 121 · function

```
const std::vector<int> SymmetricControls::GetSymmetryMapping() const
```

AST · строки 121–123

```
122 Возвращает m->symmetryMapping
```

<a id="sym-488446"></a>

## SymmetricControls::GetControlNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 126 · function

```
const std::vector<std::string> & SymmetricControls::GetControlNames() const
```

Границы Ctags · строки 126–128

```
127 Возвращает m->controlNames
```

<a id="sym-488447"></a>

## SymmetricControls::GuiIndicesToSymmetricIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 131 · function

```
std::vector<int> SymmetricControls::GuiIndicesToSymmetricIndices(const std::vector<int> & guiIndices) const
```

AST · строки 131–144

```
133 Объявляет — std::vector<int> symIndices;
134 Перебор — for (int guiIdx : guiIndices)
136   Если (guiIdx >= 0 && guiIdx < (int)m->symmetryMapping.size())
138     Объявляет — const int symIdx = m->symmetryMapping[guiIdx];
139     Если (std::find(symIndices.begin(), symIndices.end(), symIdx) == symIndices.end())
140       Вызывает symIndices.push_back(symIdx)
143 Возвращает symIndices
```

<a id="sym-488448"></a>

## SymmetricControls::GetSymmetricGuiIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 147 · function

```
std::vector<int> SymmetricControls::GetSymmetricGuiIndices() const
```

AST · строки 147–158

```
149 Объявляет — std::vector<int> refCount(m->solveCount, 0);
150 Цикл — for (int i = 0; i < (int)m->symmetryMapping.size(); ++i)
151   Операция — refCount[m->symmetryMapping[i]]++
153 Объявляет — std::vector<int> result;
154 Цикл — for (int i = 0; i < (int)m->symmetryMapping.size(); ++i)
155   Если (refCount[m->symmetryMapping[i]] > 1)
156     Вызывает result.push_back(i)
157 Возвращает result
```

<a id="sym-488449"></a>

## SymmetricControls::GetNonSymmetricGuiIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 161 · function

```
std::vector<int> SymmetricControls::GetNonSymmetricGuiIndices() const
```

AST · строки 161–172

```
163 Объявляет — std::vector<int> refCount(m->solveCount, 0);
164 Цикл — for (int i = 0; i < (int)m->symmetryMapping.size(); ++i)
165   Операция — refCount[m->symmetryMapping[i]]++
167 Объявляет — std::vector<int> result;
168 Цикл — for (int i = 0; i < (int)m->symmetryMapping.size(); ++i)
169   Если (refCount[m->symmetryMapping[i]] == 1)
170     Вызывает result.push_back(i)
171 Возвращает result
```

<a id="sym-488450"></a>

## SymmetricControls::SymmetricToGuiControlsMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 175 · function

```
const Eigen::SparseMatrix<T,Eigen::RowMajor> & SymmetricControls::SymmetricToGuiControlsMatrix() const
```

Границы Ctags · строки 175–178

```
177 Возвращает m->solveToGuiControlMatrix
```

<a id="sym-488451"></a>

## SymmetricControls::EvaluateSymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 181 · function

```
DiffData<T> SymmetricControls::EvaluateSymmetricControls(const DiffData<T> & solveControls) const
```

AST · строки 181–215

```
183 Если (solveControls.Size() != m->solveCount)
185   Вызывает CARBON_CRITICAL("solveControl control count incorrect")
188 Объявляет — Eigen::VectorX<T> output = Eigen::VectorX<T>::Zero(m->guiControlCount);
191 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.size()); i++)
193   Объявляет — const int inputIndex = m->solveToGuiControlMapping[i][0];
194   Объявляет — const int outputIndex = m->solveToGuiControlMapping[i][1];
195   Объявляет — const T value = solveControls.Value()[inputIndex];
196   Обновляет output[outputIndex] операцией += с value
199 Объявляет — JacobianConstPtr<T> Jacobian;
200 Если (solveControls.HasJacobian())
202   Объявляет — SparseMatrix<T> localJacobian(m->guiControlCount, solveControls.Size());
203   Объявляет — std::vector<Eigen::Triplet<T>> triplets;
204   Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.size()); i++)
206     Объявляет — const int inputIndex = m->solveToGuiControlMapping[i][0];
207     Объявляет — const int outputIndex = m->solveToGuiControlMapping[i][1];
208     Вызывает triplets.push_back(Eigen::Triplet<T>(outputIndex, inputIndex, T(1.0)))
210   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
211   Записывает в Jacobian значение solveControls.Jacobian().Premultiply(localJacobian)
214 Возвращает DiffData<T>(std::move(output), Jacobian)
```

<a id="sym-488452"></a>

## SymmetricControls::GuiToSymmetricControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 218 · function

```
const Vector<T> SymmetricControls::GuiToSymmetricControls(const Vector<T> & guiControls) const
```

AST · строки 218–241

```
219 Если (guiControls.size() != m->guiControlCount)
220   Вызывает CARBON_CRITICAL("guiControl control count incorrect")
223 Объявляет — Eigen::VectorX<T> output = Eigen::VectorX<T>::Zero(m->solveCount);
224 Объявляет — Eigen::VectorX<T> count = Eigen::VectorX<T>::Zero(m->solveCount);
227 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.size()); i++)
228   Объявляет — const int inputIndex = m->solveToGuiControlMapping[i][0];
229   Объявляет — const int outputIndex = m->solveToGuiControlMapping[i][1];
230   Обновляет output[inputIndex] операцией += с guiControls[outputIndex]
231   Обновляет count[inputIndex] операцией += с T(1)
234 Цикл — for (int i = 0; i < m->solveCount; i++)
235   Если (count[i] > T(0))
236     Обновляет output[i] операцией /= с count[i]
240 Возвращает output
```

<a id="sym-488453"></a>

## SymmetricControls::SymmetricToGuiControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/SymmetricControls.cpp, строка 244 · function

```
const Vector<T> SymmetricControls::SymmetricToGuiControls(const Vector<T> & symmetricControls) const
```

AST · строки 244–259

```
245 Если (symmetricControls.size() != m->solveCount)
246   Вызывает CARBON_CRITICAL("solveControl control count incorrect")
249 Объявляет — Eigen::VectorX<T> output = Eigen::VectorX<T>::Zero(m->guiControlCount);
252 Цикл — for (int i = 0; i < int(m->solveToGuiControlMapping.size()); i++)
253   Объявляет — const int inputIndex = m->solveToGuiControlMapping[i][0];
254   Объявляет — const int outputIndex = m->solveToGuiControlMapping[i][1];
255   Обновляет output[outputIndex] операцией += с symmetricControls[inputIndex]
258 Возвращает output
```

<a id="sym-488454"></a>

## __anon298058db0111::getSwing

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 36 · function

```
void __anon298058db0111::getSwing(Eigen::Quaternion<T> & quat,TwistAxis twistAxis)
```

AST · строки 36–72

```
38 Объявляет — const T x = quat.x();
39 Объявляет — const T y = quat.y();
40 Объявляет — const T z = quat.z();
41 Объявляет — const T w = quat.w();
42 Выбор ветви — switch (twistAxis)
44   Ветка TwistAxis::X
46     Объявляет — const T new_w = -std::sqrt(x * x + w * w);
47     Записывает в quat.z() значение (w * z + x * y) / new_w
48     Записывает в quat.y() значение (w * y - x * z) / new_w
49     Записывает в quat.x() значение 0.0f
50     Записывает в quat.w() значение new_w
51     Выходит из ближайшего цикла или switch — break;
53   Ветка TwistAxis::Y
55     Объявляет — const T new_w = -std::sqrt(y * y + w * w);
56     Записывает в quat.z() значение (w * z - y * x) / new_w
57     Записывает в quat.y() значение 0.0f
58     Записывает в quat.x() значение (w * x + y * z) / new_w
59     Записывает в quat.w() значение new_w
60     Выходит из ближайшего цикла или switch — break;
62   Ветка TwistAxis::Z
64     Объявляет — const T new_w = -std::sqrt(z * z + w * w);
65     Записывает в quat.z() значение 0.0f
66     Записывает в quat.y() значение (w * y + z * x) / new_w
67     Записывает в quat.x() значение (w * x - z * y) / new_w
68     Записывает в quat.w() значение new_w
69     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-488455"></a>

## __anon298058db0111::coeff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 75 · function

```
T & __anon298058db0111::coeff(tdm::quat<T> & q,int i)
```

Границы Ctags · строки 75–90

```
77 Выбор ветви — switch (i)
79   Ветка 0
80     Возвращает q.x
81   Ветка 1
82     Возвращает q.y
83   Ветка 2
84     Возвращает q.z
85   Ветка 3
86     Возвращает q.w
87   Ветка default
88     Выбрасывает исключение — throw std::out_of_range("tdm::quat coeff index out of range");
```

<a id="sym-488456"></a>

## __anon298058db0111::coeff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 93 · function

```
const T & __anon298058db0111::coeff(const tdm::quat<T> & q,int i)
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

<a id="sym-488457"></a>

## __anon298058db0111::getTwist

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 112 · function

```
void __anon298058db0111::getTwist(tdm::quat<T> & q,TwistAxis twistAxis)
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

<a id="sym-488458"></a>

## __anon298058db0111::getTwistJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 139 · function

```
Eigen::Matrix<T,4,4> __anon298058db0111::getTwistJacobian(const tdm::quat<T> & q_in,TwistAxis twistAxis)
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

<a id="sym-488459"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 191 · function

```
TwistSwingLogic::TwistSwingLogic()
```

AST · строки 191–194

```
192 Инициализирует — : m { new Private() }
193 Пустое тело функции.
```

<a id="sym-488460"></a>

## TwistSwingLogic::~TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 196 · prototype

```
TwistSwingLogic::~TwistSwingLogic()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488461"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 199 · prototype

```
TwistSwingLogic::TwistSwingLogic(TwistSwingLogic &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488462"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 202 · prototype

```
TwistSwingLogic<T> & TwistSwingLogic::operator =(TwistSwingLogic &&)
```

Явное объявление · строки 202–202

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488463"></a>

## TwistSwingLogic::TwistSwingLogic

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 205 · function

```
TwistSwingLogic::TwistSwingLogic(const TwistSwingLogic & other)
```

AST · строки 205–208

```
206 Инициализирует — : m { new Private { *other.m } }
207 Пустое тело функции.
```

<a id="sym-488464"></a>

## TwistSwingLogic::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 211 · function

```
TwistSwingLogic<T> & TwistSwingLogic::operator =(const TwistSwingLogic & other)
```

Границы Ctags · строки 211–216

```
213 Объявляет — TwistSwingLogic<T> temp { other };
214 Вызывает std::swap(*this, temp)
215 Возвращает *this
```

<a id="sym-488465"></a>

## TwistSwingLogic::RemoveJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 219 · function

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

<a id="sym-488466"></a>

## TwistSwingLogic::RemoveJoints::__anon298058db0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 224 · function

```
TwistSwingLogic::RemoveJoints::__anon298058db0202(int oldJointIndex)
```

Лямбда AST · строки 224–233

```
223 Захват лямбды — [&]
225 Цикл — for (int newIdx = 0; newIdx < static_cast<int>(newToOldJointMapping.size()); ++newIdx)
227   Если (newToOldJointMapping[newIdx] == oldJointIndex)
229     Возвращает newIdx
232 Возвращает -1
```

<a id="sym-488467"></a>

## TwistSwingLogic::EvaluateJointsFromJoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 272 · function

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

<a id="sym-488468"></a>

## TwistSwingLogic::EvaluateJointsFromJoints::__anon298058db0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 276 · function

```
tdm::quat<T> TwistSwingLogic::EvaluateJointsFromJoints::__anon298058db0302(int index)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — [&]
277 Объявляет — const tdm::rad<T> x(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 3u]);
278 Объявляет — const tdm::rad<T> y(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 4u]);
279 Объявляет — const tdm::rad<T> z(jointDiff.Value()[index * (m->withJointScaling ? 9 : 6) + 5u]);
280 Возвращает tdm::quat<T>(tdm::rad3<T> { x, y, z }, tdm::rot_seq::xyz, tdm::rot_sign{tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive})
```

<a id="sym-488469"></a>

## TwistSwingLogic::EvaluateJointsFromJoints::__anon298058db0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 339 · function

```
tdm::rad3<T> TwistSwingLogic::EvaluateJointsFromJoints::__anon298058db0402(int jointIdx)
```

Лямбда AST · строки 339–346

```
338 Захват лямбды — [&]
340 Объявляет — const int base = jointIdx * stride + 3;
341 Возвращает tdm::rad3<T> { tdm::rad<T>(inVals[base + 0]), tdm::rad<T>(inVals[base + 1]), tdm::rad<T>(inVals[base + 2]) }
```

<a id="sym-488470"></a>

## TwistSwingLogic::EvaluateJointsFromRawControls

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 406 · function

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

<a id="sym-488471"></a>

## TwistSwingLogic::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 465 · function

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

<a id="sym-488472"></a>

## TwistSwingLogic::Write

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/TwistSwingLogic.cpp, строка 512 · function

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

<a id="sym-488473"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rbfs)
```

Границы Ctags · строки 6–9

```
8 Пустое тело функции.
```

<a id="sym-488474"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 11 · function

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverRecipe & recipe,pma::MemoryResource * memRes)
```

AST · строки 11–12

```
11 Инициализирует — : RBFSolverBase(recipe, memRes)
11 Пустое тело функции.
```

<a id="sym-488475"></a>

## AdditiveRBFSolver::AdditiveRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 14 · function

```
AdditiveRBFSolver::AdditiveRBFSolver(const RBFSolverBase * other)
```

AST · строки 14–17

```
14 Инициализирует — : RBFSolverBase(*other)
15 Пустое тело функции.
```

<a id="sym-488476"></a>

## AdditiveRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 19 · function

```
RBFSolverType AdditiveRBFSolver::getSolverType() const
```

AST · строки 19–21

```
20 Возвращает RBFSolverType::Additive
```

<a id="sym-488477"></a>

## AdditiveRBFSolver::solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/AdditiveRBFSolver.cpp, строка 23 · function

```
void AdditiveRBFSolver::solve(dna::ArrayView<float> input,dna::ArrayView<float>,dna::ArrayView<float> outputWeights) const
```

AST · строки 23–28

```
24 Вызывает convertInput(input)
25 Вызывает getDistanceWeight(targets, input, outputWeights, radius)
27 Вызывает normalizeAndCutOff(outputWeights)
```

<a id="sym-488478"></a>

## __anonc3ccea010111::decompose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 16 · function

```
bool __anonc3ccea010111::decompose(Matrix<float> & a,pma::Vector<std::size_t> & permute)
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

<a id="sym-488479"></a>

## __anonc3ccea010111::substitute

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 82 · function

```
void __anonc3ccea010111::substitute(const Matrix<float> & a,const pma::Vector<std::size_t> & permute,pma::Vector<float> & b)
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

<a id="sym-488480"></a>

## __anonc3ccea010111::invert

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 108 · function

```
void __anonc3ccea010111::invert(Matrix<float> & m)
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

<a id="sym-488481"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 128 · function

```
InterpolativeRBFSolver::InterpolativeRBFSolver(pma::MemoryResource * memRes)
```

AST · строки 128–130

```
128 Инициализирует — : RBFSolverBase(memRes), coefficients{memRes}
129 Пустое тело функции.
```

<a id="sym-488482"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 132 · function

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

<a id="sym-488483"></a>

## InterpolativeRBFSolver::InterpolativeRBFSolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 161 · function

```
InterpolativeRBFSolver::InterpolativeRBFSolver(InterpolativeRBFSolver * other)
```

AST · строки 161–165

```
161 Инициализирует — : RBFSolverBase{*other}, coefficients{other->coefficients}
163 Пустое тело функции.
```

<a id="sym-488484"></a>

## InterpolativeRBFSolver::getSolverType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 167 · function

```
RBFSolverType InterpolativeRBFSolver::getSolverType() const
```

AST · строки 167–169

```
168 Возвращает RBFSolverType::Interpolative
```

<a id="sym-488485"></a>

## InterpolativeRBFSolver::solve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 171 · function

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

<a id="sym-488486"></a>

## InterpolativeRBFSolver::solve::__anonc3ccea010202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 177 · function

```
InterpolativeRBFSolver::solve::__anonc3ccea010202(float value, float low, float high)
```

Лямбда AST · строки 177–179

```
177 Захват лямбды — []
178 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-488487"></a>

## InterpolativeRBFSolver::getCoefficients

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/InterpolativeRBFSolver.cpp, строка 192 · function

```
const Matrix<float> & InterpolativeRBFSolver::getCoefficients() const
```

Границы Ctags · строки 192–194

```
193 Возвращает coefficients
```

<a id="sym-488488"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::rbfs)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-488489"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 16 · function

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

<a id="sym-488490"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 27 · function

```
RBFSolver * RBFSolver::create(pma::MemoryResource * memRes)
```

AST · строки 27–30

```
28 Объявляет — pma::PolyAllocator<InterpolativeRBFSolver> alloc{memRes};
29 Возвращает alloc.newObject(memRes)
```

<a id="sym-488491"></a>

## RBFSolver::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 32 · function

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

<a id="sym-488492"></a>

## RBFSolver::destroy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolver.cpp, строка 43 · function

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

<a id="sym-488493"></a>

## __anoncc8680f60111::pow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 25 · prototype

```
float __anoncc8680f60111::pow(float base)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0489.md#sym-488494) · [вариант 2](symbols-0489.md#sym-488495)

<a id="sym-488494"></a>

## __anoncc8680f60111::pow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 28 · function

```
float __anoncc8680f60111::pow(float base)
```

AST · строки 28–30

```
29 Возвращает base
```

<a id="sym-488495"></a>

## __anoncc8680f60111::pow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 33 · function

```
float __anoncc8680f60111::pow(float base)
```

AST · строки 33–35

```
34 Возвращает base * pow<Exponent - 1u>(base)
```

<a id="sym-488496"></a>

## __anoncc8680f60111::dotProduct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 37 · function

```
float __anoncc8680f60111::dotProduct(dna::ConstArrayView<float> qA,dna::ConstArrayView<float> qB)
```

AST · строки 37–39

```
38 Возвращает qA[0] * qB[0] + qA[1] * qB[1] + qA[2] * qB[2] + qA[3] * qB[3]
```

<a id="sym-488497"></a>

## __anoncc8680f60111::getArcLength

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 41 · function

```
float __anoncc8680f60111::getArcLength(dna::ConstArrayView<float> qA,dna::ConstArrayView<float> qB)
```

AST · строки 41–48

```
42 Вызывает assert(qA.size() == qB.size() && qB.size() == 4u)
43 Объявляет — float dotSqr = pow<2>(dotProduct(qA, qB));
44 Если (dotSqr > 1.0f)
45   Возвращает 0.0f
47 Возвращает std::acos((2 * dotSqr) - 1.0f)
```

<a id="sym-488498"></a>

## __anoncc8680f60111::getSwing

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 51 · prototype

```
void __anoncc8680f60111::getSwing(dna::ArrayView<float> q)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0489.md#sym-488499) · [вариант 2](symbols-0489.md#sym-488500) · [вариант 3](symbols-0489.md#sym-488501)

<a id="sym-488499"></a>

## __anoncc8680f60111::getSwing

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 54 · function

```
void __anoncc8680f60111::getSwing(dna::ArrayView<float> q)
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

<a id="sym-488500"></a>

## __anoncc8680f60111::getSwing

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 66 · function

```
void __anoncc8680f60111::getSwing(dna::ArrayView<float> q)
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

<a id="sym-488501"></a>

## __anoncc8680f60111::getSwing

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 78 · function

```
void __anoncc8680f60111::getSwing(dna::ArrayView<float> q)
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

<a id="sym-488502"></a>

## __anoncc8680f60111::getTwist

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 90 · function

```
void __anoncc8680f60111::getTwist(dna::ArrayView<float> q)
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

<a id="sym-488503"></a>

## __anoncc8680f60111::DistanceMethodFunctor::getDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 107 · function

```
void __anoncc8680f60111::DistanceMethodFunctor::getDistance(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> rawControlValues,dna::ArrayView<float> intermediateWeights)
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

<a id="sym-488504"></a>

## __anoncc8680f60111::DistanceMethodFunctor::getDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 124 · function

```
void __anoncc8680f60111::DistanceMethodFunctor::getDistance(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> rawControlValues,dna::ArrayView<float> intermediateWeights)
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

<a id="sym-488505"></a>

## __anoncc8680f60111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 151 · function

```
float __anoncc8680f60111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 151–154

```
152 Записывает в value значение 1.0f - (value / kernelWidth)
153 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-488506"></a>

## __anoncc8680f60111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 160 · function

```
float __anoncc8680f60111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 160–163

```
161 Записывает в value значение 1.0f - pow<3>(value / kernelWidth)
162 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-488507"></a>

## __anoncc8680f60111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 169 · function

```
float __anoncc8680f60111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 169–172

```
170 Записывает в value значение 1.0f - pow<5>(value / kernelWidth)
171 Возвращает value > 0.0f ? value : 0.0f
```

<a id="sym-488508"></a>

## __anoncc8680f60111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 178 · function

```
float __anoncc8680f60111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

AST · строки 178–180

```
179 Возвращает std::exp(-value / pow<2>(kernelWidth))
```

<a id="sym-488509"></a>

## __anoncc8680f60111::WeightMethodFunctor::getWeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 186 · function

```
float __anoncc8680f60111::WeightMethodFunctor::getWeight(float value,float kernelWidth)
```

Возвращает результат std::exp с аргументами -2.0f * value / kernelWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает std::exp(-2.0f * value / kernelWidth)
```

<a id="sym-488510"></a>

## __anoncc8680f60111::getDistanceFun

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 202 · function

```
DistanceFun __anoncc8680f60111::getDistanceFun(RBFDistanceMethod distanceMethod)
```

AST · строки 202–207

```
203 Если (distanceMethod == RBFDistanceMethod::Euclidean)
204   Возвращает D<RBFDistanceMethod::Euclidean>::getDistance
206 Возвращает D<RBFDistanceMethod::Quaternion>::getDistance
```

<a id="sym-488511"></a>

## __anoncc8680f60111::DistanceWeightFunctor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 211 · function

```
void __anoncc8680f60111::DistanceWeightFunctor::operator ()(dna::ConstArrayView<AlignedVector<float>> targets,dna::ConstArrayView<float> input,dna::ArrayView<float> intermediateWeights,float kernelWidth)
```

AST · строки 211–219

```
215 Вызывает TDistanceFunctionProvider::getDistance(targets, input, intermediateWeights)
216 Цикл — for (std::size_t ti = 0u; ti < targets.size(); ++ti)
217   Записывает в intermediateWeights[ti] значение TWeightFunctionProvider::getWeight(intermediateWeights[ti], kernelWidth)
```

<a id="sym-488512"></a>

## __anoncc8680f60111::getDistanceWeightFun

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 223 · function

```
DistanceWeightFun __anoncc8680f60111::getDistanceWeightFun(RBFFunctionType weightMethod,RBFDistanceMethod distanceMethod)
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

<a id="sym-488513"></a>

## __anoncc8680f60111::getInputConvertFun

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 266 · function

```
InputConvertFun __anoncc8680f60111::getInputConvertFun(RBFDistanceMethod distanceMethod)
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

<a id="sym-488514"></a>

## __anoncc8680f60111::getInputConvertFun::__anoncc8680f60202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 270 · function

```
__anoncc8680f60111::getInputConvertFun::__anoncc8680f60202(dna::ArrayView<float> input)
```

Лямбда AST · строки 270–272

```
270 Захват лямбды — []
271 Возвращает input
```

<a id="sym-488515"></a>

## __anoncc8680f60111::getInputConvertFun::__anoncc8680f60302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 274 · function

```
__anoncc8680f60111::getInputConvertFun::__anoncc8680f60302(dna::ArrayView<float> input)
```

Лямбда AST · строки 274–280

```
274 Захват лямбды — []
275 Вызывает assert(input.size() % 4 == 0)
276 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
277   Вызывает getTwist<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-488516"></a>

## __anoncc8680f60111::getInputConvertFun::__anoncc8680f60402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 283 · function

```
__anoncc8680f60111::getInputConvertFun::__anoncc8680f60402(dna::ArrayView<float> input)
```

Лямбда AST · строки 283–288

```
283 Захват лямбды — []
284 Вызывает assert(input.size() % 4 == 0)
285 Цикл — for (std::size_t qi = {}; qi < input.size(); qi += 4ul)
286   Вызывает getSwing<TTwistAxis>(input.subview(qi, 4ul))
```

<a id="sym-488517"></a>

## __anoncc8680f60111::getInputConvertFun

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 292 · function

```
InputConvertFun __anoncc8680f60111::getInputConvertFun(RBFDistanceMethod distanceMethod,TwistAxis axis)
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

<a id="sym-488518"></a>

## RBFSolverBase::~RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 307 · prototype

```
RBFSolverBase::~RBFSolverBase()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488519"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 309 · function

```
RBFSolverBase::RBFSolverBase(pma::MemoryResource * memRes)
```

AST · строки 309–320

```
309 Инициализирует — : targets{memRes}, targetScale{memRes}, getDistanceWeight{}, convertInput{}, radius{}, weightThreshold{}, distanceMethod{}, weightFunction{}, normalizeMethod{}, twistAxis{}
319 Пустое тело функции.
```

<a id="sym-488520"></a>

## RBFSolverBase::RBFSolverBase

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 322 · function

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

<a id="sym-488521"></a>

## RBFSolverBase::getMemoryResource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 363 · function

```
pma::MemoryResource * RBFSolverBase::getMemoryResource() const
```

AST · строки 363–365

```
364 Возвращает targets.get_allocator().getMemoryResource()
```

<a id="sym-488522"></a>

## RBFSolverBase::normalizeAndCutOff

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 367 · function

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

<a id="sym-488523"></a>

## RBFSolverBase::getTarget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 387 · function

```
dna::ConstArrayView<float> RBFSolverBase::getTarget(std::uint16_t targetIndex) const
```

AST · строки 387–392

```
388 Если (targetIndex < targets.size())
389   Возвращает targets[targetIndex]
391 Возвращает {}
```

<a id="sym-488524"></a>

## RBFSolverBase::getTargetCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 394 · function

```
std::uint16_t RBFSolverBase::getTargetCount() const
```

AST · строки 394–396

```
395 Возвращает static_cast<std::uint16_t>(targets.size())
```

<a id="sym-488525"></a>

## RBFSolverBase::getTargetScales

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 398 · function

```
dna::ConstArrayView<float> RBFSolverBase::getTargetScales() const
```

AST · строки 398–400

```
399 Возвращает targetScale
```

<a id="sym-488526"></a>

## RBFSolverBase::getRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 402 · function

```
float RBFSolverBase::getRadius() const
```

AST · строки 402–404

```
403 Возвращает radius
```

<a id="sym-488527"></a>

## RBFSolverBase::getWeightThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 406 · function

```
float RBFSolverBase::getWeightThreshold() const
```

AST · строки 406–408

```
407 Возвращает weightThreshold
```

<a id="sym-488528"></a>

## RBFSolverBase::getDistanceMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 410 · function

```
RBFDistanceMethod RBFSolverBase::getDistanceMethod() const
```

AST · строки 410–412

```
411 Возвращает distanceMethod
```

<a id="sym-488529"></a>

## RBFSolverBase::getWeightFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 414 · function

```
RBFFunctionType RBFSolverBase::getWeightFunction() const
```

AST · строки 414–416

```
415 Возвращает weightFunction
```

<a id="sym-488530"></a>

## RBFSolverBase::getNormalizeMethod

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 418 · function

```
RBFNormalizeMethod RBFSolverBase::getNormalizeMethod() const
```

AST · строки 418–420

```
419 Возвращает normalizeMethod
```

<a id="sym-488531"></a>

## RBFSolverBase::getTwistAxis

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/rbfs/RBFSolverBase.cpp, строка 422 · function

```
TwistAxis RBFSolverBase::getTwistAxis() const
```

AST · строки 422–424

```
423 Возвращает twistAxis
```

<a id="sym-488532"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 18 · function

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

<a id="sym-488533"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 59 · prototype

```
std::vector ReadMeshFromObjOrDNA(const std::string & filename,const std::vector<int> & meshIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-488534"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 60 · prototype

```
std::vector ReadMeshFromObjOrDNA(const std::string & filename,const std::vector<int> & meshIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-488535"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 63 · function

```
Mesh<T> ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

AST · строки 63–64

```
63 Возвращает ReadMeshFromObjOrDNA<T>(filename, std::vector<int>{ meshId }).front()
```

<a id="sym-488536"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 66 · prototype

```
Mesh ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

Реализация для этой записи пока не установлена.

<a id="sym-488537"></a>

## ReadMeshFromObjOrDNA

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 67 · prototype

```
Mesh ReadMeshFromObjOrDNA(const std::string & filename,int meshId)
```

Реализация для этой записи пока не установлена.

<a id="sym-488538"></a>

## GetObjsOrDNAsFromDirectory

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/rig/src/serialization/DirectoryMeshReader.cpp, строка 69 · function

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

<a id="sym-488539"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/Features.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0489.md#sym-488583)

<a id="sym-488540"></a>

## calib::rfm::featureMatching

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/ImageFeatures.h, строка 25 · prototype

```
std::vector<Match> calib::rfm::featureMatching(const Eigen::MatrixX<real_t> & descriptor1,const Eigen::MatrixX<real_t> & descriptor2,const Eigen::MatrixX<real_t> & keypoints1,const Eigen::MatrixX<real_t> & keypoints2,const MetaShapeCamera<real_t> & refCamera,const MetaShapeCamera<real_t> & pairCamera,real_t ratioThreshold,int & currMaxId,int offset,int featureDetectorType=0)
```

[Разбор связанной реализации](symbols-0489.md#sym-488590)

<a id="sym-488541"></a>

## calib::rfm::featureDetection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/ImageFeatures.h, строка 35 · prototype

```
void calib::rfm::featureDetection(const Eigen::MatrixX<real_t> & img,Eigen::MatrixX<real_t> & kptsMatrix,Eigen::MatrixX<real_t> & desc,size_t ptsNumThreshold=200000,int featureDetectorType=0)
```

[Разбор связанной реализации](symbols-0489.md#sym-488589)

<a id="sym-488542"></a>

## calib::rfm::triangulateMatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/ImageFeatures.h, строка 40 · prototype

```
Eigen::Vector3<real_t> calib::rfm::triangulateMatch(const MetaShapeCamera<real_t> & leftCamera,const MetaShapeCamera<real_t> & rightCamera,const Eigen::MatrixX<real_t> & leftPt,const Eigen::MatrixX<real_t> & rightPt)
```

[Разбор связанной реализации](symbols-0489.md#sym-488602)

<a id="sym-488543"></a>

## calib::rfm::createMultiViewScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/ImageFeatures.h, строка 44 · prototype

```
void calib::rfm::createMultiViewScene(const std::vector<calib::rfm::Match> & matches,const std::vector<MetaShapeCamera<real_t>> & cameras,std::vector<Eigen::MatrixX<real_t>> & cameraPoints,Eigen::MatrixX<real_t> & pts3d,std::vector<Eigen::MatrixX<real_t>> & pts3dReprojected,std::vector<std::vector<bool>> & vis,real_t reprojFilterThresh)
```

[Разбор связанной реализации](symbols-0489.md#sym-488597)

<a id="sym-488544"></a>

## calib::rfm::applyClahe

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/ImageFeatures.h, строка 51 · prototype

```
Eigen::MatrixX<real_t> calib::rfm::applyClahe(const Eigen::MatrixX<real_t> & image,int limit)
```

[Разбор связанной реализации](symbols-0489.md#sym-488598)

<a id="sym-488545"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/Matches.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0489.md#sym-488603)

<a id="sym-488546"></a>

## RobustFeatureMatcherContext::RobustFeatureMatcherContext

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 29 · prototype

```
RobustFeatureMatcherContext::RobustFeatureMatcherContext()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488547"></a>

## RobustFeatureMatcherContext::~RobustFeatureMatcherContext

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 30 · prototype

```
RobustFeatureMatcherContext::~RobustFeatureMatcherContext()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488548"></a>

## RobustFeatureMatcherContext::setParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 41 · prototype

```
void RobustFeatureMatcherContext::setParams(const RobustFeatureMatcherParams & parameters)
```

[Разбор связанной реализации](symbols-0489.md#sym-488608)

Комментарий исходника

```
@brief Sets the data description object, which contains all neccessary data: cameras, calibration and images.

@param parameters
Object representing data description
```

<a id="sym-488549"></a>

## RobustFeatureMatcherContext::getCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 49 · prototype

```
std::vector<TITAN_NAMESPACE::MetaShapeCamera<real_t>> & RobustFeatureMatcherContext::getCameras()
```

Комментарий исходника

```
@brief Get all camera models

@return
Array of CameraModel objects.
```

<a id="sym-488550"></a>

## RobustFeatureMatcherContext::getFeatureNumThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 51 · prototype

```
size_t RobustFeatureMatcherContext::getFeatureNumThreshold()
```

[Разбор связанной реализации](symbols-0489.md#sym-488611)

<a id="sym-488551"></a>

## RobustFeatureMatcherContext::setFeatureNumThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 53 · prototype

```
void RobustFeatureMatcherContext::setFeatureNumThreshold(size_t threshold)
```

[Разбор связанной реализации](symbols-0489.md#sym-488610)

<a id="sym-488552"></a>

## RobustFeatureMatcherContext::computeFeaturesAndMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 61 · prototype

```
void RobustFeatureMatcherContext::computeFeaturesAndMatches(size_t frame,const std::vector<const unsigned char * > & images)
```

[Разбор связанной реализации](symbols-0489.md#sym-488612)

Комментарий исходника

```
@brief Compute matches between stereo pair images.

@return
Vector of matches.
```

<a id="sym-488553"></a>

## RobustFeatureMatcherContext::computeFeaturesAndMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 69 · prototype

```
void RobustFeatureMatcherContext::computeFeaturesAndMatches(const std::map<size_t,std::vector<const unsigned char * >> & images)
```

[Разбор связанной реализации](symbols-0489.md#sym-488613)

Комментарий исходника

```
@brief Compute matches between list of stereo pair images.

@return
Vector of matches.
```

<a id="sym-488554"></a>

## RobustFeatureMatcherContext::getMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 77 · prototype

```
std::map<size_t,std::vector<calib::rfm::Match>> RobustFeatureMatcherContext::getMatches() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488614)

Комментарий исходника

```
@brief Get matches between images computed in computeFeaturesAndMatches() method.

@return
Vector of matches.
```

<a id="sym-488555"></a>

## RobustFeatureMatcherContext::getMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 85 · prototype

```
std::vector<calib::rfm::Match> RobustFeatureMatcherContext::getMatches(size_t frame) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488615)

Комментарий исходника

```
@brief Get matches between images computed in computeFeaturesAndMatches(size_t frame) method.

@return
Vector of matches.
```

<a id="sym-488556"></a>

## RobustFeatureMatcherContext::createScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 90 · prototype

```
void RobustFeatureMatcherContext::createScene(size_t frame)
```

[Разбор связанной реализации](symbols-0489.md#sym-488617)

Комментарий исходника

```
@brief Create multi-view scene for a frame (image points, 3d points and visibility information)
```

<a id="sym-488557"></a>

## RobustFeatureMatcherContext::createScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 95 · prototype

```
void RobustFeatureMatcherContext::createScene()
```

[Разбор связанной реализации](symbols-0489.md#sym-488616)

Комментарий исходника

```
@brief Create multi-view scene for all the matched frames (image points, 3d points and visibility information)
```

<a id="sym-488558"></a>

## RobustFeatureMatcherContext::getScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 100 · prototype

```
void RobustFeatureMatcherContext::getScene(size_t frame,Eigen::MatrixX<real_t> & outPts3d,std::vector<std::vector<bool>> & outVisibility,std::vector<Eigen::MatrixX<real_t>> & outCameraPoints,std::vector<Eigen::MatrixX<real_t>> & outPts3dReprojected) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488619)

Комментарий исходника

```
@brief get the scene of specified frame: image points, 3d reconstructions, reprojectd reconstructions and visibility
```

<a id="sym-488559"></a>

## RobustFeatureMatcherContext::getScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherContext.h, строка 109 · prototype

```
void RobustFeatureMatcherContext::getScene(std::map<size_t,Eigen::MatrixX<real_t>> & outPts3d,std::map<size_t,std::vector<std::vector<bool>>> & outVisibility,std::map<size_t,std::vector<Eigen::MatrixX<real_t>>> & outCameraPoints,std::map<size_t,std::vector<Eigen::MatrixX<real_t>>> & outPts3dReprojected) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488618)

Комментарий исходника

```
@brief get the scene of all matched frames: image points, 3d reconstructions, reprojectd reconstructions and visibility
```

<a id="sym-488560"></a>

## RobustFeatureMatcherParams::RobustFeatureMatcherParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 17 · prototype

```
RobustFeatureMatcherParams::RobustFeatureMatcherParams()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488561"></a>

## RobustFeatureMatcherParams::getCameraLabels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 26 · function

```
std::vector<std::string> RobustFeatureMatcherParams::getCameraLabels() const
```

AST · строки 26–33

```
27 Объявляет — std::vector<std::string> cameraLabels;
28 Вызывает std::transform(cameras.begin(), cameras.end(), std::back_inserter(cameraLabels), [](const Camera& camera) { return camera.name; })
32 Возвращает cameraLabels
```

<a id="sym-488562"></a>

## RobustFeatureMatcherParams::getCameraLabels::__anon61761a890102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 28 · function

```
RobustFeatureMatcherParams::getCameraLabels::__anon61761a890102(const Camera& camera)
```

Лямбда AST · строки 28–30

```
28 Захват лямбды — []
29 Возвращает camera.name
```

<a id="sym-488563"></a>

## RobustFeatureMatcherParams::getCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 35 · function

```
std::vector<Camera> RobustFeatureMatcherParams::getCameras() const
```

AST · строки 35–37

```
36 Возвращает cameras
```

<a id="sym-488564"></a>

## RobustFeatureMatcherParams::addCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 39 · function

```
void RobustFeatureMatcherParams::addCamera(const Camera & camera)
```

Передаёт управление cameras.push_back с аргументами camera. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает cameras.push_back(camera)
```

<a id="sym-488565"></a>

## RobustFeatureMatcherParams::getCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 43 · function

```
std::optional<Camera> RobustFeatureMatcherParams::getCamera(const std::string & cameraLabel)
```

AST · строки 43–54

```
44 Объявляет — std::vector<Camera>::const_iterator found = std::find_if(cameras.begin(), cameras.end(), [&cameraLabel](const Camera& camera) { return camera.name == cameraLabel; });
49 Если (found == cameras.end())
50   Возвращает std::nullopt
53 Возвращает *found
```

<a id="sym-488566"></a>

## RobustFeatureMatcherParams::getCamera::__anon61761a890202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 45 · function

```
RobustFeatureMatcherParams::getCamera::__anon61761a890202(const Camera& camera)
```

Лямбда AST · строки 45–47

```
45 Захват лямбды — [&cameraLabel]
46 Возвращает camera.name == cameraLabel
```

<a id="sym-488567"></a>

## RobustFeatureMatcherParams::getMetaShapeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 56 · function

```
const std::vector<MetaShapeCamera<real_t>> & RobustFeatureMatcherParams::getMetaShapeCameras() const
```

Границы Ctags · строки 56–58

```
57 Возвращает calibrations
```

<a id="sym-488568"></a>

## RobustFeatureMatcherParams::setMetaShapeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 60 · function

```
void RobustFeatureMatcherParams::setMetaShapeCameras(const std::vector<MetaShapeCamera<real_t>> & calibs)
```

Выполняет присваивание calibrations из calibs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–62

```
61 Записывает в calibrations значение calibs
```

<a id="sym-488569"></a>

## RobustFeatureMatcherParams::setMetaShapeCamerasFromFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 64 · function

```
void RobustFeatureMatcherParams::setMetaShapeCamerasFromFile(const std::string & inputFilePath)
```

AST · строки 64–66

```
65 Вызывает ReadMetaShapeCamerasFromJsonFile<real_t>(inputFilePath, calibrations)
```

<a id="sym-488570"></a>

## RobustFeatureMatcherParams::getReprojectionThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 68 · function

```
real_t RobustFeatureMatcherParams::getReprojectionThreshold() const
```

AST · строки 68–70

```
69 Возвращает reprojectionThreshold
```

<a id="sym-488571"></a>

## RobustFeatureMatcherParams::setReprojectionThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 72 · function

```
void RobustFeatureMatcherParams::setReprojectionThreshold(real_t reprojectionThresh)
```

Выполняет присваивание reprojectionThreshold из reprojectionThresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–74

```
73 Записывает в reprojectionThreshold значение reprojectionThresh
```

<a id="sym-488572"></a>

## RobustFeatureMatcherParams::getRatioThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 76 · function

```
real_t RobustFeatureMatcherParams::getRatioThreshold() const
```

AST · строки 76–78

```
77 Возвращает ratioThreshold
```

<a id="sym-488573"></a>

## RobustFeatureMatcherParams::setRatioThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 80 · function

```
void RobustFeatureMatcherParams::setRatioThreshold(real_t ratioThresh)
```

Выполняет присваивание ratioThreshold из ratioThresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–82

```
81 Записывает в ratioThreshold значение ratioThresh
```

<a id="sym-488574"></a>

## RobustFeatureMatcherParams::getFeatureDetectorType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 85 · function

```
int RobustFeatureMatcherParams::getFeatureDetectorType() const
```

AST · строки 85–87

```
86 Возвращает featureDetectorType
```

<a id="sym-488575"></a>

## RobustFeatureMatcherParams::setFeatureDetectorType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/RobustFeatureMatcherParams.h, строка 89 · function

```
void RobustFeatureMatcherParams::setFeatureDetectorType(int detectorType)
```

Выполняет присваивание featureDetectorType из detectorType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–91

```
90 Записывает в featureDetectorType значение detectorType
```

<a id="sym-488576"></a>

## calib::rfm::adjustNlsCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 17 · prototype

```
void calib::rfm::adjustNlsCamera(const MetaShapeCamera<real_t> & camera,Eigen::Matrix3<real_t> & K,Eigen::VectorX<real_t> & D)
```

[Разбор связанной реализации](symbols-0489.md#sym-488620)

<a id="sym-488577"></a>

## calib::rfm::computeEuclidDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 18 · prototype

```
real_t calib::rfm::computeEuclidDistance(Eigen::Vector3<real_t> point1,Eigen::Vector3<real_t> point2)
```

[Разбор связанной реализации](symbols-0489.md#sym-488621)

<a id="sym-488578"></a>

## calib::rfm::getCameraPairs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 19 · prototype

```
std::vector<std::vector<size_t>> calib::rfm::getCameraPairs(const std::vector<Camera * > & cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-488579"></a>

## calib::rfm::findCameraByLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 20 · prototype

```
MetaShapeCamera<real_t> calib::rfm::findCameraByLabel(std::vector<MetaShapeCamera<real_t>> cameras,std::string cameraLabel,int & id)
```

[Разбор связанной реализации](symbols-0489.md#sym-488623)

<a id="sym-488580"></a>

## calib::rfm::compareCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 23 · prototype

```
bool calib::rfm::compareCalibrations(std::vector<MetaShapeCamera<real_t>> cameras,std::vector<MetaShapeCamera<real_t>> priorCameras,const real_t angleThreshold,const real_t distanceThreshold)
```

[Разбор связанной реализации](symbols-0489.md#sym-488622)

<a id="sym-488581"></a>

## calib::rfm::tagToId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 27 · prototype

```
std::map<std::string,size_t> calib::rfm::tagToId(const std::vector<MetaShapeCamera<real_t>> & cameras)
```

[Разбор связанной реализации](symbols-0489.md#sym-488626)

<a id="sym-488582"></a>

## calib::rfm::writePly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/include/robustfeaturematcher/UtilsCamera.h, строка 28 · prototype

```
void calib::rfm::writePly(const Eigen::MatrixX<real_t> & points3d)
```

[Разбор связанной реализации](symbols-0489.md#sym-488627)

<a id="sym-488583"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/Features.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–30

```
14 Объявляет — std::vector<std::string> cameraLabels = appData.getCameraLabels();
15 Цикл — for (int i = 0; i < int(cameraLabels.size()); i++)
17   Операция — std::cout << "Processing camera: " << cameraLabels[i] << std::endl
19   Объявляет — const Eigen::MatrixX<real_t>& image = images[i];
20   Объявляет — Eigen::MatrixX<real_t> imageClahe = calib::rfm::applyClahe(image, 12);
22   Объявляет — Eigen::MatrixX<real_t> kptsMatrix, desc;
23   Вызывает calib::rfm::featureDetection(imageClahe, kptsMatrix, desc, ptsNumThreshold, appData.getFeatureDetectorType())
25   Вызывает kptsMatrices.push_back(kptsMatrix)
26   Вызывает descriptors.push_back(desc)
28   Операция — std::cout << "Detected: " << kptsMatrix.rows() << std::endl
```

<a id="sym-488584"></a>

## calib::rfm::ratioTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 25 · prototype

```
std::vector<cv::DMatch> calib::rfm::ratioTest(const std::vector<std::vector<cv::DMatch>> & matches,real_t ratio)
```

[Разбор связанной реализации](symbols-0489.md#sym-488599)

<a id="sym-488585"></a>

## calib::rfm::symmetryTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 26 · prototype

```
std::vector<cv::DMatch> calib::rfm::symmetryTest(const std::vector<cv::DMatch> & goodMatches1,const std::vector<cv::DMatch> & goodMatches2)
```

[Разбор связанной реализации](symbols-0489.md#sym-488600)

<a id="sym-488586"></a>

## calib::rfm::pointLineDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 27 · prototype

```
real_t calib::rfm::pointLineDistance(cv::Point2f point,cv::Vec3f line)
```

[Разбор связанной реализации](symbols-0489.md#sym-488601)

<a id="sym-488587"></a>

## calib::rfm::nonMaxSupression

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 29 · function

```
void calib::rfm::nonMaxSupression(std::vector<cv::KeyPoint> & kpts,size_t winSize,size_t imgWidth,size_t imgHeight)
```

AST · строки 29–56

```
30 Объявляет — std::vector<cv::KeyPoint> suppresedKpts;
32 Цикл — for (int j = static_cast<int>(winSize) / 2; j < static_cast<int>(imgHeight - winSize); j += static_cast<int>(winSize))
33   Цикл — for (int i = static_cast<int>(winSize) / 2; i < static_cast<int>(imgWidth - winSize); i += static_cast<int>(winSize))
34     Объявляет — cv::Point2i blockCenter = cv::Point2i(i, j);
35     Объявляет — cv::KeyPoint blockKeypoint;
36     Объявляет — bool hasKeypoint = false;
37     Объявляет — real_t maxResponse = -1e-6;
38     Цикл — for (size_t k = 0; k < kpts.size(); ++k)
39       Объявляет — auto currentKeypoint = kpts[k];
40       Если ((abs(currentKeypoint.pt.x - blockCenter.x) <= winSize / 2) && (abs(currentKeypoint.pt.y - blockCenter.y) <= winSize / 2))
42         Если (currentKeypoint.response > maxResponse)
43           Записывает в maxResponse значение currentKeypoint.response
44           Записывает в blockKeypoint значение currentKeypoint
45           Записывает в hasKeypoint значение true
49     Если (hasKeypoint)
50       Вызывает suppresedKpts.push_back(blockKeypoint)
55 Записывает в kpts значение suppresedKpts
```

<a id="sym-488588"></a>

## calib::rfm::compareKeypoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 58 · function

```
bool calib::rfm::compareKeypoints(cv::KeyPoint lhs,cv::KeyPoint rhs)
```

Результат определяет оператор > для левого операнда lhs.response и правого операнда rhs.response.

AST · строки 58–60

```
59 Возвращает lhs.response > rhs.response
```

<a id="sym-488589"></a>

## calib::rfm::featureDetection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 62 · function

```
void calib::rfm::featureDetection(const Eigen::MatrixX<real_t> & img,Eigen::MatrixX<real_t> & kptsMatrix,Eigen::MatrixX<real_t> & desc,size_t ptsNumThreshold,int featureDetectorType)
```

AST · строки 62–100

```
67 Объявляет — cv::Mat cvImage, cvdesc;
68 Вызывает cv::eigen2cv(img, cvImage)
69 Вызывает cvImage.convertTo(cvImage, CV_8U)
71 Объявляет — std::vector<cv::Point2f> kptsPoints;
72 Объявляет — std::vector<cv::KeyPoint> kpts;
73 Объявляет — cv::Ptr<cv::Feature2D> detector;
75 Если (featureDetectorType == 1)
76   Записывает в detector значение cv::AKAZE::create()
77 Иначе
78   Записывает в detector значение cv::SIFT::create(static_cast<int>(ptsNumThreshold))
81 Вызывает detector->detect(cvImage, kpts)
82 Вызывает nonMaxSupression(kpts, 8, cvImage.cols, cvImage.rows)
83 Если (kpts.size() > ptsNumThreshold)
84   Вызывает std::sort(kpts.begin(), kpts.end(), compareKeypoints)
85   Объявляет — int delta = static_cast<int>(kpts.size() - ptsNumThreshold);
86   Вызывает kpts.erase(kpts.end() - delta, kpts.end())
89 Вызывает detector->compute(cvImage, kpts, cvdesc)
90 Вызывает cv::KeyPoint::convert(kpts, kptsPoints, std::vector<int>())
92 Объявляет — Eigen::MatrixX<real_t> pointmatrix(kptsPoints.size(), 2);
93 Цикл — for (size_t i = 0; i < kptsPoints.size(); ++i)
94   Записывает в pointmatrix(i, 0) значение (kptsPoints[i].x)
95   Записывает в pointmatrix(i, 1) значение (kptsPoints[i].y)
97 Записывает в kptsMatrix значение pointmatrix
98 Вызывает cvdesc.convertTo(cvdesc, CV_64F)
99 Вызывает cv::cv2eigen(cvdesc, desc)
```

<a id="sym-488590"></a>

## calib::rfm::featureMatching

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 102 · function

```
std::vector<Match> calib::rfm::featureMatching(const Eigen::MatrixX<real_t> & descriptor1,const Eigen::MatrixX<real_t> & descriptor2,const Eigen::MatrixX<real_t> & keypoints1,const Eigen::MatrixX<real_t> & keypoints2,const MetaShapeCamera<real_t> & refCamera,const MetaShapeCamera<real_t> & pairCamera,real_t ratioThreshold,int & currMaxId,int offset,int featureDetectorType)
```

AST · строки 102–159

```
113 Вызывает CARBON_ASSERT((keypoints1.size() != 0) && (keypoints2.size() != 0), "Input image container is empty." )
114 Объявляет — cv::Mat descriptor1cv, descriptor2cv;
115 Вызывает cv::eigen2cv(descriptor1, descriptor1cv)
116 Вызывает cv::eigen2cv(descriptor2, descriptor2cv)
118 Объявляет — cv::Ptr<cv::DescriptorMatcher> matcher;
119 Если (featureDetectorType == 1)
120   Вызывает descriptor1cv.convertTo(descriptor1cv, CV_8U)
121   Вызывает descriptor2cv.convertTo(descriptor2cv, CV_8U)
122   Записывает в matcher значение cv::DescriptorMatcher::create(cv::DescriptorMatcher::MatcherType::BRUTEFORCE_HAMMING)
123 Иначе
124   Вызывает descriptor1cv.convertTo(descriptor1cv, CV_32F)
125   Вызывает descriptor2cv.convertTo(descriptor2cv, CV_32F)
126   Записывает в matcher значение cv::DescriptorMatcher::create(cv::DescriptorMatcher::MatcherType::BRUTEFORCE)
129 Объявляет — std::vector<std::vector<cv::DMatch> > knnMatches12, knnMatches21;
130 Объявляет — std::vector<cv::DMatch> newKnn12, newKnn21;
131 Объявляет — std::vector<cv::Point2f> matches;
132 Объявляет — std::vector<Match> matchesF;
134 Вызывает matcher->knnMatch(descriptor1cv, descriptor2cv, knnMatches12, 2)
135 Вызывает matcher->knnMatch(descriptor2cv, descriptor1cv, knnMatches21, 2)
137 Записывает в newKnn12 значение ratioTest(knnMatches12, ratioThreshold)
138 Записывает в newKnn21 значение ratioTest(knnMatches21, ratioThreshold)
140 Объявляет — std::vector<cv::DMatch> goodMatches = symmetryTest(newKnn12, newKnn21);
144 Объявляет — std::vector<cv::Point2f> srcPts, dstPts;
145 Цикл — for (auto it = goodMatches.begin(); it != goodMatches.end(); ++it)
146   Объявляет — Match ma;
147   Записывает в ma.keypointLeft значение keypoints1.row(it->queryIdx)
148   Записывает в ma.keypointRight значение keypoints2.row(it->trainIdx)
149   Записывает в ma.matchId значение (it->queryIdx) + offset
150   Записывает в ma.refCamera значение refCamera
151   Записывает в ma.pairCamera значение pairCamera
152   Вызывает matchesF.push_back(ma)
153   Если (int(ma.matchId) > currMaxId)
154     Записывает в currMaxId значение static_cast<int>(ma.matchId)
158 Возвращает matchesF
```

<a id="sym-488591"></a>

## calib::rfm::points2dToCameraPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 161 · function

```
void calib::rfm::points2dToCameraPoints(std::vector<std::vector<cv::Point2f>> points2d,size_t numCameras,std::vector<Eigen::MatrixX<real_t>> & cameraPoints)
```

AST · строки 161–171

```
163 Цикл — for (size_t j = 0; j < numCameras; ++j)
164   Объявляет — Eigen::MatrixX<real_t> p2d1(points2d.size(), 2);
165   Цикл — for (size_t i = 0; i < points2d.size(); ++i)
166     Записывает в p2d1(i, 0) значение (points2d[i][j].x)
167     Записывает в p2d1(i, 1) значение (points2d[i][j].y)
169   Вызывает cameraPoints.push_back(std::move(p2d1))
```

<a id="sym-488592"></a>

## calib::rfm::points3dFromCvToMat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 173 · function

```
void calib::rfm::points3dFromCvToMat(std::vector<cv::Point3f> points3d,Eigen::MatrixX<real_t> & pts3d)
```

AST · строки 173–180

```
174 Вызывает pts3d.resize(points3d.size(), 3)
175 Цикл — for (size_t i = 0; i < points3d.size(); ++i)
176   Записывает в pts3d(i, 0) значение (points3d[i].x)
177   Записывает в pts3d(i, 1) значение (points3d[i].y)
178   Записывает в pts3d(i, 2) значение (points3d[i].z)
```

<a id="sym-488593"></a>

## calib::rfm::repackVisibility

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 182 · function

```
void calib::rfm::repackVisibility(const std::vector<std::vector<bool>> & inputVis,size_t numCameras,std::vector<std::vector<bool>> & outputVis)
```

AST · строки 182–196

```
186 Цикл — for (size_t i = 0; i < numCameras; ++i)
188   Объявляет — std::vector<bool> cameraVis;
189   Цикл — for (size_t j = 0; j < inputVis.size(); ++j)
191     Вызывает cameraVis.push_back(inputVis[j][i])
194   Вызывает outputVis.push_back(std::move(cameraVis))
```

<a id="sym-488594"></a>

## calib::rfm::findMatchById

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 198 · function

```
std::vector<calib::rfm::Match> calib::rfm::findMatchById(size_t matchId,const std::vector<calib::rfm::Match> & matches)
```

AST · строки 198–211

```
200 Объявляет — std::vector<calib::rfm::Match> matchVis;
201 Объявляет — auto it = matches.begin();
202 Цикл с условием — while (it != matches.end())
203   Если (it->matchId == matchId)
204     Вызывает matchVis.push_back(*it)
205     Операция — it++
206   Иначе
207     Операция — it++
210 Возвращает matchVis
```

<a id="sym-488595"></a>

## calib::rfm::getUniqueMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 213 · function

```
void calib::rfm::getUniqueMatches(std::vector<calib::rfm::Match> matches,std::vector<size_t> & indices)
```

AST · строки 213–223

```
215 Цикл — for (size_t i = 0; i < matches.size(); ++i)
216   Объявляет — Match match = matches[i];
217   Объявляет — size_t id = matches[i].matchId;
218   Вызывает indices.push_back(id)
221 Вызывает std::sort(indices.begin(), indices.end())
222 Вызывает indices.erase(std::unique(indices.begin(), indices.end()), indices.end())
```

<a id="sym-488596"></a>

## calib::rfm::checkMatchReprojection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 225 · function

```
bool calib::rfm::checkMatchReprojection(const Match & match,real_t reprojectionThresh,Eigen::Vector3<real_t> & pt3d)
```

AST · строки 225–257

```
226 Объявляет — MetaShapeCamera<real_t> refCamera = match.refCamera;
227 Объявляет — MetaShapeCamera<real_t> pairCamera = match.pairCamera;
228 Объявляет — Eigen::MatrixX<real_t> p2d1 = match.keypointLeft;
229 Объявляет — Eigen::MatrixX<real_t> p2d2 = match.keypointRight;
230 Записывает в pt3d значение calib::rfm::triangulateMatch(refCamera, pairCamera, p2d1, p2d2)
232 Объявляет — Eigen::Matrix3<real_t> refIntrinsics, pairIntrinsics;
233 Объявляет — Eigen::VectorX<real_t> refDistortion, pairDistortion;
235 Вызывает calib::rfm::adjustNlsCamera(refCamera, refIntrinsics, refDistortion)
236 Вызывает calib::rfm::adjustNlsCamera(pairCamera, pairIntrinsics, pairDistortion)
238 Объявляет — auto reproj2d1 = projectPointOnImagePlane(pt3d, refIntrinsics, refDistortion, refCamera.Extrinsics().Matrix());
242 Объявляет — auto reproj2d2 = projectPointOnImagePlane(pt3d, pairIntrinsics, pairDistortion, pairCamera.Extrinsics().Matrix());
247 Объявляет — real_t leftMse = sqrt((p2d1(0) - reproj2d1(0)) * (p2d1(0) - reproj2d1(0)) + (p2d1(1) - reproj2d1(1)) * (p2d1(1) - reproj2d1(1)));
249 Объявляет — real_t rightMse = sqrt((p2d2(0) - reproj2d2(0)) * (p2d2(0) - reproj2d2(0)) + (p2d2(1) - reproj2d2(1)) * (p2d2(1) - reproj2d2(1)));
252 Если ((leftMse > reprojectionThresh) || (rightMse > reprojectionThresh))
253   Возвращает false
256 Возвращает true
```

<a id="sym-488597"></a>

## calib::rfm::createMultiViewScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 259 · function

```
void calib::rfm::createMultiViewScene(const std::vector<calib::rfm::Match> & matches,const std::vector<MetaShapeCamera<real_t>> & cameras,std::vector<Eigen::MatrixX<real_t>> & cameraPoints,Eigen::MatrixX<real_t> & pts3d,std::vector<Eigen::MatrixX<real_t>> & pts3dReprojected,std::vector<std::vector<bool>> & vis,real_t reprojFilterThresh)
```

AST · строки 259–353

```
263 Объявляет — std::vector<cv::Point3f> points3d;
264 Объявляет — std::vector<std::vector<cv::Point2f>> points2d;
265 Объявляет — std::vector<std::vector<cv::Point2f>> points3dReprojected;
266 Объявляет — std::vector<std::vector<bool>> visibility;
267 Объявляет — cv::Point3f p3d;
268 Объявляет — std::vector<calib::rfm::Match> matchesById;
269 Объявляет — std::vector<size_t> indices;
270 Объявляет — std::map<std::string, size_t> camerasId = tagToId(cameras);
271 Вызывает getUniqueMatches(matches, indices)
273 Цикл — for (size_t i = 0; i < indices.size(); ++i)
274   Объявляет — std::vector<bool> matchVis(cameras.size(), false);
275   Объявляет — std::vector<cv::Point2f> matchCoords(cameras.size());
276   Объявляет — std::vector<cv::Point2f> reprojectedCoords(cameras.size());
277   Объявляет — Eigen::Vector3<real_t> pt3d;
278   Объявляет — Eigen::MatrixX<real_t> reproj2d1, reproj2d2;
280   Записывает в matchesById значение findMatchById(indices[i], matches)
281   Если (!checkMatchReprojection(matchesById[0], reprojFilterThresh, pt3d))
282     Переходит к следующей итерации — continue;
285   Записывает в p3d.x значение (float)pt3d[0]
286   Записывает в p3d.y значение (float)pt3d[1]
287   Записывает в p3d.z значение (float)pt3d[2]
289   Цикл — for (size_t j = 0; j < matchesById.size(); j++)
291     Объявляет — Match match = matchesById[j];
292     Объявляет — auto refIt = camerasId.find(match.refCamera.Label());
293     Объявляет — size_t ref = refIt->second;
294     Объявляет — auto pairIt = camerasId.find(match.pairCamera.Label());
295     Объявляет — size_t pair = pairIt->second;
297     Если (match.refCamera.Label() != matchesById[0].refCamera.Label())
298       Переходит к следующей итерации — continue;
301     Объявляет — auto pairCamera = match.pairCamera;
302     Объявляет — auto refCamera = match.refCamera;
304     Записывает в matchCoords[ref].x значение (float)match.keypointLeft[0]
305     Записывает в matchCoords[ref].y значение (float)match.keypointLeft[1]
307     Объявляет — Eigen::MatrixX<real_t> p2d1 = match.keypointLeft;
308     Объявляет — Eigen::MatrixX<real_t> p2d2 = match.keypointRight;
310     Объявляет — Eigen::Matrix3<real_t> refIntrinsics;
311     Объявляет — Eigen::VectorX<real_t> refDistortion;
312     Вызывает calib::rfm::adjustNlsCamera(refCamera, refIntrinsics, refDistortion)
313     Объявляет — Eigen::Matrix3<real_t> pairIntrinsics;
314     Объявляет — Eigen::VectorX<real_t> pairDistortion;
315     Вызывает calib::rfm::adjustNlsCamera(pairCamera, pairIntrinsics, pairDistortion)
317     Записывает в matchVis[ref] значение true
318     Записывает в reproj2d1 значение projectPointOnImagePlane(pt3d, refIntrinsics, refDistortion, refCamera.Extrinsics().Matrix())
323     Записывает в reproj2d2 значение projectPointOnImagePlane(pt3d, pairIntrinsics, pairDistortion, pairCamera.Extrinsics().Matrix())
328     Записывает в reprojectedCoords[ref].x значение (float)reproj2d1(0)
329     Записывает в reprojectedCoords[ref].y значение (float)reproj2d1(1)
331     Объявляет — real_t rightMse = sqrt((p2d2(0) - reproj2d2(0)) * (p2d2(0) - reproj2d2(0)) + (p2d2(1) - reproj2d2(1)) * (p2d2(1) - reproj2d2(1)));
335     Если (rightMse < reprojFilterThresh)
336       Записывает в matchVis[pair] значение true
337       Записывает в matchCoords[pair].x значение (float)match.keypointRight[0]
338       Записывает в matchCoords[pair].y значение (float)match.keypointRight[1]
339       Записывает в reprojectedCoords[pair].x значение (float)reproj2d2(0)
340       Записывает в reprojectedCoords[pair].y значение (float)reproj2d2(1)
343   Вызывает visibility.push_back(matchVis)
344   Вызывает points2d.push_back(matchCoords)
345   Вызывает points3d.push_back(p3d)
346   Вызывает points3dReprojected.push_back(reprojectedCoords)
349 Вызывает points2dToCameraPoints(points2d, cameras.size(), cameraPoints)
350 Вызывает points2dToCameraPoints(points3dReprojected, cameras.size(), pts3dReprojected)
351 Вызывает points3dFromCvToMat(points3d, pts3d)
352 Вызывает repackVisibility(visibility, cameras.size(), vis)
```

<a id="sym-488598"></a>

## calib::rfm::applyClahe

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 355 · function

```
Eigen::MatrixX<real_t> calib::rfm::applyClahe(const Eigen::MatrixX<real_t> & image,int limit)
```

AST · строки 355–366

```
356 Объявляет — cv::Mat cvImage, dst;
357 Вызывает cv::eigen2cv(image, cvImage)
358 Объявляет — cv::Ptr<cv::CLAHE> clahe = cv::createCLAHE();
359 Вызывает clahe->setClipLimit(limit)
360 Вызывает cvImage.convertTo(cvImage, CV_8U)
361 Вызывает clahe->apply(cvImage, dst)
362 Объявляет — Eigen::MatrixX<real_t> eigenImage;
363 Вызывает cv::cv2eigen(dst, eigenImage)
365 Возвращает eigenImage
```

<a id="sym-488599"></a>

## calib::rfm::ratioTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 368 · function

```
std::vector<cv::DMatch> calib::rfm::ratioTest(const std::vector<std::vector<cv::DMatch>> & matches,real_t ratio)
```

AST · строки 368–376

```
369 Объявляет — std::vector<cv::DMatch> goodMatches;
370 Цикл — for (size_t i = 0; i < matches.size(); i++)
371   Если (matches[i][0].distance < ratio * matches[i][1].distance)
372     Вызывает goodMatches.push_back(matches[i][0])
375 Возвращает goodMatches
```

<a id="sym-488600"></a>

## calib::rfm::symmetryTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 378 · function

```
std::vector<cv::DMatch> calib::rfm::symmetryTest(const std::vector<cv::DMatch> & goodMatches1,const std::vector<cv::DMatch> & goodMatches2)
```

AST · строки 378–390

```
379 Объявляет — std::vector<cv::DMatch> newMatches;
380 Цикл — for (size_t i = 0; i < goodMatches1.size(); i++)
381   Цикл — for (size_t j = 0; j < goodMatches2.size(); j++)
382     Если ((goodMatches1[i].queryIdx == goodMatches2[j].trainIdx) && (goodMatches2[j].queryIdx == goodMatches1[i].trainIdx))
384       Вызывает newMatches.push_back(cv::DMatch(goodMatches1[i].queryIdx, goodMatches1[i].trainIdx, goodMatches1[i].distance))
385       Выходит из ближайшего цикла или switch — break;
389 Возвращает newMatches
```

<a id="sym-488601"></a>

## calib::rfm::pointLineDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 392 · function

```
real_t calib::rfm::pointLineDistance(cv::Point2f point,cv::Vec3f line)
```

AST · строки 392–396

```
393 Объявляет — real_t distance = std::fabs(line(0) * point.x + line(1) * point.y + line(2)) / std::sqrt(line(0) * line(0) + line(1) * line( 1));
395 Возвращает distance
```

<a id="sym-488602"></a>

## calib::rfm::triangulateMatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/ImageFeatures.cpp, строка 398 · function

```
Eigen::Vector3<real_t> calib::rfm::triangulateMatch(const MetaShapeCamera<real_t> & leftCamera,const MetaShapeCamera<real_t> & rightCamera,const Eigen::MatrixX<real_t> & p2d1,const Eigen::MatrixX<real_t> & p2d2)
```

AST · строки 398–414

```
401 Объявляет — Affine<real_t, 3, 3> T1a = leftCamera.Extrinsics();
402 Объявляет — Affine<real_t, 3, 3> T2a = rightCamera.Extrinsics();
403 Объявляет — Eigen::MatrixX<real_t> T1 = T1a.Matrix();
404 Объявляет — Eigen::MatrixX<real_t> T2 = T2a.Matrix();
405 Объявляет — Eigen::Matrix3<real_t> K1 = leftCamera.Intrinsics();
406 Объявляет — Eigen::Matrix3<real_t> K2 = rightCamera.Intrinsics();
408 Объявляет — Eigen::Vector2<real_t> p2d1Undistorted = leftCamera.Undistort(p2d1);
409 Объявляет — Eigen::Vector2<real_t> p2d2Undistorted = leftCamera.Undistort(p2d2);
410 Объявляет — std::optional<Eigen::MatrixX<real_t>> pt3D = calib::triangulatePoint(p2d1Undistorted, p2d2Undistorted, K1, K2, T1, T2);
411 Объявляет — Eigen::Vector3<real_t> point3d = pt3D.value();
413 Возвращает point3d
```

<a id="sym-488603"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/Matches.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–47

```
15 Объявляет — std::vector<std::string> cameraLabels = appData.getCameraLabels();
16 Объявляет — real_t ratioThreshold = appData.getRatioThreshold();
18 Объявляет — std::vector<int> visitedByRef;
19 Объявляет — int currMaxId = 0;
20 Цикл — for (int refId = 0; refId < int(cameraLabels.size()); refId++)
22   Вызывает visitedByRef.push_back(refId)
23   Объявляет — int offset = currMaxId;
24   Цикл — for (int j = 0; j < int(cameraLabels.size()); j++)
26     Объявляет — int pairId = j;
27     Объявляет — bool visited = std::find(std::begin(visitedByRef), std::end(visitedByRef), pairId) != std::end(visitedByRef);
28     Если ((refId == pairId) || (visited))
30       Переходит к следующей итерации — continue;
33     Объявляет — std::vector<calib::rfm::Match> maybeMatches = calib::rfm::featureMatching(descriptors[refId], descriptors[pairId], kptsMatrices[refId], kptsMatrices[pairId], cameras[refId], cameras[pairId], ratioThreshold, currMaxId, offset, appData.getFeatureDetectorType());
43     Вызывает matches.insert(matches.end(), maybeMatches.begin(), maybeMatches.end())
44     Операция — std::cout << cameraLabels[refId] << " " << cameraLabels[pairId] << " potential matches: " << maybeMatches.size() << std::endl
```

<a id="sym-488604"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 16 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 16–29

```
20 Объявляет — int count = 0;
21 Цикл — for (size_t i = 0; i < array.size(); i++)
23   Если (array[i] != 0)
25     Операция — count++
28 Возвращает count
```

<a id="sym-488605"></a>

## reorganizeByVisibility

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 31 · function

```
void reorganizeByVisibility(Eigen::MatrixX<real_t> & imagePoints,const std::vector<bool> & vis)
```

AST · строки 31–45

```
33 Объявляет — int visSize = countNonZero(vis);
34 Объявляет — Eigen::MatrixX<real_t> newImgPoints(visSize, 2);
35 Объявляет — int counter = 0;
36 Цикл — for (size_t i = 0; i < vis.size(); i++)
38   Если (vis[i] == 1)
40     Записывает в newImgPoints.row(counter) значение imagePoints.row(i)
41     Операция — counter++
44 Записывает в imagePoints значение newImgPoints
```

<a id="sym-488606"></a>

## drawPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 47 · function

```
void drawPoints(const Eigen::MatrixX<real_t> & image1,Eigen::MatrixX<real_t> p2d,Eigen::MatrixX<real_t> reproj2d,Eigen::MatrixX<real_t> reproj2dBa,const std::vector<bool> & vis,const std::string & filename)
```

AST · строки 47–76

```
54 Объявляет — cv::Mat cvImage1;
55 Объявляет — cv::Mat cvImage1bgr;
56 Вызывает cv::eigen2cv(image1, cvImage1)
57 Вызывает cvImage1.convertTo(cvImage1, CV_8U)
59 Вызывает cv::cvtColor(cvImage1, cvImage1bgr, cv::COLOR_GRAY2BGR)
61 Вызывает reorganizeByVisibility(p2d, vis)
62 Вызывает reorganizeByVisibility(reproj2d, vis)
63 Вызывает reorganizeByVisibility(reproj2dBa, vis)
65 Цикл — for (int i = 0; i < reproj2d.rows(); ++i)
68   Вызывает cv::circle(cvImage1bgr, cv::Point2f((float)p2d(i, 0), (float)p2d(i, 1)), 2, cv::Scalar(0, 255, 0), cv::FILLED, 8, 0)
70   Вызывает cv::circle(cvImage1bgr, cv::Point2f((float)reproj2d(i, 0), (float)reproj2d(i, 1)), 4, cv::Scalar(255, 0, 0), 1, 8, 0)
72   Вызывает cv::circle(cvImage1bgr, cv::Point2f((float)reproj2dBa(i, 0), (float)reproj2dBa(i, 1)), 4, cv::Scalar(0, 0, 255), 1, 8, 0)
74 Вызывает cv::imwrite(filename, cvImage1bgr)
```

<a id="sym-488607"></a>

## Compare

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 78 · function

```
bool Compare(const calib::rfm::Match & a,const calib::rfm::Match & b)
```

Результат определяет оператор < для левого операнда a.matchId и правого операнда b.matchId.

AST · строки 78–81

```
80 Возвращает a.matchId < b.matchId
```

<a id="sym-488608"></a>

## RobustFeatureMatcherContext::setParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 83 · function

```
void RobustFeatureMatcherContext::setParams(const RobustFeatureMatcherParams & parameters)
```

AST · строки 83–103

```
85 Записывает в params значение parameters
87 Объявляет — const std::vector<MetaShapeCamera<real_t>>& allCameras = params.getMetaShapeCameras();
88 Объявляет — std::vector<std::string> cameraLabels = params.getCameraLabels();
90 Объявляет — std::vector<MetaShapeCamera<real_t>> selectedCameras;
91 Цикл — for (size_t i = 0; i < cameraLabels.size(); ++i)
93   Цикл — for (size_t j = 0; j < allCameras.size(); ++j)
95     Если (cameraLabels[i] == allCameras[j].Label())
97       Вызывает selectedCameras.push_back(allCameras[j])
102 Записывает в cameras значение selectedCameras
```

<a id="sym-488609"></a>

## RobustFeatureMatcherContext::getCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 105 · function

```
std::vector<MetaShapeCamera<real_t>> & RobustFeatureMatcherContext::getCameras()
```

Границы Ctags · строки 105–108

```
107 Возвращает cameras
```

<a id="sym-488610"></a>

## RobustFeatureMatcherContext::setFeatureNumThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 110 · function

```
void RobustFeatureMatcherContext::setFeatureNumThreshold(size_t threshold)
```

Выполняет присваивание ptsNumThreshold из threshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в ptsNumThreshold значение threshold
```

<a id="sym-488611"></a>

## RobustFeatureMatcherContext::getFeatureNumThreshold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 115 · function

```
size_t RobustFeatureMatcherContext::getFeatureNumThreshold()
```

AST · строки 115–118

```
117 Возвращает ptsNumThreshold
```

<a id="sym-488612"></a>

## RobustFeatureMatcherContext::computeFeaturesAndMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 120 · function

```
void RobustFeatureMatcherContext::computeFeaturesAndMatches(size_t frame,const std::vector<const unsigned char * > & images)
```

AST · строки 120–147

```
122 Объявляет — std::vector<Eigen::MatrixX<real_t>> eigenImages;
124 Если (params.getCameras().empty())
126   Выбрасывает исключение — throw std::runtime_error("Cameras are not initialized");
129 Объявляет — RobustFeatureMatcherParams::Camera firstCamera = params.getCameras()[0];
130 Объявляет — int32_t height = firstCamera.height;
131 Объявляет — int32_t width = firstCamera.width;
133 Перебор — for (const unsigned char* image : images)
135   Объявляет — cv::Mat cvImage(height, width, CV_8U, (void*)image);
137   Вызывает cvImage.convertTo(cvImage, CV_64F)
139   Объявляет — Eigen::MatrixX<real_t> out;
140   Вызывает cv::cv2eigen(cvImage, out)
142   Вызывает eigenImages.push_back(std::move(out))
145 Вызывает computeImageFeatures(eigenImages, params, kptsMatrices[frame], descriptors[frame], ptsNumThreshold)
146 Вызывает computeMatches(kptsMatrices[frame], descriptors[frame], cameras, params, matches[frame])
```

<a id="sym-488613"></a>

## RobustFeatureMatcherContext::computeFeaturesAndMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 149 · function

```
void RobustFeatureMatcherContext::computeFeaturesAndMatches(const std::map<size_t,std::vector<const unsigned char * >> & images)
```

AST · строки 149–155

```
151 Перебор — for (const auto& stereoPairImage : images)
153   Вызывает computeFeaturesAndMatches(stereoPairImage.first, stereoPairImage.second)
```

<a id="sym-488614"></a>

## RobustFeatureMatcherContext::getMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 157 · function

```
std::map<size_t,std::vector<calib::rfm::Match>> RobustFeatureMatcherContext::getMatches() const
```

AST · строки 157–160

```
159 Возвращает matches
```

<a id="sym-488615"></a>

## RobustFeatureMatcherContext::getMatches

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 162 · function

```
std::vector<calib::rfm::Match> RobustFeatureMatcherContext::getMatches(size_t frame) const
```

Возвращает результат matches.at с аргументами frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает matches.at(frame)
```

<a id="sym-488616"></a>

## RobustFeatureMatcherContext::createScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 167 · function

```
void RobustFeatureMatcherContext::createScene()
```

AST · строки 167–175

```
170 Перебор — for (const auto& matchesFrame : matches)
172   Объявляет — const auto frame = matchesFrame.first;
173   Вызывает createScene(frame)
```

<a id="sym-488617"></a>

## RobustFeatureMatcherContext::createScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 177 · function

```
void RobustFeatureMatcherContext::createScene(size_t frame)
```

AST · строки 177–186

```
179 Вызывает calib::rfm::createMultiViewScene(matches[frame], cameras, cameraPoints[frame], pts3d[frame], pts3dReprojected[frame], visibility[frame], params.getReprojectionThreshold())
```

<a id="sym-488618"></a>

## RobustFeatureMatcherContext::getScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 188 · function

```
void RobustFeatureMatcherContext::getScene(std::map<size_t,Eigen::MatrixX<real_t>> & outPts3d,std::map<size_t,std::vector<std::vector<bool>>> & outVisibility,std::map<size_t,std::vector<Eigen::MatrixX<real_t>>> & outCameraPoints,std::map<size_t,std::vector<Eigen::MatrixX<real_t>>> & outPts3dReprojected) const
```

AST · строки 188–197

```
193 Записывает в outPts3d значение pts3d
194 Записывает в outVisibility значение visibility
195 Записывает в outCameraPoints значение cameraPoints
196 Записывает в outPts3dReprojected значение pts3dReprojected
```

<a id="sym-488619"></a>

## RobustFeatureMatcherContext::getScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/RobustFeatureMatcherContext.cpp, строка 199 · function

```
void RobustFeatureMatcherContext::getScene(size_t frame,Eigen::MatrixX<real_t> & outPts3d,std::vector<std::vector<bool>> & outVisibility,std::vector<Eigen::MatrixX<real_t>> & outCameraPoints,std::vector<Eigen::MatrixX<real_t>> & outPts3dReprojected) const
```

AST · строки 199–209

```
205 Записывает в outPts3d значение pts3d.at(frame)
206 Записывает в outVisibility значение visibility.at(frame)
207 Записывает в outCameraPoints значение cameraPoints.at(frame)
208 Записывает в outPts3dReprojected значение pts3dReprojected.at(frame)
```

<a id="sym-488620"></a>

## calib::rfm::adjustNlsCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 13 · function

```
void calib::rfm::adjustNlsCamera(const MetaShapeCamera<real_t> & camera,Eigen::Matrix3<real_t> & K,Eigen::VectorX<real_t> & D)
```

AST · строки 13–25

```
14 Объявляет — Eigen::Matrix3<real_t> intrinsics = camera.Intrinsics();
15 Объявляет — Eigen::Vector2 <real_t> skew = camera.Skew();
16 Обновляет intrinsics(0, 0) операцией += с skew[0]
17 Записывает в intrinsics(0, 1) значение skew[1]
18 Записывает в K значение intrinsics
20 Объявляет — Eigen::VectorX<real_t> radialD = camera.RadialDistortion();
21 Объявляет — Eigen::VectorX<real_t> tangentialD = camera.TangentialDistortion();
22 Объявляет — Eigen::VectorX<real_t> distortionCV(5);
23 Операция — distortionCV << radialD[0], radialD[1], tangentialD[1], tangentialD[0], radialD[2]
24 Записывает в D значение distortionCV
```

<a id="sym-488621"></a>

## calib::rfm::computeEuclidDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 27 · function

```
real_t calib::rfm::computeEuclidDistance(Eigen::Vector3<real_t> point1,Eigen::Vector3<real_t> point2)
```

AST · строки 27–31

```
28 Объявляет — real_t estDistance = static_cast<real_t>(sqrt(std::pow((point1[0] - point2[0]), 2) + pow((point1[1] - point2[1]), 2) + std::pow((point1[2] - point2[2]), 2)));
30 Возвращает estDistance
```

<a id="sym-488622"></a>

## calib::rfm::compareCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 33 · function

```
bool calib::rfm::compareCalibrations(std::vector<MetaShapeCamera<real_t>> cameras,std::vector<MetaShapeCamera<real_t>> priorCameras,const real_t angleThreshold,const real_t distanceThreshold)
```

AST · строки 33–81

```
37 Перебор — for (auto& cam : cameras)
38   Перебор — for (auto& priorCam : priorCameras)
39     Если (cam.Label() == priorCam.Label())
40       Объявляет — Affine<real_t, 3, 3> extrinsics = cam.Extrinsics();
41       Объявляет — Affine<real_t, 3, 3> priorExtrinsics = priorCam.Extrinsics();
43       Объявляет — Eigen::MatrixX<real_t> T = extrinsics.Translation();
44       Объявляет — Eigen::MatrixX<real_t> priorT = priorExtrinsics.Translation();
45       Объявляет — real_t diff = computeEuclidDistance(T, priorT);
46       Если (diff > distanceThreshold)
47         Операция — std::cout << "Camera " << cam.Label() << " has translation offset: " << diff << " compared to prior calibration" << std::endl
49         Возвращает false
52       Объявляет — Eigen::Matrix3<real_t> R = extrinsics.Linear();
53       Объявляет — Eigen::Vector3<real_t> euler = R.eulerAngles(2, 1, 0);
54       Объявляет — Eigen::Matrix3<real_t> priorR = priorExtrinsics.Linear();
55       Объявляет — Eigen::Vector3<real_t> priorEuler = priorR.eulerAngles(2, 1, 0);
56       Объявляет — real_t diffX = abs(euler[0] - priorEuler[0]);
57       Объявляет — real_t diffY = abs(euler[1] - priorEuler[1]);
58       Объявляет — real_t diffZ = abs(euler[2] - priorEuler[2]);
60       Если (diffX > angleThreshold)
61         Операция — std::cout << "Camera " << cam.Label() << " has X rotation offset: " << diffX << " compared to prior calibration" << std::endl
63         Возвращает false
66       Если (diffY > angleThreshold)
67         Операция — std::cout << "Camera " << cam.Label() << " has Y rotation offset: " << diffY << " compared to prior calibration" << std::endl
69         Возвращает false
72       Если (diffZ > angleThreshold)
73         Операция — std::cout << "Camera " << cam.Label() << " has Z rotation offset: " << diffZ << " compared to prior calibration" << std::endl
75         Возвращает false
80 Возвращает true
```

<a id="sym-488623"></a>

## calib::rfm::findCameraByLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 83 · function

```
MetaShapeCamera<real_t> calib::rfm::findCameraByLabel(std::vector<MetaShapeCamera<real_t>> cameras,std::string cameraLabel,int & id)
```

AST · строки 83–98

```
86 Объявляет — MetaShapeCamera<real_t> camera;
87 Цикл — for (size_t i = 0; i < cameras.size(); i++)
88   Объявляет — std::string labelExt = cameras[i].Label();
89   Объявляет — size_t extension = labelExt.find_last_of(".");
90   Объявляет — std::string label = labelExt.substr(0, extension);
91   Если (label == cameraLabel)
92     Записывает в id значение int(i)
93     Записывает в camera значение cameras[i]
97 Возвращает camera
```

<a id="sym-488624"></a>

## calib::rfm::cameraDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 101 · function

```
real_t calib::rfm::cameraDistance(MetaShapeCamera<real_t> camera1,MetaShapeCamera<real_t> camera2)
```

AST · строки 101–107

```
102 Объявляет — Eigen::Vector3<real_t> t1 = camera1.Extrinsics().Translation();
103 Объявляет — Eigen::Vector3<real_t> t2 = camera2.Extrinsics().Translation();
104 Объявляет — real_t distance = static_cast<real_t>(sqrt(pow((t1[0] - t2[0]), 2) + pow((t1[1] - t2[1]), 2) + pow((t1[2] - t2[2]), 2)));
106 Возвращает distance
```

<a id="sym-488625"></a>

## calib::rfm::getCameraPairs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 109 · function

```
std::vector<std::vector<size_t>> calib::rfm::getCameraPairs(const std::vector<MetaShapeCamera<real_t>> & cameras)
```

AST · строки 109–147

```
110 Объявляет — std::vector<std::vector<size_t> > pairs;
111 Объявляет — int firstId = -1;
112 Объявляет — int secId = -1;
113 Объявляет — int thirdId = -1;
114 Объявляет — real_t first, sec, third;
115 Цикл — for (size_t j = 0; j < cameras.size(); j++)
116   Объявляет — std::vector<size_t> pairCameras;
117   Записывает в first значение sec = third = 10000.
118   Цикл — for (int i = 0; i < (int)cameras.size(); i++)
119     Объявляет — real_t distance = calib::rfm::cameraDistance(cameras[j], cameras[i]);
120     Если (distance != 0)
121       Если (distance < first)
122         Записывает в third значение sec
123         Записывает в thirdId значение secId
124         Записывает в sec значение first
125         Записывает в secId значение firstId
126         Записывает в first значение distance
127         Записывает в firstId значение i
128       Иначе
128         Если (distance < sec)
129           Записывает в third значение sec
130           Записывает в thirdId значение secId
131           Записывает в sec значение distance
132           Записывает в secId значение i
133         Иначе
133           Если (distance < third)
134             Записывает в third значение distance
135             Записывает в thirdId значение i
136           Иначе
137             Выходит из ближайшего цикла или switch — break;
141   Вызывает pairCameras.push_back(firstId)
142   Вызывает pairCameras.push_back(secId)
143   Вызывает pairCameras.push_back(thirdId)
144   Вызывает pairs.push_back(pairCameras)
146 Возвращает pairs
```

<a id="sym-488626"></a>

## calib::rfm::tagToId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 149 · function

```
std::map<std::string,size_t> calib::rfm::tagToId(const std::vector<MetaShapeCamera<real_t>> & cameras)
```

AST · строки 149–155

```
150 Объявляет — std::map<std::string, size_t> camerasMap;
151 Цикл — for (size_t i = 0; i < cameras.size(); i++)
152   Записывает в camerasMap[cameras[i].Label()] значение i
154 Возвращает camerasMap
```

<a id="sym-488627"></a>

## calib::rfm::writePly

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/robustfeaturematcher/src/UtilsCamera.cpp, строка 157 · function

```
void calib::rfm::writePly(const Eigen::MatrixX<real_t> & points3d)
```

AST · строки 157–172

```
158 Объявляет — std::ofstream file;
159 Вызывает file.open("file.ply")
160 Операция — file << "ply\n"
161 Операция — file << "format ascii 1.0\n"
162 Операция — file << "element vertex " << points3d.rows() << "\n"
163 Операция — file << "property float x\n"
164 Операция — file << "property float y\n"
165 Операция — file << "property float z\n"
166 Операция — file << "end_header\n"
167 Цикл — for (int i = 0; i < points3d.rows(); ++i)
168   Операция — file << points3d.row(i).col(0) << " " << points3d.row(i).col(1) << " " << points3d.row(i).col(2) << "\n"
170 Вызывает file.close()
```

<a id="sym-488628"></a>

## FMetaHumanCalibrationLibModule::GetVersion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanCalibrationLib.h, строка 14 · prototype

```
UE_API FString FMetaHumanCalibrationLibModule::GetVersion()
```

[Разбор связанной реализации](symbols-0485.md#sym-484607)

<a id="sym-488629"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::FMetaHumanRobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 20 · prototype

```
UE_API UE::Wrappers::FMetaHumanRobustFeatureMatcher::FMetaHumanRobustFeatureMatcher()
```

[Разбор связанной реализации](symbols-0485.md#sym-484610)

<a id="sym-488630"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 29 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init(const TArray<FCameraCalibration> & InCameraCalibrations,double InReprojectionThreshold=5.0,double InRatioThreshold=0.75)
```

[Разбор связанной реализации](symbols-0485.md#sym-484611)

Комментарий исходника

```
Initialize robust feature matcher.
@param[in] InCameraCalibrations An array of camera calibrations
@param[in] InReprojectionThreshold Max allowed reprojection error (in pixels) to consider a 3D-2D correspondence
@param[in] InRatioThreshold Ratio used for comparing best match distance to second-best; keeps match if sufficiently better
@returns True if initialization is successful, False otherwise.
```

<a id="sym-488631"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 40 · prototype

```
UE_INTERNAL UE_API bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init(const FString & InCameraCalibrationFile,double InReprojectionThreshold=5.0,double InRatioThreshold=0.75)
```

Комментарий исходника

```
Initialize robust feature matcher.
@param[in] InCameraCalibrationFile Camera Calibration file
@param[in] InReprojectionThreshold Max allowed reprojection error (in pixels) to consider a 3D-2D correspondence
@param[in] InRatioThreshold Ratio used for comparing best match distance to second-best; keeps match if sufficiently better
@returns True if initialization is successful, False otherwise.
```

<a id="sym-488632"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 51 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::AddCamera(const FString & InCameraName,int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0485.md#sym-484613)

Комментарий исходника

```
Adds a footage information for the camera.
@param[in] InCameraName Name of the camera used for calibration
@param[in] InWidth Image width
@param[in] InHeight Image height
@returns True if adding is successful, False otherwise.
```

<a id="sym-488633"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 59 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::DetectFeatures(int64 InFrame,const TArray<const unsigned char * > & InImages)
```

[Разбор связанной реализации](symbols-0485.md#sym-484614)

Комментарий исходника

```
Detects the matching features for the cameras.
@param[in] InFrame Frame index
@param[in] InImages Image data for all cameras for a specified frame
@returns True if matching is successful, False otherwise.
```

<a id="sym-488634"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::GetFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanRobustFeatureMatcher.h, строка 69 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::GetFeatures(int64 InFrame,TArray<FVector> & OutPoints3d,TArray<TArray<FVector2D>> & OutCameraPoints,TArray<TArray<FVector2D>> & OutPoints3dReprojected)
```

[Разбор связанной реализации](symbols-0485.md#sym-484615)

Комментарий исходника

```
Provides the matching features for the cameras.
@param[in] InFrame Frame index
@param[out] OutPoints3d Triangulated 3D coordinates of calibration target points in stereo camera frame
@param[out] OutCameraPoints 2D detected points in each image
@param[out] OutPoints3dReprojected 2D points obtained by projecting Points3D back into the image using camera calibration
@returns True if matching is successful, False otherwise.
```

<a id="sym-488635"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::FMetaHumanStereoCalibrator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 18 · prototype

```
UE_API UE::Wrappers::FMetaHumanStereoCalibrator::FMetaHumanStereoCalibrator()
```

[Разбор связанной реализации](symbols-0485.md#sym-484618)

<a id="sym-488636"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 27 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanStereoCalibrator::Init(uint32 PatternWidth,uint32 PatternHeight,float SquareSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484619)

Комментарий исходника

```
Initialize multi camera calibration.
@param[in] InPatternWidth The number of inner corners on the chessboard pattern wide
@param[in] InPatternHeight The number of inner corners on the chessboard pattern high
@param[in] InPatternSquareSize The size of the square on the chessboard pattern in cm
@returns True if initialization is successful, False otherwise.
```

<a id="sym-488637"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 36 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanStereoCalibrator::AddCamera(const FString & InCameraName,uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-0485.md#sym-484620)

Комментарий исходника

```
Adds a camera view used for calibration
@param[in] InCameraName The name of the camera view
@param[in] InWidth The width of the camera image in pixels
@param[in] InHeight The height of the camera image in pixels
@returns True if successful, false upon any error.
```

<a id="sym-488638"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 46 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanStereoCalibrator::DetectPattern(const FString & InCameraName,const unsigned char * InImage,TArray<FVector2D> & OutCornerPoints,double & OutChessboardSharpness)
```

[Разбор связанной реализации](symbols-0485.md#sym-484621)

Комментарий исходника

```
Detects the corner points in the image of a chessboard pattern. Calculates an average sharpness of the corner points in the image 
@param[in] InCameraName The name of the camera view
@param[in] InImage The image of the chessboard pattern
@param[out] OutPoints The corner points detected in the image
@param[out] OutChessboardSharpness The estimated sharpness of the corner points in the image points detected in the image
@returns True if successful, false if chessboard pattern is not detected.
```

<a id="sym-488639"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 55 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanStereoCalibrator::Calibrate(const TArray<TMap<FString,TArray<FVector2D>>> & InPointsPerCameraPerFrame,TArray<FCameraCalibration> & OutCalibrations,double & OutMse)
```

[Разбор связанной реализации](symbols-0485.md#sym-484622)

Комментарий исходника

```
Calibrates the intrinsics and extrinsics of the added cameras
@param[in] InCornerPointsPerCameraPerFrame The detected corner points per camera per frame
@param[out] OutCalibrations A array of the calibrated cameras
@param[out] OutMSE The reprojection error from the calibration
@returns True if successful, false upon any error.
```

<a id="sym-488640"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::ExportCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Public/MetaHumanStereoCalibrator.h, строка 63 · prototype

```
UE_API bool UE::Wrappers::FMetaHumanStereoCalibrator::ExportCalibrations(const TArray<FCameraCalibration> & InCalibrations,const FString & ExportFilepath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484623)

Комментарий исходника

```
Exports the results of Calibrate to a json file
@param[in] InCalibrations A array of the calibrated cameras
@param[in] InExportFilepath The filepath the calibration json will be written to
@returns True if successful, false upon any error.
```

<a id="sym-488641"></a>

## FMetaHumanCharacterAssetsSection::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 27 · function

```
bool FMetaHumanCharacterAssetsSection::operator ==(const FMetaHumanCharacterAssetsSection & Other) const
```

AST · строки 27–33

```
29 Возвращает (ContentDirectoryToMonitor.Path == Other.ContentDirectoryToMonitor.Path && SlotName == Other.SlotName && ClassesToFilter == Other.ClassesToFilter)
```

<a id="sym-488642"></a>

## UE::MetaHuman::CompressAndUpdateBulkData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 58 · function

```
void UE::MetaHuman::CompressAndUpdateBulkData(UE::Serialization::FEditorBulkData & InBulkData,const FSharedBuffer & InBuffer,UObject * InOwner)
```

AST · строки 58–62

```
60 Объявляет — FCompressedBuffer CompressedPayLoad = FCompressedBuffer::Compress(InBuffer);
61 Вызывает InBulkData.UpdatePayload(CompressedPayLoad, InOwner)
```

<a id="sym-488643"></a>

## UE::MetaHuman::CompressAndUpdateBulkData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 64 · function

```
void UE::MetaHuman::CompressAndUpdateBulkData(UE::Serialization::FEditorBulkData & InBulkData,FMemoryView InData,UObject * InOwner)
```

AST · строки 64–68

```
66 Объявляет — FSharedBuffer Payload = FSharedBuffer::Clone(InData);
67 Вызывает CompressAndUpdateBulkData(InBulkData, Payload, InOwner)
```

<a id="sym-488644"></a>

## UE::MetaHuman::GetBufferBulkData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 70 · function

```
FSharedBuffer UE::MetaHuman::GetBufferBulkData(const UE::Serialization::FEditorBulkData & InBulkData)
```

AST · строки 70–81

```
72 Объявляет — FSharedBuffer PayloadData;
74 Если (InBulkData.HasPayloadData())
76   Объявляет — TSharedFuture<FSharedBuffer> PayloadFuture = InBulkData.GetPayload();
77   Записывает в PayloadData значение PayloadFuture.Get()
80 Возвращает PayloadData
```

<a id="sym-488645"></a>

## UMetaHumanCharacter::UMetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 84 · function

```
UMetaHumanCharacter::UMetaHumanCharacter()
```

AST · строки 84–115

```
88 Перебор — for (EFaceTextureType TextureType : TEnumRange<EFaceTextureType>())
90   Вызывает SynthesizedFaceTexturesData.Add(TextureType)
93 Перебор — for (EBodyTextureType TextureType : TEnumRange<EBodyTextureType>())
95   Вызывает HighResBodyTexturesData.Add(TextureType)
98 Если (!HasAnyFlags(RF_ClassDefaultObject))
100   Записывает в InternalCollection значение CreateDefaultSubobject<UMetaHumanCollection>(TEXT("InternalCollection"))
101   Вызывает InternalCollection->SetFlags(RF_Public)
103   Ветка препроцессора — #if WITH_EDITORONLY_DATA
104     Записывает в ThumbnailAux_CharacterBody значение CreateDefaultSubobject<UMetaHumanCharacterThumbnailAux>(UE::MetaHuman::ThumbnailObjectName::CharacterBody.GetData())
105     Записывает в ThumbnailAux_Face значение CreateDefaultSubobject<UMetaHumanCharacterThumbnailAux>(UE::MetaHuman::ThumbnailObjectName::Face.GetData())
106     Записывает в ThumbnailAux_Body значение CreateDefaultSubobject<UMetaHumanCharacterThumbnailAux>(UE::MetaHuman::ThumbnailObjectName::Body.GetData())
109   Ветка препроцессора — #if WITH_EDITOR
112     Вызывает InternalCollection->OnPipelineChanged.AddUObject(this, &UMetaHumanCharacter::ConfigureCollection)
```

<a id="sym-488646"></a>

## UMetaHumanCharacter::PostInitProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 118 · function

```
void UMetaHumanCharacter::PostInitProperties()
```

AST · строки 118–132

```
120 Вызывает Super::PostInitProperties()
122 Вызывает ConfigureCollection()
128 Если (!HasAnyFlags(RF_ClassDefaultObject) && AssemblySettings.NameOverride.IsEmpty())
130   Записывает в AssemblySettings.NameOverride значение GetName()
```

<a id="sym-488647"></a>

## UMetaHumanCharacter::PostLoad

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 134 · function

```
void UMetaHumanCharacter::PostLoad()
```

AST · строки 134–139

```
136 Вызывает Super::PostLoad()
138 Вызывает ConfigureCollection()
```

<a id="sym-488648"></a>

## UMetaHumanCharacter::PostRename

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 141 · function

```
void UMetaHumanCharacter::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 141–154

```
143 Вызывает Super::PostRename(OldOuter, OldName)
149 Если (!HasAnyFlags(RF_ClassDefaultObject) && (AssemblySettings.NameOverride.IsEmpty() || AssemblySettings.NameOverride == OldName.ToString()))
152   Записывает в AssemblySettings.NameOverride значение GetName()
```

<a id="sym-488649"></a>

## UMetaHumanCharacter::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 156 · function

```
void UMetaHumanCharacter::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 156–168

```
158 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
160 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
161 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
163 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanCharacter, WardrobePaths) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanCharacter, WardrobePaths))
166   Вызывает OnWardrobePathsChanged.Broadcast()
```

<a id="sym-488650"></a>

## UMetaHumanCharacter::PostTransacted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 170 · function

```
void UMetaHumanCharacter::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 170–183

```
172 Вызывает Super::PostTransacted(InTransactionEvent)
174 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
176   Объявляет — TArray<FName> PropertiesChanged = InTransactionEvent.GetChangedProperties();
178   Если (PropertiesChanged.Contains(GET_MEMBER_NAME_CHECKED(UMetaHumanCharacter, WardrobePaths)))
180     Вызывает OnWardrobePathsChanged.Broadcast()
```

<a id="sym-488651"></a>

## UMetaHumanCharacter::Serialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 186 · function

```
void UMetaHumanCharacter::Serialize(FArchive & InAr)
```

AST · строки 186–351

```
188 Вызывает Super::Serialize(InAr)
190 Вызывает InAr.UsingCustomVersion(FMetaHumanCharacterCustomVersion::GUID)
192 Вызывает FaceStateBulkData.Serialize(InAr, this)
193 Вызывает FaceDNABulkData.Serialize(InAr, this)
194 Вызывает BodyStateBulkData.Serialize(InAr, this)
195 Вызывает BodyDNABulkData.Serialize(InAr, this)
197 Перебор — for (TPair<EFaceTextureType, UE::Serialization::FEditorBulkData>& TextureBulkDataPair : SynthesizedFaceTexturesData)
199   Вызывает TextureBulkDataPair.Value.Serialize(InAr, this)
202 Объявляет — bool bSerializeHighResBodyTextures = true;
203 Если (InAr.IsLoading() && InAr.CustomVer(FMetaHumanCharacterCustomVersion::GUID) < FMetaHumanCharacterCustomVersion::BodyTexturesSerialized)
205   Записывает в bSerializeHighResBodyTextures значение false
208 Если (bSerializeHighResBodyTextures)
210   Перебор — for (TPair<EBodyTextureType, UE::Serialization::FEditorBulkData>& TextureBulkDataPair : HighResBodyTexturesData)
212     Вызывает TextureBulkDataPair.Value.Serialize(InAr, this)
216 Объявляет — int32 NumTargetMeshKeys = BodyTargetPoseStateBulkData.Num();
217 Если (InAr.IsSaving())
219   Если (InAr.IsObjectReferenceCollector())
222     Объявляет — bool bNeedsRehash = false;
223     Перебор — for (TPair<FMetaHumanCharacterTargetMeshKey, TUniquePtr<UE::Serialization::FEditorBulkData>>& Pair : BodyTargetPoseStateBulkData)
225       Объявляет — const FMetaHumanCharacterTargetMeshKey BeforeSerialization = Pair.Key;
226       Операция — InAr << Pair.Key
227       Обновляет bNeedsRehash операцией |= с !(Pair.Key == BeforeSerialization)
230     Если (bNeedsRehash)
232       Объявляет — TMap<FMetaHumanCharacterTargetMeshKey, TUniquePtr<UE::Serialization::FEditorBulkData>> Rehashed;
233       Вызывает Rehashed.Reserve(BodyTargetPoseStateBulkData.Num())
234       Перебор — for (TPair<FMetaHumanCharacterTargetMeshKey, TUniquePtr<UE::Serialization::FEditorBulkData>>& Pair : BodyTargetPoseStateBulkData)
236         Вызывает Rehashed.Add(MoveTemp(Pair.Key), MoveTemp(Pair.Value))
238       Записывает в BodyTargetPoseStateBulkData значение MoveTemp(Rehashed)
241   Иначе
243     Объявляет — TArray<FMetaHumanCharacterTargetMeshKey> TargetMeshKeys;
244     Вызывает BodyTargetPoseStateBulkData.GetKeys(TargetMeshKeys)
245     Вызывает TargetMeshKeys.Sort()
247     Операция — InAr << NumTargetMeshKeys
249     Перебор — for (FMetaHumanCharacterTargetMeshKey& TargetMeshKey : TargetMeshKeys)
251       Операция — InAr << TargetMeshKey
253       Если (TUniquePtr<UE::Serialization::FEditorBulkData>& BulkDataPtr = BodyTargetPoseStateBulkData.FindChecked(TargetMeshKey))
255         Вызывает BulkDataPtr->Serialize(InAr, this)
260 Иначе
260   Если (InAr.IsLoading() && InAr.CustomVer(FMetaHumanCharacterCustomVersion::GUID) >= FMetaHumanCharacterCustomVersion::BodyTargetPoseStatesSerialized)
263     Операция — InAr << NumTargetMeshKeys
265     Объявляет — constexpr int32 MaxTargetMeshKeys = 1024;
266     Если (NumTargetMeshKeys < 0 || NumTargetMeshKeys > MaxTargetMeshKeys)
268       Вызывает UE_LOGFMT(LogMetaHumanCharacter, Error, "Invalid number of target states {} loaded from serialized character data: {}", NumTargetMeshKeys, *GetPathName())
269       Вызывает InAr.SetError()
270       Завершает вызов без значения
273     Вызывает BodyTargetPoseStateBulkData.Empty(NumTargetMeshKeys)
275     Цикл — for (int32 i = 0; i < NumTargetMeshKeys; ++i)
277       Объявляет — FMetaHumanCharacterTargetMeshKey TargetMeshKey;
278       Операция — InAr << TargetMeshKey
280       Объявляет — TUniquePtr<UE::Serialization::FEditorBulkData>& BulkData = BodyTargetPoseStateBulkData.FindOrAdd(TargetMeshKey);
281       Если (!BulkData)
283         Записывает в BulkData значение MakeUnique<UE::Serialization::FEditorBulkData>()
285       Вызывает BulkData->Serialize(InAr, this)
289 Если (InAr.IsSaving())
291   Если (InAr.IsObjectReferenceCollector())
294     Объявляет — bool bNeedsRehash = false;
295     Перебор — for (TPair<FMetaHumanCharacterTargetMeshKey, TArray<float>>& Pair : FaceModelCoefficientsAtTargetPoseMap)
297       Объявляет — const FMetaHumanCharacterTargetMeshKey BeforeSerialization = Pair.Key;
298       Операция — InAr << Pair.Key
299       Обновляет bNeedsRehash операцией |= с !(Pair.Key == BeforeSerialization)
302     Если (bNeedsRehash)
304       Объявляет — TMap<FMetaHumanCharacterTargetMeshKey, TArray<float>> Rehashed;
305       Вызывает Rehashed.Reserve(FaceModelCoefficientsAtTargetPoseMap.Num())
306       Перебор — for (TPair<FMetaHumanCharacterTargetMeshKey, TArray<float>>& Pair : FaceModelCoefficientsAtTargetPoseMap)
308         Вызывает Rehashed.Add(MoveTemp(Pair.Key), MoveTemp(Pair.Value))
310       Записывает в FaceModelCoefficientsAtTargetPoseMap значение MoveTemp(Rehashed)
313   Иначе
315     Объявляет — TArray<FMetaHumanCharacterTargetMeshKey> TargetMeshKeys;
316     Вызывает FaceModelCoefficientsAtTargetPoseMap.GetKeys(TargetMeshKeys)
317     Вызывает TargetMeshKeys.Sort()
319     Объявляет — int32 NumKeys = TargetMeshKeys.Num();
320     Операция — InAr << NumKeys
322     Перебор — for (FMetaHumanCharacterTargetMeshKey& TargetMeshKey : TargetMeshKeys)
324       Операция — InAr << TargetMeshKey
325       Операция — InAr << FaceModelCoefficientsAtTargetPoseMap[TargetMeshKey]
329 Иначе
329   Если (InAr.IsLoading() && InAr.CustomVer(FMetaHumanCharacterCustomVersion::GUID) >= FMetaHumanCharacterCustomVersion::FaceModelCoefficientsAtTargetPoseSerialized)
331     Вызывает FaceModelCoefficientsAtTargetPoseMap.Empty()
333     Объявляет — int32 NumKeys = 0;
334     Операция — InAr << NumKeys
336     Объявляет — constexpr int32 MaxKeys = 1024;
337     Если (NumKeys < 0 || NumKeys > MaxKeys)
339       Вызывает UE_LOGFMT(LogMetaHumanCharacter, Error, "Invalid number of face model coefficient entries {} loaded from serialized character data: {}", NumKeys, *GetPathName())
340       Вызывает InAr.SetError()
341       Завершает вызов без значения
344     Цикл — for (int32 i = 0; i < NumKeys; ++i)
346       Объявляет — FMetaHumanCharacterTargetMeshKey TargetMeshKey;
347       Операция — InAr << TargetMeshKey
348       Операция — InAr << FaceModelCoefficientsAtTargetPoseMap.FindOrAdd(TargetMeshKey)
```

<a id="sym-488652"></a>

## UMetaHumanCharacter::IsCharacterValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 353 · function

```
bool UMetaHumanCharacter::IsCharacterValid() const
```

Возвращает результат FaceStateBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–357

```
356 Возвращает FaceStateBulkData.HasPayloadData()
```

<a id="sym-488653"></a>

## UMetaHumanCharacter::SetFaceStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 359 · function

```
void UMetaHumanCharacter::SetFaceStateData(const FSharedBuffer & InFaceStateData)
```

Передаёт управление UE::MetaHuman::CompressAndUpdateBulkData с аргументами FaceStateBulkData, InFaceStateData, this. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает UE::MetaHuman::CompressAndUpdateBulkData(FaceStateBulkData, InFaceStateData, this)
```

<a id="sym-488654"></a>

## UMetaHumanCharacter::GetFaceStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 364 · function

```
FSharedBuffer UMetaHumanCharacter::GetFaceStateData() const
```

Возвращает результат UE::MetaHuman::GetBufferBulkData с аргументами FaceStateBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает UE::MetaHuman::GetBufferBulkData(FaceStateBulkData)
```

<a id="sym-488655"></a>

## UMetaHumanCharacter::SetFaceDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 369 · function

```
void UMetaHumanCharacter::SetFaceDNABuffer(TConstArrayView<uint8> InFaceDNABuffer,bool bInHasFaceDNABlendshapes)
```

AST · строки 369–377

```
371 Вызывает FaceDNABulkData.UpdatePayload(FSharedBuffer::MakeView(InFaceDNABuffer.GetData(), InFaceDNABuffer.Num()))
372 Записывает в bHasFaceDNABlendshapes значение bInHasFaceDNABlendshapes
374 Ветка препроцессора — #if WITH_EDITOR
375   Вызывает NotifyRiggingStateChanged()
```

<a id="sym-488656"></a>

## UMetaHumanCharacter::HasFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 379 · function

```
bool UMetaHumanCharacter::HasFaceDNA() const
```

Возвращает результат FaceDNABulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает FaceDNABulkData.HasPayloadData()
```

<a id="sym-488657"></a>

## UMetaHumanCharacter::GetFaceDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 384 · function

```
TArray<uint8> UMetaHumanCharacter::GetFaceDNABuffer() const
```

AST · строки 384–396

```
386 Если (FaceDNABulkData.HasPayloadData())
388   Объявляет — TArray<uint8> DNABuffer;
389   Объявляет — FSharedBuffer Payload = FaceDNABulkData.GetPayload().Get();
390   Вызывает DNABuffer.Append((const uint8*)Payload.GetData(), Payload.GetSize())
392   Возвращает DNABuffer
395 Возвращает {}
```

<a id="sym-488658"></a>

## UMetaHumanCharacter::HasFaceDNABlendshapes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 398 · function

```
bool UMetaHumanCharacter::HasFaceDNABlendshapes() const
```

AST · строки 398–401

```
400 Возвращает bHasFaceDNABlendshapes
```

<a id="sym-488659"></a>

## UMetaHumanCharacter::SetBodyStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 403 · function

```
void UMetaHumanCharacter::SetBodyStateData(const FSharedBuffer & InBodyStateData)
```

Передаёт управление UE::MetaHuman::CompressAndUpdateBulkData с аргументами BodyStateBulkData, InBodyStateData, this. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает UE::MetaHuman::CompressAndUpdateBulkData(BodyStateBulkData, InBodyStateData, this)
```

<a id="sym-488660"></a>

## UMetaHumanCharacter::SetBodyTargetPoseStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 408 · function

```
void UMetaHumanCharacter::SetBodyTargetPoseStateData(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FSharedBuffer & InBodyStateData)
```

AST · строки 408–417

```
410 Объявляет — TUniquePtr<UE::Serialization::FEditorBulkData>& BulkData = BodyTargetPoseStateBulkData.FindOrAdd(InTargetMeshKey);
410 Операция — ;
411 Если (!BulkData)
413   Записывает в BulkData значение MakeUnique<UE::Serialization::FEditorBulkData>()
416 Вызывает UE::MetaHuman::CompressAndUpdateBulkData(*BulkData, InBodyStateData, this)
```

<a id="sym-488661"></a>

## UMetaHumanCharacter::SetTargetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 419 · function

```
void UMetaHumanCharacter::SetTargetFaceModelCoefficients(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const TArray<float> & InCoefficients)
```

AST · строки 419–422

```
421 Записывает в FaceModelCoefficientsAtTargetPoseMap.FindOrAdd(InTargetMeshKey) значение InCoefficients
```

<a id="sym-488662"></a>

## UMetaHumanCharacter::GetTargetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 424 · function

```
TArray<float> UMetaHumanCharacter::GetTargetFaceModelCoefficients(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey) const
```

AST · строки 424–431

```
426 Если (const TArray<float>* Coefficients = FaceModelCoefficientsAtTargetPoseMap.Find(InTargetMeshKey))
428   Возвращает *Coefficients
430 Возвращает {}
```

<a id="sym-488663"></a>

## UMetaHumanCharacter::GetBodyStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 433 · function

```
FSharedBuffer UMetaHumanCharacter::GetBodyStateData() const
```

Возвращает результат UE::MetaHuman::GetBufferBulkData с аргументами BodyStateBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает UE::MetaHuman::GetBufferBulkData(BodyStateBulkData)
```

<a id="sym-488664"></a>

## UMetaHumanCharacter::GetBodyTargetPoseStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 438 · function

```
FSharedBuffer UMetaHumanCharacter::GetBodyTargetPoseStateData(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey) const
```

AST · строки 438–449

```
440 Объявляет — FSharedBuffer OutBuffer;
441 Если (BodyTargetPoseStateBulkData.Contains(InTargetMeshKey))
443   Если (const TUniquePtr<UE::Serialization::FEditorBulkData>& BulkData = BodyTargetPoseStateBulkData[InTargetMeshKey])
445     Записывает в OutBuffer значение UE::MetaHuman::GetBufferBulkData(*BulkData)
448 Возвращает OutBuffer
```

<a id="sym-488665"></a>

## UMetaHumanCharacter::SetBodyDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 451 · function

```
void UMetaHumanCharacter::SetBodyDNABuffer(TConstArrayView<uint8> InBodyDNABuffer)
```

AST · строки 451–454

```
453 Вызывает BodyDNABulkData.UpdatePayload(FSharedBuffer::MakeView(InBodyDNABuffer.GetData(), InBodyDNABuffer.Num()))
```

<a id="sym-488666"></a>

## UMetaHumanCharacter::HasBodyDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 456 · function

```
bool UMetaHumanCharacter::HasBodyDNA() const
```

Возвращает результат BodyDNABulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает BodyDNABulkData.HasPayloadData()
```

<a id="sym-488667"></a>

## UMetaHumanCharacter::GetBodyDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 461 · function

```
TArray<uint8> UMetaHumanCharacter::GetBodyDNABuffer() const
```

AST · строки 461–473

```
463 Если (BodyDNABulkData.HasPayloadData())
465   Объявляет — TArray<uint8> DNABuffer;
466   Объявляет — FSharedBuffer Payload = BodyDNABulkData.GetPayload().Get();
467   Вызывает DNABuffer.Append((const uint8*)Payload.GetData(), Payload.GetSize())
469   Возвращает DNABuffer
472 Возвращает {}
```

<a id="sym-488668"></a>

## UMetaHumanCharacter::HasSynthesizedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 475 · function

```
bool UMetaHumanCharacter::HasSynthesizedTextures() const
```

AST · строки 475–478

```
477 Возвращает !SynthesizedFaceTexturesInfo.IsEmpty()
```

<a id="sym-488669"></a>

## UMetaHumanCharacter::SetHasHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 480 · function

```
void UMetaHumanCharacter::SetHasHighResolutionTextures(bool bInHasHighResolutionTextures)
```

AST · строки 480–503

```
482 Записывает в bHasHighResolutionTextures значение bInHasHighResolutionTextures
484 Если (!bInHasHighResolutionTextures)
487   Объявляет — constexpr TStaticArray<EFaceTextureType, 6> AnimatedMapTypes = { EFaceTextureType::Basecolor_Animated_CM1, EFaceTextureType::Basecolor_Animated_CM2, EFaceTextureType::Basecolor_Animated_CM3, EFaceTextureType::Normal_Animated_WM1, EFaceTextureType::Normal_Animated_WM2, EFaceTextureType::Normal_Animated_WM3, };
498   Перебор — for (EFaceTextureType AnimatedMap : AnimatedMapTypes)
500     Вызывает SynthesizedFaceTexturesInfo.Remove(AnimatedMap)
```

<a id="sym-488670"></a>

## UMetaHumanCharacter::HasHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 505 · function

```
bool UMetaHumanCharacter::HasHighResolutionTextures() const
```

AST · строки 505–508

```
507 Возвращает bHasHighResolutionTextures
```

<a id="sym-488671"></a>

## UMetaHumanCharacter::StoreSynthesizedFaceTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 510 · function

```
void UMetaHumanCharacter::StoreSynthesizedFaceTexture(EFaceTextureType InTextureType,const FImage & InTextureData)
```

AST · строки 510–541

```
512 Объявляет — FMetaHumanCharacterTextureInfo& TextureInfo = SynthesizedFaceTexturesInfo.FindOrAdd(InTextureType);
513 Вызывает TextureInfo.Init(InTextureData)
515 Объявляет — UE::Serialization::FEditorBulkData& BulkData = SynthesizedFaceTexturesData[InTextureType];
517 Если (UE::MetaHuman::CVarMHCUseTextureCompression.GetValueOnAnyThread())
522   Объявляет — TArray64<uint8> CompressedData;
523   Если (FImageUtils::CompressImage(CompressedData, TEXT("png"), InTextureData))
525     Объявляет — FSharedBuffer CompressedPayLoad = FSharedBuffer::MakeView(CompressedData.GetData(), CompressedData.NumBytes());
526     Вызывает BulkData.UpdatePayload(CompressedPayLoad, this)
528   Иначе
530     Объявляет — FMemoryView TextureDataView(InTextureData.RawData.GetData(), InTextureData.GetImageSizeBytes());
531     Вызывает BulkData.UpdatePayload(FSharedBuffer::MakeView(TextureDataView), this)
534 Иначе
536   Объявляет — FMemoryView Data(InTextureData.RawData.GetData(), InTextureData.GetImageSizeBytes());
537   Вызывает UE::MetaHuman::CompressAndUpdateBulkData(BulkData, Data, this)
540 Вызывает MarkPackageDirty()
```

<a id="sym-488672"></a>

## UMetaHumanCharacter::GetSynthesizedFaceTexturesResolution

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 543 · function

```
FInt32Point UMetaHumanCharacter::GetSynthesizedFaceTexturesResolution(EFaceTextureType InFaceTextureType) const
```

AST · строки 543–550

```
545 Если (const FMetaHumanCharacterTextureInfo* Info = SynthesizedFaceTexturesInfo.Find(InFaceTextureType))
547   Возвращает FInt32Point(Info->SizeX, Info->SizeY)
549 Возвращает FInt32Point(0, 0)
```

<a id="sym-488673"></a>

## UMetaHumanCharacter::NeedsToDownloadTextureSources

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 552 · function

```
bool UMetaHumanCharacter::NeedsToDownloadTextureSources() const
```

AST · строки 552–592

```
554 Объявляет — const FInt32Point FaceAlbedoResolution = GetSynthesizedFaceTexturesResolution(EFaceTextureType::Basecolor);
555 Объявляет — const FInt32Point FaceNormalResolution = GetSynthesizedFaceTexturesResolution(EFaceTextureType::Normal);
556 Объявляет — const FInt32Point FaceCavityResolution = GetSynthesizedFaceTexturesResolution(EFaceTextureType::Cavity);
557 Объявляет — const FInt32Point FaceAnimMapsResolutions = GetSynthesizedFaceTexturesResolution(EFaceTextureType::Basecolor_Animated_CM1);
559 Объявляет — const FInt32Point BodyAlbedoResolution = GetSynthesizedBodyTexturesResolution(EBodyTextureType::Body_Basecolor);
560 Объявляет — const FInt32Point BodyNormalResolution = GetSynthesizedBodyTexturesResolution(EBodyTextureType::Body_Normal);
561 Объявляет — const FInt32Point BodyCavityResolution = GetSynthesizedBodyTexturesResolution(EBodyTextureType::Body_Cavity);
562 Объявляет — const FInt32Point BodyMasksResolution = GetSynthesizedBodyTexturesResolution(EBodyTextureType::Body_Underwear_Mask);
564 Объявляет — const TStaticArray<int32, 8> CurrentResolutionsList = { FaceAlbedoResolution.X, FaceNormalResolution.X, FaceCavityResolution.X, FaceAnimMapsResolutions.X, BodyAlbedoResolution.X, BodyNormalResolution.X, BodyCavityResolution.X, BodyMasksResolution.X };
576 Объявляет — const FMetaHumanCharacterTextureSourceResolutions& DesiredResolutions = SkinSettings.DesiredTextureSourcesResolutions;
578 Объявляет — const TStaticArray<int32, 8> DesiredResolutionsList = { (int32) DesiredResolutions.FaceAlbedo, (int32) DesiredResolutions.FaceNormal, (int32) DesiredResolutions.FaceCavity, (int32) DesiredResolutions.FaceAnimatedMaps, (int32) DesiredResolutions.BodyAlbedo, (int32) DesiredResolutions.BodyNormal, (int32) DesiredResolutions.BodyCavity, (int32) DesiredResolutions.BodyMasks, };
590 Объявляет — const bool bIsUpToDate = Algo::Compare(CurrentResolutionsList, DesiredResolutionsList);
591 Возвращает !bIsUpToDate
```

<a id="sym-488674"></a>

## UMetaHumanCharacter::GetValidFaceTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 594 · function

```
TMap<EFaceTextureType,TObjectPtr<UTexture2D>> UMetaHumanCharacter::GetValidFaceTextures() const
```

AST · строки 594–609

```
596 Объявляет — TMap<EFaceTextureType, TObjectPtr<UTexture2D>> ValidFaceTextures;
598 Перебор — for (const TPair<EFaceTextureType, FMetaHumanCharacterTextureInfo>& FaceTextureInfoPair : SynthesizedFaceTexturesInfo)
600   Объявляет — EFaceTextureType TextureType = FaceTextureInfoPair.Key;
602   Если (const TObjectPtr<UTexture2D>* FoundTexture = SynthesizedFaceTextures.Find(TextureType))
604     Вызывает ValidFaceTextures.Add(TextureType, *FoundTexture)
608 Возвращает ValidFaceTextures
```

<a id="sym-488675"></a>

## UMetaHumanCharacter::StoreHighResBodyTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 611 · function

```
void UMetaHumanCharacter::StoreHighResBodyTexture(EBodyTextureType InTextureType,const FImage & InTextureData)
```

AST · строки 611–639

```
613 Объявляет — FMetaHumanCharacterTextureInfo& TextureInfo = HighResBodyTexturesInfo.FindOrAdd(InTextureType);
614 Вызывает TextureInfo.Init(InTextureData)
616 Объявляет — UE::Serialization::FEditorBulkData& BulkData = HighResBodyTexturesData[InTextureType];
618 Если (UE::MetaHuman::CVarMHCUseTextureCompression.GetValueOnAnyThread())
620   Объявляет — TArray64<uint8> CompressedData;
621   Если (FImageUtils::CompressImage(CompressedData, TEXT("png"), InTextureData))
623     Объявляет — FSharedBuffer CompressedPayLoad = FSharedBuffer::MakeView(CompressedData.GetData(), CompressedData.NumBytes());
624     Вызывает BulkData.UpdatePayload(CompressedPayLoad, this)
626   Иначе
628     Объявляет — FMemoryView TextureDataView(InTextureData.RawData.GetData(), InTextureData.GetImageSizeBytes());
629     Вызывает BulkData.UpdatePayload(FSharedBuffer::MakeView(TextureDataView), this)
632 Иначе
634   Объявляет — FMemoryView Data(InTextureData.RawData.GetData(), InTextureData.GetImageSizeBytes());
635   Вызывает UE::MetaHuman::CompressAndUpdateBulkData(BulkData, Data, this)
638 Вызывает MarkPackageDirty()
```

<a id="sym-488676"></a>

## UMetaHumanCharacter::ResetUnreferencedHighResTextureData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 641 · function

```
void UMetaHumanCharacter::ResetUnreferencedHighResTextureData()
```

AST · строки 641–658

```
643 Перебор — for (TPair<EFaceTextureType, UE::Serialization::FEditorBulkData>& Data : SynthesizedFaceTexturesData)
645   Если (!SynthesizedFaceTexturesInfo.Contains(Data.Key))
647     Вызывает Data.Value.Reset()
651 Перебор — for (TPair<EBodyTextureType, UE::Serialization::FEditorBulkData>& Data : HighResBodyTexturesData)
653   Если (!HighResBodyTexturesInfo.Contains(Data.Key))
655     Вызывает Data.Value.Reset()
```

<a id="sym-488677"></a>

## UMetaHumanCharacter::RemoveAllTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 660 · function

```
void UMetaHumanCharacter::RemoveAllTextures()
```

AST · строки 660–676

```
662 Вызывает SynthesizedFaceTexturesInfo.Empty()
663 Вызывает HighResBodyTexturesInfo.Empty()
665 Перебор — for (TPair<EFaceTextureType, UE::Serialization::FEditorBulkData>& Data : SynthesizedFaceTexturesData)
667   Вызывает Data.Value.Reset()
670 Перебор — for (TPair<EBodyTextureType, UE::Serialization::FEditorBulkData>& Data : HighResBodyTexturesData)
672   Вызывает Data.Value.Reset()
675 Вызывает SetHasHighResolutionTextures(false)
```

<a id="sym-488678"></a>

## UMetaHumanCharacter::GetSynthesizedBodyTexturesResolution

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 678 · function

```
FInt32Point UMetaHumanCharacter::GetSynthesizedBodyTexturesResolution(EBodyTextureType InBodyTextureType) const
```

AST · строки 678–685

```
680 Если (const TObjectPtr<class UTexture2D>* Texture = BodyTextures.Find(InBodyTextureType))
682   Возвращает FInt32Point(Texture->Get()->GetSizeX(), Texture->Get()->GetSizeY())
684 Возвращает FInt32Point(0, 0)
```

<a id="sym-488679"></a>

## UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 687 · function

```
TFuture<FSharedBuffer> UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync(EFaceTextureType InTextureType) const
```

AST · строки 687–711

```
689 Вызывает check(SynthesizedFaceTexturesData.Contains(InTextureType))
691 Объявляет — TSharedRef<TPromise<FSharedBuffer>> Promise = MakeShared<TPromise<FSharedBuffer>>();
694 Вызывает SynthesizedFaceTexturesData[InTextureType].GetPayload().Next( [Promise](FSharedBuffer PayloadData) { FSharedBuffer FinalBuffer = PayloadData; // Check if the image was compressed when stored, if not just return the loaded buffer FImage DecompressedImage; if (FImageUtils::DecompressImage(PayloadData.GetData(), PayloadData.GetSize(), DecompressedImage)) { FMemoryView Data(DecompressedImage.RawData.GetData(), DecompressedImage.GetImageSizeBytes()); FinalBuffer = FSharedBuffer::Clone(Data); } Promise.Get().SetValue(FinalBuffer); })
710 Возвращает Promise.Get().GetFuture()
```

<a id="sym-488680"></a>

## UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync::__anone58dbc050102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 696 · function

```
UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync::__anone58dbc050102(FSharedBuffer PayloadData)
```

Лямбда AST · строки 696–708

```
695 Захват лямбды — [Promise]
697 Объявляет — FSharedBuffer FinalBuffer = PayloadData;
700 Объявляет — FImage DecompressedImage;
701 Если (FImageUtils::DecompressImage(PayloadData.GetData(), PayloadData.GetSize(), DecompressedImage))
703   Объявляет — FMemoryView Data(DecompressedImage.RawData.GetData(), DecompressedImage.GetImageSizeBytes());
704   Записывает в FinalBuffer значение FSharedBuffer::Clone(Data)
707 Вызывает Promise.Get().SetValue(FinalBuffer)
```

<a id="sym-488681"></a>

## UMetaHumanCharacter::GetHighResBodyTextureDataAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 713 · function

```
TFuture<FSharedBuffer> UMetaHumanCharacter::GetHighResBodyTextureDataAsync(EBodyTextureType InTextureType) const
```

AST · строки 713–737

```
715 Вызывает check(HighResBodyTexturesData.Contains(InTextureType))
717 Объявляет — TSharedRef<TPromise<FSharedBuffer>> Promise = MakeShared<TPromise<FSharedBuffer>>();
720 Вызывает HighResBodyTexturesData[InTextureType].GetPayload().Next( [Promise](FSharedBuffer PayloadData) { FSharedBuffer FinalBuffer = PayloadData; // Check if the image was compressed when stored, if not just return the loaded buffer FImage DecompressedImage; if (FImageUtils::DecompressImage(PayloadData.GetData(), PayloadData.GetSize(), DecompressedImage)) { FMemoryView Data(DecompressedImage.RawData.GetData(), DecompressedImage.GetImageSizeBytes()); FinalBuffer = FSharedBuffer::Clone(Data); } Promise.Get().SetValue(FinalBuffer); })
736 Возвращает Promise.Get().GetFuture()
```

<a id="sym-488682"></a>

## UMetaHumanCharacter::GetHighResBodyTextureDataAsync::__anone58dbc050202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 722 · function

```
UMetaHumanCharacter::GetHighResBodyTextureDataAsync::__anone58dbc050202(FSharedBuffer PayloadData)
```

Лямбда AST · строки 722–734

```
721 Захват лямбды — [Promise]
723 Объявляет — FSharedBuffer FinalBuffer = PayloadData;
726 Объявляет — FImage DecompressedImage;
727 Если (FImageUtils::DecompressImage(PayloadData.GetData(), PayloadData.GetSize(), DecompressedImage))
729   Объявляет — FMemoryView Data(DecompressedImage.RawData.GetData(), DecompressedImage.GetImageSizeBytes());
730   Записывает в FinalBuffer значение FSharedBuffer::Clone(Data)
733 Вызывает Promise.Get().SetValue(FinalBuffer)
```

<a id="sym-488683"></a>

## UMetaHumanCharacter::GetMutableInternalCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 739 · function

```
TObjectPtr<UMetaHumanCollection> UMetaHumanCharacter::GetMutableInternalCollection()
```

AST · строки 739–742

```
741 Возвращает InternalCollection
```

<a id="sym-488684"></a>

## UMetaHumanCharacter::GetInternalCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 744 · function

```
const TObjectPtr<UMetaHumanCollection> UMetaHumanCharacter::GetInternalCollection() const
```

AST · строки 744–747

```
746 Возвращает InternalCollection
```

<a id="sym-488685"></a>

## UMetaHumanCharacter::GetInternalCollectionKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 749 · function

```
FMetaHumanPaletteItemKey UMetaHumanCharacter::GetInternalCollectionKey() const
```

AST · строки 749–752

```
751 Возвращает InternalCollectionKey
```

<a id="sym-488686"></a>

## UMetaHumanCharacter::ConfigureCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 755 · function

```
void UMetaHumanCharacter::ConfigureCollection()
```

AST · строки 755–820

```
757 Вызывает InternalCollectionKey.Reset()
761 Если (HasAnyFlags(RF_ClassDefaultObject | RF_NeedInitialization))
766   Завершает вызов без значения
770 Вызывает check(InternalCollection)
772 Если (!InternalCollection->GetPipeline())
774   Завершает вызов без значения
777 Объявляет — int32 NumCharacters = 0;
778 Объявляет — TOptional<FMetaHumanPaletteItemKey> CharacterItemKey;
779 Перебор — for (const FMetaHumanCharacterPaletteItem& Item : InternalCollection->GetItems())
781   Если (Item.SlotName == UE::MetaHuman::CharacterPipelineSlots::Character)
783     Операция — NumCharacters++
785     Если (NumCharacters == 1 && Item.WardrobeItem && Item.WardrobeItem->PrincipalAsset == this)
789       Записывает в CharacterItemKey значение Item.GetItemKey()
790       Вызывает InternalCollection->GetMutableDefaultInstance()->SetSingleSlotSelection(UE::MetaHuman::CharacterPipelineSlots::Character, CharacterItemKey.GetValue())
795 Если (NumCharacters == 1 && CharacterItemKey.IsSet())
799   Записывает в InternalCollectionKey значение CharacterItemKey.GetValue()
800   Завершает вызов без значения
806 Вызывает InternalCollection->RemoveAllItemsForSlot(UE::MetaHuman::CharacterPipelineSlots::Character)
808 Если (!InternalCollection->GetEditorPipeline()->IsPrincipalAssetClassCompatibleWithSlot(UE::MetaHuman::CharacterPipelineSlots::Character, GetClass()))
810   Вызывает UE_LOGFMT(LogMetaHumanCharacter, Error, "The Character Pipeline assigned to {Character} doesn't have a compatible Character slot", GetPathName())
811   Завершает вызов без значения
814 Вызывает verify(InternalCollection->TryAddItemFromPrincipalAsset( UE::MetaHuman::CharacterPipelineSlots::Character, this, InternalCollectionKey))
819 Вызывает InternalCollection->GetMutableDefaultInstance()->SetSingleSlotSelection(UE::MetaHuman::CharacterPipelineSlots::Character, InternalCollectionKey)
```

<a id="sym-488687"></a>

## UMetaHumanCharacter::NotifyRiggingStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 822 · function

```
void UMetaHumanCharacter::NotifyRiggingStateChanged() const
```

Передаёт управление OnRiggingStateChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 822–825

```
824 Вызывает OnRiggingStateChanged.Broadcast()
```

<a id="sym-488688"></a>

## UMetaHumanCharacter::GetThumbnailPathInPackage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacter.cpp, строка 827 · function

```
FName UMetaHumanCharacter::GetThumbnailPathInPackage(const FString & InCharacterAssetPath,EMetaHumanCharacterThumbnailCameraPosition InThumbnailPosition)
```

AST · строки 827–844

```
829 Объявляет — static const TMap<EMetaHumanCharacterThumbnailCameraPosition, FString> AuxSubobjectNames = { { EMetaHumanCharacterThumbnailCameraPosition::Character_Body, UE::MetaHuman::ThumbnailObjectName::CharacterBody.GetData() }, { EMetaHumanCharacterThumbnailCameraPosition::Face, UE::MetaHuman::ThumbnailObjectName::Face.GetData() }, { EMetaHumanCharacterThumbnailCameraPosition::Body, UE::MetaHuman::ThumbnailObjectName::Body.GetData() }, };
836 Если (const FString* SubobjectName = AuxSubobjectNames.Find(InThumbnailPosition))
838   Возвращает *FString::Format(TEXT("{0} {1}{2}{3}"), { UMetaHumanCharacterThumbnailAux::StaticClass()->GetName(), InCharacterAssetPath, SUBOBJECT_DELIMITER, *SubobjectName })
840 Иначе
842   Возвращает *FString::Format(TEXT("{0} {1}"), { UMetaHumanCharacter::StaticClass()->GetName(), InCharacterAssetPath })
```

<a id="sym-488689"></a>

## FMetaHumanCharacterAssemblySettings::FMetaHumanCharacterAssemblySettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterAssemblySettings.cpp, строка 5 · function

```
FMetaHumanCharacterAssemblySettings::FMetaHumanCharacterAssemblySettings()
```

AST · строки 5–15

```
7 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMetaHumanCharacterAssemblySettingsExtender::FeatureName))
9   Объявляет — TArray<IMetaHumanCharacterAssemblySettingsExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<IMetaHumanCharacterAssemblySettingsExtender>(IMetaHumanCharacterAssemblySettingsExtender::FeatureName);
10   Перебор — for (IMetaHumanCharacterAssemblySettingsExtender* Extender : Extenders)
12     Вызывает Extender->PostConstructionEdit(this)
```

<a id="sym-488690"></a>

## FMetaHumanCharacterAssemblySettings::~FMetaHumanCharacterAssemblySettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterAssemblySettings.cpp, строка 17 · prototype

```
FMetaHumanCharacterAssemblySettings::~FMetaHumanCharacterAssemblySettings()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488691"></a>

## FMetaHumanCharacterEyesSettings::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterEyes.cpp, строка 5 · function

```
bool FMetaHumanCharacterEyesSettings::operator ==(const FMetaHumanCharacterEyesSettings & InOther) const
```

AST · строки 5–9

```
7 Возвращает EyeLeft == InOther.EyeLeft && EyeRight == InOther.EyeRight
```

<a id="sym-488692"></a>

## FMetaHumanCharacterEyesSettings::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterEyes.cpp, строка 11 · function

```
bool FMetaHumanCharacterEyesSettings::operator !=(const FMetaHumanCharacterEyesSettings & InOther) const
```

AST · строки 11–14

```
13 Возвращает !(*this == InOther)
```

<a id="sym-488693"></a>

## FMetaHumanCharacterEyeProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterEyes.cpp, строка 16 · function

```
bool FMetaHumanCharacterEyeProperties::operator ==(const FMetaHumanCharacterEyeProperties & InOther) const
```

AST · строки 16–22

```
18 Возвращает Iris == InOther.Iris && Pupil == InOther.Pupil && Cornea == InOther.Cornea && Sclera == InOther.Sclera
```

<a id="sym-488694"></a>

## FMetaHumanCharacterEyeProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterEyes.cpp, строка 24 · function

```
bool FMetaHumanCharacterEyeProperties::operator !=(const FMetaHumanCharacterEyeProperties & InOther) const
```

AST · строки 24–27

```
26 Возвращает !(*this == InOther)
```

<a id="sym-488695"></a>

## FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterGeneratedAssets.cpp, строка 7 · function

```
bool FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata(TNotNull<const UObject * > InAsset)
```

AST · строки 7–16

```
9 Объявляет — const int NumRemoved = Metadata.RemoveAll( [InAsset](const FMetaHumanGeneratedAssetMetadata& Candidate) { return Candidate.Object == InAsset; } );
15 Возвращает NumRemoved > 0
```

<a id="sym-488696"></a>

## FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata::__anon56700cc70102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterGeneratedAssets.cpp, строка 11 · function

```
FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata::__anon56700cc70102(const FMetaHumanGeneratedAssetMetadata& Candidate)
```

Лямбда AST · строки 11–13

```
10 Захват лямбды — [InAsset]
12 Возвращает Candidate.Object == InAsset
```

<a id="sym-488697"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanCharacter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-488698"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanCharacter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-488699"></a>

## FMetaHumanCharacterModule::StartupModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterModule.cpp, строка 15 · function

```
void FMetaHumanCharacterModule::StartupModule()
```

Передаёт управление FMetaHumanCharacterStyle::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FMetaHumanCharacterStyle::Register()
```

<a id="sym-488700"></a>

## FMetaHumanCharacterModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterModule.cpp, строка 20 · function

```
void FMetaHumanCharacterModule::ShutdownModule()
```

Передаёт управление FMetaHumanCharacterStyle::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FMetaHumanCharacterStyle::Unregister()
```

<a id="sym-488701"></a>

## IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FMetaHumanCharacterModule,MetaHumanCharacter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-488702"></a>

## FMetaHumanCharacterSkinProperties::EqualForTextureSynthesis

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 9 · function

```
bool FMetaHumanCharacterSkinProperties::EqualForTextureSynthesis(const FMetaHumanCharacterSkinProperties & InOther) const
```

AST · строки 9–15

```
11 Возвращает U == InOther.U && V == InOther.V && FaceTextureIndex == InOther.FaceTextureIndex && BodyTextureIndex == InOther.BodyTextureIndex
```

<a id="sym-488703"></a>

## FMetaHumanCharacterSkinProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 17 · function

```
bool FMetaHumanCharacterSkinProperties::operator ==(const FMetaHumanCharacterSkinProperties & InOther) const
```

AST · строки 17–35

```
19 Возвращает U == InOther.U && V == InOther.V && BodyTextureIndex == InOther.BodyTextureIndex && FaceTextureIndex == InOther.FaceTextureIndex && Roughness == InOther.Roughness && PalmLightness == InOther.PalmLightness && PalmTint == InOther.PalmTint && PalmCavityDarkness == InOther.PalmCavityDarkness && FingernailTintColor == InOther.FingernailTintColor && FingernailTintIntensity == InOther.FingernailTintIntensity && FingernailMetallic == InOther.FingernailMetallic && FingernailRoughness == InOther.FingernailRoughness && ToenailTintColor == InOther.ToenailTintColor && ToenailTintIntensity == InOther.ToenailTintIntensity && ToenailMetallic == InOther.ToenailMetallic && ToenailRoughness == InOther.ToenailRoughness
```

<a id="sym-488704"></a>

## FMetaHumanCharacterSkinProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 37 · function

```
bool FMetaHumanCharacterSkinProperties::operator !=(const FMetaHumanCharacterSkinProperties & InOther) const
```

AST · строки 37–40

```
39 Возвращает !(*this == InOther)
```

<a id="sym-488705"></a>

## FMetaHumanCharacterMaterialOverrideSet::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 42 · function

```
bool FMetaHumanCharacterMaterialOverrideSet::operator ==(const FMetaHumanCharacterMaterialOverrideSet & InOther) const
```

AST · строки 42–47

```
44 Возвращает Skin.OrderIndependentCompareEqual(InOther.Skin) && TeethAndEyes.OrderIndependentCompareEqual(InOther.TeethAndEyes) && Body == InOther.Body
```

<a id="sym-488706"></a>

## FMetaHumanCharacterMaterialOverrideSet::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 49 · function

```
bool FMetaHumanCharacterMaterialOverrideSet::operator !=(const FMetaHumanCharacterMaterialOverrideSet & InOther) const
```

AST · строки 49–52

```
51 Возвращает !(*this == InOther)
```

<a id="sym-488707"></a>

## UE::MetaHuman::LoadTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 57 · function

```
TMap<TEnum,TObjectPtr<UTexture2D>> UE::MetaHuman::LoadTextures(const TMap<TEnum,TSoftObjectPtr<UTexture2D>> & InSoftTextures)
```

AST · строки 57–74

```
59 Объявляет — TMap<TEnum, TObjectPtr<UTexture2D>> LoadedTextures;
60 Перебор — for (const TPair<TEnum, TSoftObjectPtr<UTexture2D>>& SoftTexturePair : InSoftTextures)
62   Объявляет — const TEnum TextureType = SoftTexturePair.Key;
63   Объявляет — const TSoftObjectPtr<UTexture2D> Texture = SoftTexturePair.Value;
65   Если (!Texture.IsNull())
67     Если (UTexture2D* LoadedTexture = Texture.LoadSynchronous())
69       Вызывает LoadedTextures.Add(TextureType, LoadedTexture)
73 Возвращает LoadedTextures
```

<a id="sym-488708"></a>

## FMetaHumanCharacterSkinTextureSet::Append

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 77 · function

```
void FMetaHumanCharacterSkinTextureSet::Append(const FMetaHumanCharacterSkinTextureSet & InOther)
```

AST · строки 77–81

```
79 Вызывает Face.Append(InOther.Face)
80 Вызывает Body.Append(InOther.Body)
```

<a id="sym-488709"></a>

## FMetaHumanCharacterSkinTextureSoftSet::LoadTextureSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 83 · function

```
FMetaHumanCharacterSkinTextureSet FMetaHumanCharacterSkinTextureSoftSet::LoadTextureSet() const
```

AST · строки 83–90

```
85 Возвращает FMetaHumanCharacterSkinTextureSet { .Face = UE::MetaHuman::LoadTextures(Face), .Body = UE::MetaHuman::LoadTextures(Body) }
```

<a id="sym-488710"></a>

## FMetaHumanCharacterSkinSettings::GetFinalSkinTextureSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 92 · function

```
FMetaHumanCharacterSkinTextureSet FMetaHumanCharacterSkinSettings::GetFinalSkinTextureSet(const FMetaHumanCharacterSkinTextureSet & InSkinTextureSet) const
```

AST · строки 92–104

```
94 Объявляет — FMetaHumanCharacterSkinTextureSet FinalSkinTextureSet = InSkinTextureSet;
96 Если (TextureMaterialOverrides.bEnableTextureOverrides)
98   Объявляет — FMetaHumanCharacterSkinTextureSet LoadedOverrides = TextureMaterialOverrides.TextureOverrides.LoadTextureSet();
100   Вызывает FinalSkinTextureSet.Append(LoadedOverrides)
103 Возвращает FinalSkinTextureSet
```

<a id="sym-488711"></a>

## FMetaHumanCharacterSkinSettings::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 107 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FMetaHumanCharacterSkinSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 107–125

```
109 Если (Ar.IsLoading())
112   Если (bEnableTextureOverrides)
114     Записывает в TextureMaterialOverrides.bEnableTextureOverrides значение true
115     Записывает в bEnableTextureOverrides значение false
119   Если (TextureOverrides.Face.Num() > 0 || TextureOverrides.Body.Num() > 0)
121     Записывает в TextureMaterialOverrides.TextureOverrides значение MoveTemp(TextureOverrides)
122     Записывает в TextureOverrides значение FMetaHumanCharacterSkinTextureSoftSet()
```

<a id="sym-488712"></a>

## FMetaHumanCharacterTextureSourceResolutions::SetAllResolutionsTo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 128 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMetaHumanCharacterTextureSourceResolutions::SetAllResolutionsTo(ERequestTextureResolution InResolution)
```

AST · строки 128–137

```
130 Цикл — for (TFieldIterator<FEnumProperty> It(StaticStruct()); It; ++It)
132   Если (FEnumProperty* ResolutionProperty = *It)
134     Вызывает ResolutionProperty->SetValue_InContainer(this, &InResolution)
```

<a id="sym-488713"></a>

## FMetaHumanCharacterTextureSourceResolutions::AreAllResolutionsEqualTo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterSkin.cpp, строка 139 · function

```
bool FMetaHumanCharacterTextureSourceResolutions::AreAllResolutionsEqualTo(ERequestTextureResolution InResolution) const
```

AST · строки 139–156

```
141 Цикл — for (TFieldIterator<FEnumProperty> It(StaticStruct()); It; ++It)
143   Если (const FEnumProperty* ResolutionProperty = *It)
145     Объявляет — ERequestTextureResolution Resolution = ERequestTextureResolution::Res2k;
146     Вызывает ResolutionProperty->GetValue_InContainer(this, &Resolution)
148     Если (InResolution != Resolution)
150       Возвращает false
155 Возвращает true
```

<a id="sym-488714"></a>

## FMetaHumanCharacterStyle::FMetaHumanCharacterStyle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.cpp, строка 8 · function

```
FMetaHumanCharacterStyle::FMetaHumanCharacterStyle()
```

AST · строки 8–21

```
9 Инициализирует — : FSlateStyleSet{ TEXT("MetaHumanCharacterStyle") }
11 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
12 Вызывает check(Plugin.IsValid())
14 Вызывает SetContentRoot(Plugin->GetContentDir())
16 Объявляет — const FVector2D Icon16{ 16.0, 16.0 };
17 Объявляет — const FVector2D Icon64{ 64.0, 64.0 };
19 Вызывает Set(TEXT("ClassThumbnail.MetaHumanCharacter"), new IMAGE_BRUSH_SVG("UI/Icons/Asset_Character", Icon64))
20 Вызывает Set(TEXT("ClassIcon.MetaHumanCharacter"), new IMAGE_BRUSH_SVG("UI/Icons/Asset_Character", Icon16))
```

<a id="sym-488715"></a>

## FMetaHumanCharacterStyle::Register

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.cpp, строка 23 · function

```
void FMetaHumanCharacterStyle::Register()
```

AST · строки 23–26

```
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-488716"></a>

## FMetaHumanCharacterStyle::Unregister

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.cpp, строка 28 · function

```
void FMetaHumanCharacterStyle::Unregister()
```

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-488717"></a>

## FMetaHumanCharacterStyle::Get

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.cpp, строка 33 · function

```
const FMetaHumanCharacterStyle & FMetaHumanCharacterStyle::Get()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FMetaHumanCharacterStyle Inst;
36 Возвращает Inst
```

<a id="sym-488718"></a>

## FMetaHumanCharacterStyle::Get

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.h, строка 13 · prototype

```
const FMetaHumanCharacterStyle & FMetaHumanCharacterStyle::Get()
```

[Разбор связанной реализации](symbols-0489.md#sym-488717)

<a id="sym-488719"></a>

## FMetaHumanCharacterStyle::Register

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.h, строка 15 · prototype

```
void FMetaHumanCharacterStyle::Register()
```

[Разбор связанной реализации](symbols-0489.md#sym-488715)

<a id="sym-488720"></a>

## FMetaHumanCharacterStyle::Unregister

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.h, строка 16 · prototype

```
void FMetaHumanCharacterStyle::Unregister()
```

[Разбор связанной реализации](symbols-0489.md#sym-488716)

<a id="sym-488721"></a>

## FMetaHumanCharacterStyle::FMetaHumanCharacterStyle

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Private/MetaHumanCharacterStyle.h, строка 19 · prototype

```
FMetaHumanCharacterStyle::FMetaHumanCharacterStyle()
```

[Разбор связанной реализации](symbols-0489.md#sym-488714)

<a id="sym-488722"></a>

## FMetaHumanCharacterAssetsSection::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 60 · prototype

```
bool FMetaHumanCharacterAssetsSection::operator ==(const FMetaHumanCharacterAssetsSection & Other) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488641)

<a id="sym-488723"></a>

## FMetaHumanCharacterFaceEvaluationSettings::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 101 · function

```
bool FMetaHumanCharacterFaceEvaluationSettings::operator ==(const FMetaHumanCharacterFaceEvaluationSettings & InOther) const
```

AST · строки 101–106

```
103 Возвращает GlobalDelta == InOther.GlobalDelta && HighFrequencyDelta == InOther.HighFrequencyDelta && HeadScale == InOther.HeadScale
```

<a id="sym-488724"></a>

## FMetaHumanCharacterFaceEvaluationSettings::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 108 · function

```
bool FMetaHumanCharacterFaceEvaluationSettings::operator !=(const FMetaHumanCharacterFaceEvaluationSettings & InOther) const
```

AST · строки 108–111

```
110 Возвращает !(*this == InOther)
```

<a id="sym-488725"></a>

## FMetaHumanCharacterTextureInfo::Init

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 138 · function

```
void FMetaHumanCharacterTextureInfo::Init(const FImageInfo & InImageInfo)
```

AST · строки 138–145

```
140 Записывает в SizeX значение InImageInfo.SizeX
141 Записывает в SizeY значение InImageInfo.SizeY
142 Записывает в NumSlices значение InImageInfo.NumSlices
143 Записывает в Format значение InImageInfo.Format
144 Записывает в GammaSpace значение (uint8) InImageInfo.GammaSpace
```

<a id="sym-488726"></a>

## FMetaHumanCharacterTextureInfo::GetBlankImage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 147 · function

```
FImage FMetaHumanCharacterTextureInfo::GetBlankImage() const
```

AST · строки 147–153

```
149 Объявляет — FImage Result;
150 Вызывает Result.Init(ToImageInfo())
152 Возвращает Result
```

<a id="sym-488727"></a>

## FMetaHumanCharacterTextureInfo::ToImageInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 155 · function

```
FImageInfo FMetaHumanCharacterTextureInfo::ToImageInfo() const
```

AST · строки 155–158

```
157 Возвращает FImageInfo(SizeX, SizeY, NumSlices, (ERawImageFormat::Type) Format, (EGammaSpace) GammaSpace)
```

<a id="sym-488728"></a>

## UMetaHumanCharacter::UMetaHumanCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 212 · prototype

```
UMetaHumanCharacter::UMetaHumanCharacter()
```

[Разбор связанной реализации](symbols-0489.md#sym-488645)

<a id="sym-488729"></a>

## UMetaHumanCharacter::PostInitProperties

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 216 · prototype

```
void UMetaHumanCharacter::PostInitProperties()
```

[Разбор связанной реализации](symbols-0489.md#sym-488646)

<a id="sym-488730"></a>

## UMetaHumanCharacter::PostLoad

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 217 · prototype

```
void UMetaHumanCharacter::PostLoad()
```

[Разбор связанной реализации](symbols-0489.md#sym-488647)

<a id="sym-488731"></a>

## UMetaHumanCharacter::PostRename

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 218 · prototype

```
void UMetaHumanCharacter::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488648)

<a id="sym-488732"></a>

## UMetaHumanCharacter::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 219 · prototype

```
void UMetaHumanCharacter::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0489.md#sym-488649)

<a id="sym-488733"></a>

## UMetaHumanCharacter::PostTransacted

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 220 · prototype

```
void UMetaHumanCharacter::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0489.md#sym-488650)

<a id="sym-488734"></a>

## UMetaHumanCharacter::Serialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 222 · prototype

```
void UMetaHumanCharacter::Serialize(FArchive & InAr)
```

[Разбор связанной реализации](symbols-0489.md#sym-488651)

<a id="sym-488735"></a>

## UMetaHumanCharacter::IsCharacterValid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 230 · prototype

```
bool UMetaHumanCharacter::IsCharacterValid() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488652)

Комментарий исходника

```
Returns true if the character is in a valid state, meaning all of its components
are properly initialized. Call UMetaHumanCharacterEditorSubsystem::InitializeMetaHumanCharacter
to make sure the character is in a valid state
```

<a id="sym-488736"></a>

## UMetaHumanCharacter::SetFaceStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 235 · prototype

```
void UMetaHumanCharacter::SetFaceStateData(const FSharedBuffer & InFaceStateData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488653)

Комментарий исходника

```
Stores Face State data in a compressed buffer
```

<a id="sym-488737"></a>

## UMetaHumanCharacter::GetFaceStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 240 · prototype

```
FSharedBuffer UMetaHumanCharacter::GetFaceStateData() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488654)

Комментарий исходника

```
Retrieves the Face State data from the internal bulk data
```

<a id="sym-488738"></a>

## UMetaHumanCharacter::SetFaceDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 245 · prototype

```
void UMetaHumanCharacter::SetFaceDNABuffer(TConstArrayView<uint8> InFaceDNABuffer,bool bInHasFaceDNABlendshapes)
```

[Разбор связанной реализации](symbols-0489.md#sym-488655)

Комментарий исходника

```
Stores Face DNA in a compressed buffer.
```

<a id="sym-488739"></a>

## UMetaHumanCharacter::HasFaceDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 250 · prototype

```
bool UMetaHumanCharacter::HasFaceDNA() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488656)

Комментарий исходника

```
Returns true if the character has a face DNA stored in it
```

<a id="sym-488740"></a>

## UMetaHumanCharacter::GetFaceDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 255 · prototype

```
TArray<uint8> UMetaHumanCharacter::GetFaceDNABuffer() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488657)

Комментарий исходника

```
Returns a buffer with the Face DNA from the internal bulk data
```

<a id="sym-488741"></a>

## UMetaHumanCharacter::HasFaceDNABlendshapes

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 260 · prototype

```
bool UMetaHumanCharacter::HasFaceDNABlendshapes() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488658)

Комментарий исходника

```
Returns true if the character has blendshapes in the attached face DNA.
```

<a id="sym-488742"></a>

## UMetaHumanCharacter::SetBodyStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 265 · prototype

```
void UMetaHumanCharacter::SetBodyStateData(const FSharedBuffer & InBodyStateData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488659)

Комментарий исходника

```
Stores the Body State data in a compressed buffer
```

<a id="sym-488743"></a>

## UMetaHumanCharacter::SetBodyTargetPoseStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 270 · prototype

```
void UMetaHumanCharacter::SetBodyTargetPoseStateData(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const FSharedBuffer & InBodyStateData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488660)

Комментарий исходника

```
Stores the Body State data in a compressed buffer
```

<a id="sym-488744"></a>

## UMetaHumanCharacter::SetTargetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 275 · prototype

```
void UMetaHumanCharacter::SetTargetFaceModelCoefficients(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey,const TArray<float> & InCoefficients)
```

[Разбор связанной реализации](symbols-0489.md#sym-488661)

Комментарий исходника

```
Stores the face model coefficients corresponding to when the target pose state was serialized
```

<a id="sym-488745"></a>

## UMetaHumanCharacter::GetTargetFaceModelCoefficients

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 280 · prototype

```
TArray<float> UMetaHumanCharacter::GetTargetFaceModelCoefficients(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488662)

Комментарий исходника

```
Retrieves the face model coefficients corresponding to when the target pose state was serialized
```

<a id="sym-488746"></a>

## UMetaHumanCharacter::GetBodyStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 285 · prototype

```
FSharedBuffer UMetaHumanCharacter::GetBodyStateData() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488663)

Комментарий исходника

```
Retrieves the Body State data from the internal bulk data
```

<a id="sym-488747"></a>

## UMetaHumanCharacter::GetBodyTargetPoseStateData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 290 · prototype

```
FSharedBuffer UMetaHumanCharacter::GetBodyTargetPoseStateData(const FMetaHumanCharacterTargetMeshKey & InTargetMeshKey) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488664)

Комментарий исходника

```
Retrieves the Body State data from the internal bulk data
```

<a id="sym-488748"></a>

## UMetaHumanCharacter::SetBodyDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 295 · prototype

```
void UMetaHumanCharacter::SetBodyDNABuffer(TConstArrayView<uint8> InBodyDNABuffer)
```

[Разбор связанной реализации](symbols-0489.md#sym-488665)

Комментарий исходника

```
Stores Body DNA in a compressed buffer
```

<a id="sym-488749"></a>

## UMetaHumanCharacter::HasBodyDNA

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 300 · prototype

```
bool UMetaHumanCharacter::HasBodyDNA() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488666)

Комментарий исходника

```
Returns true if the character has a body DNA stored in it
```

<a id="sym-488750"></a>

## UMetaHumanCharacter::GetBodyDNABuffer

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 305 · prototype

```
TArray<uint8> UMetaHumanCharacter::GetBodyDNABuffer() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488667)

Комментарий исходника

```
Returns a buffer with the Body DNA from the internal bulk data
```

<a id="sym-488751"></a>

## UMetaHumanCharacter::HasSynthesizedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 310 · prototype

```
bool UMetaHumanCharacter::HasSynthesizedTextures() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488668)

Комментарий исходника

```
Returns true if the character has any synthesized textures stored in it
```

<a id="sym-488752"></a>

## UMetaHumanCharacter::SetHasHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 316 · prototype

```
void UMetaHumanCharacter::SetHasHighResolutionTextures(bool bInHasHighResolutionTextures)
```

[Разбор связанной реализации](symbols-0489.md#sym-488669)

Комментарий исходника

```
Mark the character as having high resolution textures which can be used to
prevent it from being overridden
```

<a id="sym-488753"></a>

## UMetaHumanCharacter::HasHighResolutionTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 321 · prototype

```
bool UMetaHumanCharacter::HasHighResolutionTextures() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488670)

Комментарий исходника

```
Returns true if the character was marked as having high resolution textures
```

<a id="sym-488754"></a>

## UMetaHumanCharacter::StoreSynthesizedFaceTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 326 · prototype

```
void UMetaHumanCharacter::StoreSynthesizedFaceTexture(EFaceTextureType InTextureType,const FImage & InTextureData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488671)

Комментарий исходника

```
Stores face texture data to be serialized
```

<a id="sym-488755"></a>

## UMetaHumanCharacter::GetSynthesizedFaceTexturesResolution

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 331 · prototype

```
FInt32Point UMetaHumanCharacter::GetSynthesizedFaceTexturesResolution(EFaceTextureType InFaceTextureType) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488672)

Комментарий исходника

```
Gets the synthesized face texture resolution.
```

<a id="sym-488756"></a>

## UMetaHumanCharacter::NeedsToDownloadTextureSources

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 336 · prototype

```
bool UMetaHumanCharacter::NeedsToDownloadTextureSources() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488673)

Комментарий исходника

```
@brief Returns true if textures needs to be download to match the desired texture sources resolutions.
```

<a id="sym-488757"></a>

## UMetaHumanCharacter::GetValidFaceTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 342 · prototype

```
TMap<EFaceTextureType,TObjectPtr<UTexture2D>> UMetaHumanCharacter::GetValidFaceTextures() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488674)

Комментарий исходника

```
Gets the map of valid face textures. A texture is considered valid if its type is being referenced
in SynthesizedFaceTexturesInfo
```

<a id="sym-488758"></a>

## UMetaHumanCharacter::StoreHighResBodyTexture

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 347 · prototype

```
void UMetaHumanCharacter::StoreHighResBodyTexture(EBodyTextureType InTextureType,const FImage & InTextureData)
```

[Разбор связанной реализации](symbols-0489.md#sym-488675)

Комментарий исходника

```
Stores high res body texture data to be serialized
```

<a id="sym-488759"></a>

## UMetaHumanCharacter::ResetUnreferencedHighResTextureData

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 352 · prototype

```
void UMetaHumanCharacter::ResetUnreferencedHighResTextureData()
```

[Разбор связанной реализации](symbols-0489.md#sym-488676)

Комментарий исходника

```
Resets the bulk data for any texture types that are missing texture infos
```

<a id="sym-488760"></a>

## UMetaHumanCharacter::RemoveAllTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 357 · prototype

```
void UMetaHumanCharacter::RemoveAllTextures()
```

[Разбор связанной реализации](symbols-0489.md#sym-488677)

Комментарий исходника

```
Removes all textures stored in character
```

<a id="sym-488761"></a>

## UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 362 · prototype

```
TFuture<FSharedBuffer> UMetaHumanCharacter::GetSynthesizedFaceTextureDataAsync(EFaceTextureType InTextureType) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488679)

Комментарий исходника

```
Gets a future that can be used to obtain the actual face texture data
```

<a id="sym-488762"></a>

## UMetaHumanCharacter::GetHighResBodyTextureDataAsync

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 367 · prototype

```
TFuture<FSharedBuffer> UMetaHumanCharacter::GetHighResBodyTextureDataAsync(EBodyTextureType InTextureType) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488681)

Комментарий исходника

```
Gets a future that can be used to obtain the actual body texture data
```

<a id="sym-488763"></a>

## UMetaHumanCharacter::GetSynthesizedBodyTexturesResolution

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 372 · prototype

```
FInt32Point UMetaHumanCharacter::GetSynthesizedBodyTexturesResolution(EBodyTextureType InBodyTextureType) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488678)

Комментарий исходника

```
Gets the synthesized body texture resolution.
```

<a id="sym-488764"></a>

## UMetaHumanCharacter::GetMutableInternalCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 376 · prototype

```
TObjectPtr<UMetaHumanCollection> UMetaHumanCharacter::GetMutableInternalCollection()
```

[Разбор связанной реализации](symbols-0489.md#sym-488683)

Комментарий исходника

```
Gets the Character's internal Collection
```

<a id="sym-488765"></a>

## UMetaHumanCharacter::GetInternalCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 377 · prototype

```
const TObjectPtr<UMetaHumanCollection> UMetaHumanCharacter::GetInternalCollection() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488684)

Комментарий исходника

```
Gets the Character's internal Collection
```

<a id="sym-488766"></a>

## UMetaHumanCharacter::GetInternalCollectionKey

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 378 · prototype

```
FMetaHumanPaletteItemKey UMetaHumanCharacter::GetInternalCollectionKey() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488685)

Комментарий исходника

```
Gets the Character's internal Collection
```

<a id="sym-488767"></a>

## UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 470 · prototype

```
UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE(FOnWardrobePathsChanged)
```

Явное объявление · строки 470–470

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWardrobePathsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-488768"></a>

## UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 474 · prototype

```
UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE(FOnRiggingStateChanged)
```

Явное объявление · строки 474–474

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRiggingStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-488769"></a>

## UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 478 · prototype

```
UMetaHumanCharacter::DECLARE_MULTICAST_DELEGATE(FOnAnimationReinitialized)
```

Явное объявление · строки 478–478

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAnimationReinitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-488770"></a>

## UMetaHumanCharacter::NotifyRiggingStateChanged

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 484 · prototype

```
void UMetaHumanCharacter::NotifyRiggingStateChanged() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488687)

Комментарий исходника

```
Notifies that the rigging state of the character changed
```

<a id="sym-488771"></a>

## UMetaHumanCharacter::GetThumbnailPathInPackage

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 487 · prototype

```
FName UMetaHumanCharacter::GetThumbnailPathInPackage(const FString & InCharacterAssetPath,EMetaHumanCharacterThumbnailCameraPosition InThumbnailPosition)
```

[Разбор связанной реализации](symbols-0489.md#sym-488688)

Комментарий исходника

```
Generates a full object path from the character object path and camera position to be used in the package thumbnail map.
```

<a id="sym-488772"></a>

## UMetaHumanCharacter::ConfigureCollection

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacter.h, строка 496 · prototype

```
void UMetaHumanCharacter::ConfigureCollection()
```

[Разбор связанной реализации](symbols-0489.md#sym-488686)

Комментарий исходника

```
Ensures the internal Collection is correctly set up to build this Character.

Should be called when the Collection is initialized and any time the Collection's Character 
slot may have been modified.
```

<a id="sym-488773"></a>

## FMetaHumanCharacterAssemblySettings::FMetaHumanCharacterAssemblySettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterAssemblySettings.h, строка 27 · prototype

```
UE_API FMetaHumanCharacterAssemblySettings::FMetaHumanCharacterAssemblySettings()
```

[Разбор связанной реализации](symbols-0489.md#sym-488689)

<a id="sym-488774"></a>

## FMetaHumanCharacterAssemblySettings::~FMetaHumanCharacterAssemblySettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterAssemblySettings.h, строка 28 · prototype

```
UE_API FMetaHumanCharacterAssemblySettings::~FMetaHumanCharacterAssemblySettings()
```

[Разбор связанной реализации](symbols-0489.md#sym-488690)

<a id="sym-488775"></a>

## IMetaHumanCharacterAssemblySettingsExtender::~IMetaHumanCharacterAssemblySettingsExtender

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterAssemblySettings.h, строка 66 · prototype

```
IMetaHumanCharacterAssemblySettingsExtender::~IMetaHumanCharacterAssemblySettingsExtender()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488776"></a>

## IMetaHumanCharacterAssemblySettingsExtender::PostConstructionEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterAssemblySettings.h, строка 69 · function

```
void IMetaHumanCharacterAssemblySettingsExtender::PostConstructionEdit(FMetaHumanCharacterAssemblySettings * AssemblySettings)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-488777"></a>

## FMetaHumanCharacterCustomVersion::FMetaHumanCharacterCustomVersion

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterCustomVersion.h, строка 30 · prototype

```
FMetaHumanCharacterCustomVersion::FMetaHumanCharacterCustomVersion()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488778"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 31 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterEyesIrisPattern,EMetaHumanCharacterEyesIrisPattern::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488779"></a>

## FMetaHumanCharacterEyeIrisProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 98 · function

```
bool FMetaHumanCharacterEyeIrisProperties::operator ==(const FMetaHumanCharacterEyeIrisProperties & InOther) const
```

AST · строки 98–115

```
100 Возвращает IrisPattern == InOther.IrisPattern && IrisRotation == InOther.IrisRotation && PrimaryColorU == InOther.PrimaryColorU && PrimaryColorV == InOther.PrimaryColorV && SecondaryColorU == InOther.SecondaryColorU && SecondaryColorV == InOther.SecondaryColorV && ColorBlend == InOther.ColorBlend && ColorBlendSoftness == InOther.ColorBlendSoftness && BlendMethod == InOther.BlendMethod && ShadowDetails == InOther.ShadowDetails && LimbalRingColor == InOther.LimbalRingColor && LimbalRingSize == InOther.LimbalRingSize && LimbalRingSoftness == InOther.LimbalRingSoftness && GlobalSaturation == InOther.GlobalSaturation && GlobalTint == InOther.GlobalTint
```

<a id="sym-488780"></a>

## FMetaHumanCharacterEyeIrisProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 117 · function

```
bool FMetaHumanCharacterEyeIrisProperties::operator !=(const FMetaHumanCharacterEyeIrisProperties & InOther) const
```

AST · строки 117–120

```
119 Возвращает !(*this == InOther)
```

<a id="sym-488781"></a>

## FMetaHumanCharacterEyePupilProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 134 · function

```
bool FMetaHumanCharacterEyePupilProperties::operator ==(const FMetaHumanCharacterEyePupilProperties & InOther) const
```

AST · строки 134–138

```
136 Возвращает Dilation == InOther.Dilation && Feather == InOther.Feather
```

<a id="sym-488782"></a>

## FMetaHumanCharacterEyePupilProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 140 · function

```
bool FMetaHumanCharacterEyePupilProperties::operator !=(const FMetaHumanCharacterEyePupilProperties & InOther) const
```

AST · строки 140–143

```
142 Возвращает !(*this == InOther)
```

<a id="sym-488783"></a>

## FMetaHumanCharacterEyeScleraProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 174 · function

```
bool FMetaHumanCharacterEyeScleraProperties::operator ==(const FMetaHumanCharacterEyeScleraProperties & InOther) const
```

AST · строки 174–183

```
176 Возвращает Rotation == InOther.Rotation && bUseCustomTint == InOther.bUseCustomTint && (bUseCustomTint? Tint == InOther.Tint : true) && TransmissionSpread == InOther.TransmissionSpread && TransmissionColor == InOther.TransmissionColor && VascularityIntensity == InOther.VascularityIntensity && VascularityCoverage == InOther.VascularityCoverage
```

<a id="sym-488784"></a>

## FMetaHumanCharacterEyeScleraProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 185 · function

```
bool FMetaHumanCharacterEyeScleraProperties::operator !=(const FMetaHumanCharacterEyeScleraProperties & InOther) const
```

AST · строки 185–188

```
187 Возвращает !(*this == InOther)
```

<a id="sym-488785"></a>

## FMetaHumanCharacterEyeCorneaProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 206 · function

```
bool FMetaHumanCharacterEyeCorneaProperties::operator ==(const FMetaHumanCharacterEyeCorneaProperties & InOther) const
```

AST · строки 206–211

```
208 Возвращает Size == InOther.Size && LimbusSoftness == InOther.LimbusSoftness && LimbusColor == InOther.LimbusColor
```

<a id="sym-488786"></a>

## FMetaHumanCharacterEyeCorneaProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 213 · function

```
bool FMetaHumanCharacterEyeCorneaProperties::operator !=(const FMetaHumanCharacterEyeCorneaProperties & InOther) const
```

AST · строки 213–216

```
215 Возвращает !(*this == InOther)
```

<a id="sym-488787"></a>

## FMetaHumanCharacterEyeProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 236 · prototype

```
bool FMetaHumanCharacterEyeProperties::operator ==(const FMetaHumanCharacterEyeProperties & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488693)

<a id="sym-488788"></a>

## FMetaHumanCharacterEyeProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 237 · prototype

```
bool FMetaHumanCharacterEyeProperties::operator !=(const FMetaHumanCharacterEyeProperties & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488694)

<a id="sym-488789"></a>

## FMetaHumanCharacterEyesSettings::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 251 · prototype

```
bool FMetaHumanCharacterEyesSettings::operator ==(const FMetaHumanCharacterEyesSettings & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488691)

<a id="sym-488790"></a>

## FMetaHumanCharacterEyesSettings::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 252 · prototype

```
bool FMetaHumanCharacterEyesSettings::operator !=(const FMetaHumanCharacterEyesSettings & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488692)

<a id="sym-488791"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 268 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterEyelashesType,EMetaHumanCharacterEyelashesType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488792"></a>

## FMetaHumanCharacterEyelashesProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 299 · function

```
bool FMetaHumanCharacterEyelashesProperties::operator ==(const FMetaHumanCharacterEyelashesProperties & InOther) const
```

AST · строки 299–309

```
301 Возвращает Type == InOther.Type && DyeColor == InOther.DyeColor && Melanin == InOther.Melanin && Redness == InOther.Redness && Roughness == InOther.Roughness && SaltAndPepper == InOther.SaltAndPepper && Lightness == InOther.Lightness && bEnableGrooms == InOther.bEnableGrooms
```

<a id="sym-488793"></a>

## FMetaHumanCharacterEyelashesProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 311 · function

```
bool FMetaHumanCharacterEyelashesProperties::operator !=(const FMetaHumanCharacterEyelashesProperties & InOther) const
```

AST · строки 311–314

```
313 Возвращает !(*this == InOther)
```

<a id="sym-488794"></a>

## FMetaHumanCharacterEyelashesProperties::AreMaterialsUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterEyes.h, строка 316 · function

```
bool FMetaHumanCharacterEyelashesProperties::AreMaterialsUpdated(const FMetaHumanCharacterEyelashesProperties & InOther) const
```

AST · строки 316–322

```
318 Возвращает !(DyeColor == InOther.DyeColor && Melanin == InOther.Melanin && Redness == InOther.Redness && Roughness == InOther.Roughness)
```

<a id="sym-488795"></a>

## FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterGeneratedAssets.h, строка 70 · prototype

```
bool FMetaHumanCharacterGeneratedAssets::RemoveAssetMetadata(TNotNull<const UObject * > InAsset)
```

[Разбор связанной реализации](symbols-0489.md#sym-488695)

Комментарий исходника

```
Utility to remove metadata for a given asset
```

<a id="sym-488796"></a>

## FMetaHumanCharacterGeneratedAssetOptions::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterGeneratedAssets.h, строка 81 · prototype

```
bool FMetaHumanCharacterGeneratedAssetOptions::operator ==(const FMetaHumanCharacterGeneratedAssetOptions & Other) const
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488797"></a>

## FMetaHumanCharacterGeneratedAssetOptions::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterGeneratedAssets.h, строка 82 · prototype

```
bool FMetaHumanCharacterGeneratedAssetOptions::operator !=(const FMetaHumanCharacterGeneratedAssetOptions & Other) const
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488798"></a>

## FMetaHumanCharacterFoundationMakeupProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 32 · function

```
bool FMetaHumanCharacterFoundationMakeupProperties::operator ==(const FMetaHumanCharacterFoundationMakeupProperties & InOther) const
```

AST · строки 32–40

```
34 Возвращает bApplyFoundation == InOther.bApplyFoundation && Color == InOther.Color && PresetIndex == InOther.PresetIndex && Intensity == InOther.Intensity && Roughness == InOther.Roughness && Concealer == InOther.Concealer
```

<a id="sym-488799"></a>

## FMetaHumanCharacterFoundationMakeupProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 42 · function

```
bool FMetaHumanCharacterFoundationMakeupProperties::operator !=(const FMetaHumanCharacterFoundationMakeupProperties & InOther) const
```

AST · строки 42–45

```
44 Возвращает !(*this == InOther)
```

<a id="sym-488800"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 63 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterEyeMakeupType,EMetaHumanCharacterEyeMakeupType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488801"></a>

## FMetaHumanCharacterEyeMakeupProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 88 · function

```
bool FMetaHumanCharacterEyeMakeupProperties::operator ==(const FMetaHumanCharacterEyeMakeupProperties & InOther) const
```

AST · строки 88–96

```
90 Возвращает Type == InOther.Type && PrimaryColor == InOther.PrimaryColor && SecondaryColor == InOther.SecondaryColor && Roughness == InOther.Roughness && Opacity == InOther.Opacity && Metalness == InOther.Metalness
```

<a id="sym-488802"></a>

## FMetaHumanCharacterEyeMakeupProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 98 · function

```
bool FMetaHumanCharacterEyeMakeupProperties::operator !=(const FMetaHumanCharacterEyeMakeupProperties & InOther) const
```

AST · строки 98–101

```
100 Возвращает !(*this == InOther)
```

<a id="sym-488803"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 115 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterBlushMakeupType,EMetaHumanCharacterBlushMakeupType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488804"></a>

## FMetaHumanCharacterBlushMakeupProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 134 · function

```
bool FMetaHumanCharacterBlushMakeupProperties::operator ==(const FMetaHumanCharacterBlushMakeupProperties & InOther) const
```

AST · строки 134–140

```
136 Возвращает Type == InOther.Type && Color == InOther.Color && Intensity == InOther.Intensity && Roughness == InOther.Roughness
```

<a id="sym-488805"></a>

## FMetaHumanCharacterBlushMakeupProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 142 · function

```
bool FMetaHumanCharacterBlushMakeupProperties::operator !=(const FMetaHumanCharacterBlushMakeupProperties & InOther) const
```

AST · строки 142–145

```
144 Возвращает !(*this == InOther)
```

<a id="sym-488806"></a>

## FMetaHumanCharacterLipsMakeupProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 180 · function

```
bool FMetaHumanCharacterLipsMakeupProperties::operator ==(const FMetaHumanCharacterLipsMakeupProperties & InOther) const
```

AST · строки 180–187

```
182 Возвращает Type == InOther.Type && Color == InOther.Color && Roughness == InOther.Roughness && Opacity == InOther.Opacity && Metalness == InOther.Metalness
```

<a id="sym-488807"></a>

## FMetaHumanCharacterLipsMakeupProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 189 · function

```
bool FMetaHumanCharacterLipsMakeupProperties::operator !=(const FMetaHumanCharacterLipsMakeupProperties & InOther) const
```

AST · строки 189–192

```
191 Возвращает !(*this == InOther)
```

<a id="sym-488808"></a>

## FMetaHumanCharacterMakeupSettings::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 214 · function

```
bool FMetaHumanCharacterMakeupSettings::operator ==(const FMetaHumanCharacterMakeupSettings & InOther) const
```

AST · строки 214–220

```
216 Возвращает Foundation == InOther.Foundation && Eyes == InOther.Eyes && Blush == InOther.Blush && Lips == InOther.Lips
```

<a id="sym-488809"></a>

## FMetaHumanCharacterMakeupSettings::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMakeup.h, строка 222 · function

```
bool FMetaHumanCharacterMakeupSettings::operator !=(const FMetaHumanCharacterMakeupSettings & InOther) const
```

AST · строки 222–225

```
224 Возвращает !(*this == InOther)
```

<a id="sym-488810"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMaterialSet.h, строка 21 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterSkinMaterialSlot,EMetaHumanCharacterSkinMaterialSlot::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488811"></a>

## FMetaHumanCharacterFaceMaterialSet::ForEachSkinMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMaterialSet.h, строка 56 · function

```
void FMetaHumanCharacterFaceMaterialSet::ForEachSkinMaterial(TFunction<void (EMetaHumanCharacterSkinMaterialSlot,MaterialType *)> InCallback) const
```

AST · строки 56–68

```
58 Перебор — for (const TPair<EMetaHumanCharacterSkinMaterialSlot, TObjectPtr<class UMaterialInstance>>& SkinMaterialPair : Skin)
60   Объявляет — const EMetaHumanCharacterSkinMaterialSlot Slot = SkinMaterialPair.Key;
61   Объявляет — class UMaterialInstance* Material = SkinMaterialPair.Value;
63   Если (MaterialType* SkinMaterial = Cast<MaterialType>(Material))
65     Вызывает InCallback(Slot, SkinMaterial)
```

<a id="sym-488812"></a>

## FMetaHumanCharacterFaceMaterialSet::ForEachEyelashMaterial

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterMaterialSet.h, строка 71 · function

```
void FMetaHumanCharacterFaceMaterialSet::ForEachEyelashMaterial(TFunction<void (MaterialType *)> InCallback) const
```

AST · строки 71–82

```
73 Если (MaterialType* EyelashMaterial = Cast<MaterialType>(Eyelashes))
75   Вызывает InCallback(EyelashMaterial)
78 Если (MaterialType* EyelashMaterial = Cast<MaterialType>(EyelashesHiLods))
80   Вызывает InCallback(EyelashMaterial)
```

<a id="sym-488813"></a>

## FMetaHumanCharacterSkinProperties::EqualForTextureSynthesis

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 82 · prototype

```
bool FMetaHumanCharacterSkinProperties::EqualForTextureSynthesis(const FMetaHumanCharacterSkinProperties & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488702)

Комментарий исходника

```
Returns true if the properties that drive texture synthesis are equal.
Used to skip re-synthesis when only non-texture properties (e.g. roughness, nail/palm settings) changed.
Keep in sync with UMetaHumanCharacterEditorSkinTool::Setup() WatchProperty -> UpdateSkinSynthesizedTexture bindings.
```

<a id="sym-488814"></a>

## FMetaHumanCharacterSkinProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 83 · prototype

```
bool FMetaHumanCharacterSkinProperties::operator ==(const FMetaHumanCharacterSkinProperties & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488703)

<a id="sym-488815"></a>

## FMetaHumanCharacterSkinProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 84 · prototype

```
bool FMetaHumanCharacterSkinProperties::operator !=(const FMetaHumanCharacterSkinProperties & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488704)

<a id="sym-488816"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 97 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterFrecklesMask,EMetaHumanCharacterFrecklesMask::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488817"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 174 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterSkinPreviewMaterial,EMetaHumanCharacterSkinPreviewMaterial::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488818"></a>

## FMetaHumanCharacterSkinTextureSet::Append

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 195 · prototype

```
void FMetaHumanCharacterSkinTextureSet::Append(const FMetaHumanCharacterSkinTextureSet & InOther)
```

[Разбор связанной реализации](symbols-0489.md#sym-488708)

Комментарий исходника

```
Appends another texture set to this one.
Replaces or adds any new textures from InOther
```

<a id="sym-488819"></a>

## FMetaHumanCharacterSkinTextureSoftSet::LoadTextureSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 217 · prototype

```
FMetaHumanCharacterSkinTextureSet FMetaHumanCharacterSkinTextureSoftSet::LoadTextureSet() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488709)

Комментарий исходника

```
Load the textures and returns a texture set
```

<a id="sym-488820"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 233 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterTeethAndEyesSlot,EMetaHumanCharacterTeethAndEyesSlot::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488821"></a>

## FMetaHumanCharacterMaterialOverrideSet::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 254 · prototype

```
bool FMetaHumanCharacterMaterialOverrideSet::operator ==(const FMetaHumanCharacterMaterialOverrideSet & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488705)

<a id="sym-488822"></a>

## FMetaHumanCharacterMaterialOverrideSet::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 255 · prototype

```
bool FMetaHumanCharacterMaterialOverrideSet::operator !=(const FMetaHumanCharacterMaterialOverrideSet & InOther) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488706)

<a id="sym-488823"></a>

## ENUM_RANGE_BY_VALUES

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 268 · prototype

```
ENUM_RANGE_BY_VALUES(ERequestTextureResolution,ERequestTextureResolution::Res2k,ERequestTextureResolution::Res4k,ERequestTextureResolution::Res8k)
```

[Одноимённые определения макроса](macros.md#macro-513)

<a id="sym-488824"></a>

## FMetaHumanCharacterTextureSourceResolutions::SetAllResolutionsTo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 302 · prototype

```
void FMetaHumanCharacterTextureSourceResolutions::SetAllResolutionsTo(ERequestTextureResolution InResolution)
```

[Разбор связанной реализации](symbols-0489.md#sym-488712)

Комментарий исходника

```
@brief Sets all resolutions to be the same
```

<a id="sym-488825"></a>

## FMetaHumanCharacterTextureSourceResolutions::AreAllResolutionsEqualTo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 307 · prototype

```
bool FMetaHumanCharacterTextureSourceResolutions::AreAllResolutionsEqualTo(ERequestTextureResolution InResolution) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488713)

Комментарий исходника

```
@brief Returns true if all resolutions are the same as InResolution
```

<a id="sym-488826"></a>

## FMetaHumanCharacterTextureMaterialOverrides::ShouldInheritUIParamsAndSrcTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 333 · function

```
bool FMetaHumanCharacterTextureMaterialOverrides::ShouldInheritUIParamsAndSrcTextures() const
```

AST · строки 333–336

```
335 Возвращает !bEnableMaterialOverrides || bInheritUIParamsAndSrcTextures
```

<a id="sym-488827"></a>

## FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 345 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488828"></a>

## FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 346 · prototype

```
FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings(const FMetaHumanCharacterSkinSettings & Other)
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488829"></a>

## FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 347 · prototype

```
FMetaHumanCharacterSkinSettings::FMetaHumanCharacterSkinSettings(FMetaHumanCharacterSkinSettings && Other)
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488830"></a>

## FMetaHumanCharacterSkinSettings::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 348 · prototype

```
FMetaHumanCharacterSkinSettings & FMetaHumanCharacterSkinSettings::operator =(const FMetaHumanCharacterSkinSettings & Other)
```

Явное объявление · строки 348–348

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488831"></a>

## FMetaHumanCharacterSkinSettings::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 349 · prototype

```
FMetaHumanCharacterSkinSettings & FMetaHumanCharacterSkinSettings::operator =(FMetaHumanCharacterSkinSettings && Other)
```

Явное объявление · строки 349–349

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488832"></a>

## FMetaHumanCharacterSkinSettings::GetFinalSkinTextureSet

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 383 · prototype

```
FMetaHumanCharacterSkinTextureSet FMetaHumanCharacterSkinSettings::GetFinalSkinTextureSet(const FMetaHumanCharacterSkinTextureSet & InSkinTextureSet) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488710)

Комментарий исходника

```
Returns a texture set considering the TextureMaterialOverrides.bEnableTextureOverrides flag.
If the flag is enabled any texture in TextureMaterialOverrides.TextureOverrides are going to be
present in the returned texture set
```

<a id="sym-488833"></a>

## FMetaHumanCharacterSkinSettings::PostSerialize

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterSkin.h, строка 386 · prototype

```
void FMetaHumanCharacterSkinSettings::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0489.md#sym-488711)

Комментарий исходника

```
Migrates deprecated properties to TextureMaterialOverrides
```

<a id="sym-488834"></a>

## FMetaHumanCharacterTargetKeyPoints::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 35 · function

```
bool FMetaHumanCharacterTargetKeyPoints::operator ==(const FMetaHumanCharacterTargetKeyPoints & Other) const
```

AST · строки 35–41

```
37 Возвращает CharacterBodyVertexIndexes.OrderIndependentCompareEqual(Other.CharacterBodyVertexIndexes) && CharacterHeadVertexIndexes.OrderIndependentCompareEqual(Other.CharacterHeadVertexIndexes) && TargetBodyPositions.OrderIndependentCompareEqual(Other.TargetBodyPositions) && TargetHeadPositions.OrderIndependentCompareEqual(Other.TargetHeadPositions)
```

<a id="sym-488835"></a>

## FMetaHumanCharacterTargetKeyPoints::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 43 · function

```
bool FMetaHumanCharacterTargetKeyPoints::operator !=(const FMetaHumanCharacterTargetKeyPoints & Other) const
```

AST · строки 43–46

```
45 Возвращает !(*this == Other)
```

<a id="sym-488836"></a>

## FMetaHumanCharacterTargetMeshKey::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 63 · function

```
bool FMetaHumanCharacterTargetMeshKey::operator ==(const FMetaHumanCharacterTargetMeshKey & Other) const
```

AST · строки 63–66

```
65 Возвращает BodyMesh == Other.BodyMesh && HeadMesh == Other.HeadMesh && CombinedMesh == Other.CombinedMesh
```

<a id="sym-488837"></a>

## FMetaHumanCharacterTargetMeshKey::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 68 · function

```
bool FMetaHumanCharacterTargetMeshKey::operator !=(const FMetaHumanCharacterTargetMeshKey & Other) const
```

AST · строки 68–71

```
70 Возвращает !(*this == Other)
```

<a id="sym-488838"></a>

## operator <<

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 74 · function

```
FArchive & operator <<(FArchive & Ar,FMetaHumanCharacterTargetMeshKey & K)
```

Границы Ctags · строки 74–80

```
76 Операция — Ar << K.BodyMesh
77 Операция — Ar << K.HeadMesh
78 Операция — Ar << K.CombinedMesh
79 Возвращает Ar
```

<a id="sym-488839"></a>

## GetTypeHash

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 82 · function

```
uint32 GetTypeHash(const FMetaHumanCharacterTargetMeshKey & Key)
```

AST · строки 82–85

```
84 Возвращает HashCombine(GetTypeHash(Key.BodyMesh), GetTypeHash(Key.HeadMesh), GetTypeHash(Key.CombinedMesh))
```

<a id="sym-488840"></a>

## operator <

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 87 · function

```
bool operator <(const FMetaHumanCharacterTargetMeshKey & Left,const FMetaHumanCharacterTargetMeshKey & Right)
```

AST · строки 87–103

```
90 Объявляет — auto ComparePaths = [](const TSoftObjectPtr<UObject>& Left, const TSoftObjectPtr<UObject>& Right) { return Left.ToSoftObjectPath().ToString() < Right.ToSoftObjectPath().ToString(); };
96 Если (ComparePaths(Left.BodyMesh, Right.BodyMesh))
96   Возвращает true
97 Если (ComparePaths(Right.BodyMesh, Left.BodyMesh))
97   Возвращает false
99 Если (ComparePaths(Left.HeadMesh, Right.HeadMesh))
99   Возвращает true
100 Если (ComparePaths(Right.HeadMesh, Left.HeadMesh))
100   Возвращает false
102 Возвращает ComparePaths(Left.CombinedMesh, Right.CombinedMesh)
```

<a id="sym-488841"></a>

## operator <::__anon5f81923b0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTargetKeyPoints.h, строка 92 · function

```
operator <::__anon5f81923b0102(const TSoftObjectPtr<UObject>& Left, const TSoftObjectPtr<UObject>& Right)
```

Лямбда AST · строки 92–94

```
90 Захват лямбды — []
93 Возвращает Left.ToSoftObjectPath().ToString() < Right.ToSoftObjectPath().ToString()
```

<a id="sym-488842"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTeeth.h, строка 25 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterTeethType,EMetaHumanCharacterTeethType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488843"></a>

## FMetaHumanCharacterTeethProperties::operator ==

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTeeth.h, строка 84 · function

```
bool FMetaHumanCharacterTeethProperties::operator ==(const FMetaHumanCharacterTeethProperties & InOther) const
```

AST · строки 84–103

```
86 Возвращает ToothLength == InOther.ToothLength && ToothSpacing == InOther.ToothSpacing && UpperShift == InOther.UpperShift && LowerShift == InOther.LowerShift && Overbite == InOther.Overbite && Overjet == InOther.Overjet && WornDown == InOther.WornDown && Polycanine == InOther.Polycanine && RecedingGums == InOther.RecedingGums && Narrowness == InOther.Narrowness && Variation == InOther.Variation && JawOpen == InOther.JawOpen && TeethColor == InOther.TeethColor && GumColor == InOther.GumColor && PlaqueColor == InOther.PlaqueColor && PlaqueAmount == InOther.PlaqueAmount && EnableShowTeethExpression == InOther.EnableShowTeethExpression
```

<a id="sym-488844"></a>

## FMetaHumanCharacterTeethProperties::operator !=

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTeeth.h, строка 105 · function

```
bool FMetaHumanCharacterTeethProperties::operator !=(const FMetaHumanCharacterTeethProperties & InOther) const
```

AST · строки 105–108

```
107 Возвращает !(*this == InOther)
```

<a id="sym-488845"></a>

## FMetaHumanCharacterTeethProperties::AreMaterialsUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTeeth.h, строка 110 · function

```
bool FMetaHumanCharacterTeethProperties::AreMaterialsUpdated(const FMetaHumanCharacterTeethProperties & InOther) const
```

AST · строки 110–116

```
112 Возвращает !(TeethColor == InOther.TeethColor && GumColor == InOther.GumColor && PlaqueColor == InOther.PlaqueColor && PlaqueAmount == InOther.PlaqueAmount)
```

<a id="sym-488846"></a>

## FMetaHumanCharacterTeethProperties::IsVariantUpdated

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterTeeth.h, строка 118 · function

```
bool FMetaHumanCharacterTeethProperties::IsVariantUpdated(const FMetaHumanCharacterTeethProperties & InOther) const
```

AST · строки 118–132

```
120 Возвращает !(ToothLength == InOther.ToothLength && ToothSpacing == InOther.ToothSpacing && UpperShift == InOther.UpperShift && LowerShift == InOther.LowerShift && Overbite == InOther.Overbite && Overjet == InOther.Overjet && WornDown == InOther.WornDown && Polycanine == InOther.Polycanine && RecedingGums == InOther.RecedingGums && Narrowness == InOther.Narrowness && Variation == InOther.Variation && JawOpen == InOther.JawOpen)
```

<a id="sym-488847"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 31 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterEnvironment,EMetaHumanCharacterEnvironment::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488848"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 47 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterLOD,EMetaHumanCharacterLOD::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488849"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 62 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterCameraFrame,EMetaHumanCharacterCameraFrame::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488850"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 73 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanCharacterRenderingQuality,EMetaHumanCharacterRenderingQuality::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-488851"></a>

## FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 82 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488852"></a>

## FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 83 · prototype

```
FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings(const FMetaHumanCharacterViewportSettings & Other)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488853"></a>

## FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 84 · prototype

```
FMetaHumanCharacterViewportSettings::FMetaHumanCharacterViewportSettings(FMetaHumanCharacterViewportSettings && Other)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-488854"></a>

## FMetaHumanCharacterViewportSettings::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 85 · prototype

```
FMetaHumanCharacterViewportSettings & FMetaHumanCharacterViewportSettings::operator =(const FMetaHumanCharacterViewportSettings & Other)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488855"></a>

## FMetaHumanCharacterViewportSettings::operator =

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacter/Public/MetaHumanCharacterViewport.h, строка 86 · prototype

```
FMetaHumanCharacterViewportSettings & FMetaHumanCharacterViewportSettings::operator =(FMetaHumanCharacterViewportSettings && Other)
```

Явное объявление · строки 86–86

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-488856"></a>

## MenuExtension_MetaHumanCharacter::ExecuteRemoveTexturesAndRigs

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 37 · function

```
void MenuExtension_MetaHumanCharacter::ExecuteRemoveTexturesAndRigs(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 37–79

```
39 Если (InCBContext)
41   Объявляет — const TArray<UMetaHumanCharacter*> Characters = InCBContext->LoadSelectedObjects<UMetaHumanCharacter>();
43   Перебор — for (UMetaHumanCharacter* Character : Characters)
45     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
47     Объявляет — const bool bFocusIfOpened = false;
48     Объявляет — const bool bHasOpenedEditor = AssetEditorSubsystem->FindEditorForAsset(Character, bFocusIfOpened) != nullptr;
50     Если (bHasOpenedEditor)
53       Объявляет — const FText Title = FText::Format(LOCTEXT("RemoveTexturesAndRigs_CloseAssetTitle", "Remove Textures and Rigs from '{0}'"), FText::FromString(Character->GetName()));
55       Объявляет — const FText Message = FText::Format(LOCTEXT("RemoveTexturesAndRigs_CloseAssetMessage", "'{0}' has its asset editor opened. Removing textures and rigs requires the asset editor to be closed first. Would you like to proceed?"), FText::FromString(Character->GetName()));
56       Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::YesNo, Message, Title);
57       Если (Response == EAppReturnType::No)
59         Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Display, "Skipping convertion to preset for character '{CharacterName}'", Character->GetName())
60         Переходит к следующей итерации — continue;
64     Если (bHasOpenedEditor)
66       Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Character)
69     Объявляет — const bool bConverted = UMetaHumanCharacterEditorSubsystem::Get()->RemoveTexturesAndRigs(Character);
71     Если (!bConverted)
73       Объявляет — const FText Message = FText::Format(LOCTEXT("ConvertToPreset_Failed", "Failed to remove texures and rigs from '{0}'"), FText::FromString(Character->GetName()));
75       Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Message)
```

<a id="sym-488857"></a>

## MenuExtension_MetaHumanCharacter::ExecuteRemoveUnusedWardrobeItems

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 81 · function

```
void MenuExtension_MetaHumanCharacter::ExecuteRemoveUnusedWardrobeItems(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 81–190

```
83 Если (InCBContext)
85   Объявляет — const TArray<UMetaHumanCharacter*> Characters = InCBContext->LoadSelectedObjects<UMetaHumanCharacter>();
87   Перебор — for (UMetaHumanCharacter* Character : Characters)
89     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
91     Объявляет — const bool bFocusIfOpened = false;
92     Объявляет — const bool bHasOpenedEditor = AssetEditorSubsystem->FindEditorForAsset(Character, bFocusIfOpened) != nullptr;
94     Если (bHasOpenedEditor)
97       Объявляет — const FText Title = FText::Format(LOCTEXT("RemoveUnusedWadrobeItems_CloseAssetTitle", "Remove unused wardrobe items from {0}"), FText::FromString(Character->GetName()));
99       Объявляет — const FText Message = FText::Format(LOCTEXT("RemoveUnusedWardrobeItems_CloseAssetMessage", "{0} has its asset editor opened. Removing unused wardrobe items requires the asset editor to be closed first. Would you like to proceed?"), FText::FromString(Character->GetName()));
101       Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::YesNo, Message, Title);
102       Если (Response == EAppReturnType::No)
104         Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Display, "Skipping removing unused wardrobe items for '{CharacterName}'", Character->GetName())
105         Переходит к следующей итерации — continue;
109     Если (bHasOpenedEditor)
111       Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(Character)
116     Вызывает Character->WardrobePaths.Empty()
117     Вызывает Character->CharacterIndividualAssets.Empty()
118     Вызывает Character->PipelinesPerClass.Empty()
121     Если (UMetaHumanCollection* Collection = Character->GetMutableInternalCollection())
123       Объявляет — TArray<FMetaHumanCharacterPaletteItem> ItemsToRemove;
125       Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Collection->GetItems())
127         Если (Item.SlotName == UE::MetaHuman::CharacterPipelineSlots::Character)
129           Переходит к следующей итерации — continue;
132         Объявляет — TNotNull<const UMetaHumanInstance*> Instance = Collection->GetDefaultInstance();
133         Объявляет — const FMetaHumanPaletteItemKey PaletteItemKey = Item.GetItemKey();
135         Объявляет — const FMetaHumanPipelineSlotSelection SlotSelection{ Item.SlotName, PaletteItemKey };
136         Если (!Instance->ContainsSlotSelection(SlotSelection))
138           Вызывает ItemsToRemove.Add(Item)
142       Перебор — for (const FMetaHumanCharacterPaletteItem& Item : ItemsToRemove)
144         Объявляет — const FMetaHumanPaletteItemKey ItemKeyToRemove = Item.GetItemKey();
146         Если (!Collection->TryRemoveItem(ItemKeyToRemove))
148           Вызывает UE_LOGFMT(LogMetaHumanCharacterEditor, Error, "Error removing {ItemKey} from {CharacterName}", ItemKeyToRemove.ToDebugString(), Character->GetName())
153       Объявляет — TMap<FName, TSet<FSoftObjectPath>> KeptPathsPerSlot;
154       Перебор — for (const FMetaHumanCharacterPaletteItem& Item : Collection->GetItems())
156         Объявляет — FEditorOnlyAssetReference ExternalWardrobeItem;
157         Если (Item.GetItemKey().TryGetExternalWardrobeItem(ExternalWardrobeItem))
159           Вызывает KeptPathsPerSlot.FindOrAdd(Item.SlotName).Add(ExternalWardrobeItem.ToSoftObjectPath())
165       Цикл — for (auto SlotIt = Character->WardrobeIndividualAssets.CreateIterator(); SlotIt; ++SlotIt)
167         Объявляет — const TSet<FSoftObjectPath>* KeptPaths = KeptPathsPerSlot.Find(SlotIt.Key());
169         Объявляет — const int32 RemovedCount = SlotIt.Value().Items.RemoveAll( [KeptPaths](const TSoftObjectPtr<UMetaHumanWardrobeItem>& WardrobeItem) { return !KeptPaths || !KeptPaths->Contains(WardrobeItem.ToSoftObjectPath()); });
175         Если (RemovedCount > 0)
177           Вызывает Character->Modify()
180         Если (SlotIt.Value().Items.IsEmpty())
182           Вызывает SlotIt.RemoveCurrent()
187     Вызывает Character->MarkPackageDirty()
```

<a id="sym-488858"></a>

## MenuExtension_MetaHumanCharacter::ExecuteRemoveUnusedWardrobeItems::__anon024f6cff0102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 171 · function

```
MenuExtension_MetaHumanCharacter::ExecuteRemoveUnusedWardrobeItems::__anon024f6cff0102(const TSoftObjectPtr<UMetaHumanWardrobeItem>& WardrobeItem)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [KeptPaths]
172 Возвращает !KeptPaths || !KeptPaths->Contains(WardrobeItem.ToSoftObjectPath())
```

<a id="sym-488859"></a>

## MenuExtension_MetaHumanCharacter::ExecuteSpawnActor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 192 · function

```
void MenuExtension_MetaHumanCharacter::ExecuteSpawnActor(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 192–203

```
194 Объявляет — const TArray<UMetaHumanCharacter*> Characters = InCBContext->LoadSelectedObjects<UMetaHumanCharacter>();
196 Перебор — for (UMetaHumanCharacter* Character : Characters)
198   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
199   Вызывает AssetEditorSubsystem->OpenEditorForAsset(Character)
201   Вызывает UMetaHumanCharacterEditorSubsystem::Get()->SpawnMetaHumanActor(Character)
```

<a id="sym-488860"></a>

## MenuExtension_MetaHumanCharacter::ExtendAssetActions

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 205 · function

```
void MenuExtension_MetaHumanCharacter::ExtendAssetActions()
```

AST · строки 205–253

```
207 Объявляет — FToolMenuOwnerScoped OwnderScoped(UE_MODULE_NAME);
209 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UMetaHumanCharacter::StaticClass()) ->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions")); { { const FText Label = LOCTEXT("MetaHumanCharacter_RemoveTexturesAndRigs", "Remove Textures and Rigs"); const FText Tooltip = LOCTEXT("MetaHumanCharacter_RemoveTexturesAndRigsTooltip", "Remove all textures and rigs from the character."); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteRemoveTexturesAndRigs, Context) ); Section.AddMenuEntry(TEXT("MetaHumanCharacter_RemoveTexturesAndRigs"), Label, Tooltip, Icon, UIAction); } { const FText Label = LOCTEXT("MetaHumanCharacter_RemoveUnusedWardrobeItems", "Remove Unused Wardrobe Items"); const FText Tooltip = LOCTEXT("MetaHumanCharacter_RemoveUnusedWardrobeItemsTooltip", "Removes references to unused wardrobe items from this character." "Useful to prevent invalid references when packaging the character for Fab"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteRemoveUnusedWardrobeItems, Context) ); Section.AddMenuEntry(TEXT("MetaHumanCharacter_RemoveUnusedWardrobeItems"), Label, Tooltip, Icon, UIAction); } { const FText Label = LOCTEXT("MetaHumanCharacter_SpawnActor", "Spawn Preview Actor"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteSpawnActor, Context) ); Section.AddMenuEntry(TEXT("MetaHumanCharacter_SpawnActor"), Label, FText::GetEmpty(), Icon, UIAction); } } } } ) )
```

<a id="sym-488861"></a>

## MenuExtension_MetaHumanCharacter::ExtendAssetActions::__anon024f6cff0202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 214 · function

```
MenuExtension_MetaHumanCharacter::ExtendAssetActions::__anon024f6cff0202(UToolMenu* InMenu)
```

Лямбда AST · строки 214–249

```
213 Захват лямбды — []
215 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>();
216 Если (Context && Context->SelectedAssets.Num() > 0)
218   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions"));
221   Объявляет — const FText Label = LOCTEXT("MetaHumanCharacter_RemoveTexturesAndRigs", "Remove Textures and Rigs");
222   Объявляет — const FText Tooltip = LOCTEXT("MetaHumanCharacter_RemoveTexturesAndRigsTooltip", "Remove all textures and rigs from the character.");
223   Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" };
224   Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteRemoveTexturesAndRigs, Context) );
227   Вызывает Section.AddMenuEntry(TEXT("MetaHumanCharacter_RemoveTexturesAndRigs"), Label, Tooltip, Icon, UIAction)
230   Объявляет — const FText Label = LOCTEXT("MetaHumanCharacter_RemoveUnusedWardrobeItems", "Remove Unused Wardrobe Items");
231   Объявляет — const FText Tooltip = LOCTEXT("MetaHumanCharacter_RemoveUnusedWardrobeItemsTooltip", "Removes references to unused wardrobe items from this character." "Useful to prevent invalid references when packaging the character for Fab");
233   Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" };
234   Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteRemoveUnusedWardrobeItems, Context) );
237   Вызывает Section.AddMenuEntry(TEXT("MetaHumanCharacter_RemoveUnusedWardrobeItems"), Label, Tooltip, Icon, UIAction)
240   Объявляет — const FText Label = LOCTEXT("MetaHumanCharacter_SpawnActor", "Spawn Preview Actor");
241   Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "ClassIcon.MetaHumanCharacter" };
242   Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteSpawnActor, Context) );
245   Вызывает Section.AddMenuEntry(TEXT("MetaHumanCharacter_SpawnActor"), Label, FText::GetEmpty(), Icon, UIAction)
```

<a id="sym-488862"></a>

## MenuExtension_MetaHumanCharacter::__anon024f6cff0302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 258 · function

```
MenuExtension_MetaHumanCharacter::__anon024f6cff0302
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — []
259 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateStatic(&ExtendAssetActions))
```

<a id="sym-488863"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 264 · function

```
FText UAssetDefinition_MetaHumanCharacter::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanCharacterDisplayName", "MetaHuman Character". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает LOCTEXT("MetaHumanCharacterDisplayName", "MetaHuman Character")
```

<a id="sym-488864"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 269 · function

```
FLinearColor UAssetDefinition_MetaHumanCharacter::GetAssetColor() const
```

AST · строки 269–272

```
271 Возвращает FColor::Orange
```

<a id="sym-488865"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 274 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCharacter::GetAssetClass() const
```

Возвращает результат UMetaHumanCharacter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает UMetaHumanCharacter::StaticClass()
```

<a id="sym-488866"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 279 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCharacter::GetAssetCategories() const
```

AST · строки 279–283

```
281 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath{ LOCTEXT("MetaHumanAssetCategoryPath", "MetaHuman") } };
282 Возвращает Categories
```

<a id="sym-488867"></a>

## UAssetDefinition_MetaHumanCharacter::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 285 · function

```
UThumbnailInfo * UAssetDefinition_MetaHumanCharacter::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 285–288

```
287 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-488868"></a>

## UAssetDefinition_MetaHumanCharacter::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.cpp, строка 290 · function

```
EAssetCommandResult UAssetDefinition_MetaHumanCharacter::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 290–420

```
292 Если (UE::MetaHuman::CVarUseDefaultEditor.GetValueOnGameThread())
294   Возвращает Super::OpenAssets(InOpenArgs)
297 Объявляет — const TArray<UMetaHumanCharacter*> LoadedCharacters = InOpenArgs.LoadObjects<UMetaHumanCharacter>();
299 Объявляет — const FText FailedToOpenCharacterBaseMessage = LOCTEXT("FailedToOpenCharacter", "Failed to open");
300 Объявляет — bool bHasErrors = false;
302 Перебор — for (UMetaHumanCharacter* MetaHumanCharacter : LoadedCharacters)
304   Если (!MetaHumanCharacter->IsCharacterValid())
306     Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FailedToOpenCharacterBaseMessage) ->AddToken(FUObjectToken::Create(MetaHumanCharacter)) ->AddText(LOCTEXT("CharacterInvalid", "is not valid"))
311     Записывает в bHasErrors значение true
313     Переходит к следующей итерации — continue;
316   Если (MetaHumanCharacter->HasFaceDNABlendshapes())
318     Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
319     Объявляет — constexpr uint64 GB = 1024 * 1024 * 1024;
320     Если (MemoryStats.AvailableVirtual < (10 * GB))
322       Объявляет — const FText NotEnoughMemoryTitle = LOCTEXT("NotEnoughMemoryDialogTitle", "Not enough memory to load MetaHuman Character");
323       Объявляет — const FText NotEnoughMemoryMessage = FText::Format(LOCTEXT("NotEnoughMemoryDialogMessage", "Loading a MetaHuman Character previously auto-rigged with blend shapes requires at least 10 GiB of free memory but only {0} is available.\n" "If you proceed the editor might crash. Would you like to continue?"), FText::AsMemory(MemoryStats.AvailableVirtual));
327       Объявляет — FSuppressableWarningDialog::FSetupInfo SetupInfo(NotEnoughMemoryMessage, NotEnoughMemoryTitle, TEXT("MetaHumanCharacterSuppressNotEnoughMemory"));
328       Записывает в SetupInfo.ConfirmText значение LOCTEXT("NotEnoughMemoryDialogConfirmText", "Yes")
329       Записывает в SetupInfo.CancelText значение LOCTEXT("NotEnoughMemoryDialogCancelText", "Cancel")
331       Объявляет — FSuppressableWarningDialog NotEnoughMemoryDialog{ SetupInfo };
333       Объявляет — const FSuppressableWarningDialog::EResult Result = NotEnoughMemoryDialog.ShowModal();
334       Если (Result == FSuppressableWarningDialog::EResult::Cancel)
336         Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FailedToOpenCharacterBaseMessage) ->AddToken(FUObjectToken::Create(MetaHumanCharacter)) ->AddText(NotEnoughMemoryTitle)
341         Записывает в bHasErrors значение true
343         Переходит к следующей итерации — continue;
348   Если (const TObjectPtr<UMetaHumanCollection> Collection = MetaHumanCharacter->GetInternalCollection())
350     Если (!IsValid(Collection->GetPipeline()))
352       Объявляет — const FText NoPipelineTitle = LOCTEXT("NoPipelineDialogTitle", "No Pipeline set on MetaHuman Character");
353       Объявляет — const FText NoPipelineMessage = LOCTEXT("NoPipelineDialogMessage", "This MetaHuman Character does not have a Pipeline set on its Collection " "which means it can't be loaded. \n" "Would you like to reset it to the default Pipeline?");
357       Объявляет — FSuppressableWarningDialog::FSetupInfo SetupInfo(NoPipelineMessage, NoPipelineTitle, TEXT("MetaHumanCharacterSuppressNoPipeline"));
358       Записывает в SetupInfo.ConfirmText значение LOCTEXT("NoPipelineDialogConfirmText", "Yes")
359       Записывает в SetupInfo.CancelText значение LOCTEXT("NoPipelineDialogCancelText", "Cancel")
361       Объявляет — FSuppressableWarningDialog NoPipelineDialog{ SetupInfo };
363       Объявляет — const FSuppressableWarningDialog::EResult Result = NoPipelineDialog.ShowModal();
364       Если (Result == FSuppressableWarningDialog::EResult::Cancel)
366         Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FailedToOpenCharacterBaseMessage) ->AddToken(FUObjectToken::Create(MetaHumanCharacter)) ->AddText(NoPipelineTitle)
371         Записывает в bHasErrors значение true
373         Переходит к следующей итерации — continue;
376       Вызывает MetaHumanCharacter->GetMutableInternalCollection()->SetDefaultPipeline()
377       Вызывает MetaHumanCharacter->MarkPackageDirty()
381   Объявляет — const bool bIsRunningPIE = GEditor && GEditor->IsPlaySessionInProgress();
382   Если (bIsRunningPIE && MetaHumanCharacter->HasFaceDNABlendshapes())
384     Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FailedToOpenCharacterBaseMessage) ->AddToken(FUObjectToken::Create(MetaHumanCharacter)) ->AddText(LOCTEXT("PIEIsRunning", "because there is an active PIE session and this character was rigged with blend shapes"))
389     Записывает в bHasErrors значение true
391     Переходит к следующей итерации — continue;
394   Если (!UMetaHumanCharacterEditorSubsystem::Get()->TryAddObjectToEdit(MetaHumanCharacter))
396     Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FailedToOpenCharacterBaseMessage) ->AddToken(FUObjectToken::Create(MetaHumanCharacter)) ->AddText(LOCTEXT("FailedToAdd", "failed to create editing state. The asset may be corrupted"))
401     Записывает в bHasErrors значение true
403     Переходит к следующей итерации — continue;
406   Объявляет — UMetaHumanCharacterAssetEditor* MetaHumanCharacterEditor = NewObject<UMetaHumanCharacterAssetEditor>(GetTransientPackage(), NAME_None, RF_Transient);
407   Вызывает MetaHumanCharacterEditor->SetObjectToEdit(MetaHumanCharacter)
408   Вызывает MetaHumanCharacterEditor->Initialize()
410   Вызывает UE::MetaHuman::Analytics::RecordOpenCharacterEditorEvent(MetaHumanCharacter)
413 Если (bHasErrors)
415   Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Open()
419 Возвращает EAssetCommandResult::Handled
```

<a id="sym-488869"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 17 · prototype

```
FText UAssetDefinition_MetaHumanCharacter::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488863)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-488870"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetColor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_MetaHumanCharacter::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488864)

<a id="sym-488871"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetClass

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCharacter::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488865)

<a id="sym-488872"></a>

## UAssetDefinition_MetaHumanCharacter::GetAssetCategories

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCharacter::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488866)

<a id="sym-488873"></a>

## UAssetDefinition_MetaHumanCharacter::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 21 · prototype

```
UThumbnailInfo * UAssetDefinition_MetaHumanCharacter::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488867)

<a id="sym-488874"></a>

## UAssetDefinition_MetaHumanCharacter::OpenAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanCharacter.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MetaHumanCharacter::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0489.md#sym-488868)

<a id="sym-488875"></a>

## UE::MetaHuman::DNAExportInternal::NormalizeReaderForLegacyUEMHCExport

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 62 · prototype

```
TSharedPtr<IDNAReader> UE::MetaHuman::DNAExportInternal::NormalizeReaderForLegacyUEMHCExport(const TSharedPtr<IDNAReader> & InReader,const FDNAConfig & TargetConfig)
```

[Разбор связанной реализации](symbols-0490.md#sym-489871)

<a id="sym-488876"></a>

## UE::MetaHuman::ExportCommonSourceAssets

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 76 · function

```
bool UE::MetaHuman::ExportCommonSourceAssets(const FString & DCCRootPath,TSharedPtr<FZipArchiveWriter> InArchiveWriter,const FString & OutputFolder,const FString & InMasksFolder,TArray<FString> & OutMaskFiles)
```

AST · строки 76–141

```
78 Объявляет — bool bResult = true;
80 Объявляет — auto AddFolderFilesToArchive = [DCCRootPath, InArchiveWriter, OutputFolder, &bResult](const FString& SubFolder, TArray<FString>& OutWrittenFiles) { // Adding common source files. const FString FullSubFolder = DCCRootPath / SubFolder; const FString SourceFolder = FPaths::ConvertRelativePathToFull(FullSubFolder); TArray<FString> FoundFiles; IFileManager::Get().FindFiles(FoundFiles, *SourceFolder); for (FString& SourceAssetFile : FoundFiles) { const FString FullAssetPath = FPaths::ConvertRelativePathToFull(SourceFolder / SourceAssetFile); bool bFileWritten = false; if (InArchiveWriter) { TArray<uint8> Data; if (FFileHelper::LoadFileToArray(Data, *FullAssetPath)) { InArchiveWriter->AddFile(SubFolder / SourceAssetFile, Data, FDateTime::Now()); bFileWritten = true; } else { const FText Message = FText::Format( LOCTEXT("DCCExportFailure_CopyCommonAsset", "Failed to copy {0}."), FText::FromString(FullAssetPath)); FMessageLog(UE::MetaHuman::MessageLogName).Error(Message); bResult = false; } } else { IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); FString DestinationFolder = OutputFolder / SubFolder; PlatformFile.CreateDirectoryTree(*DestinationFolder); FString ToFile = DestinationFolder / SourceAssetFile; if (PlatformFile.CopyFile(*ToFile, *FullAssetPath)) { bFileWritten = true; } else { const FText Message = FText::Format( LOCTEXT("DCCExportFailure_CopyCommonAsset", "Failed to copy {0}."), FText::FromString(FullAssetPath)); FMessageLog(UE::MetaHuman::MessageLogName).Error(Message); bResult = false; } } if (bFileWritten) { OutWrittenFiles.Add(SourceAssetFile); } } };
138 Вызывает AddFolderFilesToArchive(InMasksFolder, OutMaskFiles)
140 Возвращает bResult
```

<a id="sym-488877"></a>

## UE::MetaHuman::ExportCommonSourceAssets::__anon3375ea910102

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 81 · function

```
UE::MetaHuman::ExportCommonSourceAssets::__anon3375ea910102(const FString& SubFolder, TArray<FString>& OutWrittenFiles)
```

Лямбда AST · строки 81–136

```
80 Захват лямбды — [DCCRootPath, InArchiveWriter, OutputFolder, &bResult]
83 Объявляет — const FString FullSubFolder = DCCRootPath / SubFolder;
84 Объявляет — const FString SourceFolder = FPaths::ConvertRelativePathToFull(FullSubFolder);
86 Объявляет — TArray<FString> FoundFiles;
87 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SourceFolder)
88 Перебор — for (FString& SourceAssetFile : FoundFiles)
90   Объявляет — const FString FullAssetPath = FPaths::ConvertRelativePathToFull(SourceFolder / SourceAssetFile);
91   Объявляет — bool bFileWritten = false;
92   Если (InArchiveWriter)
94     Объявляет — TArray<uint8> Data;
95     Если (FFileHelper::LoadFileToArray(Data, *FullAssetPath))
97       Вызывает InArchiveWriter->AddFile(SubFolder / SourceAssetFile, Data, FDateTime::Now())
98       Записывает в bFileWritten значение true
100     Иначе
102       Объявляет — const FText Message = FText::Format( LOCTEXT("DCCExportFailure_CopyCommonAsset", "Failed to copy {0}."), FText::FromString(FullAssetPath));
106       Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
107       Записывает в bResult значение false
110   Иначе
112     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
113     Объявляет — FString DestinationFolder = OutputFolder / SubFolder;
114     Вызывает PlatformFile.CreateDirectoryTree(*DestinationFolder)
115     Объявляет — FString ToFile = DestinationFolder / SourceAssetFile;
116     Если (PlatformFile.CopyFile(*ToFile, *FullAssetPath))
118       Записывает в bFileWritten значение true
120     Иначе
122       Объявляет — const FText Message = FText::Format( LOCTEXT("DCCExportFailure_CopyCommonAsset", "Failed to copy {0}."), FText::FromString(FullAssetPath));
126       Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
127       Записывает в bResult значение false
131   Если (bFileWritten)
133     Вызывает OutWrittenFiles.Add(SourceAssetFile)
```

<a id="sym-488878"></a>

## UE::MetaHuman::FlushPendingImageWrites

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 153 · function

```
bool UE::MetaHuman::FlushPendingImageWrites(TArray<FPendingImageWrite> & InPendingWrites,TSharedPtr<FZipArchiveWriter> InArchiveWriter)
```

AST · строки 153–237

```
155 Объявляет — const int32 Num = InPendingWrites.Num();
156 Если (Num == 0)
158   Возвращает true
161 Объявляет — TArray<TArray64<uint8>> CompressedData;
162 Вызывает CompressedData.SetNum(Num)
163 Объявляет — std::atomic<int32> NumErrors{0};
166 Вызывает ParallelFor(Num, [&](int32 Index) { if (!FImageUtils::CompressImage(CompressedData[Index], TEXT("png"), InPendingWrites[Index].Image)) { ++NumErrors; } })
174 Если (NumErrors > 0)
176   Цикл — for (int32 Index = 0; Index < Num; ++Index)
178     Если (CompressedData[Index].IsEmpty())
180       Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_CompressTimage", "Failed to compress image {0}."), FText::FromString(InPendingWrites[Index].ImageName));
181       Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
184   Возвращает false
188 Если (InArchiveWriter)
191   Цикл — for (int32 Index = 0; Index < Num; ++Index)
193     Вызывает InArchiveWriter->AddFile(InPendingWrites[Index].ImageName + TEXT(".png"), CompressedData[Index], FDateTime::Now())
194     Если (InPendingWrites[Index].OnSuccess)
196       Вызывает InPendingWrites[Index].OnSuccess()
200 Иначе
203   Объявляет — TArray<bool> SaveFailed;
204   Вызывает SaveFailed.Init(false, Num)
206   Вызывает ParallelFor(Num, [&](int32 Index) { const FString ImagePath = InPendingWrites[Index].OutputFolder / InPendingWrites[Index].ImageName + TEXT(".png"); if (!FFileHelper::SaveArrayToFile(CompressedData[Index], *ImagePath)) { SaveFailed[Index] = true; } })
215   Объявляет — bool bAnySaveFailed = false;
216   Цикл — for (int32 Index = 0; Index < Num; ++Index)
218     Если (SaveFailed[Index])
220       Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_SaveImage", "Failed to save image {0}."), FText::FromString(InPendingWrites[Index].ImageName));
221       Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
222       Записывает в bAnySaveFailed значение true
224     Иначе
224       Если (InPendingWrites[Index].OnSuccess)
226         Вызывает InPendingWrites[Index].OnSuccess()
230   Если (bAnySaveFailed)
232     Возвращает false
236 Возвращает true
```

<a id="sym-488879"></a>

## UE::MetaHuman::FlushPendingImageWrites::__anon3375ea910202

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 167 · function

```
UE::MetaHuman::FlushPendingImageWrites::__anon3375ea910202(int32 Index)
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [&]
168 Если (!FImageUtils::CompressImage(CompressedData[Index], TEXT("png"), InPendingWrites[Index].Image))
170   Операция — ++NumErrors
```

<a id="sym-488880"></a>

## UE::MetaHuman::FlushPendingImageWrites::__anon3375ea910302

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 207 · function

```
UE::MetaHuman::FlushPendingImageWrites::__anon3375ea910302(int32 Index)
```

Лямбда AST · строки 207–213

```
206 Захват лямбды — [&]
208 Объявляет — const FString ImagePath = InPendingWrites[Index].OutputFolder / InPendingWrites[Index].ImageName + TEXT(".png");
209 Если (!FFileHelper::SaveArrayToFile(CompressedData[Index], *ImagePath))
211   Записывает в SaveFailed[Index] значение true
```

<a id="sym-488881"></a>

## UE::MetaHuman::WriteToArchive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 239 · function

```
bool UE::MetaHuman::WriteToArchive(const FString & Filename,const FString & RootPackagePath,TSharedPtr<FZipArchiveWriter> ArchiveWriter,const FString & OutputFolder)
```

AST · строки 239–274

```
241 Объявляет — FString RelativeFilename = Filename;
242 Вызывает FPaths::MakePathRelativeTo(RelativeFilename, *RootPackagePath)
243 Если (ArchiveWriter)
245   Объявляет — TArray<uint8> Data;
246   Если (!FFileHelper::LoadFileToArray(Data, *Filename))
248     Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_LoadFile", "Failed to load file {0}."), FText::FromString(Filename));
249     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
250     Возвращает false
252   Вызывает ArchiveWriter->AddFile(RelativeFilename, Data, FDateTime::Now())
254 Иначе
256   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
257   Объявляет — const FString ToFile = OutputFolder / RelativeFilename;
258   Объявляет — const FString ToFileDir = FPaths::GetPath(ToFile);
259   Если (!PlatformFile.DirectoryExists(*ToFileDir))
261     Вызывает PlatformFile.CreateDirectoryTree(*ToFileDir)
263   Если (!PlatformFile.CopyFile(*ToFile, *Filename))
265     Объявляет — const FText Message = FText::Format( LOCTEXT("DCCExportFailure_CopyFileToOutputFolder", "Failed to copy {0}."), FText::FromString(Filename));
269     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
270     Возвращает false
273 Возвращает true
```

<a id="sym-488882"></a>

## UE::MetaHuman::ExportDNAFiles

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 276 · function

```
bool UE::MetaHuman::ExportDNAFiles(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,TSharedPtr<FZipArchiveWriter> ArchiveWriter,const FString & OutputFolder,FMetaHumanExportDCCManifest & OutManifest)
```

AST · строки 276–408

```
278 Объявляет — bool bResult = true;
280 Объявляет — const FString HeadDNAFile = TEXT("head.dna");
281 Объявляет — const FString BodyDNAFile = TEXT("body.dna");
283 Если (InMetaHumanCharacter->HasFaceDNA())
285   Объявляет — TArray<uint8> FaceDNABuffer = InMetaHumanCharacter->GetFaceDNABuffer();
286   Объявляет — bool bFaceWritten = false;
291   Если (TSharedPtr<IDNAReader> FaceDNAReader = ReadDNAFromBuffer(&FaceDNABuffer))
293     Объявляет — const FDNAConfig TargetConfig = FDNAConfig::Source(ECoordinateSystemTransformPolicy::Transform);
294     Объявляет — const TSharedPtr<IDNAReader> ExportReader = UE::MetaHuman::DNAExportInternal::NormalizeReaderForLegacyUEMHCExport(FaceDNAReader, TargetConfig);
296     Объявляет — TArray<uint8> NormalizedFaceDNABuffer;
297     Вызывает SaveDNAToBuffer(ExportReader.Get(), EDNADataLayer::All, NormalizedFaceDNABuffer)
299     Если (ArchiveWriter)
301       Вызывает ArchiveWriter->AddFile(*HeadDNAFile, NormalizedFaceDNABuffer, FDateTime::Now())
302       Записывает в bFaceWritten значение true
304     Иначе
306       Объявляет — FString FullPath = OutputFolder / HeadDNAFile;
307       Если (FFileHelper::SaveArrayToFile(NormalizedFaceDNABuffer, *FullPath))
309         Записывает в bFaceWritten значение true
311       Иначе
313         Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_FaceDNANotSaved", "Character asset face DNA could not be saved.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
315         Записывает в bResult значение false
319   Иначе
321     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_FaceDNAUnreadable", "Character asset face DNA buffer could not be read.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
323     Записывает в bResult значение false
326   Если (bFaceWritten)
328     Записывает в OutManifest.Dna.Head значение HeadDNAFile
331 Иначе
333   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoFaceDNA", "Character asset has no face DNA.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
335   Записывает в bResult значение false
338 Объявляет — TNotNull<UMetaHumanCharacterEditorSubsystem*> MetaHumanCharacterSubsystem = GEditor->GetEditorSubsystem<UMetaHumanCharacterEditorSubsystem>();
340 Объявляет — TArray<uint8> BodyBuffer;
341 Объявляет — TSharedPtr<IDNAReader> BodyDnaReader;
342 Если (InMetaHumanCharacter->bFixedBodyType && InMetaHumanCharacter->HasBodyDNA())
345   Записывает в BodyBuffer значение InMetaHumanCharacter->GetBodyDNABuffer()
346   Записывает в BodyDnaReader значение ReadDNAFromBuffer(&BodyBuffer, EDNADataLayer::All)
348 Иначе
348   Если (!MetaHumanCharacterSubsystem->IsObjectAddedForEditing(InMetaHumanCharacter))
350     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NotOpenForEditing", "Character is not open for editing. Use TryAddObjectToEdit before exporting parametric body DNA.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
352     Записывает в bResult значение false
354   Иначе
357     Объявляет — const USkeletalMesh* ConstBodySkeletalMesh = MetaHumanCharacterSubsystem->GetBodyEditMesh(InMetaHumanCharacter);
358     Объявляет — USkeletalMesh* BodySkeletalMesh = const_cast<USkeletalMesh*>(ConstBodySkeletalMesh);
359     Если (TSharedPtr<IDNAReader> MeshDNAReader = USkelMeshDNAUtils::GetDNAReader(BodySkeletalMesh))
361       Записывает в BodyDnaReader значение MetaHumanCharacterSubsystem->GetBodyState(InMetaHumanCharacter)->StateToDna(MeshDNAReader->Unwrap())
365 Если (BodyDnaReader.IsValid())
369   Объявляет — const FDNAConfig TargetConfig = FDNAConfig::Source(ECoordinateSystemTransformPolicy::Transform);
370   Объявляет — const TSharedPtr<IDNAReader> ExportBodyReader = UE::MetaHuman::DNAExportInternal::NormalizeReaderForLegacyUEMHCExport(BodyDnaReader, TargetConfig);
372   Объявляет — TArray<uint8> BodyDnaBuffer;
373   Вызывает SaveDNAToBuffer(ExportBodyReader.Get(), EDNADataLayer::All, BodyDnaBuffer)
374   Объявляет — bool bBodyWritten = false;
375   Если (ArchiveWriter)
377     Вызывает ArchiveWriter->AddFile(*BodyDNAFile, BodyDnaBuffer, FDateTime::Now())
378     Записывает в bBodyWritten значение true
380   Иначе
382     Объявляет — FString FullPath = OutputFolder / BodyDNAFile;
383     Если (FFileHelper::SaveArrayToFile(BodyDnaBuffer, *FullPath))
385       Записывает в bBodyWritten значение true
387     Иначе
389       Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_BodyDNANotSaved", "Character asset body DNA could not be saved.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
391       Записывает в bResult значение false
395   Если (bBodyWritten)
397     Записывает в OutManifest.Dna.Body значение BodyDNAFile
400 Иначе
400   Если (bResult)
402     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoBodyDNA", "Character asset has no body DNA.")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
404     Записывает в bResult значение false
407 Возвращает bResult
```

<a id="sym-488883"></a>

## UE::MetaHuman::BakeTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 409 · function

```
bool UE::MetaHuman::BakeTextures(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterGeneratedAssets & InGeneratedAssets,TMap<EFaceTextureType,FImage> & OutFaceImages,FImage & OutBodyBaseColorImage,FImage & OutBodyNormalImage,FImage & OutEyeColorImage,FImage & OutFaceSRMFImage,FImage & OutBodySRMFImage,FImage & OutTeethColorImage,FImage & OutTeethNormalImage,const FString & TempAssetPath,bool bInBakeMakeup)
```

AST с фрагментами · строки 409–730

```
422 Объявляет — bool bResult = true;
424 Объявляет — UTextureGraphInstance* SkinTextureGraph = LoadObject<UTextureGraphInstance>(nullptr, TEXT("/Script/Engine.TextureGraphInstance'/" UE_PLUGIN_NAME "/TextureGraphs/TGI_SkinDCC.TGI_SkinDCC'"));
425 Если (!SkinTextureGraph)
427   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoFaceTextureGraph", "No Texture Graph for baking the face is assigned to the pipeline"))
428   Возвращает false
431 Объявляет — UTextureGraphInstance* EyesTextureGraph = LoadObject<UTextureGraphInstance>(nullptr, TEXT("/Script/TextureGraph.TextureGraphInstance'/" UE_PLUGIN_NAME "/TextureGraphs/TGI_Eye_Sclera_sRGB.TGI_Eye_Sclera_sRGB'"));
432 Если (!EyesTextureGraph)
434   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoEyeIrisTextureGraph", "No Texture Graph for baking the eye textures is assigned to the pipeline"))
435   Возвращает false
438 Объявляет — UTextureGraphInstance* TeethSRGBTextureGraph = LoadObject<UTextureGraphInstance>(nullptr, TEXT("/Script/TextureGraph.TextureGraphInstance'/" UE_PLUGIN_NAME "/TextureGraphs/TGI_Teeth_sRGB.TGI_Teeth_sRGB'"));
439 Если (!TeethSRGBTextureGraph)
441   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoTeethSRGBTextureGraph", "No Texture Graph for baking the teeth (sRGB) is assigned to the pipeline"))
442   Возвращает false
445 Объявляет — UTextureGraphInstance* TeethLinearTextureGraph = LoadObject<UTextureGraphInstance>(nullptr, TEXT("/Script/TextureGraph.TextureGraphInstance'/" UE_PLUGIN_NAME "/TextureGraphs/TGI_Teeth.TGI_Teeth'"));
446 Если (!TeethLinearTextureGraph)
448   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_NoTeethTextureGraph", "No Texture Graph for baking the teeth is assigned to the pipeline"))
449   Возвращает false
452 Объявляет — UTextureGraphInstance* SkinTGI = DuplicateObject<UTextureGraphInstance>(SkinTextureGraph, nullptr);
453 Объявляет — UTextureGraphInstance* EyesTGI = DuplicateObject<UTextureGraphInstance>(EyesTextureGraph, nullptr);
454 Объявляет — UTextureGraphInstance* TeethSRGBTGI = DuplicateObject<UTextureGraphInstance>(TeethSRGBTextureGraph, nullptr);
455 Объявляет — UTextureGraphInstance* TeethLinearTGI = DuplicateObject<UTextureGraphInstance>(TeethLinearTextureGraph, nullptr);
457 Вызывает check(SkinTGI)
458 Вызывает check(EyesTGI)
459 Вызывает check(TeethSRGBTGI)
460 Вызывает check(TeethLinearTGI)
463 Объявляет — FMetaHumanCharacterFaceMaterialSet FaceMaterials = FMetaHumanCharacterSkinMaterials::GetHeadMaterialsFromMesh(InGeneratedAssets.FaceMesh);
465 Объявляет — UMaterialInstance* BodyMaterialInstance = Cast<UMaterialInstance>(InGeneratedAssets.BodyMesh->GetMaterials()[0].MaterialInterface);
468 Объявляет — TStrongObjectPtr<UMaterialInstanceConstant> FaceMaterial{ UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy(FaceMaterials.Skin[EMetaHumanCharacterSkinMaterialSlot::LOD0], SkinTGI) };
469 Объявляет — TStrongObjectPtr<UMaterialInstanceConstant> EyeMaterial{ UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy(FaceMaterials.EyeLeft, EyesTGI) };
470 Объявляет — TStrongObjectPtr<UMaterialInstanceConstant> BodyMaterial{ UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy(BodyMaterialInstance, SkinTGI) };
472 Объявляет — TStrongObjectPtr<UMaterialInstanceConstant> TeethMaterial{ UE::MetaHuman::PaletteUnpackHelpers::CreateMaterialInstanceCopy(FaceMaterials.Teeth, TeethSRGBTGI) };
475 Объявляет — UTexture* BaseColorCM1Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Basecolor_Animated_CM1);
476 Обновляет bResult операцией &= с (BaseColorCM1Texture != nullptr)
477 Объявляет — UTexture* BaseColorCM2Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Basecolor_Animated_CM2);
478 Обновляет bResult операцией &= с (BaseColorCM2Texture != nullptr)
479 Объявляет — UTexture* BaseColorCM3Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Basecolor_Animated_CM3);
480 Обновляет bResult операцией &= с (BaseColorCM3Texture != nullptr)
481 Объявляет — UTexture* NormalWM1Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Normal_Animated_WM1);
482 Обновляет bResult операцией &= с (NormalWM1Texture != nullptr)
483 Объявляет — UTexture* NormalWM2Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Normal_Animated_WM2);
484 Обновляет bResult операцией &= с (NormalWM2Texture != nullptr)
485 Объявляет — UTexture* NormalWM3Texture = InGeneratedAssets.SynthesizedFaceTextures.FindRef(EFaceTextureType::Normal_Animated_WM3);
486 Обновляет bResult операцией &= с (NormalWM3Texture != nullptr)
488 Если (!bResult)
490   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_MissingSynthesizedTextures", "Failed to find one or more synthesized face textures in the generated assets"))
491   Возвращает false
494 Объявляет — auto SetMaterialInput = [](UTextureGraphInstance* TextureGraphInstance, FName InputName, UMaterialInstanceConstant* Material) { if (FVarArgument* MaterialArgument = TextureGraphInstance->InputParams.VarArguments.Find(InputName)) { FTG_Material MaterialValue; MaterialValue.SetMaterial(Material); MaterialArgument->Var.SetAs(MaterialValue); } else { FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoMaterialInput", "Failed to find material input '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance)); return false; } return true; };
514 Объявляет — auto SetTextureInput = [](UTextureGraphInstance* TextureGraphInstance, FName InputName, UTexture* Texture) { if (FVarArgument* Argument = TextureGraphInstance->InputParams.VarArguments.Find(InputName)) { FTG_Texture TextureValue; TextureValue.Descriptor.bIsSRGB = false; TextureValue.Descriptor.TextureFormat = ETG_TextureFormat::BGRA8; TextureValue.TexturePath = Texture->GetPathName(); Argument->Var.SetAs(TextureValue); } else { FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoTexureInput", "Failed to find texture input '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance)); return false; } return true; };
536 Объявляет — auto SetBoolInput = [](UTextureGraphInstance* TextureGraphInstance, FName InputName, bool Value) { if (FVarArgument* Argument = TextureGraphInstance->InputParams.VarArguments.Find(InputName)) { Argument->Var.SetAs(Value); } else { FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoBoolInput", "Failed to find bool input named '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance)); return false; } return true; };
555 Объявляет — bool bInputsOk = true;
557 Обновляет bInputsOk операцией &= с SetMaterialInput(SkinTGI, TEXT("Face Material sRGB"), FaceMaterial.Get())
558 Обновляет bInputsOk операцией &= с SetMaterialInput(SkinTGI, TEXT("Face Material"), FaceMaterial.Get())
559 Обновляет bInputsOk операцией &= с SetMaterialInput(SkinTGI, TEXT("Body Material sRGB"), BodyMaterial.Get())
560 Обновляет bInputsOk операцией &= с SetMaterialInput(SkinTGI, TEXT("Body Material"), BodyMaterial.Get())
563 Обновляет bInputsOk операцией &= с SetMaterialInput(EyesTGI, TEXT("Material"), EyeMaterial.Get())
566 Обновляет bInputsOk операцией &= с SetMaterialInput(TeethSRGBTGI, TEXT("Material"), TeethMaterial.Get())
567 Обновляет bInputsOk операцией &= с SetMaterialInput(TeethLinearTGI, TEXT("Material"), TeethMaterial.Get())
570 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_CM1"), BaseColorCM1Texture)
571 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_CM2"), BaseColorCM2Texture)
572 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_CM3"), BaseColorCM3Texture)
574 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_WM1"), NormalWM1Texture)
575 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_WM2"), NormalWM2Texture)
576 Обновляет bInputsOk операцией &= с SetTextureInput(SkinTGI, TEXT("AnimatedMap_WM3"), NormalWM3Texture)
579 Обновляет bInputsOk операцией &= с SetBoolInput(SkinTGI, TEXT("Bake Makeup"), bInBakeMakeup)
582 Обновляет bInputsOk операцией &= с SetBoolInput(EyesTGI, TEXT("BakeSclera"), false)
584 Если (!bInputsOk)
586   Возвращает false
589 Объявляет — TMap<FName, TSoftObjectPtr<UTexture>> GeneratedTextures;
591 Объявляет — const TSortedMap<UTextureGraphInstance*, FString> OutputSuffix = { { SkinTGI, TEXT("_Skin") }, { EyesTGI, TEXT("_Eye") }, { TeethSRGBTGI, TEXT("_Teeth_sRGB") }, { TeethLinearTGI, TEXT("_Teeth") } };
599 Перебор — for (UTextureGraphInstance* TextureGraphInstance : { SkinTGI, EyesTGI, TeethSRGBTGI, TeethLinearTGI })
602   Перебор — for (TPair<FTG_Id, FTG_OutputSettings>& Pair : TextureGraphInstance->OutputSettingsMap)
608     Объявляет — const int32 PinIndex = 3;
609     Объявляет — const FTG_Id PinId(Pair.Key.NodeIdx(), PinIndex);
611     Объявляет — FTG_OutputSettings& OutputSettings = Pair.Value;
613     Объявляет — FName ParamName = TextureGraphInstance->Graph()->GetParamName(PinId);
615     Если (ParamName.IsNone())
617       Записывает в ParamName значение OutputSettings.OutputName
620     Объявляет — FString OutputName = FString::Format(TEXT("{0}{1}"), { ParamName.ToString(), OutputSuffix[TextureGraphInstance] });
622     Записывает в OutputSettings.FolderPath значение *TempAssetPath
623     Записывает в OutputSettings.BaseName значение FName{ TEXT("T_") + InMetaHumanCharacter->GetName() + TEXT("_") + OutputName }
625     Объявляет — const FString PackageName = OutputSettings.FolderPath.ToString() / OutputSettings.BaseName.ToString();
626     Объявляет — const FString AssetPath = FString::Format(TEXT("{0}.{1}"), { PackageName, OutputSettings.BaseName.ToString() });
627     Объявляет — TSoftObjectPtr<UTexture> GeneratedTexture{ FSoftObjectPath(AssetPath) };
629     Вызывает GeneratedTextures.Emplace(OutputName, GeneratedTexture)
633   Объявляет — const bool bOverwriteTextures = true;
634   Объявляет — const bool bSave = false;
635   Объявляет — const bool bExportAll = false;
636   Объявляет — const bool bDisableCache = true;
637   Объявляет — UTG_AsyncExportTask* Task = UTG_AsyncExportTask::TG_AsyncExportTask(TextureGraphInstance, bOverwriteTextures, bSave, bExportAll, bDisableCache);
638   Вызывает Task->ActivateBlocking(nullptr)
641 Перебор — for (const TPair<FName, TSoftObjectPtr<UTexture>>& GeneratedTexturePair : GeneratedTextures)
643   Объявляет — FName TextureName = GeneratedTexturePair.Key;
644   Объявляет — TSoftObjectPtr<UTexture> GeneratedTexture = GeneratedTexturePair.Value;
646   Если (UTexture2D* ActualTexture = Cast<UTexture2D>(GeneratedTexture.LoadSynchronous()))
648     Объявляет — FImage Image;
649     Если (FImageUtils::GetTexture2DSourceImage(ActualTexture, Image))
651       Если (TextureName == TEXT("Out_Face_BaseColor_Skin"))
653         Вызывает OutFaceImages.Emplace(EFaceTextureType::Basecolor, Image)
655       Иначе
655         Если (TextureName == TEXT("Out_Face_Normal_Skin"))
657           Вызывает OutFaceImages.Emplace(EFaceTextureType::Normal, Image)
659         Иначе
659           Если (TextureName == TEXT("Out_Body_BaseColor_Skin"))
661             Записывает в OutBodyBaseColorImage значение Image
663           Иначе
663             Если (TextureName == TEXT("Out_Body_Normal_Skin"))
665               Записывает в OutBodyNormalImage значение Image
667             Иначе
667               Если (TextureName == TEXT("Out_AnimatedMap_CM1_Skin"))
669                 Вызывает OutFaceImages.Emplace(EFaceTextureType::Basecolor_Animated_CM1, Image)
671               Иначе
671                 Если (TextureName == TEXT("Out_AnimatedMap_CM2_Skin"))
673                   Вызывает OutFaceImages.Emplace(EFaceTextureType::Basecolor_Animated_CM2, Image)
675                 Иначе
675                   Если (TextureName == TEXT("Out_AnimatedMap_CM3_Skin"))
677                     Вызывает OutFaceImages.Emplace(EFaceTextureType::Basecolor_Animated_CM3, Image)
679                   Иначе
679                     Если (TextureName == TEXT("Out_AnimatedMap_WM1_Skin"))
681                       Вызывает OutFaceImages.Emplace(EFaceTextureType::Normal_Animated_WM1, Image)
683                     Иначе
683                       Если (TextureName == TEXT("Out_AnimatedMap_WM2_Skin"))
685                         Вызывает OutFaceImages.Emplace(EFaceTextureType::Normal_Animated_WM2, Image)
687                       Иначе
687                         Если (TextureName == TEXT("Out_AnimatedMap_WM3_Skin"))
689                           Вызывает OutFaceImages.Emplace(EFaceTextureType::Normal_Animated_WM3, Image)
691                         Иначе
691                           Если (TextureName == TEXT("Out_BaseColor_Eye"))
693                             Записывает в OutEyeColorImage значение Image
695                           Иначе
695                             Если (TextureName == TEXT("Out_Face_SRMF_Skin"))
697                               Записывает в OutFaceSRMFImage значение Image
699                             Иначе
699                               Если (TextureName == TEXT("Out_Body_SRMF_Skin"))
701                                 Записывает в OutBodySRMFImage значение Image
703                               Иначе
703                                 Если (TextureName == TEXT("Out_BaseColor_Teeth_sRGB"))
705                                   Записывает в OutTeethColorImage значение Image
707                                 Иначе
707                                   Если (TextureName == TEXT("Out_Normal_Teeth"))
709                                     Записывает в OutTeethNormalImage значение Image
712     Иначе
714       Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoSourceData", "No source data for the generated baked texture '{0}'"), FText::FromName(TextureName))) ->AddToken(FUObjectToken::Create(ActualTexture))
717       Записывает в bResult значение false
720   Иначе
722     Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_FailedToLoadGeneratedTexture", "Couldn't find baked texture '{0}'. This should have been produced by the texture graph."), FText::FromName(TextureName)))
725     Записывает в bResult значение false
729 Возвращает bResult
```

<a id="sym-488884"></a>

## UE::MetaHuman::BakeTextures::__anon3375ea910402

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 495 · function

```
UE::MetaHuman::BakeTextures::__anon3375ea910402(UTextureGraphInstance* TextureGraphInstance, FName InputName, UMaterialInstanceConstant* Material)
```

Лямбда AST · строки 495–512

```
494 Захват лямбды — []
496 Если (FVarArgument* MaterialArgument = TextureGraphInstance->InputParams.VarArguments.Find(InputName))
498   Объявляет — FTG_Material MaterialValue;
499   Вызывает MaterialValue.SetMaterial(Material)
500   Вызывает MaterialArgument->Var.SetAs(MaterialValue)
502 Иначе
504   Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoMaterialInput", "Failed to find material input '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance))
508   Возвращает false
511 Возвращает true
```

<a id="sym-488885"></a>

## UE::MetaHuman::BakeTextures::__anon3375ea910502

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 515 · function

```
UE::MetaHuman::BakeTextures::__anon3375ea910502(UTextureGraphInstance* TextureGraphInstance, FName InputName, UTexture* Texture)
```

Лямбда AST · строки 515–534

```
514 Захват лямбды — []
516 Если (FVarArgument* Argument = TextureGraphInstance->InputParams.VarArguments.Find(InputName))
518   Объявляет — FTG_Texture TextureValue;
519   Записывает в TextureValue.Descriptor.bIsSRGB значение false
520   Записывает в TextureValue.Descriptor.TextureFormat значение ETG_TextureFormat::BGRA8
521   Записывает в TextureValue.TexturePath значение Texture->GetPathName()
522   Вызывает Argument->Var.SetAs(TextureValue)
524 Иначе
526   Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoTexureInput", "Failed to find texture input '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance))
530   Возвращает false
533 Возвращает true
```

<a id="sym-488886"></a>

## UE::MetaHuman::BakeTextures::__anon3375ea910602

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 537 · function

```
UE::MetaHuman::BakeTextures::__anon3375ea910602(UTextureGraphInstance* TextureGraphInstance, FName InputName, bool Value)
```

Лямбда AST · строки 537–552

```
536 Захват лямбды — []
538 Если (FVarArgument* Argument = TextureGraphInstance->InputParams.VarArguments.Find(InputName))
540   Вызывает Argument->Var.SetAs(Value)
542 Иначе
544   Вызывает FMessageLog(UE::MetaHuman::MessageLogName) .Error(FText::Format(LOCTEXT("DCCExportFailure_NoBoolInput", "Failed to find bool input named '{0}' in Texture Graph"), FText::FromName(InputName))) ->AddToken(FUObjectToken::Create(TextureGraphInstance))
548   Возвращает false
551 Возвращает true
```

<a id="sym-488887"></a>

## UE::MetaHuman::ExportBakedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 731 · function

```
bool UE::MetaHuman::ExportBakedTextures(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterGeneratedAssets & InGeneratedAssets,TArray<FPendingImageWrite> & OutPendingWrites,const FString & InMapsFolder,const FString & InTempAssetFolderPath,bool bInBakeMakeup,const FString & OutputFolder,FMetaHumanExportDCCManifest & OutManifest)
```

AST · строки 731–801

```
733 Объявляет — TMap<EFaceTextureType, FImage> FaceTextures;
734 Объявляет — FImage BodyBaseColorTexture;
735 Объявляет — FImage BodyNormalTexture;
736 Объявляет — FImage EyeColorTexture;
737 Объявляет — FImage FaceSRMFTexture;
738 Объявляет — FImage BodySRMFTexture;
739 Объявляет — FImage TeethColorTexture;
740 Объявляет — FImage TeethNormalTexture;
741 Если (!BakeTextures(InMetaHumanCharacter, InGeneratedAssets, FaceTextures, BodyBaseColorTexture, BodyNormalTexture, EyeColorTexture, FaceSRMFTexture, BodySRMFTexture, TeethColorTexture, TeethNormalTexture, InTempAssetFolderPath, bInBakeMakeup))
743   Возвращает false
747 Объявляет — auto QueuePNG = [&OutPendingWrites, &OutManifest, &OutputFolder](FImage&& InImage, const FString& InMapsRelativeName, const FString& InName) { FPendingImageWrite Pending; Pending.Image = MoveTemp(InImage); Pending.ImageName = InMapsRelativeName; Pending.OutputFolder = OutputFolder; Pending.OnSuccess = [&OutManifest, FileName = InName + TEXT(".png")]() { OutManifest.Files.Maps.Add(FileName); }; OutPendingWrites.Add(MoveTemp(Pending)); };
761 Перебор — for (const TPair<EFaceTextureType, FImage>& FaceTexturePair : FaceTextures)
763   Объявляет — const EFaceTextureType TextureType = FaceTexturePair.Key;
764   Объявляет — const FImage& FaceTextureImage = FaceTexturePair.Value;
766   Объявляет — const FString TextureTypeName = StaticEnum<EFaceTextureType>()->GetAuthoredNameStringByValue(static_cast<int64>(TextureType));
767   Объявляет — const FString FaceTextureName = TEXT("Head_") + TextureTypeName;
768   Объявляет — FImage FaceTextureCopy = FaceTextureImage;
769   Вызывает QueuePNG(MoveTemp(FaceTextureCopy), InMapsFolder / FaceTextureName, FaceTextureName)
773 Объявляет — const FString BodyBaseColorName = StaticEnum<EBodyTextureType>()->GetAuthoredNameStringByValue(static_cast<int64>(EBodyTextureType::Body_Basecolor));
774 Вызывает QueuePNG(MoveTemp(BodyBaseColorTexture), InMapsFolder / BodyBaseColorName, BodyBaseColorName)
777 Объявляет — const FString BodyNormalName = StaticEnum<EBodyTextureType>()->GetAuthoredNameStringByValue(static_cast<int64>(EBodyTextureType::Body_Normal));
778 Вызывает QueuePNG(MoveTemp(BodyNormalTexture), InMapsFolder / BodyNormalName, BodyNormalName)
781 Объявляет — const FString EyesColorName = TEXT("Eyes_Color");
782 Вызывает QueuePNG(MoveTemp(EyeColorTexture), InMapsFolder / EyesColorName, EyesColorName)
785 Объявляет — const FString HeadSRMFName = TEXT("Head_SRMF");
786 Вызывает QueuePNG(MoveTemp(FaceSRMFTexture), InMapsFolder / HeadSRMFName, HeadSRMFName)
789 Объявляет — const FString BodySRMFName = TEXT("Body_SRMF");
790 Вызывает QueuePNG(MoveTemp(BodySRMFTexture), InMapsFolder / BodySRMFName, BodySRMFName)
793 Объявляет — const FString TeethColorName = TEXT("Teeth_Color");
794 Вызывает QueuePNG(MoveTemp(TeethColorTexture), InMapsFolder / TeethColorName, TeethColorName)
797 Объявляет — const FString TeethNormalName = TEXT("Teeth_Normal");
798 Вызывает QueuePNG(MoveTemp(TeethNormalTexture), InMapsFolder / TeethNormalName, TeethNormalName)
800 Возвращает true
```

<a id="sym-488888"></a>

## UE::MetaHuman::ExportBakedTextures::__anon3375ea910702

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 748 · function

```
UE::MetaHuman::ExportBakedTextures::__anon3375ea910702(FImage&& InImage, const FString& InMapsRelativeName, const FString& InName)
```

Лямбда AST · строки 748–758

```
747 Захват лямбды — [&OutPendingWrites, &OutManifest, &OutputFolder]
749 Объявляет — FPendingImageWrite Pending;
750 Записывает в Pending.Image значение MoveTemp(InImage)
751 Записывает в Pending.ImageName значение InMapsRelativeName
752 Записывает в Pending.OutputFolder значение OutputFolder
753 Записывает в Pending.OnSuccess значение [&OutManifest, FileName = InName + TEXT(".png")]() { OutManifest.Files.Maps.Add(FileName); }
757 Вызывает OutPendingWrites.Add(MoveTemp(Pending))
```

<a id="sym-488889"></a>

## UE::MetaHuman::ExportBakedTextures::__anon3375ea910702::__anon3375ea910802

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 754 · function

```
UE::MetaHuman::ExportBakedTextures::__anon3375ea910702::__anon3375ea910802()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [&OutManifest, FileName = InName + TEXT(".png")]
755 Вызывает OutManifest.Files.Maps.Add(FileName)
```

<a id="sym-488890"></a>

## UE::MetaHuman::ExportUnmodifiedTextures

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 803 · function

```
bool UE::MetaHuman::ExportUnmodifiedTextures(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,TSharedPtr<FZipArchiveWriter> ArchiveWriter,const FString & MapsFolder,const FString & DCCRootPath,const FString & OutputFolder,TArray<FPendingImageWrite> & OutPendingWrites,FMetaHumanExportDCCManifest & OutManifest)
```

AST · строки 803–873

```
805 Объявляет — auto AddSourceTextureToArchive = [&OutPendingWrites, &OutputFolder, &OutManifest](const FString& TextureTypeName, UTexture2D* Texture, const FString& InManifestFileName) -> bool { FImage TextureImage; if (Texture && FImageUtils::GetTexture2DSourceImage(Texture, TextureImage)) { // Change the format so the image is exported with RGB information TextureImage.ChangeFormat(ERawImageFormat::BGRA8, TextureImage.GammaSpace); // Now edit the alpha channel: TArrayView64<FColor> Pixels = TextureImage.AsBGRA8(); // The alpha component is ignored here since alpha is overwritten with the grayscale coverage below. const FColor Tint = FColor::FromHex(CVarEyelashesExportTint->GetString()); for (FColor& Pixel : Pixels) { Pixel.A = Pixel.R; // grayscale into alpha Pixel.R = Tint.R; Pixel.G = Tint.G; Pixel.B = Tint.B; } FPendingImageWrite Pending; Pending.Image = MoveTemp(TextureImage); Pending.ImageName = TextureTypeName; Pending.OutputFolder = OutputFolder; Pending.OnSuccess = [&OutManifest, ManifestFileName = InManifestFileName]() { OutManifest.Files.Maps.Add(ManifestFileName); }; OutPendingWrites.Add(MoveTemp(Pending)); return true; } const FText Message = FText::Format(LOCTEXT("DCCExportFailure_LoadTextureSource", "Failed to load source data for texture {0}."), FText::FromString(TextureTypeName)); FMessageLog(UE::MetaHuman::MessageLogName).Error(Message); return false; };
844 Объявляет — bool bResult = true;
847 Объявляет — const FString EyesNormalTexturePath = DCCRootPath / TEXT("Defaults/Maps/Eyes_Normal.png");
849 Если (FPaths::FileExists(EyesNormalTexturePath))
852   Записывает в bResult значение WriteToArchive(EyesNormalTexturePath, DCCRootPath / TEXT("Defaults/"), ArchiveWriter, OutputFolder)
853   Если (bResult)
855     Вызывает OutManifest.Files.Maps.Add(TEXT("Eyes_Normal.png"))
858 Иначе
860   Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportWarning_SkippingEyesNormal", "Skipping Eyes_Normal export: file does not exist at '{0}'"), FText::FromString(EyesNormalTexturePath));
861   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Warning(Message)
865 Объявляет — FMetaHumanCharacterEyelashesProperties EyelashesProperties = InMetaHumanCharacter->HeadModelSettings.Eyelashes;
866 Если (EyelashesProperties.Type == EMetaHumanCharacterEyelashesType::None)
868   Записывает в EyelashesProperties.Type значение EMetaHumanCharacterEyelashesType::ShortSparse
870 Обновляет bResult операцией &= с AddSourceTextureToArchive(MapsFolder / TEXT("Eyelashes_Color"), FMetaHumanCharacterSkinMaterials::GetEyelashesMask(EyelashesProperties), TEXT("Eyelashes_Color.png"))
872 Возвращает bResult
```

<a id="sym-488891"></a>

## UE::MetaHuman::ExportUnmodifiedTextures::__anon3375ea910902

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 806 · function

```
bool UE::MetaHuman::ExportUnmodifiedTextures::__anon3375ea910902(const FString& TextureTypeName, UTexture2D* Texture, const FString& InManifestFileName)
```

Лямбда AST · строки 806–842

```
805 Захват лямбды — [&OutPendingWrites, &OutputFolder, &OutManifest]
807 Объявляет — FImage TextureImage;
808 Если (Texture && FImageUtils::GetTexture2DSourceImage(Texture, TextureImage))
811   Вызывает TextureImage.ChangeFormat(ERawImageFormat::BGRA8, TextureImage.GammaSpace)
814   Объявляет — TArrayView64<FColor> Pixels = TextureImage.AsBGRA8();
817   Объявляет — const FColor Tint = FColor::FromHex(CVarEyelashesExportTint->GetString());
819   Перебор — for (FColor& Pixel : Pixels)
821     Записывает в Pixel.A значение Pixel.R
822     Записывает в Pixel.R значение Tint.R
823     Записывает в Pixel.G значение Tint.G
824     Записывает в Pixel.B значение Tint.B
827   Объявляет — FPendingImageWrite Pending;
828   Записывает в Pending.Image значение MoveTemp(TextureImage)
829   Записывает в Pending.ImageName значение TextureTypeName
830   Записывает в Pending.OutputFolder значение OutputFolder
831   Записывает в Pending.OnSuccess значение [&OutManifest, ManifestFileName = InManifestFileName]() { OutManifest.Files.Maps.Add(ManifestFileName); }
835   Вызывает OutPendingWrites.Add(MoveTemp(Pending))
836   Возвращает true
839 Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_LoadTextureSource", "Failed to load source data for texture {0}."), FText::FromString(TextureTypeName));
840 Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
841 Возвращает false
```

<a id="sym-488892"></a>

## UE::MetaHuman::ExportUnmodifiedTextures::__anon3375ea910902::__anon3375ea910a02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 832 · function

```
UE::MetaHuman::ExportUnmodifiedTextures::__anon3375ea910902::__anon3375ea910a02()
```

Лямбда AST · строки 832–834

```
831 Захват лямбды — [&OutManifest, ManifestFileName = InManifestFileName]
833 Вызывает OutManifest.Files.Maps.Add(ManifestFileName)
```

<a id="sym-488893"></a>

## UE::MetaHuman::AddManifestToArchive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 875 · function

```
bool UE::MetaHuman::AddManifestToArchive(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,TSharedPtr<FZipArchiveWriter> ArchiveWriter,const FString & OutputFolder,FMetaHumanExportDCCManifest & InOutManifest)
```

AST · строки 875–914

```
877 Объявляет — const FString MetaHumanAssetName = InMetaHumanCharacter->GetName();
880 Записывает в InOutManifest.MetaHumanName значение MetaHumanAssetName
881 Записывает в InOutManifest.ExportPluginVersion значение IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetDescriptor().VersionName
882 Записывает в InOutManifest.ExportEngineVersion значение FEngineVersion::Current().ToString()
883 Записывает в InOutManifest.ExportedAt значение FDateTime::Now()
886 Вызывает InOutManifest.Files.Maps.Sort()
888 Объявляет — FString JsonString;
889 Если (!FJsonObjectConverter::UStructToJsonObjectString(InOutManifest, JsonString))
891   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_ManifestParse", "Failed to parse manifest to json."))
892   Возвращает false
895 Объявляет — auto Convert = StringCast<ANSICHAR>(*JsonString);
896 Объявляет — TConstArrayView<uint8, int32> JsonView(reinterpret_cast<const uint8*>(Convert.Get()), Convert.Length());
898 Если (ArchiveWriter)
900   Вызывает ArchiveWriter->AddFile("ExportManifest.json", JsonView, FDateTime::Now())
902 Иначе
904   Объявляет — FString JsonPath = OutputFolder / TEXT("ExportManifest.json");
905   Если (!FFileHelper::SaveArrayToFile(JsonView, *JsonPath))
907     Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_SaveJson", "Failed to save json file {0}."), FText::FromString(JsonPath));
908     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message)
909     Возвращает false
913 Возвращает true
```

<a id="sym-488894"></a>

## UE::MetaHuman::AddThumbnailToArchive

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 917 · function

```
bool UE::MetaHuman::AddThumbnailToArchive(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,TArray<FPendingImageWrite> & OutPendingWrites,const FString & OutputFolder,FMetaHumanExportDCCManifest & OutManifest)
```

AST · строки 917–969

```
919 Объявляет — const FString MetaHumanAssetName = InMetaHumanCharacter->GetName();
920 Объявляет — const UMetaHumanCharacter* CharacterConstPtr = InMetaHumanCharacter;
923 Объявляет — UMetaHumanCharacterThumbnailRenderer* ThumbnailRenderer = nullptr;
924 Если (FThumbnailRenderingInfo* RenderInfo = UThumbnailManager::Get().GetRenderingInfo(const_cast<UMetaHumanCharacter*>(CharacterConstPtr)))
926   Записывает в ThumbnailRenderer значение Cast<UMetaHumanCharacterThumbnailRenderer>(RenderInfo->Renderer)
929 Если (ThumbnailRenderer)
931   Объявляет — const uint32 Resolution = 1024;
934   Объявляет — EMetaHumanCharacterThumbnailCameraPosition CurrentCameraPosition = ThumbnailRenderer->CameraPosition;
935   Записывает в ThumbnailRenderer->CameraPosition значение EMetaHumanCharacterThumbnailCameraPosition::Character_Face
937   Объявляет — FObjectThumbnail CharacterThumbnail;
938   Вызывает ThumbnailTools::RenderThumbnail( const_cast<UMetaHumanCharacter*>(CharacterConstPtr), Resolution, Resolution, ThumbnailTools::EThumbnailTextureFlushMode::AlwaysFlush, nullptr, &CharacterThumbnail)
946   Вызывает FlushRenderingCommands()
948   Объявляет — FImage ThumbnailImage;
949   Вызывает CharacterThumbnail.GetImage().CopyTo(ThumbnailImage)
951   Объявляет — FPendingImageWrite Pending;
952   Записывает в Pending.Image значение MoveTemp(ThumbnailImage)
953   Записывает в Pending.ImageName значение MetaHumanAssetName
954   Записывает в Pending.OutputFolder значение OutputFolder
955   Записывает в Pending.OnSuccess значение [&OutManifest, ThumbnailFileName = MetaHumanAssetName + TEXT(".png")]() { OutManifest.Thumbnail = ThumbnailFileName; }
959   Вызывает OutPendingWrites.Add(MoveTemp(Pending))
962   Записывает в ThumbnailRenderer->CameraPosition значение CurrentCameraPosition
964   Возвращает true
967 Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_GenerateThumbnail", "Failed to generate thumbnail"))
968 Возвращает false
```

<a id="sym-488895"></a>

## UE::MetaHuman::AddThumbnailToArchive::__anon3375ea910b02

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 956 · function

```
UE::MetaHuman::AddThumbnailToArchive::__anon3375ea910b02()
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — [&OutManifest, ThumbnailFileName = MetaHumanAssetName + TEXT(".png")]
957 Записывает в OutManifest.Thumbnail значение ThumbnailFileName
```

<a id="sym-488896"></a>

## UE::MetaHuman::ExportCharacterForDCC

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 971 · function

```
bool UE::MetaHuman::ExportCharacterForDCC(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterEditorDCCExportParameters & InExportParams)
```

AST с фрагментами · строки 971–1111

```
973 Если (InExportParams.OutputFolderPath.IsEmpty())
975   Возвращает false
978 Если (UMetaHumanCharacterEditorSubsystem::Get()->GetRiggingState(InMetaHumanCharacter) != EMetaHumanCharacterRigState::Rigged)
980   Возвращает false
983 Если (!InMetaHumanCharacter->HasHighResolutionTextures())
985   Возвращает false
988 Объявляет — const FString AbsPluginContentDir = FPaths::ConvertRelativePathToFull(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir());
989 Объявляет — const FString DCCRootPath = AbsPluginContentDir / TEXT("Optional/DCC");
990 Объявляет — const FString MapsFolder = TEXT("Maps");
991 Объявляет — const FString MasksFolder = TEXT("Masks");
992 Объявляет — const FString CharacterName = InMetaHumanCharacter->GetName();
993 Объявляет — const FString CharacterPath = InMetaHumanCharacter->GetPathName();
996 Объявляет — const FString TempAssetFolderPath = FString(TEXT("/Temp/" UE_PLUGIN_NAME "/DCCExport/")) / CharacterName;
998 Объявляет — const FString OutputFolder = InExportParams.OutputFolderPath / CharacterName;
999 Объявляет — TSharedPtr<FZipArchiveWriter> ArchiveWriter = nullptr;
1000 Если (InExportParams.bExportZipFile)
1002   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1003   Если (!PlatformFile.DirectoryExists(*InExportParams.OutputFolderPath))
1005     Вызывает PlatformFile.CreateDirectoryTree(*InExportParams.OutputFolderPath)
1009   Объявляет — FString ArchivePath = InExportParams.OutputFolderPath / (InExportParams.ArchiveName.IsEmpty() ? CharacterName : InExportParams.ArchiveName);
1010   Если (FPaths::FileExists(ArchivePath))
1012     Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_ArchiveFileExists", "File {0} exists."), FText::FromString(ArchivePath));
1013     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
1015     Возвращает false
1018   Если (!FPaths::GetExtension(ArchivePath).Equals("zip", ESearchCase::IgnoreCase))
1020     Записывает в ArchivePath значение FPaths::SetExtension(ArchivePath, "zip")
1023   Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*ArchivePath);
1024   Если (!ArchiveFile)
1026     Объявляет — const FText Message = FText::Format(LOCTEXT("DCCExportFailure_CannotOpenArchive", "Failed creating archive {0}."), FText::FromString(ArchivePath));
1027     Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(Message) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
1029     Возвращает false
1033   Записывает в ArchiveWriter значение MakeShared<FZipArchiveWriter>(ArchiveFile)
1035 Иначе
1037   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1039   Если (!PlatformFile.DirectoryExists(*OutputFolder))
1041     Вызывает PlatformFile.CreateDirectoryTree(*OutputFolder)
1045 Объявляет — FScopedSlowTask ExportDCCTask(6, LOCTEXT("DCCExport_ExportCharacterTaskMessage", "Exporting MetaHuman Character asset for DCC"));
1046 Вызывает ExportDCCTask.MakeDialog()
1049 Объявляет — FMetaHumanExportDCCManifest Manifest;
1050 Записывает в Manifest.Folders.Maps значение MapsFolder
1051 Записывает в Manifest.Folders.Masks значение MasksFolder
1053 Объявляет — FMetaHumanCharacterGeneratedAssets GeneratedAssets;
1054 Если (!UMetaHumanCharacterEditorSubsystem::Get()->TryGenerateCharacterAssets(InMetaHumanCharacter, GetTransientPackage(), GeneratedAssets))
1056   Вызывает FMessageLog(UE::MetaHuman::MessageLogName).Error(LOCTEXT("DCCExportFailure_GenerateAssets", "Failed to generate character assets for DCC export")) ->AddToken(FUObjectToken::Create(InMetaHumanCharacter))
1058   Возвращает false
1060 Вызывает ExportDCCTask.EnterProgressFrame()
1063 Если (!UE::MetaHuman::ExportDNAFiles(InMetaHumanCharacter, ArchiveWriter, OutputFolder, Manifest))
1065   Возвращает false
1067 Вызывает ExportDCCTask.EnterProgressFrame()
1070 Объявляет — TArray<FPendingImageWrite> PendingImageWrites;
1072 Если (!UE::MetaHuman::ExportBakedTextures(InMetaHumanCharacter, GeneratedAssets, PendingImageWrites, MapsFolder, TempAssetFolderPath, InExportParams.bBakeFaceMakeup, OutputFolder, Manifest))
1074   Возвращает false
1077 Вызывает ExportDCCTask.EnterProgressFrame()
1079 Если (!UE::MetaHuman::ExportUnmodifiedTextures(InMetaHumanCharacter, ArchiveWriter, MapsFolder, DCCRootPath, OutputFolder, PendingImageWrites, Manifest))
1081   Возвращает false
1083 Вызывает ExportDCCTask.EnterProgressFrame()
1086 Если (!UE::MetaHuman::ExportCommonSourceAssets(DCCRootPath, ArchiveWriter, OutputFolder, MasksFolder, Manifest.Files.Masks))
1088   Возвращает false
1090 Вызывает ExportDCCTask.EnterProgressFrame()
1093 Если (!UE::MetaHuman::AddThumbnailToArchive(InMetaHumanCharacter, PendingImageWrites, OutputFolder, Manifest))
1095   Возвращает false
1099 Если (!UE::MetaHuman::FlushPendingImageWrites(PendingImageWrites, ArchiveWriter))
1101   Возвращает false
1105 Если (!UE::MetaHuman::AddManifestToArchive(InMetaHumanCharacter, ArchiveWriter, OutputFolder, Manifest))
1107   Возвращает false
1110 Возвращает true
```

<a id="sym-488897"></a>

## FMetaHumanCharacterEditorDCCExport::ExportCharacterForDCC

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.cpp, строка 1115 · function

```
void FMetaHumanCharacterEditorDCCExport::ExportCharacterForDCC(TNotNull<UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterEditorDCCExportParameters & InExportParams)
```

AST · строки 1115–1125

```
1117 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1118 Вызывает MessageLogModule.GetLogListing(UE::MetaHuman::MessageLogName)->ClearMessages()
1120 Объявляет — const bool bWasSuccessful = UE::MetaHuman::ExportCharacterForDCC(InMetaHumanCharacter, InExportParams);
1121 Объявляет — const FText SuccessMessageText = LOCTEXT("CharacterDCCExportSucceeded", "MetaHuman Character DCC export succeeded");
1122 Объявляет — const FText FailureMessageText = LOCTEXT("CharacterDCCExportFailed", "MetaHuman Character DCC export failed");
1124 Вызывает FMetaHumanCharacterEditorBuild::ReportMessageLogErrors(bWasSuccessful, SuccessMessageText, FailureMessageText)
```

<a id="sym-488898"></a>

## FMetaHumanCharacterEditorDCCExport::ExportCharacterForDCC

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/DCC/MetaHumanCharacterDCCExport.h, строка 109 · prototype

```
void FMetaHumanCharacterEditorDCCExport::ExportCharacterForDCC(TNotNull<class UMetaHumanCharacter * > InMetaHumanCharacter,const FMetaHumanCharacterEditorDCCExportParameters & InExportParams)
```

[Разбор связанной реализации](symbols-0489.md#sym-488897)

Комментарий исходника

```
Generate an archive containing the MetaHuman assets for consumption in DCC tools.
```

<a id="sym-488899"></a>

## UE::MetaHuman::Analytics::Private::AnonymizeString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 29 · function

```
FString UE::MetaHuman::Analytics::Private::AnonymizeString(const FString & String)
```

AST · строки 29–35

```
31 Объявляет — FSHA1 Sha1;
32 Вызывает Sha1.UpdateWithString(*String, String.Len())
33 Объявляет — const FSHAHash HashedName = Sha1.Finalize();
34 Возвращает HashedName.ToString()
```

<a id="sym-488900"></a>

## UE::MetaHuman::Analytics::Private::AnonymizeName

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 37 · function

```
FString UE::MetaHuman::Analytics::Private::AnonymizeName(const FName & Name)
```

AST · строки 37–40

```
39 Возвращает AnonymizeString(Name.ToString())
```

<a id="sym-488901"></a>

## UE::MetaHuman::Analytics::Private::TryGetSessionIdForCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 42 · function

```
FGuid UE::MetaHuman::Analytics::Private::TryGetSessionIdForCharacter(const UMetaHumanCharacter * InMetaHumanCharacter)
```

AST · строки 42–56

```
44 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
45 Если (IAssetEditorInstance* AssetEditorInstance = AssetEditorSubsystem->FindEditorForAsset(const_cast<UObject*>(Cast<const UObject>(InMetaHumanCharacter)), false))
47   Если (UAssetEditor* AssetEditor = static_cast<UAssetEditor*>(AssetEditorInstance))
49     Объявляет — UMetaHumanCharacterAssetEditor* MetaHumanAssetEditor = static_cast<UMetaHumanCharacterAssetEditor*>(AssetEditor);
51     Возвращает MetaHumanAssetEditor->GetSessionGuid()
55 Возвращает {}
```

<a id="sym-488902"></a>

## UE::MetaHuman::Analytics::Private::SetSessionIdForCharacter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 58 · function

```
void UE::MetaHuman::Analytics::Private::SetSessionIdForCharacter(TArray<FAnalyticsEventAttribute> & EventAttributes,const UMetaHumanCharacter * InMetaHumanCharacter)
```

AST · строки 58–63

```
61 Объявляет — FString SessionId = TryGetSessionIdForCharacter(InMetaHumanCharacter).ToString();
62 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SessionId"), SessionId))
```

<a id="sym-488903"></a>

## UE::MetaHuman::Analytics::Private::StartRecordEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 65 · function

```
void UE::MetaHuman::Analytics::Private::StartRecordEvent(TArray<FAnalyticsEventAttribute> & EventAttributes,const UMetaHumanCharacter * InMetaHumanCharacter)
```

AST · строки 65–72

```
67 Объявляет — FPrimaryAssetId PrimaryAssetId(*InMetaHumanCharacter->GetPathName(), InMetaHumanCharacter->GetFName());
68 Объявляет — const FString PrimaryAssetIdStr = PrimaryAssetId.PrimaryAssetType.GetName().ToString() / PrimaryAssetId.PrimaryAssetName.ToString();
69 Объявляет — const UGeneralProjectSettings* GeneralProjectSettings = GetDefault<UGeneralProjectSettings>();
70 Объявляет — const FString ProjectInfoStr = GeneralProjectSettings->ProjectID.ToString();
71 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CharacterId"), AnonymizeString(ProjectInfoStr / PrimaryAssetIdStr)))
```

<a id="sym-488904"></a>

## UE::MetaHuman::Analytics::Private::FinishRecordEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 74 · function

```
void UE::MetaHuman::Analytics::Private::FinishRecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & EventAttributes)
```

AST · строки 74–83

```
77 Если (!FEngineAnalytics::IsAvailable())
79   Завершает вызов без значения
81 Объявляет — const FString FullEventName = EventNamePrefix + EventName;
82 Вызывает FEngineAnalytics::GetProvider().RecordEvent(FullEventName, EventAttributes)
```

<a id="sym-488905"></a>

## UE::MetaHuman::Analytics::Private::RecordBodyTypeInformation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 85 · function

```
void UE::MetaHuman::Analytics::Private::RecordBodyTypeInformation(TArray<FAnalyticsEventAttribute> & EventAttributes,const UMetaHumanCharacter * InMetaHumanCharacter)
```

AST · строки 85–100

```
87 Если (UMetaHumanCharacterEditorSubsystem* MetaHumanCharacterEditorSubsystem = UMetaHumanCharacterEditorSubsystem::Get())
89   Объявляет — TSharedRef<const FMetaHumanCharacterBodyIdentity::FState> BodyState = MetaHumanCharacterEditorSubsystem->GetBodyState(InMetaHumanCharacter);
90   Объявляет — EMetaHumanBodyType BodyType = BodyState->GetMetaHumanBodyType();
91   Если (BodyType == EMetaHumanBodyType::BlendableBody)
93     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("BlendableBody"), true))
95   Иначе
97     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LegacyBodyType"), static_cast<int32>(BodyType)))
```

<a id="sym-488906"></a>

## UE::MetaHuman::Analytics::Private::GetToolNameOverrides

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 105 · function

```
const TMap<FString,FString> & UE::MetaHuman::Analytics::Private::GetToolNameOverrides()
```

Границы Ctags · строки 105–112

```
107 Объявляет — static const TMap<FString, FString> Overrides = { // Example placeholder, leave empty unless a tool's stripped name reads poorly on the wire. // { TEXT("BeginSomeTool"), TEXT("FriendlyName") }, };
111 Возвращает Overrides
```

<a id="sym-488907"></a>

## UE::MetaHuman::Analytics::Private::DeriveToolEventSuffix

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 115 · function

```
FString UE::MetaHuman::Analytics::Private::DeriveToolEventSuffix(const FString & ToolNameString)
```

AST · строки 115–157

```
117 Если (ToolNameString.IsEmpty())
119   Возвращает TEXT("Unknown")
122 Если (const FString* Override = GetToolNameOverrides().Find(ToolNameString))
124   Возвращает *Override
127 Объявляет — FString Result = ToolNameString;
129 Если (Result.StartsWith(TEXT("Begin"), ESearchCase::CaseSensitive))
131   Вызывает Result.RightChopInline(5, EAllowShrinking::No)
134 Если (Result.EndsWith(TEXT("Tools"), ESearchCase::CaseSensitive))
136   Вызывает Result.LeftChopInline(5, EAllowShrinking::No)
138 Иначе
138   Если (Result.EndsWith(TEXT("Tool"), ESearchCase::CaseSensitive))
140     Вызывает Result.LeftChopInline(4, EAllowShrinking::No)
143 Если (Result.IsEmpty())
145   Возвращает TEXT("Unknown")
148 Перебор — for (const TCHAR C : Result)
150   Если (!FChar::IsAlnum(C) && C != TEXT('_'))
152     Возвращает TEXT("Unknown")
156 Возвращает Result
```

<a id="sym-488908"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 192 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(New,NewCharacter)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488909"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 193 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(OpenEditor,OpenCharacterEditor)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488910"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 194 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(CloseEditor,CloseCharacterEditor)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488911"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 196 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(Build,BuildPipelineCharacter,const TSubclassOf<UMetaHumanCharacterPipeline> InMaybePipeline)
```

AST · строки 196–206

```
198 Если (InMaybePipeline != nullptr)
200   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PipelineID"), AnonymizeString(InMaybePipeline->GetPathName())))
202 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HasSynthesisedTextures"), InMetaHumanCharacter->HasSynthesizedTextures()))
203 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HasHighResolutionTextures"), InMetaHumanCharacter->HasHighResolutionTextures()))
205 Вызывает RecordBodyTypeInformation(EventAttributes, InMetaHumanCharacter)
```

<a id="sym-488912"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 207 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-488913"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 209 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(Autorig,RequestAutorig,UE::MetaHuman::ERigType RigType)
```

AST · строки 209–213

```
211 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("RigType"), static_cast<int32>(RigType)))
212 Вызывает RecordBodyTypeInformation(EventAttributes, InMetaHumanCharacter)
```

<a id="sym-488914"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 214 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-488915"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 216 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(HighResolutionTextures,RequestHighResolutionTextures,ERequestTextureResolution RequestTextureResolution)
```

AST · строки 216–219

```
218 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Resolution"), static_cast<int32>(RequestTextureResolution)))
```

<a id="sym-488916"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 220 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-488917"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 222 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(SaveFaceDNA,SaveFaceDNA)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488918"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 223 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(SaveBodyDNA,SaveBodyDNA)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488919"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 224 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(SaveHighResolutionTextures,SaveHighResolutionTextures)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488920"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 225 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(ImportFaceDNA,ImportFaceDNA)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488921"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 226 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(ImportBodyDNA,ImportBodyDNA)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488922"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 227 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(CreateMeshFromDNA,CreateMeshFromDNA)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488923"></a>

## UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 228 · prototype

```
UE::MetaHuman::Analytics::DEFINE_RECORD_EVENT(RemoveFaceRig,RemoveFaceRig)
```

[Одноимённые определения макроса](macros.md#macro-443)

<a id="sym-488924"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 230 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(WardrobeItemWorn,WardrobeItemWorn,const FName & SlotName,const FName & AssetName)
```

AST · строки 230–234

```
232 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AssetName"), AnonymizeName(AssetName)))
233 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SlotName"), SlotName.ToString()))
```

<a id="sym-488925"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 235 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-488926"></a>

## UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 237 · function

```
UE::MetaHuman::Analytics::BEGIN_RECORD_EVENT(WardrobeItemPrepared,WardrobeItemPrepared,const FName & SlotName,const FName & AssetName)
```

AST · строки 237–241

```
239 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("AssetName"), AnonymizeName(AssetName)))
240 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SlotName"), SlotName.ToString()))
```

<a id="sym-488927"></a>

## UE::MetaHuman::Analytics::END_RECORD_EVENT

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 242 · prototype

```
UE::MetaHuman::Analytics::END_RECORD_EVENT()
```

[Одноимённые определения макроса](macros.md#macro-504)

<a id="sym-488928"></a>

## UE::MetaHuman::Analytics::RecordOnToolStartEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 245 · function

```
void UE::MetaHuman::Analytics::RecordOnToolStartEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FString & ToolNameString,const FString & ActivePaletteNameString)
```

AST · строки 245–266

```
247 Вызывает NO_ANALYTICS_CIRCUIT_BREAK()
249 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
250 Вызывает StartRecordEvent(EventAttributes, InMetaHumanCharacter)
251 Вызывает SetSessionIdForCharacter(EventAttributes, InMetaHumanCharacter)
253 Если (ActivePaletteNameString.Contains(TEXT("Head")))
255   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Type"), TEXT("Face")))
257 Иначе
257   Если (ActivePaletteNameString.Contains(TEXT("Body")))
259     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Type"), TEXT("Body")))
262 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ToolNameVersion"), TEXT("2")))
264 Объявляет — const FString ToolEventId = Private::DeriveToolEventSuffix(ToolNameString);
265 Вызывает FinishRecordEvent(TEXT("ToolActivate.") + ToolEventId, EventAttributes)
```

<a id="sym-488929"></a>

## UE::MetaHuman::Analytics::RecordOnToolStartEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 268 · function

```
void UE::MetaHuman::Analytics::RecordOnToolStartEvent(UMetaHumanCharacterEditorMode * MetaHumanCharacterEditorMode,FToolkitBuilder * ToolkitBuilder,const FString & ToolName)
```

AST · строки 268–277

```
270 Если (MetaHumanCharacterEditorMode && ToolkitBuilder)
272   Если (TObjectPtr<UMetaHumanCharacter> Character = MetaHumanCharacterEditorMode->GetCharacter())
274     Вызывает UE::MetaHuman::Analytics::RecordOnToolStartEvent(Character, ToolName, ToolkitBuilder->GetActivePaletteName().ToString())
```

<a id="sym-488930"></a>

## UE::MetaHuman::Analytics::Private::OperationToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 288 · function

```
const TCHAR * UE::MetaHuman::Analytics::Private::OperationToString(EConformOperation Operation)
```

AST · строки 288–297

```
290 Выбор ветви — switch (Operation)
292   Ветка EConformOperation::Conform
292     Возвращает TEXT("Conform")
293   Ветка EConformOperation::ImportMesh
293     Возвращает TEXT("ImportMesh")
294   Ветка EConformOperation::ImportWholeRig
294     Возвращает TEXT("ImportWholeRig")
295   Ветка default
295     Возвращает TEXT("Unknown")
```

<a id="sym-488931"></a>

## UE::MetaHuman::Analytics::Private::PartsToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 299 · function

```
const TCHAR * UE::MetaHuman::Analytics::Private::PartsToString(EConformParts Parts)
```

AST · строки 299–308

```
301 Выбор ветви — switch (Parts)
303   Ветка EConformParts::Head
303     Возвращает TEXT("Head")
304   Ветка EConformParts::Body
304     Возвращает TEXT("Body")
305   Ветка EConformParts::HeadAndBody
305     Возвращает TEXT("HeadAndBody")
306   Ветка default
306     Возвращает TEXT("Unknown")
```

<a id="sym-488932"></a>

## UE::MetaHuman::Analytics::Private::SourceToString

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 310 · function

```
const TCHAR * UE::MetaHuman::Analytics::Private::SourceToString(EConformSource Source)
```

AST · строки 310–319

```
312 Выбор ветви — switch (Source)
314   Ветка EConformSource::DNA
314     Возвращает TEXT("DNA")
315   Ветка EConformSource::Identity
315     Возвращает TEXT("Identity")
316   Ветка EConformSource::Template
316     Возвращает TEXT("Template")
317   Ветка default
317     Возвращает TEXT("Unknown")
```

<a id="sym-488933"></a>

## UE::MetaHuman::Analytics::Private::RecordConformEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 321 · function

```
void UE::MetaHuman::Analytics::Private::RecordConformEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,EConformSource Source,const FConformEventExtras & InExtras)
```

AST · строки 321–355

```
323 Вызывает EVENT_BEGIN_BODY(ToolActivate.Conform)
325 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Source"), SourceToString(Source)))
326 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Operation"), OperationToString(InExtras.Operation)))
327 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Parts"), PartsToString(InExtras.Parts)))
330 Если (InExtras.bHeadSuccess.IsSet())
332   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bHeadSuccess"), InExtras.bHeadSuccess.GetValue()))
334 Если (InExtras.bBodySuccess.IsSet())
336   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bBodySuccess"), InExtras.bBodySuccess.GetValue()))
340 Если (InExtras.bImportEyes.IsSet())
342   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bImportEyes"), InExtras.bImportEyes.GetValue()))
344 Если (InExtras.bImportTeeth.IsSet())
346   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bImportTeeth"), InExtras.bImportTeeth.GetValue()))
349 Перебор — for (const FAnalyticsEventAttribute& Attr : InExtras.ExtraAttributes)
351   Вызывает EventAttributes.Add(Attr)
354 Вызывает EVENT_END_BODY()
```

<a id="sym-488934"></a>

## UE::MetaHuman::Analytics::RecordConformFromDnaEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 358 · function

```
void UE::MetaHuman::Analytics::RecordConformFromDnaEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras)
```

Передаёт управление RecordConformEvent с аргументами InMetaHumanCharacter, EConformSource::DNA, InExtras. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает RecordConformEvent(InMetaHumanCharacter, EConformSource::DNA, InExtras)
```

<a id="sym-488935"></a>

## UE::MetaHuman::Analytics::RecordConformFromIdentityEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 363 · function

```
void UE::MetaHuman::Analytics::RecordConformFromIdentityEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras)
```

Передаёт управление RecordConformEvent с аргументами InMetaHumanCharacter, EConformSource::Identity, InExtras. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает RecordConformEvent(InMetaHumanCharacter, EConformSource::Identity, InExtras)
```

<a id="sym-488936"></a>

## UE::MetaHuman::Analytics::RecordConformFromTemplateEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 368 · function

```
void UE::MetaHuman::Analytics::RecordConformFromTemplateEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras)
```

Передаёт управление RecordConformEvent с аргументами InMetaHumanCharacter, EConformSource::Template, InExtras. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает RecordConformEvent(InMetaHumanCharacter, EConformSource::Template, InExtras)
```

<a id="sym-488937"></a>

## UE::MetaHuman::Analytics::RecordImportJointsEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 373 · function

```
void UE::MetaHuman::Analytics::RecordImportJointsEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FImportJointsEventExtras & InExtras)
```

AST · строки 373–379

```
375 Вызывает EVENT_BEGIN_BODY(ToolActivate.ImportJoints)
376 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Source"), InExtras.Source))
377 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bSuccess"), InExtras.bSuccess))
378 Вызывает EVENT_END_BODY()
```

<a id="sym-488938"></a>

## UE::MetaHuman::Analytics::RecordMeshConformEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.cpp, строка 381 · function

```
void UE::MetaHuman::Analytics::RecordMeshConformEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FMeshConformEventExtras & InExtras)
```

AST · строки 381–389

```
383 Вызывает EVENT_BEGIN_BODY(ToolActivate.MeshConform)
384 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Step"), InExtras.Step))
385 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TargetPartsType"), InExtras.TargetPartsType))
386 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bSuccess"), InExtras.bSuccess))
387 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("bHasKeyPoints"), InExtras.bHasKeyPoints))
388 Вызывает EVENT_END_BODY()
```

<a id="sym-488939"></a>

## UE::MetaHuman::Analytics::RecordNewCharacterEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 152 · prototype

```
void UE::MetaHuman::Analytics::RecordNewCharacterEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 28](symbols-0490.md#sym-489888)

<a id="sym-488940"></a>

## UE::MetaHuman::Analytics::RecordOpenCharacterEditorEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 153 · prototype

```
void UE::MetaHuman::Analytics::RecordOpenCharacterEditorEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 410](symbols-0489.md#sym-488868)

<a id="sym-488941"></a>

## UE::MetaHuman::Analytics::RecordCloseCharacterEditorEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 154 · prototype

```
void UE::MetaHuman::Analytics::RecordCloseCharacterEditorEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-0490.md#sym-489612)

<a id="sym-488942"></a>

## UE::MetaHuman::Analytics::RecordBuildPipelineCharacterEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 155 · prototype

```
void UE::MetaHuman::Analytics::RecordBuildPipelineCharacterEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const TSubclassOf<UMetaHumanCharacterPipeline> InMaybePipeline)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1776](symbols-0491.md#sym-490130)

<a id="sym-488943"></a>

## UE::MetaHuman::Analytics::RecordRequestAutorigEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 156 · prototype

```
void UE::MetaHuman::Analytics::RecordRequestAutorigEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,ERigType RigType)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3359](symbols-0490.md#sym-489406)

<a id="sym-488944"></a>

## UE::MetaHuman::Analytics::RecordRemoveFaceRigEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 157 · prototype

```
void UE::MetaHuman::Analytics::RecordRemoveFaceRigEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3190](symbols-0490.md#sym-489403)

<a id="sym-488945"></a>

## UE::MetaHuman::Analytics::RecordRequestHighResolutionTexturesEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 158 · prototype

```
void UE::MetaHuman::Analytics::RecordRequestHighResolutionTexturesEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,ERequestTextureResolution RequestTextureResolution)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4132](symbols-0490.md#sym-489436)

<a id="sym-488946"></a>

## UE::MetaHuman::Analytics::RecordSaveFaceDNAEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 159 · prototype

```
void UE::MetaHuman::Analytics::RecordSaveFaceDNAEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 249](symbols-0490.md#sym-489872)

<a id="sym-488947"></a>

## UE::MetaHuman::Analytics::RecordSaveBodyDNAEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 160 · prototype

```
void UE::MetaHuman::Analytics::RecordSaveBodyDNAEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 316](symbols-0490.md#sym-489872)

<a id="sym-488948"></a>

## UE::MetaHuman::Analytics::RecordSaveHighResolutionTexturesEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 161 · prototype

```
void UE::MetaHuman::Analytics::RecordSaveHighResolutionTexturesEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1505](symbols-0490.md#sym-489660)

<a id="sym-488949"></a>

## UE::MetaHuman::Analytics::RecordCreateMeshFromDNAEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 162 · prototype

```
void UE::MetaHuman::Analytics::RecordCreateMeshFromDNAEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1320](symbols-0490.md#sym-489335)

<a id="sym-488950"></a>

## UE::MetaHuman::Analytics::RecordWardrobeItemPreparedEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 163 · prototype

```
void UE::MetaHuman::Analytics::RecordWardrobeItemPreparedEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FName & ItemSlotName,const FName & ItemAssetName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1515](symbols-0493.md#sym-492918)

<a id="sym-488951"></a>

## UE::MetaHuman::Analytics::RecordWardrobeItemWornEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 164 · prototype

```
void UE::MetaHuman::Analytics::RecordWardrobeItemWornEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FName & ItemSlotName,const FName & ItemAssetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-488952"></a>

## UE::MetaHuman::Analytics::RecordImportFaceDNAEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 165 · prototype

```
void UE::MetaHuman::Analytics::RecordImportFaceDNAEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6703](symbols-0490.md#sym-489547)

<a id="sym-488953"></a>

## UE::MetaHuman::Analytics::RecordImportBodyDNAEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 166 · prototype

```
void UE::MetaHuman::Analytics::RecordImportBodyDNAEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 8464](symbols-0490.md#sym-489601)

<a id="sym-488954"></a>

## UE::MetaHuman::Analytics::RecordOnToolStartEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 167 · prototype

```
void UE::MetaHuman::Analytics::RecordOnToolStartEvent(UMetaHumanCharacterEditorMode * MetaHumanCharacterEditorMode,FToolkitBuilder * ToolkitBuilder,const FString & ToolName)
```

[Разбор связанной реализации](symbols-0489.md#sym-488929)

<a id="sym-488955"></a>

## UE::MetaHuman::Analytics::RecordConformFromDnaEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 175 · prototype

```
void UE::MetaHuman::Analytics::RecordConformFromDnaEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488934)

Комментарий исходника

```
Recorders for the unified Conform event family.

Each call emits exactly one `Editor.MetaHumanCharacter.ToolActivate.Conform`
row, carrying `Source` (encoded by the recorder), `Operation`, `Parts`,
per-part success bits, and any template-only/extra attrs.
```

<a id="sym-488956"></a>

## UE::MetaHuman::Analytics::RecordConformFromIdentityEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 176 · prototype

```
void UE::MetaHuman::Analytics::RecordConformFromIdentityEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488935)

<a id="sym-488957"></a>

## UE::MetaHuman::Analytics::RecordConformFromTemplateEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 177 · prototype

```
void UE::MetaHuman::Analytics::RecordConformFromTemplateEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FConformEventExtras & InExtras={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488936)

<a id="sym-488958"></a>

## UE::MetaHuman::Analytics::RecordImportJointsEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 179 · prototype

```
void UE::MetaHuman::Analytics::RecordImportJointsEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FImportJointsEventExtras & InExtras={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488937)

<a id="sym-488959"></a>

## UE::MetaHuman::Analytics::RecordMeshConformEvent

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnalytics.h, строка 180 · prototype

```
void UE::MetaHuman::Analytics::RecordMeshConformEvent(TNotNull<const UMetaHumanCharacter * > InMetaHumanCharacter,const FMeshConformEventExtras & InExtras={})
```

[Разбор связанной реализации](symbols-0489.md#sym-488938)

<a id="sym-488960"></a>

## UMetaHumanCharacterAnimInstance::PlayAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 9 · function

```
void UMetaHumanCharacterAnimInstance::PlayAnimation()
```

AST · строки 9–18

```
11 Записывает в bIsAnimationPlaying значение true
12 Записывает в bIsPaused значение false
14 Если (PlayRate < 0)
16   Записывает в PlayRate значение - PlayRate
```

<a id="sym-488961"></a>

## UMetaHumanCharacterAnimInstance::PlayReverseAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 20 · function

```
void UMetaHumanCharacterAnimInstance::PlayReverseAnimation()
```

AST · строки 20–28

```
22 Записывает в bIsAnimationPlaying значение true
23 Записывает в bIsPaused значение false
24 Если (PlayRate > 0)
26   Записывает в PlayRate значение - PlayRate
```

<a id="sym-488962"></a>

## UMetaHumanCharacterAnimInstance::PauseAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 30 · function

```
void UMetaHumanCharacterAnimInstance::PauseAnimation()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в bIsPaused значение true
```

<a id="sym-488963"></a>

## UMetaHumanCharacterAnimInstance::StopAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 35 · function

```
void UMetaHumanCharacterAnimInstance::StopAnimation()
```

Выполняет присваивание bIsAnimationPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bIsAnimationPlaying значение false
```

<a id="sym-488964"></a>

## UMetaHumanCharacterAnimInstance::BeginScrubbingAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 40 · function

```
void UMetaHumanCharacterAnimInstance::BeginScrubbingAnimation()
```

AST · строки 40–44

```
42 Записывает в bIsAnimationPlaying значение true
43 Записывает в bIsScrubbing значение true
```

<a id="sym-488965"></a>

## UMetaHumanCharacterAnimInstance::ScrubAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 46 · function

```
void UMetaHumanCharacterAnimInstance::ScrubAnimation(float InScrubValue)
```

Выполняет присваивание CurrentPlayTime из InScrubValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в CurrentPlayTime значение InScrubValue
```

<a id="sym-488966"></a>

## UMetaHumanCharacterAnimInstance::EndScrubbingAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 51 · function

```
void UMetaHumanCharacterAnimInstance::EndScrubbingAnimation()
```

Выполняет присваивание bIsScrubbing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в bIsScrubbing значение false
```

<a id="sym-488967"></a>

## UMetaHumanCharacterAnimInstance::SetAnimationPlayRate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 56 · function

```
void UMetaHumanCharacterAnimInstance::SetAnimationPlayRate(float InNewPlayRate)
```

AST · строки 56–66

```
58 Если (PlayRate < 0 )
60   Записывает в PlayRate значение -InNewPlayRate
62 Иначе
64   Записывает в PlayRate значение InNewPlayRate
```

<a id="sym-488968"></a>

## UMetaHumanCharacterAnimInstance::GetAnimationLenght

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 68 · function

```
float UMetaHumanCharacterAnimInstance::GetAnimationLenght() const
```

AST · строки 68–76

```
70 Если (IsValid(PrimaryAnimation))
72   Возвращает PrimaryAnimation->GetPlayLength()
75 Возвращает 0.f
```

<a id="sym-488969"></a>

## UMetaHumanCharacterAnimInstance::GetCurrentPlayTime

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 78 · function

```
float UMetaHumanCharacterAnimInstance::GetCurrentPlayTime() const
```

AST · строки 78–81

```
80 Возвращает CurrentPlayTime
```

<a id="sym-488970"></a>

## UMetaHumanCharacterAnimInstance::GetNumberOfKeys

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 83 · function

```
int32 UMetaHumanCharacterAnimInstance::GetNumberOfKeys() const
```

AST · строки 83–91

```
85 Если (IsValid(PrimaryAnimation))
87   Возвращает PrimaryAnimation->GetNumberOfSampledKeys()
90 Возвращает 0
```

<a id="sym-488971"></a>

## UMetaHumanCharacterAnimInstance::SetAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 94 · function

```
void UMetaHumanCharacterAnimInstance::SetAnimation(UAnimSequence * FaceAnimation,UAnimSequence * BodyAnimation)
```

AST · строки 94–106

```
96 Если (BodyAnimation)
98   Записывает в PrimaryAnimation значение BodyAnimation
99   Записывает в SecondaryAnimation значение FaceAnimation
101 Иначе
103   Записывает в PrimaryAnimation значение FaceAnimation
104   Записывает в SecondaryAnimation значение nullptr
```

<a id="sym-488972"></a>

## UMetaHumanCharacterAnimInstance::NativeInitializeAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 108 · function

```
void UMetaHumanCharacterAnimInstance::NativeInitializeAnimation()
```

AST · строки 108–120

```
113 Записывает в bIsScrubbing значение false
114 Записывает в bIsPaused значение true
115 Записывает в PlayRate значение 1.0f
116 Записывает в PrimaryAnimation значение nullptr
117 Записывает в SecondaryAnimation значение nullptr
118 Записывает в bIsAnimationPlaying значение false
119 Записывает в CurrentPlayTime значение 0.0f
```

<a id="sym-488973"></a>

## UMetaHumanCharacterAnimInstance::NativeUpdateAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.cpp, строка 122 · function

```
void UMetaHumanCharacterAnimInstance::NativeUpdateAnimation(float DeltaSeconds)
```

AST · строки 122–133

```
124 Вызывает Super::NativeUpdateAnimation(DeltaSeconds)
126 Если (PrimaryAnimation)
128   Если (!bIsAnimationPlaying)
130     Записывает в CurrentPlayTime значение 0.0f
```

<a id="sym-488974"></a>

## UMetaHumanCharacterAnimInstance::PlayAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 38 · prototype

```
void UMetaHumanCharacterAnimInstance::PlayAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488960)

<a id="sym-488975"></a>

## UMetaHumanCharacterAnimInstance::PlayReverseAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 39 · prototype

```
void UMetaHumanCharacterAnimInstance::PlayReverseAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488961)

<a id="sym-488976"></a>

## UMetaHumanCharacterAnimInstance::StopAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 40 · prototype

```
void UMetaHumanCharacterAnimInstance::StopAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488963)

<a id="sym-488977"></a>

## UMetaHumanCharacterAnimInstance::PauseAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 41 · prototype

```
void UMetaHumanCharacterAnimInstance::PauseAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488962)

<a id="sym-488978"></a>

## UMetaHumanCharacterAnimInstance::BeginScrubbingAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 42 · prototype

```
void UMetaHumanCharacterAnimInstance::BeginScrubbingAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488964)

<a id="sym-488979"></a>

## UMetaHumanCharacterAnimInstance::ScrubAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 43 · prototype

```
void UMetaHumanCharacterAnimInstance::ScrubAnimation(float InScrubValue)
```

[Разбор связанной реализации](symbols-0489.md#sym-488965)

<a id="sym-488980"></a>

## UMetaHumanCharacterAnimInstance::EndScrubbingAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 44 · prototype

```
void UMetaHumanCharacterAnimInstance::EndScrubbingAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488966)

<a id="sym-488981"></a>

## UMetaHumanCharacterAnimInstance::SetAnimationPlayRate

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 45 · prototype

```
void UMetaHumanCharacterAnimInstance::SetAnimationPlayRate(float InNewPlayRate)
```

[Разбор связанной реализации](symbols-0489.md#sym-488967)

<a id="sym-488982"></a>

## UMetaHumanCharacterAnimInstance::GetAnimationLenght

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 46 · prototype

```
float UMetaHumanCharacterAnimInstance::GetAnimationLenght() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488968)

<a id="sym-488983"></a>

## UMetaHumanCharacterAnimInstance::GetCurrentPlayTime

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 47 · prototype

```
float UMetaHumanCharacterAnimInstance::GetCurrentPlayTime() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488969)

<a id="sym-488984"></a>

## UMetaHumanCharacterAnimInstance::GetNumberOfKeys

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 48 · prototype

```
int32 UMetaHumanCharacterAnimInstance::GetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488970)

<a id="sym-488985"></a>

## UMetaHumanCharacterAnimInstance::SetAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 50 · prototype

```
void UMetaHumanCharacterAnimInstance::SetAnimation(UAnimSequence * FaceAnimation,UAnimSequence * BodyAnimation)
```

[Разбор связанной реализации](symbols-0489.md#sym-488971)

<a id="sym-488986"></a>

## UMetaHumanCharacterAnimInstance::NativeInitializeAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 55 · prototype

```
void UMetaHumanCharacterAnimInstance::NativeInitializeAnimation()
```

[Разбор связанной реализации](symbols-0489.md#sym-488972)

Комментарий исходника

```
UAnimInstance interface begin
```

<a id="sym-488987"></a>

## UMetaHumanCharacterAnimInstance::NativeUpdateAnimation

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAnimInstance.h, строка 56 · prototype

```
void UMetaHumanCharacterAnimInstance::NativeUpdateAnimation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0489.md#sym-488973)

<a id="sym-488988"></a>

## UMetaHumanCharacterAssetEditor::UMetaHumanCharacterAssetEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.cpp, строка 7 · function

```
UMetaHumanCharacterAssetEditor::UMetaHumanCharacterAssetEditor()
```

AST · строки 7–10

```
9 Записывает в EditorSessionGuid значение FGuid::NewGuid()
```

<a id="sym-488989"></a>

## UMetaHumanCharacterAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.cpp, строка 12 · function

```
void UMetaHumanCharacterAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

Передаёт управление OutObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает OutObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-488990"></a>

## UMetaHumanCharacterAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.cpp, строка 17 · function

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanCharacterAssetEditor::CreateToolkit()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FMetaHumanCharacterEditorToolkit>(this)
```

<a id="sym-488991"></a>

## UMetaHumanCharacterAssetEditor::GetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.cpp, строка 22 · function

```
UMetaHumanCharacter * UMetaHumanCharacterAssetEditor::GetObjectToEdit() const
```

AST · строки 22–25

```
24 Возвращает ObjectToEdit
```

<a id="sym-488992"></a>

## UMetaHumanCharacterAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.cpp, строка 27 · function

```
void UMetaHumanCharacterAssetEditor::SetObjectToEdit(UMetaHumanCharacter * InObjectToEdit)
```

Выполняет присваивание ObjectToEdit из InObjectToEdit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в ObjectToEdit значение InObjectToEdit
```

<a id="sym-488993"></a>

## UMetaHumanCharacterAssetEditor::UMetaHumanCharacterAssetEditor

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 15 · prototype

```
UMetaHumanCharacterAssetEditor::UMetaHumanCharacterAssetEditor()
```

[Разбор связанной реализации](symbols-0489.md#sym-488988)

<a id="sym-488994"></a>

## UMetaHumanCharacterAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 17 · prototype

```
void UMetaHumanCharacterAssetEditor::GetObjectsToEdit(TArray<UObject * > & OutObjectsToEdit)
```

[Разбор связанной реализации](symbols-0489.md#sym-488989)

Комментарий исходника

```
~Begin UAssetEditor Interface
```

<a id="sym-488995"></a>

## UMetaHumanCharacterAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 18 · prototype

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanCharacterAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0489.md#sym-488990)

<a id="sym-488996"></a>

## UMetaHumanCharacterAssetEditor::GetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 21 · prototype

```
class:UMetaHumanCharacter * UMetaHumanCharacterAssetEditor::GetObjectToEdit() const
```

[Разбор связанной реализации](symbols-0489.md#sym-488991)

<a id="sym-488997"></a>

## UMetaHumanCharacterAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 22 · prototype

```
void UMetaHumanCharacterAssetEditor::SetObjectToEdit(class UMetaHumanCharacter * InObject)
```

[Разбор связанной реализации](symbols-0489.md#sym-488992)

<a id="sym-488998"></a>

## UMetaHumanCharacterAssetEditor::GetSessionGuid

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetEditor.h, строка 26 · function

```
FGuid UMetaHumanCharacterAssetEditor::GetSessionGuid()
```

AST · строки 26–29

```
28 Возвращает EditorSessionGuid
```

<a id="sym-488999"></a>

## UE::MetaHuman::Private::GetDirectoryWatcherIfLoaded

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetObserver.cpp, строка 16 · function

```
IDirectoryWatcher * UE::MetaHuman::Private::GetDirectoryWatcherIfLoaded()
```

AST · строки 16–26

```
18 Объявляет — static const FName DirectoryWatcherModuleName = FName("DirectoryWatcher");
20 Если (FModuleManager::Get().IsModuleLoaded(DirectoryWatcherModuleName))
22   Возвращает FModuleManager::GetModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherModuleName).Get()
25 Возвращает nullptr
```

<a id="sym-489000"></a>

## UE::MetaHuman::Private::GetAssetFilter

Plugins/MetaHuman/MetaHumanCharacter/Source/MetaHumanCharacterEditor/Private/MetaHumanCharacterAssetObserver.cpp, строка 28 · function

```
FARCompiledFilter UE::MetaHuman::Private::GetAssetFilter(FName InPackagePath,const TSet<TSubclassOf<UObject>> & InClassesToFilter)
```

AST · строки 28–38

```
30 Объявляет — FARCompiledFilter Filter;
31 Вызывает Filter.PackagePaths.Add(InPackagePath)
32 Перебор — for (const TSubclassOf<UObject>& Class : InClassesToFilter)
34   Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(Class))
37 Возвращает Filter
```

