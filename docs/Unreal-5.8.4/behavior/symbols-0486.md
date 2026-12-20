# Записи 485001–486000

[По модулям](README.md) · [Предыдущий том](symbols-0485.md) · [Следующий том](symbols-0487.md)

<a id="sym-485001"></a>

## CameraImpl::CameraImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 158 · prototype

```
CameraImpl::CameraImpl(const CameraImpl &)
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485002"></a>

## CameraImpl::CameraImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 159 · prototype

```
CameraImpl::CameraImpl(CameraImpl &&)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485003"></a>

## CameraImpl::~CameraImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 161 · prototype

```
CameraImpl::~CameraImpl()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485004"></a>

## CameraImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 163 · prototype

```
CameraImpl & CameraImpl::operator =(const CameraImpl &)
```

Явное объявление · строки 163–163

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485005"></a>

## CameraImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 164 · prototype

```
CameraImpl & CameraImpl::operator =(CameraImpl &&)
```

Явное объявление · строки 164–164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485006"></a>

## CameraImpl::getTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 166 · function

```
const char * CameraImpl::getTag() const
```

AST · строки 166–170

```
168 Объявляет — const char* tag = this->camTag.c_str();
169 Возвращает tag
```

<a id="sym-485007"></a>

## CameraImpl::getProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 172 · function

```
const std::vector<ObjectPlaneProjection * > & CameraImpl::getProjectionData() const
```

Границы Ctags · строки 172–175

```
174 Возвращает this->projections
```

<a id="sym-485008"></a>

## CameraImpl::extractCameraProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 177 · function

```
void CameraImpl::extractCameraProjectionData()
```

AST · строки 177–194

```
179 Объявляет — std::vector<ObjectPlaneProjection*> camera_projs;
180 Объявляет — std::vector<ObjectPlaneProjection*> model_projs = this->getCameraModel()->getProjectionData();
182 Объявляет — const size_t proj_count = model_projs.size();
184 Цикл — for (size_t i = 0; i < proj_count; i++)
186   Если (std::string(model_projs[i]->getImage()->getCameraTag()) == std::string(this->getTag()))
188     Объявляет — ObjectPlaneProjection* projection;
189     Записывает в projection значение model_projs[i]
190     Вызывает camera_projs.push_back(projection)
193 Записывает в this->projections значение camera_projs
```

<a id="sym-485009"></a>

## CameraImpl::setWorldPosition

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 196 · function

```
void CameraImpl::setWorldPosition(const Eigen::Matrix4<real_t> & transform)
```

AST · строки 196–203

```
198 Записывает в this->worldPosition значение transform
199 Если (!hasWorldPosition)
201   Записывает в hasWorldPosition значение true
```

<a id="sym-485010"></a>

## CameraImpl::getWorldPosition

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 205 · function

```
const Eigen::Matrix4<real_t> & CameraImpl::getWorldPosition() const
```

Границы Ctags · строки 205–208

```
207 Возвращает worldPosition
```

<a id="sym-485011"></a>

## CameraImpl::getCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 210 · function

```
CameraModel * CameraImpl::getCameraModel() const
```

AST · строки 210–213

```
212 Возвращает cameraModel
```

<a id="sym-485012"></a>

## CameraImpl::isPlaneVisible

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 215 · function

```
int CameraImpl::isPlaneVisible(ObjectPlane & plane) const
```

AST · строки 215–225

```
217 Цикл — for (size_t i = 0; i < this->getProjectionData().size(); i++)
219   Если (&plane == this->getProjectionData()[i]->getObjectPlane())
221     Возвращает (int)i
224 Возвращает -1
```

<a id="sym-485013"></a>

## CameraImpl::isPlaneVisibleOnFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 227 · function

```
int CameraImpl::isPlaneVisibleOnFrame(ObjectPlane & plane,size_t frame) const
```

AST · строки 227–239

```
229 Цикл — for (size_t i = 0; i < this->getProjectionData().size(); i++)
231   Объявляет — ObjectPlane* currPlane = this->getProjectionData()[i]->getObjectPlane();
232   Объявляет — size_t currFrame = this->getProjectionData()[i]->getImage()->getFrameId();
233   Если ((&plane == currPlane) && (currFrame == frame))
235     Возвращает (int)i
238 Возвращает -1
```

<a id="sym-485014"></a>

## CameraImpl::setCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 241 · function

```
void CameraImpl::setCameraModel(CameraModel & model)
```

AST · строки 241–244

```
243 Записывает в cameraModel значение &model
```

<a id="sym-485015"></a>

## CameraImpl::calibrateExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 246 · function

```
bool CameraImpl::calibrateExtrinsics()
```

AST · строки 246–266

```
248 Объявляет — Eigen::Matrix3<real_t> K = this->getCameraModel()->getIntrinsicMatrix();
249 Объявляет — Eigen::VectorX<real_t> D = this->getCameraModel()->getDistortionParams();
250 Объявляет — Eigen::MatrixX<real_t> points2d, points3d;
251 Объявляет — Eigen::Matrix4<real_t> transform = Eigen::Matrix4<real_t>::Identity();
252 Вызывает this->extractCameraProjectionData()
254 Перебор — for (auto projection : projections)
256   Записывает в points2d значение projection->getProjectionPoints()
257   Записывает в points3d значение projection->getObjectPlane()->getLocalPoints()
258   Объявляет — std::optional<real_t> maybeMse = TITAN_NAMESPACE::calib::calibrateExtrinsics(points2d, points3d, K, D, transform);
259   Если (!maybeMse.has_value())
261     Возвращает false
263   Вызывает projection->setTransform(transform)
265 Возвращает true
```

<a id="sym-485016"></a>

## CameraImpl::packDataForStereoCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 268 · function

```
void CameraImpl::packDataForStereoCalibration(CameraModel * model1,CameraModel * model2,std::vector<Eigen::MatrixX<real_t>> & points2d1,std::vector<Eigen::MatrixX<real_t>> & points2d2,std::vector<Eigen::MatrixX<real_t>> & points3d)
```

AST · строки 268–292

```
274 Объявляет — auto projections1 = model1->getProjectionData();
275 Объявляет — const size_t proj_count1 = projections1.size();
277 Объявляет — auto projections2 = model2->getProjectionData();
278 Объявляет — const size_t proj_count2 = projections2.size();
280 Цикл — for (size_t i = 0; i < proj_count1; i++)
282   Цикл — for (size_t j = 0; j < proj_count2; j++)
284     Если (projections1[i]->getImage()->getFrameId() == projections2[j]->getImage()->getFrameId())
286       Вызывает points2d1.push_back(projections1[i]->getProjectionPoints())
287       Вызывает points2d2.push_back(projections2[j]->getProjectionPoints())
288       Вызывает points3d.push_back(projections1[i]->getObjectPlane()->getLocalPoints())
```

<a id="sym-485017"></a>

## CameraImpl::calibrateExtrinsicsStereo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 294 · function

```
Eigen::Matrix4<real_t> CameraImpl::calibrateExtrinsicsStereo(Camera * other)
```

AST · строки 294–312

```
296 Объявляет — size_t w = this->getCameraModel()->getFrameWidth();
297 Объявляет — size_t h = this->getCameraModel()->getFrameHeight();
298 Объявляет — Eigen::Matrix3<real_t> K2 = other->getCameraModel()->getIntrinsicMatrix();
299 Объявляет — Eigen::VectorX<real_t> D2 = other->getCameraModel()->getDistortionParams();
301 Объявляет — Eigen::Matrix3<real_t> K1 = this->getCameraModel()->getIntrinsicMatrix();
302 Объявляет — Eigen::VectorX<real_t> D1 = this->getCameraModel()->getDistortionParams();
303 Объявляет — Eigen::Matrix4<real_t> T;
305 Объявляет — std::vector<Eigen::MatrixX<real_t>> points2d1, points2d2, points3d;
307 Вызывает packDataForStereoCalibration(this->getCameraModel(), other->getCameraModel(), points2d1, points2d2, points3d)
309 Вызывает calibrateStereoExtrinsics(points2d1, points2d2, points3d, K1, D1, K2, D2, T, w, h)
311 Возвращает T
```

<a id="sym-485018"></a>

## Camera::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 315 · function

```
std::optional<Camera * > Camera::create(const char * camTag,CameraModel * cameraModel,const Eigen::Matrix4<real_t> & position)
```

AST · строки 315–320

```
317 Объявляет — CameraImpl* camera = new CameraImpl(camTag, cameraModel, position);
319 Возвращает camera
```

<a id="sym-485019"></a>

## Camera::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 322 · function

```
void Camera::destructor::operator ()(Camera * camera)
```

Границы Ctags · строки 322–322

```
322 Операция — delete camera
```

<a id="sym-485020"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 6–24

```
10 Объявляет — std::vector<Camera*> output;
12 Цикл — for (size_t i = 0; i < cameras_left.size(); i++)
14   Цикл — for (size_t j = 0; j < cameras_right.size(); j++)
16     Если (cameras_left[i] == cameras_right[j])
18       Вызывает output.push_back(cameras_left[i])
23 Возвращает output
```

<a id="sym-485021"></a>

## subtractOverlappingCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 26 · function

```
void subtractOverlappingCameras(std::vector<Camera * > & lhs,const std::vector<Camera * > & rhs)
```

AST · строки 26–47

```
28 Объявляет — std::vector<Camera*> output;
29 Объявляет — bool ol = false;
30 Цикл — for (size_t i = 0; i < lhs.size(); i++)
32   Записывает в ol значение false
33   Цикл — for (size_t j = 0; j < rhs.size(); j++)
35     Если (lhs[i] == rhs[j])
37       Записывает в ol значение true
40   Если (!ol)
42     Вызывает output.push_back(lhs[i])
46 Записывает в lhs значение output
```

<a id="sym-485022"></a>

## estimatePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 49 · function

```
Eigen::Matrix4<real_t> estimatePatternTransform(Camera * referent,ObjectPlane * ref,ObjectPlane * al)
```

AST · строки 49–82

```
51 Объявляет — size_t pos_size = referent->getProjectionData().size();
52 Объявляет — Eigen::Matrix4<real_t> rel_transform;
53 Объявляет — Eigen::MatrixX<real_t> points_ai_2d, points_ref_2d, points_ai_3d, points_ref_3d;
55 Цикл — for (size_t i = 0; i < pos_size; i++)
57   Если (ref == referent->getProjectionData()[i]->getObjectPlane())
59     Записывает в points_ref_2d значение referent->getProjectionData()[i]->getProjectionPoints()
60     Записывает в points_ref_3d значение referent->getProjectionData()[i]->getObjectPlane()->getLocalPoints()
62   Если (al == referent->getProjectionData()[i]->getObjectPlane())
64     Записывает в points_ai_2d значение referent->getProjectionData()[i]->getProjectionPoints()
65     Записывает в points_ai_3d значение referent->getProjectionData()[i]->getObjectPlane()->getLocalPoints()
69 Объявляет — bool transform = estimateRelativePatternTransform(points_ref_2d, points_ref_3d, points_ai_2d, points_ai_3d, referent->getCameraModel()->getIntrinsicMatrix(), referent->getCameraModel()->getDistortionParams(), rel_transform);
76 Если (!transform)
78   Вызывает LOG_WARNING("Relative pattern transform estimation failed.")
81 Возвращает rel_transform
```

<a id="sym-485023"></a>

## estimatePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 84 · function

```
Eigen::Matrix4<real_t> estimatePatternTransform(Camera * referent,ObjectPlane * plane,size_t refFrame,size_t alFrame)
```

AST · строки 84–120

```
86 Объявляет — size_t pos_size = referent->getProjectionData().size();
87 Объявляет — Eigen::Matrix4<real_t> rel_transform;
88 Объявляет — Eigen::MatrixX<real_t> points_ai_2d, points_ref_2d, points_ai_3d, points_ref_3d;
90 Цикл — for (size_t i = 0; i < pos_size; i++)
92   Если ((plane == referent->getProjectionData()[i]->getObjectPlane()) && (refFrame == referent->getProjectionData()[i]->getImage()->getFrameId()))
95     Записывает в points_ref_2d значение referent->getProjectionData()[i]->getProjectionPoints()
96     Записывает в points_ref_3d значение referent->getProjectionData()[i]->getObjectPlane()->getLocalPoints()
98   Если ((plane == referent->getProjectionData()[i]->getObjectPlane()) && (alFrame == referent->getProjectionData()[i]->getImage()->getFrameId()))
101     Записывает в points_ai_2d значение referent->getProjectionData()[i]->getProjectionPoints()
102     Записывает в points_ai_3d значение referent->getProjectionData()[i]->getObjectPlane()->getLocalPoints()
106 Объявляет — bool transform = estimateRelativePatternTransform(points_ref_2d, points_ref_3d, points_ai_2d, points_ai_3d, referent->getCameraModel()->getIntrinsicMatrix(), referent->getCameraModel()->getDistortionParams(), rel_transform);
114 Если (!transform)
116   Вызывает LOG_WARNING("Relative pattern transform estimation failed.")
119 Возвращает rel_transform
```

<a id="sym-485024"></a>

## estimatePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 122 · function

```
Eigen::Matrix4<real_t> estimatePatternTransform(std::vector<Camera * > & referent,ObjectPlane * ref,ObjectPlane * al)
```

AST · строки 122–135

```
124 Объявляет — std::vector<Eigen::Matrix4<real_t>> transforms;
125 Объявляет — Eigen::Matrix4<real_t> transform;
127 Цикл — for (size_t i = 0; i < referent.size(); i++)
129   Записывает в transform значение estimatePatternTransform(referent[i], ref, al)
130   Вызывает transforms.push_back(transform)
133 Вызывает averageTransformationMatrices(transforms)
134 Возвращает averageTransformationMatrices(transforms)
```

<a id="sym-485025"></a>

## findOverlappingCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 137 · function

```
std::vector<Camera * > findOverlappingCameras(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras)
```

AST · строки 137–146

```
139 Объявляет — std::vector<Camera*> maybe_ref_cameras = CameraManager::groupCamerasByPattern(ref, cameras);
140 Объявляет — std::vector<Camera*> maybe_aligned_cameras = CameraManager::groupCamerasByPattern(al, cameras);
141 Объявляет — std::vector<Camera*> ref_cameras = maybe_ref_cameras;
142 Объявляет — std::vector<Camera*> aligned_cameras = maybe_aligned_cameras;
144 Возвращает findOverlappingCameras(ref_cameras, aligned_cameras)
```

<a id="sym-485026"></a>

## findOverlappingCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 148 · function

```
std::vector<Camera * > findOverlappingCameras(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras,std::vector<Camera * > & ref_cameras,std::vector<Camera * > & al_cameras)
```

AST · строки 148–157

```
151 Объявляет — std::vector<Camera*> maybe_ref_cameras = CameraManager::groupCamerasByPattern(ref, cameras);
152 Объявляет — std::vector<Camera*> maybe_aligned_cameras = CameraManager::groupCamerasByPattern(al, cameras);
153 Записывает в ref_cameras значение maybe_ref_cameras
154 Записывает в al_cameras значение maybe_aligned_cameras
156 Возвращает findOverlappingCameras(ref_cameras, al_cameras)
```

<a id="sym-485027"></a>

## getPlaneIdForCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 159 · function

```
int getPlaneIdForCamera(ObjectPlane * plane,Camera * camera)
```

AST · строки 159–169

```
161 Цикл — for (size_t i = 0; i < camera->getProjectionData().size(); i++)
163   Если (plane == camera->getProjectionData()[i]->getObjectPlane())
165     Возвращает (int)i
168 Возвращает -1
```

<a id="sym-485028"></a>

## CoordinateSystemAligner::transformCamerasGlobal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 171 · function

```
void CoordinateSystemAligner::transformCamerasGlobal(ObjectPlane * plane,std::vector<Camera * > & cameras)
```

AST · строки 171–186

```
173 Цикл — for (size_t i = 0; i < cameras.size(); i++)
175   Объявляет — int plane_id = getPlaneIdForCamera(plane, cameras[i]);
176   Если (plane_id == -1)
178     Переходит к следующей итерации — continue;
180   Объявляет — Eigen::Matrix4<real_t> pTransform = cameras[i]->getProjectionData()[plane_id]->getTransform();
181   Вызывает inverseGeometricTransform(pTransform)
183   Объявляет — Eigen::Matrix4<real_t> world_transform = plane->getTransform() * pTransform;
184   Вызывает cameras[i]->setWorldPosition(world_transform)
```

<a id="sym-485029"></a>

## CoordinateSystemAligner::neighborhoodCheck

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 188 · function

```
bool CoordinateSystemAligner::neighborhoodCheck(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras)
```

AST · строки 188–199

```
190 Объявляет — std::vector<Camera*> overlap = findOverlappingCameras(ref, al, cameras);
191 Если (overlap.empty())
193   Возвращает false
195 Иначе
197   Возвращает true
```

<a id="sym-485030"></a>

## CoordinateSystemAligner::alignCoordinateSystems

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CoordinateSystemAligner.cpp, строка 201 · function

```
void CoordinateSystemAligner::alignCoordinateSystems(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras)
```

AST · строки 201–236

```
203 Объявляет — std::vector<Camera*> ref_cameras, aligned_cameras;
204 Объявляет — std::vector<Camera*> overlap = findOverlappingCameras(ref, al, cameras, ref_cameras, aligned_cameras);
205 Объявляет — Eigen::Matrix4<real_t> p2middleman, middleman2orig, p2orig;
207 Если (overlap.empty())
209   Цикл — for (size_t i = 0; i < aligned_cameras.size(); i++)
211     Цикл — for (size_t j = 0; j < aligned_cameras[i]->getProjectionData().size(); j++)
213       Если (aligned_cameras[i]->getProjectionData()[j]->getObjectPlane() != al)
215         Записывает в p2middleman значение estimatePatternTransform(aligned_cameras[i], al, aligned_cameras[i]->getProjectionData()[j]->getObjectPlane())
218         Записывает в middleman2orig значение aligned_cameras[i]->getProjectionData()[j]->getObjectPlane()->getTransform()
224   Записывает в p2orig значение middleman2orig * p2middleman
226 Иначе
228   Записывает в p2orig значение estimatePatternTransform(overlap[0], ref, al)
231 Вызывает inverseGeometricTransform(p2orig)
232 Вызывает al->setTransform(p2orig)
234 Вызывает subtractOverlappingCameras(aligned_cameras, ref_cameras)
235 Вызывает transformCamerasGlobal(al, aligned_cameras)
```

<a id="sym-485031"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 10–96

```
26 Объявляет — std::ofstream file;
27 Вызывает file.open(filename)
29 Объявляет — auto position = -rotation.transpose() * translation;
31 Операция — file << "<x:xmpmeta xmlns:x=\"adobe:ns:meta / \">" << std::endl
32 Операция — file << "  "
33 Операция — file << "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">" << std::endl
34 Операция — file << "    "
35 Операция — file << "<rdf:Description xcr:Version=\"3\" xcr:PosePrior=\"" << calibrationPrior << "\"" << " xcr:DistortionPrior=\"" << calibrationPrior << "\"" << " xcr:Coordinates=\"absolute\"" << std::endl
37 Операция — file << "       "
38 Операция — file << "xcr:DistortionModel=\"brown3t2\"" << std::endl
39 Операция — file << "       "
40 Операция — file << "xcr:FocalLength35mm=\"" << std::setprecision(8) << rcFocalLength << "\" xcr:Skew=\"" << skew << "\"" << std::endl
42 Операция — file << "       "
43 Операция — file << "xcr:AspectRatio=\"" << std::setprecision(8) << aspectRatio << "\" xcr:PrincipalPointU=\"" << std::setprecision(8) << principalPointU << "\"" << std::endl
45 Операция — file << "       "
46 Операция — file << "xcr:PrincipalPointV=\"" << std::setprecision(8) << principalPointV << "\" xcr:CalibrationPrior=\"" << calibrationPrior << "\"" << std::endl
48 Операция — file << "       "
49 Операция — file << "xcr:CalibrationGroup=\"" << group << "\" xcr:DistortionGroup=\"" << group << "\"" << " xcr:LockedPoseGroup=\"" << group << "\"" << " xcr:InTexturing=\"" << group << "\"" << std::endl
51 Операция — file << "       "
52 Операция — file << "xcr:InMeshing=\"" << group << "\" xmlns:xcr=\"http://www.capturingreality.com/ns/xcr/1.1#\">" << std::endl
53 Операция — file << "      "
54 Операция — file << "<xcr:Rotation>"
55 Цикл — for (int j = 0; j < rotation.rows(); j++)
57   Цикл — for (int k = 0; k < rotation.cols(); k++)
59     Если ((j == 2) && (k == 2))
61       Операция — file << std::setprecision(8) << std::to_string(rotation(j, k))
63     Иначе
65       Операция — file << std::setprecision(8) << rotation(j, k) << " "
69 Операция — file << "</xcr:Rotation>" << std::endl
70 Операция — file << "      "
71 Операция — file << "<xcr:Position>"
72 Цикл — for (int j = 0; j < position.size(); j++)
74   Если (j == 2)
76     Операция — file << std::setprecision(8) << std::to_string(position(j))
78   Иначе
80     Операция — file << std::setprecision(8) << position(j) << " "
83 Операция — file << "</xcr:Position>" << std::endl
84 Операция — file << "      "
85 Операция — file << "<xcr:DistortionCoeficients>"
86 Операция — file << radialDistortion(0) << " " << radialDistortion(1) << " " << radialDistortion(2) << " " << radialDistortion(3) << " " << tangentialDistortion(0) << " " << tangentialDistortion(1) << "</xcr:DistortionCoeficients>" << std::endl
89 Операция — file << "    "
90 Операция — file << "</rdf:Description>" << std::endl
91 Операция — file << "  "
92 Операция — file << "</rdf:RDF>" << std::endl
93 Операция — file << "</x:xmpmeta>" << std::endl
95 Вызывает file.close()
```

<a id="sym-485032"></a>

## writeCamerasRealityCapture

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 125 · function

```
void writeCamerasRealityCapture(const std::string & path,const std::vector<TITAN_NAMESPACE::MetaShapeCamera<T>> & cameras,int type)
```

AST · строки 125–167

```
127 Объявляет — std::string calibrationPrior = "exact";
129 Если (type == 0)
131   Записывает в calibrationPrior значение "initial"
134 Объявляет — const int group = 1;
135 Объявляет — const T rcSensorWidth = 36.0;
137 Перебор — for (const auto& camera : cameras)
139   Объявляет — T f = camera.Intrinsics()(0, 0) + camera.Skew()(0);
141   Объявляет — T cameraImageWidth = (T)(std::max(camera.Width(), camera.Height()));
142   Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
143   Объявляет — T rcFocalLength = f * rcPixelSize;
144   Объявляет — T aspectRatio = camera.Intrinsics()(1, 1) / f;
146   Объявляет — T principalPointU = (camera.Intrinsics()(0, 2) - (T)camera.Width() / T(2)) / cameraImageWidth;
147   Объявляет — T principalPointV = (camera.Intrinsics()(1, 2) - (T)camera.Height() / T(2)) / cameraImageWidth;
148   Объявляет — const T skew = T(camera.Skew()(1) / cameraImageWidth);
149   Объявляет — Eigen::Matrix3<T> rotation = camera.Extrinsics().Linear();
150   Объявляет — Eigen::Vector3<T> translation = camera.Extrinsics().Translation();
151   Объявляет — auto radialDistortion = camera.RadialDistortion();
152   Объявляет — auto tangentialDistortion = camera.TangentialDistortion();
153   Объявляет — std::string filename = path + camera.Label() + ".xmp";
154   Вызывает writeXmp<T>(filename, calibrationPrior, group, rcFocalLength, principalPointU, principalPointV, skew, aspectRatio, radialDistortion, tangentialDistortion, rotation, translation)
```

<a id="sym-485033"></a>

## writeCameraRealityCapture

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 173 · function

```
void writeCameraRealityCapture(const std::string & path,const TITAN_NAMESPACE::MetaShapeCamera<T> & camera,int type)
```

AST · строки 173–211

```
175 Объявляет — std::string calibrationPrior = "exact";
177 Если (type == 0)
179   Записывает в calibrationPrior значение "initial"
182 Объявляет — const int group = 1;
183 Объявляет — const T rcSensorWidth = 36.0;
185 Объявляет — T f = camera.Intrinsics()(0, 0) + camera.Skew()(0);
187 Объявляет — T cameraImageWidth = (T)(std::max(camera.Width(), camera.Height()));
188 Объявляет — T rcPixelSize = rcSensorWidth / cameraImageWidth;
189 Объявляет — T rcFocalLength = f * rcPixelSize;
190 Объявляет — T aspectRatio = camera.Intrinsics()(1, 1) / f;
192 Объявляет — T principalPointU = (camera.Intrinsics()(0, 2) - (T)camera.Width() / T(2)) / cameraImageWidth;
193 Объявляет — T principalPointV = (camera.Intrinsics()(1, 2) - (T)camera.Height() / T(2)) / cameraImageWidth;
194 Объявляет — const T skew = T(camera.Skew()(1) / cameraImageWidth);
195 Объявляет — Eigen::Matrix3<T> rotation = camera.Extrinsics().Linear();
196 Объявляет — Eigen::Vector3<T> translation = camera.Extrinsics().Translation();
197 Объявляет — auto radialDistortion = camera.RadialDistortion();
198 Объявляет — auto tangentialDistortion = camera.TangentialDistortion();
199 Вызывает writeXmp<T>(path, calibrationPrior, group, rcFocalLength, principalPointU, principalPointV, skew, aspectRatio, radialDistortion, tangentialDistortion, rotation, translation)
```

<a id="sym-485034"></a>

## loadCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 217 · function

```
std::vector<Camera * > loadCamerasJson(const std::string & path)
```

AST · строки 217–246

```
219 Объявляет — std::vector<TITAN_NAMESPACE::CameraModelOpenCV<T>> carbonCameras = TITAN_NAMESPACE::ReadOpenCvModelJson<T>(path);
220 Объявляет — std::vector<Camera*> calibCameras;
222 Перебор — for (auto carbonCamera : carbonCameras)
224   Объявляет — std::string cameraLabel = carbonCamera.GetLabel();
225   Объявляет — std::string modelLabel = carbonCamera.GetModel();
227   Объявляет — std::optional<Camera*> maybeCamera = Camera::create(cameraLabel.c_str());
228   Объявляет — Camera* camera = maybeCamera.value();
229   Объявляет — std::optional<CameraModel*> model = CameraModel::create(modelLabel.c_str(), carbonCamera.GetWidth(), carbonCamera.GetHeight());
232   Объявляет — CameraModel* calibModel = model.value();
234   Вызывает calibModel->setDistortionParams(carbonCamera.GetDistortionParams().template cast<real_t>())
235   Вызывает calibModel->setIntrinsicMatrix(carbonCamera.GetIntrinsics().template cast<real_t>())
236   Вызывает camera->setCameraModel(*calibModel)
238   Объявляет — const auto cam = carbonCamera.GetExtrinsics();
239   Объявляет — Eigen::MatrixX<real_t> cameraTransform = Eigen::MatrixX<real_t>::Identity(4, 4);
240   Записывает в cameraTransform.block<3, 4>(0, 0) значение cam.template cast<real_t>()
242   Вызывает camera->setWorldPosition(cameraTransform)
243   Вызывает calibCameras.push_back(camera)
245 Возвращает calibCameras
```

<a id="sym-485035"></a>

## loadCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 248 · prototype

```
std::vector loadCamerasJson(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-485036"></a>

## loadCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 249 · prototype

```
std::vector loadCamerasJson(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-485037"></a>

## loadCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 252 · function

```
std::vector<Camera * > loadCamerasXml(const std::string & path)
```

AST · строки 252–282

```
254 Объявляет — std::vector<TITAN_NAMESPACE::CameraModelOpenCV<T>> carbonCameras = TITAN_NAMESPACE::ReadOpenCvModelXml<T>(path);
255 Объявляет — std::vector<Camera*> calibCameras;
257 Перебор — for (auto carbonCamera : carbonCameras)
259   Объявляет — std::string cameraLabel = carbonCamera.GetLabel();
260   Объявляет — std::string modelLabel = carbonCamera.GetModel();
262   Объявляет — std::optional<Camera*> maybeCamera = Camera::create(cameraLabel.c_str());
263   Объявляет — Camera* camera = maybeCamera.value();
265   Объявляет — std::optional<CameraModel*> model = CameraModel::create(modelLabel.c_str(), carbonCamera.GetWidth(), carbonCamera.GetHeight());
268   Объявляет — CameraModel* calibModel = model.value();
269   Вызывает calibModel->setDistortionParams(carbonCamera.GetDistortionParams().template cast<real_t>())
270   Вызывает calibModel->setIntrinsicMatrix(carbonCamera.GetIntrinsics().template cast<real_t>())
272   Вызывает camera->setCameraModel(*calibModel)
274   Объявляет — Eigen::MatrixX<T> cam = carbonCamera.GetExtrinsics();
275   Объявляет — Eigen::MatrixX<real_t> cameraTransform = Eigen::MatrixX<real_t>::Identity(4, 4);
276   Записывает в cameraTransform.block<3, 4>(0, 0) значение cam.template cast<real_t>()
278   Вызывает camera->setWorldPosition(cameraTransform)
279   Вызывает calibCameras.push_back(camera)
281 Возвращает calibCameras
```

<a id="sym-485038"></a>

## loadCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 284 · prototype

```
std::vector loadCamerasXml(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-485039"></a>

## loadCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 285 · prototype

```
std::vector loadCamerasXml(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-485040"></a>

## writeCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 288 · function

```
void writeCamerasJson(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

AST · строки 288–322

```
290 Объявляет — std::vector<TITAN_NAMESPACE::CameraModelOpenCV<T>> carbonCameras;
292 Перебор — for (const auto& calibCamera : cameras)
294   Объявляет — Eigen::Matrix<T, 4, 4> transform44 = calibCamera->getWorldPosition().inverse().template cast<T>();
295   Если (setOriginInFirstCamera)
297     Записывает в transform44 значение transform44 * cameras[0]->getWorldPosition().template cast<T>()
299   Объявляет — Eigen::Matrix<T, 3, 4> transform = transform44.template block<3, 4>(0, 0);
301   Объявляет — const Eigen::Matrix3<T> K = calibCamera->getCameraModel()->getIntrinsicMatrix().template cast<T>();
302   Объявляет — const Eigen::Vector<T, 5> D = calibCamera->getCameraModel()->getDistortionParams().template cast<T>();
304   Объявляет — const int cameraWidth = static_cast<int>(calibCamera->getCameraModel()->getFrameWidth());
305   Объявляет — const int cameraHeight = static_cast<int>(calibCamera->getCameraModel()->getFrameHeight());
306   Объявляет — const std::string cameraLabel = calibCamera->getTag();
307   Объявляет — const std::string sensorLabel = calibCamera->getCameraModel()->getTag();
309   Объявляет — TITAN_NAMESPACE::CameraModelOpenCV<T> cameraToWrite;
311   Вызывает cameraToWrite.SetIntrinsics(K)
312   Вызывает cameraToWrite.SetExtrinsics(transform)
313   Вызывает cameraToWrite.SetHeight(cameraHeight)
314   Вызывает cameraToWrite.SetWidth(cameraWidth)
315   Вызывает cameraToWrite.SetLabel(cameraLabel)
316   Вызывает cameraToWrite.SetModel(sensorLabel)
317   Вызывает cameraToWrite.SetDistortionParams(D)
319   Вызывает carbonCameras.push_back(cameraToWrite)
321 Вызывает TITAN_NAMESPACE::WriteOpenCvModelJson<T>(path, carbonCameras)
```

<a id="sym-485041"></a>

## writeCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 324 · prototype

```
void writeCamerasJson(const std::string & path,const std::vector<Camera * > & camera,bool setOriginInFirstCameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485040)

<a id="sym-485042"></a>

## writeCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 325 · prototype

```
void writeCamerasJson(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485040)

<a id="sym-485043"></a>

## writeCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 328 · function

```
void writeCamerasXml(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

AST · строки 328–360

```
330 Объявляет — std::vector<TITAN_NAMESPACE::CameraModelOpenCV<T>> carbonCameras;
331 Перебор — for (const auto& calibCamera : cameras)
333   Объявляет — TITAN_NAMESPACE::CameraModelOpenCV<T> cameraToWrite;
335   Объявляет — Eigen::Matrix<T, 4, 4> transform44 = calibCamera->getWorldPosition().inverse().template cast<T>();
336   Если (setOriginInFirstCamera)
338     Записывает в transform44 значение transform44 * cameras[0]->getWorldPosition().template cast<T>()
340   Объявляет — Eigen::Matrix<T, 3, 4> transform = transform44.template block<3, 4>(0, 0);
341   Объявляет — const Eigen::Matrix3<T> K = calibCamera->getCameraModel()->getIntrinsicMatrix().template cast<T>();
342   Объявляет — const Eigen::VectorX<T> D = calibCamera->getCameraModel()->getDistortionParams().template cast<T>();
344   Объявляет — const int cameraWidth = static_cast<int>(calibCamera->getCameraModel()->getFrameWidth());
345   Объявляет — const int cameraHeight = static_cast<int>(calibCamera->getCameraModel()->getFrameHeight());
346   Объявляет — const std::string cameraLabel = calibCamera->getTag();
347   Объявляет — const std::string sensorLabel = calibCamera->getCameraModel()->getTag();
349   Вызывает cameraToWrite.SetIntrinsics(K)
350   Вызывает cameraToWrite.SetExtrinsics(transform)
351   Вызывает cameraToWrite.SetHeight(cameraHeight)
352   Вызывает cameraToWrite.SetWidth(cameraWidth)
353   Вызывает cameraToWrite.SetLabel(cameraLabel)
354   Вызывает cameraToWrite.SetModel(sensorLabel)
355   Вызывает cameraToWrite.SetDistortionParams(D)
357   Вызывает carbonCameras.push_back(cameraToWrite)
359 Вызывает TITAN_NAMESPACE::WriteOpenCvModelXml<T>(path, carbonCameras)
```

<a id="sym-485044"></a>

## writeCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 362 · prototype

```
void writeCamerasXml(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485043)

<a id="sym-485045"></a>

## writeCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/DHInputOutput.cpp, строка 363 · prototype

```
void writeCamerasXml(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485043)

<a id="sym-485046"></a>

## calibPrintLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Error.cpp, строка 12 · function

```
void calibPrintLastError(const char * message)
```

AST · строки 12–19

```
14 Если (message)
16   Операция — std::cout << message << ": "
18 Операция — std::cout << "Error code: " << lastError << ", Message: " << lastMessage << std::endl
```

<a id="sym-485047"></a>

## calibGetLastErrorMessage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Error.cpp, строка 21 · function

```
const char * calibGetLastErrorMessage()
```

Возвращает результат lastMessage.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает lastMessage.c_str()
```

<a id="sym-485048"></a>

## calibGetLastErrorCode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Error.cpp, строка 23 · function

```
CalibStatus calibGetLastErrorCode()
```

AST · строки 23–23

```
23 Возвращает lastError
```

<a id="sym-485049"></a>

## calibSetLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Error.cpp, строка 25 · function

```
void calibSetLastError(const std::string & errorMessage,CalibStatus error)
```

AST · строки 25–29

```
27 Записывает в lastMessage значение errorMessage
28 Записывает в lastError значение error
```

<a id="sym-485050"></a>

## calibSetLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ErrorInternal.h, строка 41 · prototype

```
void calibSetLastError(const std::string & errorMessage,CalibStatus error)
```

[Разбор связанной реализации](symbols-0486.md#sym-485049)

<a id="sym-485051"></a>

## ImageImpl::getModelTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 19 · function

```
const char * ImageImpl::getModelTag() const
```

AST · строки 19–22

```
21 Возвращает modelTag
```

<a id="sym-485052"></a>

## ImageImpl::getCameraTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 24 · function

```
const char * ImageImpl::getCameraTag() const
```

AST · строки 24–27

```
26 Возвращает camTag
```

<a id="sym-485053"></a>

## ImageImpl::getFrameId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 29 · function

```
size_t ImageImpl::getFrameId() const
```

AST · строки 29–32

```
31 Возвращает frameId
```

<a id="sym-485054"></a>

## ImageRaw::ImageRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 38 · function

```
ImageRaw::ImageRaw(const std::string & path,const char * camTag,const char * modelTag,size_t frameId)
```

AST · строки 38–46

```
40 Записывает в this->camTag значение camTag
41 Записывает в this->modelTag значение modelTag
42 Записывает в this->frameId значение frameId
43 Записывает в this->cTagPy значение camTag
44 Записывает в this->mTagPy значение modelTag
45 Записывает в this->image значение loadImage(path.c_str()).value()
```

<a id="sym-485055"></a>

## ImageRaw::getPixels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 48 · function

```
std::optional<Eigen::MatrixX<real_t>> ImageRaw::getPixels()
```

AST · строки 48–52

```
50 Вызывает CARBON_ASSERT(image.size() != 0, "Image container is empty.")
51 Возвращает image
```

<a id="sym-485056"></a>

## ImageProxy::ImageProxy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 59 · function

```
ImageProxy::ImageProxy(const std::string & path,const char * camTag,const char * modelTag,size_t frameId)
```

AST · строки 59–67

```
61 Записывает в this->camTag значение camTag
62 Записывает в this->modelTag значение modelTag
63 Записывает в this->frameId значение frameId
64 Записывает в this->cTagPy значение camTag
65 Записывает в this->mTagPy значение modelTag
66 Записывает в this->path значение path.c_str()
```

<a id="sym-485057"></a>

## ImageProxy::getPixels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 69 · function

```
std::optional<Eigen::MatrixX<real_t>> ImageProxy::getPixels()
```

AST · строки 69–73

```
71 Объявляет — std::optional<Eigen::MatrixX<real_t>> maybeImage = loadImage(this->path.c_str());
72 Возвращает maybeImage
```

<a id="sym-485058"></a>

## Image::loadRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 76 · function

```
std::optional<Image * > Image::loadRaw(const char * path,const char * modelTag,const char * camTag,size_t frameId)
```

AST · строки 76–78

```
77 Возвращает new ImageRaw(path, camTag, modelTag, frameId)
```

<a id="sym-485059"></a>

## Image::loadProxy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 80 · function

```
std::optional<Image * > Image::loadProxy(const char * path,const char * modelTag,const char * camTag,size_t frameId)
```

AST · строки 80–82

```
81 Возвращает new ImageProxy(path, camTag, modelTag, frameId)
```

<a id="sym-485060"></a>

## Image::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Image.cpp, строка 84 · function

```
void Image::destructor::operator ()(Image * image)
```

Границы Ctags · строки 84–84

```
84 Операция — delete image
```

<a id="sym-485061"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 13 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 13–17

```
16 Возвращает (l->getPatternShape()[0] * l->getPatternShape()[1] > r->getPatternShape()[0] * r->getPatternShape()[1])
```

<a id="sym-485062"></a>

## ObjectPlaneImpl::ObjectPlaneImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 28 · function

```
ObjectPlaneImpl::ObjectPlaneImpl(size_t pWidth,size_t pHeight,real_t sqSize,Eigen::Matrix4<real_t> transform=Eigen::Matrix4<real_t>::Identity ())
```

AST · строки 28–38

```
30 Вызывает assert(pWidth > 0 && pHeight > 0 && sqSize > 0)
31 Записывает в this->patternShape[0] значение static_cast<int>(pWidth)
32 Записывает в this->patternShape[1] значение static_cast<int>(pHeight)
33 Записывает в this->squareSize значение sqSize
34 Вызывает this->transforms.resize(1)
35 Записывает в this->transforms[0] значение transform
36 Записывает в this->projectionsFlag значение false
37 Записывает в patternPoints значение generate3dPatternPoints(pWidth, pHeight, sqSize)
```

<a id="sym-485063"></a>

## ObjectPlaneImpl::ObjectPlaneImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 40 · prototype

```
ObjectPlaneImpl::ObjectPlaneImpl(const ObjectPlaneImpl &)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485064"></a>

## ObjectPlaneImpl::ObjectPlaneImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 41 · prototype

```
ObjectPlaneImpl::ObjectPlaneImpl(ObjectPlaneImpl &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485065"></a>

## ObjectPlaneImpl::~ObjectPlaneImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 43 · prototype

```
ObjectPlaneImpl::~ObjectPlaneImpl()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485066"></a>

## ObjectPlaneImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 45 · prototype

```
ObjectPlaneImpl & ObjectPlaneImpl::operator =(const ObjectPlaneImpl &)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485067"></a>

## ObjectPlaneImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 46 · prototype

```
ObjectPlaneImpl & ObjectPlaneImpl::operator =(ObjectPlaneImpl &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485068"></a>

## ObjectPlaneImpl::getTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 48 · function

```
const Eigen::Matrix4<real_t> & ObjectPlaneImpl::getTransform(size_t atFrame) const
```

Возвращает результат индексирования transforms значением atFrame. Проверка допустимости индекса внутри оператора [] зависит от типа transforms.

Границы Ctags · строки 48–51

```
50 Возвращает transforms[atFrame]
```

<a id="sym-485069"></a>

## ObjectPlaneImpl::hasProjections

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 53 · function

```
bool ObjectPlaneImpl::hasProjections() const
```

AST · строки 53–56

```
55 Возвращает projectionsFlag
```

<a id="sym-485070"></a>

## ObjectPlaneImpl::setProjectionFlag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 58 · function

```
void ObjectPlaneImpl::setProjectionFlag(bool flag)
```

Выполняет присваивание this->projectionsFlag из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в this->projectionsFlag значение flag
```

<a id="sym-485071"></a>

## ObjectPlaneImpl::getPatternShape

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 63 · function

```
Eigen::Vector2i ObjectPlaneImpl::getPatternShape() const
```

AST · строки 63–66

```
65 Возвращает patternShape
```

<a id="sym-485072"></a>

## ObjectPlaneImpl::setNumberOfFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 68 · function

```
void ObjectPlaneImpl::setNumberOfFrames(size_t numberOfFrames)
```

Передаёт управление this->transforms.resize с аргументами numberOfFrames. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает this->transforms.resize(numberOfFrames)
```

<a id="sym-485073"></a>

## ObjectPlaneImpl::setTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 73 · function

```
void ObjectPlaneImpl::setTransform(const Eigen::Matrix4<real_t> & transform,size_t atFrame)
```

AST · строки 73–77

```
75 Вызывает CARBON_ASSERT(atFrame < transforms.size(), "Given frame number exceeds defined number of frames.")
76 Записывает в this->transforms[atFrame] значение transform
```

<a id="sym-485074"></a>

## ObjectPlaneImpl::getLocalPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 79 · function

```
const Eigen::MatrixX<real_t> & ObjectPlaneImpl::getLocalPoints() const
```

Границы Ctags · строки 79–82

```
81 Возвращает patternPoints
```

<a id="sym-485075"></a>

## ObjectPlaneImpl::getSquareSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 84 · function

```
real_t ObjectPlaneImpl::getSquareSize() const
```

AST · строки 84–87

```
86 Возвращает squareSize
```

<a id="sym-485076"></a>

## ObjectPlaneImpl::getGlobalPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 89 · function

```
Eigen::MatrixX<real_t> ObjectPlaneImpl::getGlobalPoints(size_t atFrame) const
```

AST · строки 89–102

```
91 Объявляет — Eigen::MatrixX<real_t> transformedPoints = Eigen::MatrixX<real_t>::Zero(patternPoints.rows(), patternPoints.cols());
92 Объявляет — Eigen::Vector4<real_t> point;
94 Цикл — for (int i = 0; i < patternPoints.rows(); i++)
96   Вызывает pointFromRow3dHomogenious(patternPoints, i, point)
97   Объявляет — Eigen::Vector4<real_t> point_t = transforms[atFrame] * point;
98   Вызывает rowFromPoint3d(transformedPoints, i, point_t)
101 Возвращает transformedPoints
```

<a id="sym-485077"></a>

## ObjectPlane::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 105 · function

```
std::optional<ObjectPlane * > ObjectPlane::create(size_t pWidth,size_t pHeight,real_t squareSize)
```

AST · строки 105–109

```
107 Вызывает CARBON_ASSERT(pWidth >= 2 && pHeight >= 2 && squareSize >= 0., "Pattern shape parameters are invalid.")
108 Возвращает new ObjectPlaneImpl(pWidth, pHeight, squareSize)
```

<a id="sym-485078"></a>

## ObjectPlane::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 111 · function

```
void ObjectPlane::destructor::operator ()(ObjectPlane * objectPlane)
```

Границы Ctags · строки 111–111

```
111 Операция — delete objectPlane
```

<a id="sym-485079"></a>

## ObjectImpl::ObjectImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 118 · function

```
ObjectImpl::ObjectImpl(const Eigen::Matrix4<real_t> & transform=Eigen::Matrix4<real_t>::Identity ())
```

Выполняет присваивание this->transform из transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в this->transform значение transform
```

<a id="sym-485080"></a>

## ObjectImpl::ObjectImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 123 · prototype

```
ObjectImpl::ObjectImpl(const ObjectImpl &)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485081"></a>

## ObjectImpl::ObjectImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 124 · prototype

```
ObjectImpl::ObjectImpl(ObjectImpl &&)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485082"></a>

## ObjectImpl::~ObjectImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 126 · prototype

```
ObjectImpl::~ObjectImpl()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485083"></a>

## ObjectImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 128 · prototype

```
ObjectImpl & ObjectImpl::operator =(const ObjectImpl &)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485084"></a>

## ObjectImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 129 · prototype

```
ObjectImpl & ObjectImpl::operator =(ObjectImpl &&)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485085"></a>

## ObjectImpl::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 131 · function

```
void ObjectImpl::addObjectPlane(ObjectPlane * plane)
```

Передаёт управление this->planes.push_back с аргументами plane. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает this->planes.push_back(plane)
```

<a id="sym-485086"></a>

## ObjectImpl::sortPlanes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 136 · function

```
void ObjectImpl::sortPlanes()
```

AST · строки 136–139

```
138 Вызывает std::sort(planes.begin(), planes.end(), patternSortFunc)
```

<a id="sym-485087"></a>

## ObjectImpl::getObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 141 · function

```
ObjectPlane * ObjectImpl::getObjectPlane(size_t planeId) const
```

Возвращает результат planes.at с аргументами planeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает planes.at(planeId)
```

<a id="sym-485088"></a>

## ObjectImpl::getPlaneCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 146 · function

```
size_t ObjectImpl::getPlaneCount() const
```

Возвращает результат planes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает planes.size()
```

<a id="sym-485089"></a>

## Object::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 152 · function

```
Object * Object::create(const Eigen::Matrix4<real_t> & transform)
```

AST · строки 152–152

```
152 Возвращает new ObjectImpl(transform)
```

<a id="sym-485090"></a>

## Object::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 154 · function

```
void Object::destructor::operator ()(Object * object)
```

Границы Ctags · строки 154–154

```
154 Операция — delete object
```

<a id="sym-485091"></a>

## ObjectPlaneProjImpl::ObjectPlaneProjImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 163 · function

```
ObjectPlaneProjImpl::ObjectPlaneProjImpl(ObjectPlane * plane,const Eigen::MatrixX<real_t> & points,Image * image)
```

AST · строки 163–168

```
165 Записывает в this->plane значение plane
166 Записывает в this->points значение points
167 Записывает в this->image значение image
```

<a id="sym-485092"></a>

## ObjectPlaneProjImpl::ObjectPlaneProjImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 170 · prototype

```
ObjectPlaneProjImpl::ObjectPlaneProjImpl(const ObjectPlaneProjImpl &)
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485093"></a>

## ObjectPlaneProjImpl::ObjectPlaneProjImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 171 · prototype

```
ObjectPlaneProjImpl::ObjectPlaneProjImpl(ObjectPlaneProjImpl &&)
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485094"></a>

## ObjectPlaneProjImpl::~ObjectPlaneProjImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 173 · prototype

```
ObjectPlaneProjImpl::~ObjectPlaneProjImpl()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485095"></a>

## ObjectPlaneProjImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 175 · prototype

```
ObjectPlaneProjImpl & ObjectPlaneProjImpl::operator =(const ObjectPlaneProjImpl &)
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485096"></a>

## ObjectPlaneProjImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 176 · prototype

```
ObjectPlaneProjImpl & ObjectPlaneProjImpl::operator =(ObjectPlaneProjImpl &&)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485097"></a>

## ObjectPlaneProjImpl::getObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 178 · function

```
ObjectPlane * ObjectPlaneProjImpl::getObjectPlane() const
```

AST · строки 178–181

```
180 Возвращает plane
```

<a id="sym-485098"></a>

## ObjectPlaneProjImpl::setImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 183 · function

```
void ObjectPlaneProjImpl::setImage(Image * curImage)
```

Выполняет присваивание this->image из curImage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в this->image значение curImage
```

<a id="sym-485099"></a>

## ObjectPlaneProjImpl::getImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 188 · function

```
Image * ObjectPlaneProjImpl::getImage() const
```

AST · строки 188–191

```
190 Возвращает this->image
```

<a id="sym-485100"></a>

## ObjectPlaneProjImpl::getTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 193 · function

```
const Eigen::Matrix4<real_t> ObjectPlaneProjImpl::getTransform() const
```

AST · строки 193–196

```
195 Возвращает this->transform
```

<a id="sym-485101"></a>

## ObjectPlaneProjImpl::setTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 198 · function

```
void ObjectPlaneProjImpl::setTransform(const Eigen::Matrix4<real_t> & curTransform)
```

Выполняет присваивание this->transform из curTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в this->transform значение curTransform
```

<a id="sym-485102"></a>

## ObjectPlaneProjImpl::setProjectionPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 203 · function

```
void ObjectPlaneProjImpl::setProjectionPoints(const Eigen::MatrixX<real_t> & curPoints)
```

AST · строки 203–207

```
205 Вызывает CARBON_ASSERT(curPoints.size() != 0, "Matrix is empty")
206 Записывает в this->points значение curPoints
```

<a id="sym-485103"></a>

## ObjectPlaneProjImpl::getProjectionPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 209 · function

```
const Eigen::MatrixX<real_t> & ObjectPlaneProjImpl::getProjectionPoints() const
```

Границы Ctags · строки 209–212

```
211 Возвращает points
```

<a id="sym-485104"></a>

## ObjectPlaneProjection::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 215 · function

```
ObjectPlaneProjection * ObjectPlaneProjection::create(ObjectPlane * plane,Image * image,const Eigen::MatrixX<real_t> & points)
```

AST · строки 215–219

```
217 Вызывает CARBON_ASSERT(plane->getLocalPoints().size() != 0, "Input arguments are not valid.")
218 Возвращает new ObjectPlaneProjImpl(plane, points, image)
```

<a id="sym-485105"></a>

## ObjectPlaneProjection::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Object.cpp, строка 221 · function

```
void ObjectPlaneProjection::destructor::operator ()(ObjectPlaneProjection * objectPlaneProj)
```

Границы Ctags · строки 221–221

```
221 Операция — delete objectPlaneProj
```

<a id="sym-485106"></a>

## ObjectDetectorSingle::ObjectDetectorSingle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 27 · function

```
ObjectDetectorSingle::ObjectDetectorSingle(Image * image,Object * object,PatternDetect type)
```

AST · строки 27–32

```
29 Записывает в this->image значение image
30 Записывает в this->object значение object
31 Записывает в this->type значение type
```

<a id="sym-485107"></a>

## ObjectDetectorSingle::tryDetect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 34 · function

```
std::optional<std::vector<ObjectPlaneProjection * >> ObjectDetectorSingle::tryDetect()
```

AST · строки 34–72

```
36 Объявляет — std::vector<ObjectPlaneProjection*> projections;
37 Вызывает object->sortPlanes()
38 Объявляет — const size_t obj_planes_count = object->getPlaneCount();
39 Объявляет — std::optional<Eigen::MatrixX<real_t>> img = image->getPixels();
40 Вызывает CARBON_ASSERT(img.has_value(), "Image container is empty.")
42 Объявляет — std::vector<size_t> p_w, p_h;
43 Объявляет — std::vector<real_t> sq_size;
46 Цикл — for (size_t i = 0; i < obj_planes_count; i++)
48   Вызывает p_w.push_back(object->getObjectPlane(i)->getPatternShape()[0])
49   Вызывает p_h.push_back(object->getObjectPlane(i)->getPatternShape()[1])
50   Вызывает sq_size.push_back(object->getObjectPlane(i)->getSquareSize())
52 Объявляет — std::vector<Eigen::MatrixX<real_t>> detectedPatterns = detectMultiplePatterns(img.value(), p_w, p_h, sq_size, type);
53 Цикл — for (size_t i = 0; i < obj_planes_count; i++)
55   Цикл — for (size_t j = 0; j < detectedPatterns.size(); j++)
57     Вызывает CARBON_ASSERT(object->getObjectPlane(i) && object->getObjectPlane(i)->isInternalType(), "Invalid conversion between ObjectPlane* and ObjectPlaneInternal*.")
58     Объявляет — auto objectPlane = static_cast<ObjectPlaneInternal*>(object->getObjectPlane(i));
59     Если (detectedPatterns[j].rows() == objectPlane->getPatternShape()[0] * object->getObjectPlane(i)->getPatternShape()[1])
62       Вызывает objectPlane->setProjectionFlag(true)
63       Объявляет — ObjectPlaneProjection* obj_plane = ObjectPlaneProjection::create(object->getObjectPlane(i), image, detectedPatterns[j]);
67       Вызывает projections.push_back(obj_plane)
71 Возвращает projections
```

<a id="sym-485108"></a>

## ObjectDetectorMulti::ObjectDetectorMulti

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 82 · function

```
ObjectDetectorMulti::ObjectDetectorMulti(const std::vector<Image * > & images,Object * object,PatternDetect type)
```

AST · строки 82–87

```
84 Записывает в this->images значение images
85 Записывает в this->object значение object
86 Записывает в this->type значение type
```

<a id="sym-485109"></a>

## ObjectDetectorMulti::tryDetect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 89 · function

```
std::optional<std::vector<ObjectPlaneProjection * >> ObjectDetectorMulti::tryDetect()
```

AST · строки 89–131

```
91 Объявляет — std::vector<ObjectPlaneProjection*> projections;
92 Объявляет — std::string errorMsg;
94 Объявляет — std::atomic<bool> terminate = false;
95 Объявляет — std::mutex projectionsMutex;
96 Объявляет — int numImages = static_cast<int>(images.size());
98 Вызывает threadPool->AddTaskRangeAndWait(numImages, [this, &projections, &terminate, &projectionsMutex](int start, int end) { for (int i = start; i < end; i++) { ObjectDetectorSingle oDetect(images[i], object, type); std::optional<std::vector<ObjectPlaneProjection*>> maybeImgProjections = oDetect.tryDetect(); std::vector<ObjectPlaneProjection*> imgProjections; if (maybeImgProjections.has_value()) { imgProjections = maybeImgProjections.value(); } else { // object detection failed, return empty projections terminate = true; } if (!terminate) { std::scoped_lock lock(projectionsMutex); for (size_t j = 0; j < imgProjections.size(); j++) { projections.push_back(imgProjections[j]); } } } })
125 Если (terminate)
127   Вызывает projections.clear()
130 Возвращает projections
```

<a id="sym-485110"></a>

## ObjectDetectorMulti::tryDetect::__anon11266cd40102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 98 · function

```
ObjectDetectorMulti::tryDetect::__anon11266cd40102(int start, int end)
```

Лямбда AST · строки 98–123

```
98 Захват лямбды — [this, &projections, &terminate, &projectionsMutex]
99 Цикл — for (int i = start; i < end; i++)
101   Объявляет — ObjectDetectorSingle oDetect(images[i], object, type);
102   Объявляет — std::optional<std::vector<ObjectPlaneProjection*>> maybeImgProjections = oDetect.tryDetect();
103   Объявляет — std::vector<ObjectPlaneProjection*> imgProjections;
104   Если (maybeImgProjections.has_value())
106     Записывает в imgProjections значение maybeImgProjections.value()
108   Иначе
111     Записывает в terminate значение true
114   Если (!terminate)
116     Объявляет — std::scoped_lock lock(projectionsMutex);
117     Цикл — for (size_t j = 0; j < imgProjections.size(); j++)
119       Вызывает projections.push_back(imgProjections[j])
```

<a id="sym-485111"></a>

## ObjectDetector::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 135 · function

```
ObjectDetector * ObjectDetector::create(Image * image,Object * object,PatternDetect type)
```

AST · строки 135–139

```
137 Вызывает CARBON_ASSERT(image->getPixels().has_value() && (object->getPlaneCount() >= 1), "Input arguments are not valid.")
138 Возвращает new ObjectDetectorSingle(image, object, type)
```

<a id="sym-485112"></a>

## ObjectDetector::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 141 · function

```
ObjectDetector * ObjectDetector::create(const std::vector<Image * > & images,Object * object,PatternDetect type)
```

AST · строки 141–145

```
143 Вызывает CARBON_ASSERT((images.size() >= 1) && (object->getPlaneCount() >= 1), "Input arguments are not valid.")
144 Возвращает new ObjectDetectorMulti(images, object, type)
```

<a id="sym-485113"></a>

## ObjectDetector::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectDetector.cpp, строка 147 · function

```
void ObjectDetector::destructor::operator ()(ObjectDetector * detector)
```

Границы Ctags · строки 147–147

```
147 Операция — delete detector
```

<a id="sym-485114"></a>

## ObjectPlaneInternal::setProjectionFlag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectImpl.h, строка 12 · prototype

```
void ObjectPlaneInternal::setProjectionFlag(bool)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-485115"></a>

## ObjectPlaneInternal::isInternalType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/ObjectImpl.h, строка 14 · function

```
bool ObjectPlaneInternal::isInternalType() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-485116"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 17 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 17–58

```
29 Объявляет — Eigen::Vector3<real_t> p1h, p2h, ray1, ray2;
31 Записывает в p1h значение Eigen::Vector3<real_t>(p2d1(0), p2d1(1), 1.0)
32 Записывает в p2h значение Eigen::Vector3<real_t>(p2d2(0), p2d2(1), 1.0)
34 Записывает в ray1 значение K1.inverse() * p1h
35 Записывает в ray2 значение K2.inverse() * p2h
38 Объявляет — Eigen::Matrix<real_t, 4, 3> A;
39 Операция — A << (ray1(0, 0) * T1(2, 0) - T1(0, 0)) / w1, (ray1(0, 0) * T1(2, 1) - T1(0, 1)) / w1, (ray1(0, 0) * T1(2, 2) - T1(0, 2)) / w1, (ray1(1, 0) * T1(2, 0) - T1(1, 0)) / w1, (ray1(1, 0) * T1(2, 1) - T1(1, 1)) / w1, (ray1(1, 0) * T1(2, 2) - T1(1, 2)) / w1, (ray2(0, 0) * T2(2, 0) - T2(0, 0)) / w2, (ray2(0, 0) * T2(2, 1) - T2(0, 1)) / w2, (ray2(0, 0) * T2(2, 2) - T2(0, 2)) / w2, (ray2(1, 0) * T2(2, 0) - T2(1, 0)) / w2, (ray2(1, 0) * T2(2, 1) - T2(1, 1)) / w2, (ray2(1, 0) * T2(2, 2) - T2(1, 2)) / w2
48 Объявляет — Eigen::Vector4<real_t> b;
49 Операция — b << -(ray1(0, 0) * T1(2, 3) - T1(0, 3)) / w1, -(ray1(1, 0) * T1(2, 3) - T1(1, 3)) / w1, -(ray2(0, 0) * T2(2, 3) - T2(0, 3)) / w2, -(ray2(1, 0) * T2(2, 3) - T2(1, 3)) / w2
53 Объявляет — Eigen::Vector3<real_t> X;
55 Записывает в X значение (A.transpose() * A).ldlt().solve(A.transpose() * b)
57 Возвращает X
```

<a id="sym-485117"></a>

## splitRotationAndTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 61 · function

```
void splitRotationAndTranslation(const Eigen::Matrix4<real_t> & transformation,Eigen::Matrix3<real_t> & rotation,Eigen::Vector3<real_t> & translation)
```

AST · строки 61–74

```
63 Записывает в translation(0, 0) значение transformation(0, 3)
64 Записывает в translation(1, 0) значение transformation(1, 3)
65 Записывает в translation(2, 0) значение transformation(2, 3)
67 Цикл — for (int j = 0; j < rotation.rows(); j++)
69   Цикл — for (int i = 0; i < rotation.cols(); i++)
71     Записывает в rotation(j, i) значение transformation(j, i)
```

<a id="sym-485118"></a>

## inverseGeometricTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 76 · function

```
void inverseGeometricTransform(Eigen::Matrix4<real_t> & transformation)
```

AST · строки 76–85

```
78 Объявляет — Eigen::Matrix3<real_t> R, Ri;
79 Объявляет — Eigen::Vector3<real_t> t, ti;
80 Вызывает splitRotationAndTranslation(transformation, R, t)
81 Записывает в Ri значение R.transpose()
82 Записывает в ti значение (-1.0 * Ri) * t
83 Объявляет — Eigen::MatrixX<real_t> maybeTransform = makeTransformationMatrix(Ri, ti);
84 Записывает в transformation значение maybeTransform
```

<a id="sym-485119"></a>

## pointFromRow3dHomogenious

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 87 · function

```
bool pointFromRow3dHomogenious(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector4<real_t> & point)
```

AST · строки 87–101

```
89 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
90 Если (rowCount < row)
92   Операция — std::cout << "Input point container dimension is less than input row position." << std::endl
93   Возвращает false
96 Записывает в point(0, 0) значение matrix(row, 0)
97 Записывает в point(1, 0) значение matrix(row, 1)
98 Записывает в point(2, 0) значение matrix(row, 2)
99 Записывает в point(3, 0) значение 1.
100 Возвращает true
```

<a id="sym-485120"></a>

## pointFromRow3d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 103 · function

```
void pointFromRow3d(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector3<real_t> & point)
```

AST · строки 103–111

```
105 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
106 Вызывает CARBON_ASSERT(rowCount >= row, "Input point container dimension is less than input row position.")
108 Записывает в point(0, 0) значение matrix(row, 0)
109 Записывает в point(1, 0) значение matrix(row, 1)
110 Записывает в point(2, 0) значение matrix(row, 2)
```

<a id="sym-485121"></a>

## rowFromPoint3d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 113 · function

```
void rowFromPoint3d(Eigen::MatrixX<real_t> & matrix,size_t row,const Eigen::VectorX<real_t> & point)
```

AST · строки 113–124

```
115 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
116 Объявляет — size_t colCount = static_cast<size_t>(matrix.cols());
118 Вызывает CARBON_ASSERT(rowCount >= row && colCount == 3, "Matrix shape is not compatible.")
119 Вызывает CARBON_ASSERT(point.rows() <= 4 && point.cols() == 1, "Point coordinate count is not compatible.")
121 Записывает в matrix(row, 0) значение point(0)
122 Записывает в matrix(row, 1) значение point(1)
123 Записывает в matrix(row, 2) значение point(2)
```

<a id="sym-485122"></a>

## pointFromRow2dHomogenious

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 126 · function

```
void pointFromRow2dHomogenious(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector3<real_t> & point)
```

AST · строки 126–134

```
128 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
129 Вызывает CARBON_ASSERT(rowCount >= row, "Input point container dimension is less than input row position.")
131 Записывает в point(0, 0) значение matrix(row, 0)
132 Записывает в point(1, 0) значение matrix(row, 1)
133 Записывает в point(2, 0) значение 1.
```

<a id="sym-485123"></a>

## pointFromRow2d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 136 · function

```
void pointFromRow2d(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector2<real_t> & point)
```

AST · строки 136–142

```
138 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
139 Вызывает CARBON_ASSERT(rowCount >= row, "Input point container dimension is less than input row position.")
140 Записывает в point(0, 0) значение matrix(row, 0)
141 Записывает в point(1, 0) значение matrix(row, 1)
```

<a id="sym-485124"></a>

## rowFromPoint2d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 144 · function

```
void rowFromPoint2d(Eigen::MatrixX<real_t> & matrix,size_t row,const Eigen::VectorX<real_t> & point)
```

AST · строки 144–151

```
146 Объявляет — size_t rowCount = static_cast<size_t>(matrix.rows());
147 Вызывает CARBON_ASSERT((rowCount >= row) && (matrix.cols() == 2), "Matrix shape is not compatible.")
149 Записывает в matrix(row, 0) значение point(0, 0)
150 Записывает в matrix(row, 1) значение point(1, 0)
```

<a id="sym-485125"></a>

## makeTransformationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 153 · function

```
Eigen::Matrix4<real_t> makeTransformationMatrix(const Eigen::Matrix3<real_t> & rotation,const Eigen::Vector3<real_t> & translation)
```

AST · строки 153–174

```
155 Объявляет — Eigen::MatrixX<real_t> transform = Eigen::MatrixX<real_t>(4, 4);
157 Цикл — for (int j = 0; j < rotation.rows(); j++)
159   Цикл — for (int i = 0; i < rotation.cols(); i++)
161     Записывает в transform(j, i) значение rotation(j, i)
164 Записывает в transform(0, 3) значение translation(0, 0)
165 Записывает в transform(1, 3) значение translation(1, 0)
166 Записывает в transform(2, 3) значение translation(2, 0)
168 Записывает в transform(3, 0) значение 0.
169 Записывает в transform(3, 1) значение 0.
170 Записывает в transform(3, 2) значение 0.
171 Записывает в transform(3, 3) значение 1.
173 Возвращает transform
```

<a id="sym-485126"></a>

## SIGN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 176 · function

```
real_t SIGN(real_t x)
```

AST · строки 176–176

```
176 Возвращает (x >= 0.0f) ? +1.0f : -1.0f
```

<a id="sym-485127"></a>

## rotationMatrixToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 178 · function

```
Eigen::Vector4<real_t> rotationMatrixToQuaternion(const Eigen::Matrix3<real_t> & r)
```

AST · строки 178–256

```
180 Объявляет — real_t r11 = r(0, 0);
181 Объявляет — real_t r12 = r(0, 1);
182 Объявляет — real_t r13 = r(0, 2);
183 Объявляет — real_t r21 = r(1, 0);
184 Объявляет — real_t r22 = r(1, 1);
185 Объявляет — real_t r23 = r(1, 2);
186 Объявляет — real_t r31 = r(2, 0);
187 Объявляет — real_t r32 = r(2, 1);
188 Объявляет — real_t r33 = r(2, 2);
190 Объявляет — real_t q0, q1, q2, q3;
192 Записывает в q0 значение (r11 + r22 + r33 + 1.0f) / 4.0f
193 Записывает в q1 значение (r11 - r22 - r33 + 1.0f) / 4.0f
194 Записывает в q2 значение (-r11 + r22 - r33 + 1.0f) / 4.0f
195 Записывает в q3 значение (-r11 - r22 + r33 + 1.0f) / 4.0f
196 Если (q0 < 0.0f)
198   Записывает в q0 значение 0.0f
200 Если (q1 < 0.0f)
202   Записывает в q1 значение 0.0f
204 Если (q2 < 0.0f)
206   Записывает в q2 значение 0.0f
208 Если (q3 < 0.0f)
210   Записывает в q3 значение 0.0f
212 Записывает в q0 значение sqrt(q0)
213 Записывает в q1 значение sqrt(q1)
214 Записывает в q2 значение sqrt(q2)
215 Записывает в q3 значение sqrt(q3)
216 Если ((q0 >= q1) && (q0 >= q2) && (q0 >= q3))
218   Обновляет q0 операцией *= с +1.0f
219   Обновляет q1 операцией *= с SIGN(r32 - r23)
220   Обновляет q2 операцией *= с SIGN(r13 - r31)
221   Обновляет q3 операцией *= с SIGN(r21 - r12)
223 Иначе
223   Если ((q1 >= q0) && (q1 >= q2) && (q1 >= q3))
225     Обновляет q0 операцией *= с SIGN(r32 - r23)
226     Обновляет q1 операцией *= с +1.0f
227     Обновляет q2 операцией *= с SIGN(r21 + r12)
228     Обновляет q3 операцией *= с SIGN(r13 + r31)
230   Иначе
230     Если ((q2 >= q0) && (q2 >= q1) && (q2 >= q3))
232       Обновляет q0 операцией *= с SIGN(r13 - r31)
233       Обновляет q1 операцией *= с SIGN(r21 + r12)
234       Обновляет q2 операцией *= с +1.0f
235       Обновляет q3 операцией *= с SIGN(r32 + r23)
237     Иначе
237       Если ((q3 >= q0) && (q3 >= q1) && (q3 >= q2))
239         Обновляет q0 операцией *= с SIGN(r21 - r12)
240         Обновляет q1 операцией *= с SIGN(r31 + r13)
241         Обновляет q2 операцией *= с SIGN(r32 + r23)
242         Обновляет q3 операцией *= с +1.0f
244       Иначе
246         Операция — std::cout << "Error in quaternion calculation." << std::endl
248 Объявляет — real_t r_ = sqrt(q0 * q0 + q1 * q1 + q2 * q2 + q3 * q3);
249 Обновляет q0 операцией /= с r_
250 Обновляет q1 операцией /= с r_
251 Обновляет q2 операцией /= с r_
252 Обновляет q3 операцией /= с r_
254 Объявляет — Eigen::Vector4<real_t> quat = { q0, q1, q2, q3 };
255 Возвращает quat
```

<a id="sym-485128"></a>

## quaternionToNormQuat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 258 · function

```
Eigen::Vector3<real_t> quaternionToNormQuat(const Eigen::Vector4<real_t> & quat)
```

AST · строки 258–271

```
260 Объявляет — Eigen::Vector3<real_t> normQuat;
261 Объявляет — double mag, sg;
262 Записывает в mag значение sqrt(quat[0] * quat[0] + quat[1] * quat[1] + quat[2] * quat[2] + quat[3] * quat[3])
264 Записывает в sg значение (quat[0] >= 0.0) ? 1.0 : -1.0
265 Записывает в mag значение sg / mag
266 Записывает в normQuat[0] значение quat[1] * mag
267 Записывает в normQuat[1] значение quat[2] * mag
268 Записывает в normQuat[2] значение quat[3] * mag
270 Возвращает normQuat
```

<a id="sym-485129"></a>

## normQuatToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 273 · function

```
Eigen::Vector4<real_t> normQuatToQuaternion(const Eigen::Vector3<real_t> & normQuat)
```

AST · строки 273–285

```
275 Объявляет — Eigen::Vector4<real_t> quat;
277 Записывает в quat[1] значение normQuat[0]
278 Записывает в quat[2] значение normQuat[1]
279 Записывает в quat[3] значение normQuat[2]
280 Записывает в quat[0] значение sqrt(1.0 - quat[1] * quat[1] - quat[2] * quat[2] - quat[3] * quat[3])
284 Возвращает quat
```

<a id="sym-485130"></a>

## quaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 287 · function

```
Eigen::Matrix3<real_t> quaternionToRotationMatrix(const Eigen::Vector4<real_t> & quat)
```

AST · строки 287–309

```
289 Объявляет — Eigen::Matrix3<real_t> rotation;
291 Объявляет — double a = quat[0];
292 Объявляет — double b = quat[1];
293 Объявляет — double c = quat[2];
294 Объявляет — double d = quat[3];
296 Записывает в rotation(0, 0) значение a * a + b * b - c * c - d * d
297 Записывает в rotation(0, 1) значение 2 * (b * c - a * d)
298 Записывает в rotation(0, 2) значение 2 * (b * d + a * c)
300 Записывает в rotation(1, 0) значение 2 * (b * c + a * d)
301 Записывает в rotation(1, 1) значение a * a - b * b + c * c - d * d
302 Записывает в rotation(1, 2) значение 2 * (c * d - a * b)
304 Записывает в rotation(2, 0) значение 2 * (b * d - a * c)
305 Записывает в rotation(2, 1) значение 2 * (c * d + a * b)
306 Записывает в rotation(2, 2) значение a * a - b * b - c * c + d * d
308 Возвращает rotation
```

<a id="sym-485131"></a>

## averageTransformationMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 311 · function

```
Eigen::Matrix4<real_t> averageTransformationMatrices(const std::vector<Eigen::Matrix4<real_t>> & transformations)
```

AST · строки 311–329

```
313 Объявляет — Eigen::Vector3<real_t> t, t_sum;
314 Объявляет — Eigen::Matrix3<real_t> r, r_sum;
316 Объявляет — size_t transform_num = transformations.size();
318 Цикл — for (size_t i = 0; i < transform_num; i++)
320   Вызывает splitRotationAndTranslation(transformations[i], r, t)
321   Обновляет r_sum операцией += с r
322   Обновляет t_sum операцией += с t
325 Записывает в t значение t_sum / (real_t)transform_num
326 Записывает в r значение r_sum / (real_t)transform_num
328 Возвращает makeTransformationMatrix(r, t)
```

<a id="sym-485132"></a>

## vectorToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 331 · function

```
Eigen::Vector4<real_t> vectorToQuaternion(const Eigen::Vector3<real_t> & vec)
```

AST · строки 331–340

```
333 Объявляет — Eigen::Vector4<real_t> q;
334 Записывает в q[1] значение vec[0]
335 Записывает в q[2] значение vec[1]
336 Записывает в q[3] значение vec[2]
337 Записывает в q[0] значение sqrt(1.0 - q[1] * q[1] - q[2] * q[2] - q[3] * q[3])
339 Возвращает q
```

<a id="sym-485133"></a>

## quaternionMultFast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 342 · function

```
Eigen::Vector4<real_t> quaternionMultFast(const Eigen::Vector4<real_t> & q1,const Eigen::Vector4<real_t> & q2)
```

AST · строки 342–363

```
344 Объявляет — real_t t1, t2, t3, t4, t5, t6, t7, t8, t9;
345 Объявляет — Eigen::Vector4<real_t> qm;
347 Записывает в t1 значение (q1[0] + q1[1]) * (q2[0] + q2[1])
348 Записывает в t2 значение (q1[3] - q1[2]) * (q2[2] - q2[3])
349 Записывает в t3 значение (q1[1] - q1[0]) * (q2[2] + q2[3])
350 Записывает в t4 значение (q1[2] + q1[3]) * (q2[1] - q2[0])
351 Записывает в t5 значение (q1[1] + q1[3]) * (q2[1] + q2[2])
352 Записывает в t6 значение (q1[1] - q1[3]) * (q2[1] - q2[2])
353 Записывает в t7 значение (q1[0] + q1[2]) * (q2[0] - q2[3])
354 Записывает в t8 значение (q1[0] - q1[2]) * (q2[0] + q2[3])
356 Записывает в t9 значение 0.5 * (t5 - t6 + t7 + t8)
357 Записывает в qm[0] значение t2 + t9 - t5
358 Записывает в qm[1] значение t1 - t9 - t6
359 Записывает в qm[2] значение -t3 + t9 - t8
360 Записывает в qm[3] значение -t4 + t9 - t7
362 Возвращает qm
```

<a id="sym-485134"></a>

## triangulatePoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 365 · function

```
std::optional<Eigen::MatrixX<real_t>> triangulatePoint(const Eigen::Vector2<real_t> & p2d1,const Eigen::Vector2<real_t> & p2d2,const Eigen::Matrix3<real_t> & K1,const Eigen::Matrix3<real_t> & K2,const Eigen::Matrix4<real_t> & T1,const Eigen::Matrix4<real_t> & T2)
```

AST · строки 365–404

```
372 Объявляет — real_t wi1 = 1., wi2 = 1.;
373 Объявляет — real_t epsilon = 10e-8;
374 Объявляет — int iterNum = 1000;
375 Объявляет — Eigen::Vector3<real_t> X;
376 Объявляет — cv::Mat Xcv = cv::Mat::ones(4, 1, CV_REAL);
378 Цикл — for (int i = 0; i < iterNum; i++)
380   Записывает в X значение linearTriangulation(p2d1, p2d2, K1, K2, T1, T2, wi1, wi2)
381   Записывает в Xcv.at<real_t>(0, 0) значение X(0)
382   Записывает в Xcv.at<real_t>(1, 0) значение X(1)
383   Записывает в Xcv.at<real_t>(2, 0) значение X(2)
384   Объявляет — cv::Mat t1r2, t2r2, t1, t2;
385   Вызывает cv::eigen2cv(T1, t1)
386   Записывает в t1r2 значение t1.row(2)
387   Вызывает cv::eigen2cv(T2, t2)
388   Записывает в t2r2 значение t2.row(2)
389   Вызывает t1r2.convertTo(t1r2, CV_REAL)
390   Вызывает t2r2.convertTo(t2r2, CV_REAL)
391   Вызывает Xcv.convertTo(Xcv, CV_REAL)
392   Объявляет — real_t t1x1 = t1r2.t().dot(Xcv);
393   Объявляет — real_t t2x1 = t2r2.t().dot(Xcv);
395   Если ((fabs(wi1 - t1x1) <= epsilon) && (fabs(wi2 - t2x1) <= epsilon))
397     Выходит из ближайшего цикла или switch — break;
400   Записывает в wi1 значение t1x1
401   Записывает в wi2 значение t2x1
403 Возвращает X
```

<a id="sym-485135"></a>

## triangulatePoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 406 · function

```
std::optional<Eigen::MatrixX<real_t>> triangulatePoints(const Eigen::MatrixX<real_t> & p2d1,const Eigen::MatrixX<real_t> & p2d2,const Eigen::Matrix3<real_t> & K1,const Eigen::Matrix3<real_t> & K2,const Eigen::Matrix4<real_t> & T1,const Eigen::Matrix4<real_t> & T2)
```

AST · строки 406–438

```
413 Объявляет — Eigen::MatrixX<real_t> p3d(p2d1.rows(), 3);
414 Объявляет — bool success = false;
416 Цикл — for (int i = 0; i < p3d.rows(); i++)
418   Объявляет — Eigen::Vector2<real_t> p1, p2;
419   Объявляет — Eigen::Vector3<real_t> P;
420   Вызывает pointFromRow2d(p2d1, i, p1)
421   Вызывает pointFromRow2d(p2d2, i, p2)
423   Объявляет — std::optional<Eigen::MatrixX<real_t>> maybePoint = triangulatePoint(p1, p2, K1, K2, T1, T2);
424   Если (maybePoint.has_value())
426     Записывает в P значение maybePoint.value()
427     Вызывает rowFromPoint3d(p3d, i, P)
428     Записывает в success значение true
432 Если (!success)
434   Возвращает std::nullopt
437 Возвращает p3d
```

<a id="sym-485136"></a>

## calculateMeanSquaredError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 440 · function

```
std::optional<real_t> calculateMeanSquaredError(const Eigen::MatrixX<real_t> & lhs,const Eigen::MatrixX<real_t> & rhs)
```

AST · строки 440–458

```
442 Вызывает CARBON_ASSERT(lhs.size() == rhs.size(), "Input matrices must have the same shape.")
444 Объявляет — real_t errorSum = 0;
445 Объявляет — const size_t pointCount = lhs.rows();
446 Объявляет — const size_t dimCount = lhs.cols();
448 Цикл — for (size_t i = 0; i < pointCount; i++)
450   Объявляет — real_t pErr = 0;
451   Цикл — for (size_t j = 0; j < dimCount; j++)
453     Обновляет pErr операцией += с (rhs(i, j) - lhs(i, j)) * (rhs(i, j) - lhs(i, j))
455   Обновляет errorSum операцией += с pErr
457 Возвращает errorSum / pointCount
```

<a id="sym-485137"></a>

## transformPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Utilities.cpp, строка 460 · function

```
void transformPoints(Eigen::MatrixX<real_t> & points,const Eigen::Matrix4<real_t> & transform)
```

AST · строки 460–471

```
462 Вызывает CARBON_ASSERT(points.cols() == 3, "Points container must have Nx3 shape.")
464 Цикл — for (int i = 0; i < points.rows(); i++)
466   Объявляет — Eigen::Vector3<real_t> p;
467   Вызывает pointFromRow3d(points, i, p)
468   Объявляет — Eigen::Vector4<real_t> transformedH = transform * Eigen::Vector4<real_t>(p[0], p[1], p[2], real_t(1));
469   Записывает в points.row(i) значение Eigen::Vector3<real_t>(transformedH[0], transformedH[1], transformedH[2])
```

<a id="sym-485138"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/Algorithm.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–22

```
17 Объявляет — auto it = std::find(vec.begin(), vec.end(), item);
18 Если (it != vec.end())
19   Возвращает (int)std::distance(vec.begin(), it)
21 Возвращает -1
```

<a id="sym-485139"></a>

## ConcatenateVectorsWithMatchingEndPointsAndUnknownDirection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/Algorithm.h, строка 29 · function

```
bool ConcatenateVectorsWithMatchingEndPointsAndUnknownDirection(const std::vector<T> & vector1,const std::vector<T> & vector2,std::vector<T> & mergedVector)
```

AST · строки 29–71

```
31 Если (vector1.empty() || vector2.empty())
34   Возвращает false
37 Объявляет — std::vector<T> newMergedVector;
38 Вызывает newMergedVector.reserve(vector1.size() + vector2.size() - 1)
39 Объявляет — bool success = false;
41 Если (vector2.front() == vector1.front())
43   Вызывает newMergedVector.insert(newMergedVector.begin(), vector1.rbegin(), vector1.rend())
44   Вызывает newMergedVector.insert(newMergedVector.end(), vector2.begin() + 1, vector2.end())
45   Записывает в success значение true
47 Иначе
47   Если (vector2.front() == vector1.back())
49     Вызывает newMergedVector.insert(newMergedVector.begin(), vector1.begin(), vector1.end())
50     Вызывает newMergedVector.insert(newMergedVector.end(), vector2.begin() + 1, vector2.end())
51     Записывает в success значение true
53   Иначе
53     Если (vector2.back() == vector1.front())
55       Вызывает newMergedVector.insert(newMergedVector.begin(), vector2.begin(), vector2.end())
56       Вызывает newMergedVector.insert(newMergedVector.end(), vector1.begin() + 1, vector1.end())
57       Записывает в success значение true
59     Иначе
59       Если (vector2.back() == vector1.back())
61         Вызывает newMergedVector.insert(newMergedVector.begin(), vector2.begin(), vector2.end())
62         Вызывает newMergedVector.insert(newMergedVector.end(), vector1.rbegin() + 1, vector1.rend())
63         Записывает в success значение true
66 Если (success)
68   Вызывает mergedVector.swap(newMergedVector)
70 Возвращает success
```

<a id="sym-485140"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/Common.h, строка 19 · function

```
std::string from_u8string(const std::string & s)
```

AST · строки 19–22

```
21 Возвращает s
```

<a id="sym-485141"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/Common.h, строка 24 · function

```
std::string from_u8string(std::string && s)
```

Возвращает результат std::move с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает std::move(s)
```

<a id="sym-485142"></a>

## from_u8string

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/Common.h, строка 30 · function

```
std::string from_u8string(const std::u8string & s)
```

AST · строки 30–33

```
32 Возвращает std::string(s.begin(), s.end())
```

<a id="sym-485143"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 22 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::fmt)
```

Границы Ctags · строки 22–38

```
27 Объявляет — std::ostringstream s;
28 Если (std::is_floating_point<T>::value)
30   Операция — s << std::setprecision(std::numeric_limits<T>::max_digits10) << std::noshowpoint
31   Операция — s << value
32 Иначе
32   Если (std::is_enum<T>::value)
33     Операция — s << int(value)
34   Иначе
35     Операция — s << value
37 Возвращает s.str()
```

<a id="sym-485144"></a>

## to_string

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 41 · function

```
std::string to_string(const bool & value)
```

AST · строки 41–43

```
42 Возвращает value ? "true" : "false"
```

<a id="sym-485145"></a>

## format

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 48 · function

```
std::string format(Types &&...args)
```

AST · строки 48–50

```
49 Возвращает ::fmt::format(args ...)
```

<a id="sym-485146"></a>

## print

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 53 · function

```
void print(Types &&...args)
```

AST · строки 53–55

```
54 Вызывает ::fmt::print(args ...)
```

<a id="sym-485147"></a>

## BasicFormat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 60 · function

```
std::string BasicFormat(const std::string & str,Types &&...args)
```

AST · строки 60–86

```
61 Объявляет — std::vector<std::string> items = {to_string(args)...};
63 Объявляет — std::string output;
64 Объявляет — size_t pos = 0;
65 Объявляет — size_t itemIndex = 0;
66 Цикл с условием — while (true)
67   Объявляет — size_t nextItem = str.find("{}", pos);
68   Если (nextItem != std::string::npos)
69     Вызывает output.append(str.substr(pos, nextItem - pos))
70     Записывает в pos значение nextItem + 2
71     Если (itemIndex < items.size())
72       Вызывает output.append(items[itemIndex])
73       Операция — itemIndex++
74     Иначе
75       Выбрасывает исключение — throw std::logic_error("BasicFormat: missing argument");
77   Иначе
78     Если (itemIndex != items.size())
79       Выбрасывает исключение — throw std::logic_error("BasicFormat: too many arguments");
81     Вызывает output.append(str.substr(pos, str.length() - pos))
82     Возвращает output
85 Возвращает output
```

<a id="sym-485148"></a>

## format

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 88 · function

```
std::string format()
```

AST · строки 88–88

```
88 Возвращает {}
```

<a id="sym-485149"></a>

## format

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 91 · function

```
std::string format(Types &&...args)
```

Возвращает результат BasicFormat с аргументами args .... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает BasicFormat(args ...)
```

<a id="sym-485150"></a>

## print

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Format.h, строка 96 · function

```
void print(Types &&...args)
```

AST · строки 96–98

```
97 Вызывает printf("%s", format(args ...).c_str())
```

<a id="sym-485151"></a>

## GetIntegrationParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Integration.h, строка 24 · prototype

```
EPIC_CARBON_API Integration & GetIntegrationParams()
```

Комментарий исходника

```
@Brief Gets/Sets Integration struct to be used in the core tech lib

@returns Integraton parameters - singleton instance.
```

<a id="sym-485152"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Log.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–22

```
14 Объявляет — const char* file = path;
15 Цикл с условием — while (*path)
16   Объявляет — const char c = *path++;
17   Если ((c == '/') || (c == '\\'))
18     Записывает в file значение path
21 Возвращает file
```

<a id="sym-485153"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 34 · prototype

```
Logger::Logger()
```

[Разбор связанной реализации](symbols-0486.md#sym-485685)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-485154"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 42 · prototype

```
Logger::Logger(LogFunction logFunction_)
```

[Разбор связанной реализации](symbols-0486.md#sym-485686)

Комментарий исходника

```
Constructor.

@param[in] logFunction_ logging function provided from the external system. Initially set to DefaultLogger.
```

<a id="sym-485155"></a>

## Logger::~Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 47 · prototype

```
Logger::~Logger()
```

[Разбор связанной реализации](symbols-0486.md#sym-485687)

Комментарий исходника

```
Destructor.
```

<a id="sym-485156"></a>

## Logger::Log

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 61 · function

```
void Logger::Log(LogLevel logLevel,const char * format,ARGS &&...params)
```

AST · строки 61–67

```
63 Если (logLevel != LogLevel::VERBOSE || m_logVerbose)
65   Вызывает m_logFunction(logLevel, format, params...)
```

<a id="sym-485157"></a>

## Logger::SetVerbose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 70 · function

```
void Logger::SetVerbose(bool enable)
```

Выполняет присваивание m_logVerbose из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в m_logVerbose значение enable
```

<a id="sym-485158"></a>

## Logger::DefaultLogger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Logger.h, строка 73 · prototype

```
void Logger::DefaultLogger(LogLevel logLevel,const char * format,...)
```

[Разбор связанной реализации](symbols-0486.md#sym-485688)

<a id="sym-485159"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 24 · function

```
Pimpl::Pimpl(std::unique_ptr<T,Deleter> && obj)
```

AST · строки 24–24

```
24 Инициализирует — : m_ptr(std::move(obj))
24 Пустое тело функции.
```

<a id="sym-485160"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 25 · function

```
Pimpl::Pimpl(T * ptr)
```

AST · строки 25–25

```
25 Инициализирует — : m_ptr(ptr)
25 Пустое тело функции.
```

<a id="sym-485161"></a>

## Pimpl::~Pimpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 26 · prototype

```
Pimpl::~Pimpl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485162"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 27 · prototype

```
Pimpl::Pimpl(Pimpl &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485163"></a>

## Pimpl::Pimpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 28 · prototype

```
Pimpl::Pimpl(const Pimpl &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485164"></a>

## Pimpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 29 · prototype

```
Pimpl & Pimpl::operator =(Pimpl &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485165"></a>

## Pimpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 30 · prototype

```
Pimpl & Pimpl::operator =(const Pimpl &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485166"></a>

## Pimpl::operator ->

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 32 · function

```
T * Pimpl::operator ->()
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает m_ptr.get()
```

<a id="sym-485167"></a>

## Pimpl::operator ->

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 33 · function

```
const T * Pimpl::operator ->() const
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает m_ptr.get()
```

<a id="sym-485168"></a>

## Pimpl::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 34 · function

```
T & Pimpl::operator *()
```

Границы Ctags · строки 34–34

```
34 Возвращает *m_ptr.get()
```

<a id="sym-485169"></a>

## Pimpl::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 35 · function

```
const T & Pimpl::operator *() const
```

Границы Ctags · строки 35–35

```
35 Возвращает *m_ptr.get()
```

<a id="sym-485170"></a>

## Pimpl::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 36 · function

```
T * Pimpl::Get()
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает m_ptr.get()
```

<a id="sym-485171"></a>

## Pimpl::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/common/Pimpl.h, строка 37 · function

```
const T * Pimpl::Get() const
```

Возвращает результат m_ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает m_ptr.get()
```

<a id="sym-485172"></a>

## CameraModelOpenCV::CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 46 · prototype

```
EIGEN_MAKE_ALIGNED_OPERATOR_NEW CameraModelOpenCV::CameraModelOpenCV()
```

Реализация для этой записи пока не установлена.

<a id="sym-485173"></a>

## CameraModelOpenCV::~CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 56 · prototype

```
CameraModelOpenCV::~CameraModelOpenCV()
```

[Разбор связанной реализации](symbols-0486.md#sym-485690)

<a id="sym-485174"></a>

## CameraModelOpenCV::GetDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 65 · prototype

```
const Eigen::Vector<T,5> & CameraModelOpenCV::GetDistortionParams() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485691)

<a id="sym-485175"></a>

## CameraModelOpenCV::SetDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelOpenCV.h, строка 74 · prototype

```
void CameraModelOpenCV::SetDistortionParams(const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485692)

<a id="sym-485176"></a>

## CameraModelPinhole::CameraModelPinhole

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 50 · prototype

```
CameraModelPinhole::CameraModelPinhole()
```

Реализация для этой записи пока не установлена.

<a id="sym-485177"></a>

## CameraModelPinhole::~CameraModelPinhole

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 60 · prototype

```
CameraModelPinhole::~CameraModelPinhole()
```

[Разбор связанной реализации](symbols-0486.md#sym-485694)

<a id="sym-485178"></a>

## CameraModelPinhole::GetIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 68 · prototype

```
const Eigen::Matrix<T,3,3,Eigen::DontAlign> & CameraModelPinhole::GetIntrinsics() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485695)

<a id="sym-485179"></a>

## CameraModelPinhole::SetIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 79 · prototype

```
void CameraModelPinhole::SetIntrinsics(const Eigen::Matrix<T,3,3,Eigen::DontAlign> & intrinsics)
```

[Разбор связанной реализации](symbols-0486.md#sym-485696)

<a id="sym-485180"></a>

## CameraModelPinhole::GetExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 90 · prototype

```
const Eigen::Matrix<T,3,4,Eigen::DontAlign> & CameraModelPinhole::GetExtrinsics() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485697)

<a id="sym-485181"></a>

## CameraModelPinhole::SetExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 101 · prototype

```
void CameraModelPinhole::SetExtrinsics(const Eigen::Matrix<T,3,4,Eigen::DontAlign> & extrinsics)
```

[Разбор связанной реализации](symbols-0486.md#sym-485698)

<a id="sym-485182"></a>

## CameraModelPinhole::GetWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 110 · prototype

```
int CameraModelPinhole::GetWidth() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485699)

<a id="sym-485183"></a>

## CameraModelPinhole::SetWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 119 · prototype

```
void CameraModelPinhole::SetWidth(const int width)
```

[Разбор связанной реализации](symbols-0486.md#sym-485700)

<a id="sym-485184"></a>

## CameraModelPinhole::GetHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 128 · prototype

```
int CameraModelPinhole::GetHeight() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485701)

<a id="sym-485185"></a>

## CameraModelPinhole::SetHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 137 · prototype

```
void CameraModelPinhole::SetHeight(const int height)
```

[Разбор связанной реализации](symbols-0486.md#sym-485702)

<a id="sym-485186"></a>

## CameraModelPinhole::GetLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 147 · prototype

```
std::string CameraModelPinhole::GetLabel() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485703)

<a id="sym-485187"></a>

## CameraModelPinhole::SetLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 156 · prototype

```
void CameraModelPinhole::SetLabel(std::string label)
```

[Разбор связанной реализации](symbols-0486.md#sym-485704)

<a id="sym-485188"></a>

## CameraModelPinhole::GetModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 165 · prototype

```
std::string CameraModelPinhole::GetModel() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485705)

<a id="sym-485189"></a>

## CameraModelPinhole::SetModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/data/CameraModelPinhole.h, строка 174 · prototype

```
void CameraModelPinhole::SetModel(std::string model)
```

[Разбор связанной реализации](symbols-0486.md#sym-485706)

<a id="sym-485190"></a>

## AABBTree::node_t::node_t

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 53 · function

```
AABBTree::node_t::node_t(size_t start,size_t end)
```

AST · строки 53–55

```
54 Инициализирует — : range({ start, end })
55 Пустое тело функции.
```

<a id="sym-485191"></a>

## AABBTree::AABBTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 80 · function

```
AABBTree::AABBTree(const scalar_t * pointsData_,int numPoints_,const int * primitivesData_,int numPrimitives_,Types &&...args)
```

AST · строки 80–113

```
82 Инициализирует — : points(Eigen::Map<const point_data_t>(pointsData_, numPoints_, 3)), primitives(Eigen::Map<const primitive_data_t>(primitivesData_, numPrimitives_, 3)), comp(args ...)
87 Объявляет — const int numPrimitives = numPrimitives_;
90 Вызывает indices.resize(numPrimitives)
91 Вызывает std::iota(indices.begin(), indices.end(), 0)
94 Вызывает meta.resize(numPrimitives)
95 Цикл — for (auto i = 0; i < numPrimitives; i++)
97   Объявляет — const auto f = primitives.row(i);
98   Записывает в meta[i].edge0 значение points.row(f[1]) - points.row(f[0])
99   Записывает в meta[i].edge1 значение points.row(f[2]) - points.row(f[0])
100   Записывает в meta[i].normal значение meta[i].edge0.cross(meta[i].edge1)
101   Записывает в meta[i].centroid значение (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0))
102   Записывает в meta[i].a значение point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1))
108 Вызывает nodes.reserve(numPrimitives * 4)
109 Вызывает nodes.emplace_back(0, indices.size())
112 Вызывает splitNode(0)
```

<a id="sym-485192"></a>

## AABBTree::AABBTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 116 · function

```
AABBTree::AABBTree(const Eigen::Ref<const point_data_t> & points_,const Eigen::Ref<const primitive_data_t> & primitives_,Types &&...args)
```

AST · строки 116–118

```
116 Инициализирует — : AABBTree(points_.data(), (int)points_.rows(), primitives_.data(), (int)primitives_.rows(), args ...)
118 Пустое тело функции.
```

<a id="sym-485193"></a>

## AABBTree::getAllPointsWithinDistance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 122 · function

```
std::vector<std::tuple<int64_t,point_t,scalar_t>> AABBTree::getAllPointsWithinDistance(const Eigen::Ref<const point_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 122–199

```
124 Объявляет — std::vector<std::tuple<int64_t, point_t, scalar_t>> closestPoints;
126 Объявляет — scalar_t minDistance2 = distance * distance;
129 Объявляет — std::array<size_t, 200> stack;
130 Записывает в stack[0] значение 0
131 Объявляет — int stackIndex = 0;
133 Цикл с условием — while (stackIndex >= 0)
136   Объявляет — const node_t& node = nodes[stack[stackIndex]];
137   Операция — stackIndex--
140   Объявляет — scalar_t bbox_dist = 0.0;
141   Цикл — for (size_t d = 0; d < 3; d++)
143     Если (point[d] < node.bbox.first[d])
145       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
147     Если (point[d] > node.bbox.second[d])
149       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
152   Если (bbox_dist > minDistance2)
154     Переходит к следующей итерации — continue;
158   Если (node.children.first == invalid)
160     Объявляет — const auto numElements = node.range.second - node.range.first;
161     Цикл — for (size_t i = 0; i < numElements; i++)
163       Объявляет — const auto index = indices[node.range.first + i];
164       Если (comp.isCompatible(index, args...))
166         Объявляет — const auto [pointDistance, bary] = getClosestPointToPrimitive(point, index);
168         Если (pointDistance <= minDistance2)
170           Вызывает closestPoints.emplace_back(std::make_tuple(index, bary, pointDistance))
175   Иначе
178     Объявляет — const scalar_t d = point[node.dim] - node.split;
179     Если (d < scalar_t(0))
182       Операция — stackIndex++
183       Записывает в stack[stackIndex] значение node.children.second
184       Операция — stackIndex++
185       Записывает в stack[stackIndex] значение node.children.first
187     Иначе
190       Операция — stackIndex++
191       Записывает в stack[stackIndex] значение node.children.first
192       Операция — stackIndex++
193       Записывает в stack[stackIndex] значение node.children.second
198 Возвращает closestPoints
```

<a id="sym-485194"></a>

## AABBTree::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 205 · function

```
void AABBTree::Update(TaskThreadPool * threadPool=nullptr)
```

AST · строки 205–227

```
207 Объявляет — const int numPrimitives = (int)primitives.rows();
208 Объявляет — auto updateMetaData = [&](int start, int end) { for (auto i = start; i < end; ++i) { const auto f = primitives.row(i); meta[i].edge0 = points.row(f[1]) - points.row(f[0]); meta[i].edge1 = points.row(f[2]) - points.row(f[0]); meta[i].normal = meta[i].edge0.cross(meta[i].edge1); meta[i].centroid = (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0)); meta[i].a = point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1)); } };
222 Если (threadPool)
222   Вызывает threadPool->AddTaskRangeAndWait(numPrimitives, updateMetaData)
223 Иначе
223   Вызывает updateMetaData(0, numPrimitives)
226 Вызывает updateNode(0, 0, threadPool)
```

<a id="sym-485195"></a>

## AABBTree::Update::__anon227970f30102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 209 · function

```
AABBTree::Update::__anon227970f30102(int start, int end)
```

Лямбда AST · строки 209–221

```
208 Захват лямбды — [&]
210 Цикл — for (auto i = start; i < end; ++i)
212   Объявляет — const auto f = primitives.row(i);
213   Записывает в meta[i].edge0 значение points.row(f[1]) - points.row(f[0])
214   Записывает в meta[i].edge1 значение points.row(f[2]) - points.row(f[0])
215   Записывает в meta[i].normal значение meta[i].edge0.cross(meta[i].edge1)
216   Записывает в meta[i].centroid значение (points.row(f[0]) + points.row(f[1]) + points.row(f[2])) * (scalar_t(1.0 / 3.0))
217   Записывает в meta[i].a значение point_t(meta[i].edge0.dot(meta[i].edge0), meta[i].edge0.dot(meta[i].edge1), meta[i].edge1.dot(meta[i].edge1))
```

<a id="sym-485196"></a>

## AABBTree::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 233 · function

```
void AABBTree::Update(const scalar_t * pointsData_,TaskThreadPool * threadPool=nullptr)
```

AST · строки 233–237

```
235 Операция — new (&points) Eigen::Map<const point_data_t>(pointsData_, points.rows(), 3)
236 Вызывает Update(threadPool)
```

<a id="sym-485197"></a>

## AABBTree::getClosestPoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 241 · function

```
std::tuple<int64_t,point_t,scalar_t> AABBTree::getClosestPoint(const Eigen::Ref<const point_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 241–321

```
244 Объявляет — int64_t bestIndex = -1;
245 Объявляет — point_t bestBarycentric;
246 Объявляет — scalar_t bestDistance = distance * distance;
249 Объявляет — std::array<size_t, 200> stack;
250 Записывает в stack[0] значение 0
251 Объявляет — int stackIndex = 0;
253 Цикл с условием — while (stackIndex >= 0)
256   Объявляет — const node_t& node = nodes[stack[stackIndex]];
257   Операция — stackIndex--
260   Объявляет — scalar_t bbox_dist = 0.0;
261   Цикл — for (size_t d = 0; d < 3; d++)
263     Если (point[d] < node.bbox.first[d])
265       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
267     Если (point[d] > node.bbox.second[d])
269       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
272   Если (bbox_dist > bestDistance)
274     Переходит к следующей итерации — continue;
278   Если (node.children.first == invalid)
280     Объявляет — const auto numElements = node.range.second - node.range.first;
281     Цикл — for (size_t i = 0; i < numElements; i++)
283       Объявляет — const auto index = indices[node.range.first + i];
284       Если (comp.isCompatible(index, args ...))
286         Объявляет — const auto [pointDistance, bary] = getClosestPointToPrimitive(point, index);
288         Если (pointDistance < bestDistance)
290           Записывает в bestIndex значение index
291           Записывает в bestBarycentric значение bary
292           Записывает в bestDistance значение pointDistance
297   Иначе
300     Объявляет — const scalar_t d = point[node.dim] - node.split;
301     Если (d < scalar_t(0))
304       Операция — stackIndex++
305       Записывает в stack[stackIndex] значение node.children.second
306       Операция — stackIndex++
307       Записывает в stack[stackIndex] значение node.children.first
309     Иначе
312       Операция — stackIndex++
313       Записывает в stack[stackIndex] значение node.children.first
314       Операция — stackIndex++
315       Записывает в stack[stackIndex] значение node.children.second
320 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-485198"></a>

## AABBTree::intersectRay

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 323 · function

```
std::tuple<int,point_t,scalar_t> AABBTree::intersectRay(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction) const
```

AST · строки 323–459

```
326 Объявляет — int bestIndex = -1;
327 Объявляет — point_t bestBarycentric;
328 Объявляет — scalar_t bestDistance = std::numeric_limits<scalar_t>::max();
331 Объявляет — std::array<size_t, 200> stack;
332 Записывает в stack[0] значение 0
333 Объявляет — int stackIndex = 0;
336 Объявляет — point_t invDir;
337 Цикл — for (int k = 0; k < invDir.size(); ++k)
339   Записывает в invDir[k] значение direction[k] != 0 ? scalar_t(1) / direction[k] : std::numeric_limits<scalar_t>::max()
342 Цикл с условием — while (stackIndex >= 0)
345   Объявляет — const node_t& node = nodes[stack[stackIndex]];
346   Операция — stackIndex--
349   Объявляет — scalar_t tmin;
350   Объявляет — scalar_t tmax;
351   Если (invDir[0] >= scalar_t(0))
353     Записывает в tmin значение (node.bbox.first[0] - origin[0]) * invDir[0]
354     Записывает в tmax значение (node.bbox.second[0] - origin[0]) * invDir[0]
356   Иначе
358     Записывает в tmin значение (node.bbox.second[0] - origin[0]) * invDir[0]
359     Записывает в tmax значение (node.bbox.first[0] - origin[0]) * invDir[0]
362   Объявляет — scalar_t tymin;
363   Объявляет — scalar_t tymax;
364   Если (invDir[1] >= scalar_t(0))
366     Записывает в tymin значение (node.bbox.first[1] - origin[1]) * invDir[1]
367     Записывает в tymax значение (node.bbox.second[1] - origin[1]) * invDir[1]
369   Иначе
371     Записывает в tymin значение (node.bbox.second[1] - origin[1]) * invDir[1]
372     Записывает в tymax значение (node.bbox.first[1] - origin[1]) * invDir[1]
375   Если ((tmin > tymax) || (tymin > tmax))
377     Переходит к следующей итерации — continue;
379   Если (tymin > tmin)
381     Записывает в tmin значение tymin
383   Если (tymax < tmax)
385     Записывает в tmax значение tymax
388   Объявляет — scalar_t tzmin;
389   Объявляет — scalar_t tzmax;
390   Если (invDir[2] >= scalar_t(0))
392     Записывает в tzmin значение (node.bbox.first[2] - origin[2]) * invDir[2]
393     Записывает в tzmax значение (node.bbox.second[2] - origin[2]) * invDir[2]
395   Иначе
397     Записывает в tzmin значение (node.bbox.second[2] - origin[2]) * invDir[2]
398     Записывает в tzmax значение (node.bbox.first[2] - origin[2]) * invDir[2]
401   Если ((tmin > tzmax) || (tzmin > tmax))
403     Переходит к следующей итерации — continue;
405   Если (tzmin > tmin)
407     Записывает в tmin значение tzmin
409   Если (tzmax < tmax)
411     Записывает в tmax значение tzmax
414   Если ((tmin > bestDistance) || (tmax < 0))
416     Переходит к следующей итерации — continue;
420   Если (node.children.first == invalid)
422     Объявляет — const auto numElements = node.range.second - node.range.first;
423     Цикл — for (size_t i = 0; i < numElements; i++)
425       Объявляет — const auto index = indices[node.range.first + i];
426       Объявляет — const auto [hit, bary, distance] = intersectRayPrimitive(origin, direction, index);
427       Если (hit && (distance >= scalar_t(0)) && (distance < bestDistance))
429         Записывает в bestIndex значение index
430         Записывает в bestBarycentric значение bary
431         Записывает в bestDistance значение distance
435   Иначе
438     Объявляет — const scalar_t d = direction[node.dim];
439     Если (d < scalar_t(0))
442       Операция — stackIndex++
443       Записывает в stack[stackIndex] значение node.children.second
444       Операция — stackIndex++
445       Записывает в stack[stackIndex] значение node.children.first
447     Иначе
450       Операция — stackIndex++
451       Записывает в stack[stackIndex] значение node.children.first
452       Операция — stackIndex++
453       Записывает в stack[stackIndex] значение node.children.second
458 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-485199"></a>

## AABBTree::intersectRayBidirectional

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 466 · function

```
std::tuple<int,point_t,scalar_t> AABBTree::intersectRayBidirectional(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction) const
```

AST · строки 466–603

```
469 Объявляет — int bestIndex = -1;
470 Объявляет — point_t bestBarycentric;
471 Объявляет — scalar_t bestDistance = std::numeric_limits<scalar_t>::max();
474 Объявляет — std::array<size_t, 200> stack;
475 Записывает в stack[0] значение 0
476 Объявляет — int stackIndex = 0;
479 Объявляет — point_t invDir;
480 Цикл — for (int k = 0; k < invDir.size(); ++k)
482   Записывает в invDir[k] значение direction[k] != 0 ? scalar_t(1) / direction[k] : std::numeric_limits<scalar_t>::max()
485 Цикл с условием — while (stackIndex >= 0)
488   Объявляет — const node_t& node = nodes[stack[stackIndex]];
489   Операция — stackIndex--
492   Объявляет — scalar_t tmin;
493   Объявляет — scalar_t tmax;
494   Если (invDir[0] >= scalar_t(0))
496     Записывает в tmin значение (node.bbox.first[0] - origin[0]) * invDir[0]
497     Записывает в tmax значение (node.bbox.second[0] - origin[0]) * invDir[0]
499   Иначе
501     Записывает в tmin значение (node.bbox.second[0] - origin[0]) * invDir[0]
502     Записывает в tmax значение (node.bbox.first[0] - origin[0]) * invDir[0]
505   Объявляет — scalar_t tymin;
506   Объявляет — scalar_t tymax;
507   Если (invDir[1] >= scalar_t(0))
509     Записывает в tymin значение (node.bbox.first[1] - origin[1]) * invDir[1]
510     Записывает в tymax значение (node.bbox.second[1] - origin[1]) * invDir[1]
512   Иначе
514     Записывает в tymin значение (node.bbox.second[1] - origin[1]) * invDir[1]
515     Записывает в tymax значение (node.bbox.first[1] - origin[1]) * invDir[1]
518   Если ((tmin > tymax) || (tymin > tmax))
520     Переходит к следующей итерации — continue;
522   Если (tymin > tmin)
524     Записывает в tmin значение tymin
526   Если (tymax < tmax)
528     Записывает в tmax значение tymax
531   Объявляет — scalar_t tzmin;
532   Объявляет — scalar_t tzmax;
533   Если (invDir[2] >= scalar_t(0))
535     Записывает в tzmin значение (node.bbox.first[2] - origin[2]) * invDir[2]
536     Записывает в tzmax значение (node.bbox.second[2] - origin[2]) * invDir[2]
538   Иначе
540     Записывает в tzmin значение (node.bbox.second[2] - origin[2]) * invDir[2]
541     Записывает в tzmax значение (node.bbox.first[2] - origin[2]) * invDir[2]
544   Если ((tmin > tzmax) || (tzmin > tmax))
546     Переходит к следующей итерации — continue;
548   Если (tzmin > tmin)
550     Записывает в tmin значение tzmin
552   Если (tzmax < tmax)
554     Записывает в tmax значение tzmax
557   Если ((tmin > bestDistance) || (tmax < -bestDistance))
559     Переходит к следующей итерации — continue;
563   Если (node.children.first == invalid)
565     Объявляет — const auto numElements = node.range.second - node.range.first;
566     Цикл — for (size_t i = 0; i < numElements; i++)
568       Объявляет — const auto index = indices[node.range.first + i];
569       Объявляет — const auto [hit, bary, distance] = intersectRayPrimitive(origin, direction, index);
570       Объявляет — const auto absDistance = fabs(distance);
571       Если (hit && (absDistance < bestDistance))
573         Записывает в bestIndex значение index
574         Записывает в bestBarycentric значение bary
575         Записывает в bestDistance значение absDistance
579   Иначе
582     Объявляет — const scalar_t d = direction[node.dim];
583     Если (d < scalar_t(0))
586       Операция — stackIndex++
587       Записывает в stack[stackIndex] значение node.children.second
588       Операция — stackIndex++
589       Записывает в stack[stackIndex] значение node.children.first
591     Иначе
594       Операция — stackIndex++
595       Записывает в stack[stackIndex] значение node.children.first
596       Операция — stackIndex++
597       Записывает в stack[stackIndex] значение node.children.second
602 Возвращает { bestIndex, bestBarycentric, bestDistance }
```

<a id="sym-485200"></a>

## AABBTree::getClosestPointToPrimitive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 607 · function

```
std::tuple<scalar_t,point_t> AABBTree::getClosestPointToPrimitive(const Eigen::Ref<const point_t> & point,const size_t index) const
```

AST · строки 607–740

```
609 Объявляет — const auto f = primitives.row(index);
610 Объявляет — const auto& m = meta[index];
611 Объявляет — const auto diff = point - points.row(f[0]);
612 Объявляет — const scalar_t b0 = -diff.dot(m.edge0);
613 Объявляет — const scalar_t b1 = -diff.dot(m.edge1);
614 Объявляет — scalar_t f00 = b0;
615 Объявляет — scalar_t f10 = b0 + m.a[0];
616 Объявляет — scalar_t f01 = b0 + m.a[1];
617 Объявляет — point2_t p0;
618 Объявляет — point2_t p1;
619 Объявляет — point2_t p;
620 Объявляет — scalar_t dt1;
621 Объявляет — scalar_t h0;
622 Объявляет — scalar_t h1;
624 Если (f00 >= scalar_t(0))
626   Если (f01 >= scalar_t(0))
628     Вызывает getMinEdge02(m.a[2], b1, p)
630   Иначе
632     Записывает в p0[0] значение scalar_t(0)
633     Записывает в p0[1] значение f00 / (f00 - f01)
634     Записывает в p1[0] значение f01 / (f01 - f10)
635     Записывает в p1[1] значение scalar_t(1) - p1[0]
636     Записывает в dt1 значение p1[1] - p0[1]
637     Записывает в h0 значение dt1 * (m.a[2] * p0[1] + b1)
638     Если (h0 >= scalar_t(0))
640       Вызывает getMinEdge02(m.a[2], b1, p)
642     Иначе
644       Записывает в h1 значение dt1 * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
645       Если (h1 <= scalar_t(0))
647         Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
649       Иначе
651         Вызывает getMinInterior(p0, h0, p1, h1, p)
656 Иначе
656   Если (f01 <= scalar_t(0))
658     Если (f10 <= scalar_t(0))
660       Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
662     Иначе
664       Записывает в p0[0] значение f00 / (f00 - f10)
665       Записывает в p0[1] значение scalar_t(0)
666       Записывает в p1[0] значение f01 / (f01 - f10)
667       Записывает в p1[1] значение scalar_t(1) - p1[0]
668       Записывает в h0 значение p1[1] * (m.a[1] * p0[0] + b1)
669       Если (h0 >= scalar_t(0))
671         Записывает в p значение p0
673       Иначе
675         Записывает в h1 значение p1[1] * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
676         Если (h1 <= scalar_t(0))
678           Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
680         Иначе
682           Вызывает getMinInterior(p0, h0, p1, h1, p)
687   Иначе
687     Если (f10 <= scalar_t(0))
689       Записывает в p0[0] значение scalar_t(0)
690       Записывает в p0[1] значение f00 / (f00 - f01)
691       Записывает в p1[0] значение f01 / (f01 - f10)
692       Записывает в p1[1] значение scalar_t(1) - p1[0]
693       Записывает в dt1 значение p1[1] - p0[1]
694       Записывает в h0 значение dt1 * (m.a[2] * p0[1] + b1)
695       Если (h0 >= scalar_t(0))
697         Вызывает getMinEdge02(m.a[2], b1, p)
699       Иначе
701         Записывает в h1 значение dt1 * (m.a[1] * p1[0] + m.a[2] * p1[1] + b1)
702         Если (h1 <= scalar_t(0))
704           Вызывает getMinEdge12(m.a[1], m.a[2], b1, f10, f01, p)
706         Иначе
708           Вызывает getMinInterior(p0, h0, p1, h1, p)
712     Иначе
714       Записывает в p0[0] значение f00 / (f00 - f10)
715       Записывает в p0[1] значение scalar_t(0)
716       Записывает в p1[0] значение scalar_t(0)
717       Записывает в p1[1] значение f00 / (f00 - f01)
718       Записывает в h0 значение p1[1] * (m.a[1] * p0[0] + b1)
719       Если (h0 >= scalar_t(0))
721         Записывает в p значение p0
723       Иначе
725         Записывает в h1 значение p1[1] * (m.a[2] * p1[1] + b1)
726         Если (h1 <= scalar_t(0))
728           Вызывает getMinEdge02(m.a[2], b1, p)
730         Иначе
732           Вызывает getMinInterior(p0, h0, p1, h1, p)
737 Объявляет — const point_t bc{ scalar_t(1) - p[0] - p[1], p[0], p[1] };
738 Объявляет — point_t closestPoint = points.row(f[0]) + p[0] * m.edge0 + p[1] * m.edge1;
739 Возвращает { (point - closestPoint).squaredNorm(), bc }
```

<a id="sym-485201"></a>

## AABBTree::getMinEdge02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 742 · function

```
void AABBTree::getMinEdge02(const scalar_t & a11,const scalar_t & b1,point2_t & p) const
```

AST · строки 742–757

```
744 Записывает в p[0] значение scalar_t(0)
745 Если (b1 >= scalar_t(0))
747   Записывает в p[1] значение scalar_t(0)
749 Иначе
749   Если (a11 + b1 <= scalar_t(0))
751     Записывает в p[1] значение scalar_t(1)
753   Иначе
755     Записывает в p[1] значение -b1 / a11
```

<a id="sym-485202"></a>

## AABBTree::getMinEdge12

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 759 · function

```
void AABBTree::getMinEdge12(const scalar_t & a01,const scalar_t & a11,const scalar_t & b1,const scalar_t & f10,const scalar_t & f01,point2_t & p) const
```

AST · строки 759–779

```
761 Объявляет — const scalar_t h0 = a01 + b1 - f10;
762 Если (h0 >= scalar_t(0))
764   Записывает в p[1] значение scalar_t(0)
766 Иначе
768   Объявляет — scalar_t h1 = a11 + b1 - f01;
769   Если (h1 <= scalar_t(0))
771     Записывает в p[1] значение scalar_t(1)
773   Иначе
775     Записывает в p[1] значение h0 / (h0 - h1)
778 Записывает в p[0] значение scalar_t(1) - p[1]
```

<a id="sym-485203"></a>

## AABBTree::getMinInterior

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 781 · function

```
void AABBTree::getMinInterior(const point2_t & p0,const scalar_t & h0,const point2_t & p1,const scalar_t & h1,point2_t & p) const
```

AST · строки 781–785

```
783 Объявляет — const scalar_t z = h0 / (h0 - h1);
784 Записывает в p значение (scalar_t(1) - z) * p0 + z * p1
```

<a id="sym-485204"></a>

## AABBTree::intersectRayPrimitive

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 788 · function

```
std::tuple<bool,point_t,scalar_t> AABBTree::intersectRayPrimitive(const Eigen::Ref<const point_t> & origin,const Eigen::Ref<const point_t> & direction,const size_t & index) const
```

AST · строки 788–821

```
792 Объявляет — const auto f = primitives.row(index);
793 Объявляет — const auto& m = meta[index];
794 Объявляет — const auto v0 = points.row(f[0]);
796 Объявляет — const point_t pvec = direction.cross(m.edge1);
797 Объявляет — const scalar_t det = m.edge0.dot(pvec);
799 Если (det == 0)
801   Возвращает { false, point_t::Zero(), scalar_t(0) }
803 Объявляет — const scalar_t inv_det = scalar_t(1) / det;
805 Объявляет — const point_t tvec = origin - v0;
806 Объявляет — const scalar_t u = tvec.dot(pvec) * inv_det;
807 Если ((u < scalar_t(-eps)) || (u > scalar_t(1 + eps)))
809   Возвращает { false, point_t::Zero(), scalar_t(0) }
812 Объявляет — const point_t qvec = tvec.cross(m.edge0);
813 Объявляет — const scalar_t v = direction.dot(qvec) * inv_det;
814 Если ((v < scalar_t(-eps)) || (u + v > scalar_t(1 + eps)))
816   Возвращает { false, point_t::Zero(), scalar_t(0) }
819 Объявляет — const scalar_t t = m.edge1.dot(qvec) * inv_det;
820 Возвращает { true, point_t(scalar_t(1) - u - v, u, v), t }
```

<a id="sym-485205"></a>

## AABBTree::splitNode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 824 · function

```
void AABBTree::splitNode(size_t index)
```

AST · строки 824–884

```
827 Объявляет — auto& node = nodes[index];
830 Объявляет — const size_t numElements = node.range.second - node.range.first;
831 Если (numElements <= leafSize)
834   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
835   Завершает вызов без значения
839 Записывает в node.bbox значение centroidBoundingBox(node.range.first, node.range.second)
842 Объявляет — const auto size = node.bbox.second - node.bbox.first;
843 Вызывает size.maxCoeff(&node.dim)
845 Если (size[node.dim] < scalar_t(1e-9))
848   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
849   Завершает вызов без значения
854 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * scalar_t(0.5)
855 Объявляет — auto it = std::partition(indices.begin() + node.range.first, indices.begin() + node.range.second, [&](size_t i) { return meta[i].centroid[node.dim] < node.split; });
862 Объявляет — size_t splitIndex = it - indices.begin();
867 Объявляет — const size_t splitSize = splitIndex - node.range.first;
868 Если (splitSize == 0 || splitSize == numElements)
869   Записывает в splitIndex значение (node.range.second + node.range.first) / 2
873 Записывает в node.children.first значение nodes.size()
874 Вызывает nodes.emplace_back(node.range.first, splitIndex)
875 Вызывает splitNode(node.children.first)
877 Записывает в node.children.second значение nodes.size()
878 Вызывает nodes.emplace_back(splitIndex, node.range.second)
879 Вызывает splitNode(node.children.second)
882 Записывает в node.bbox.first значение nodes[node.children.first].bbox.first.cwiseMin(nodes[node.children.second].bbox.first)
883 Записывает в node.bbox.second значение nodes[node.children.first].bbox.second.cwiseMax(nodes[node.children.second].bbox.second)
```

<a id="sym-485206"></a>

## AABBTree::splitNode::__anon227970f30202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 858 · function

```
AABBTree::splitNode::__anon227970f30202(size_t i)
```

Лямбда AST · строки 858–860

```
857 Захват лямбды — [&]
859 Возвращает meta[i].centroid[node.dim] < node.split
```

<a id="sym-485207"></a>

## AABBTree::updateNode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 887 · function

```
void AABBTree::updateNode(size_t index,int level,TaskThreadPool * threadPool)
```

AST · строки 887–918

```
889 Объявляет — auto& node = nodes[index];
892 Если (node.children.first == invalid)
894   Записывает в node.bbox значение primitiveBoundingBox(node.range.first, node.range.second)
895   Завершает вызов без значения
897 Иначе
899   Если (threadPool && level < 3)
901     Объявляет — TaskFutures futures;
902     Вызывает futures.Add(threadPool->AddTask([&]() { updateNode(node.children.first, level + 1, threadPool); }))
903     Вызывает futures.Add(threadPool->AddTask([&]() { updateNode(node.children.second, level + 1, threadPool); }))
904     Вызывает futures.Wait()
906   Иначе
908     Вызывает updateNode(node.children.first, level + 1, threadPool)
909     Вызывает updateNode(node.children.second, level + 1, threadPool)
914 Записывает в node.bbox.first значение nodes[node.children.first].bbox.first.cwiseMin(nodes[node.children.second].bbox.first)
915 Записывает в node.bbox.second значение nodes[node.children.first].bbox.second.cwiseMax(nodes[node.children.second].bbox.second)
917 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * scalar_t(0.5)
```

<a id="sym-485208"></a>

## AABBTree::updateNode::__anon227970f30302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 902 · function

```
AABBTree::updateNode::__anon227970f30302()
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — [&]
902 Вызывает updateNode(node.children.first, level + 1, threadPool)
```

<a id="sym-485209"></a>

## AABBTree::updateNode::__anon227970f30402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 903 · function

```
AABBTree::updateNode::__anon227970f30402()
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [&]
903 Вызывает updateNode(node.children.second, level + 1, threadPool)
```

<a id="sym-485210"></a>

## AABBTree::centroidBoundingBox

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 920 · function

```
bbox_t AABBTree::centroidBoundingBox(const size_t start,const size_t end) const
```

AST · строки 920–934

```
922 Объявляет — point_t pmin = point_t::Constant(std::numeric_limits<scalar_t>::max());
923 Объявляет — point_t pmax = point_t::Constant(std::numeric_limits<scalar_t>::lowest());
926 Цикл — for (size_t i = start; i < end; i++)
928   Объявляет — const auto& p = meta[indices[i]].centroid;
929   Записывает в pmin значение pmin.cwiseMin(p)
930   Записывает в pmax значение pmax.cwiseMax(p)
933 Возвращает { pmin, pmax }
```

<a id="sym-485211"></a>

## AABBTree::primitiveBoundingBox

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/AABBTree.h, строка 936 · function

```
bbox_t AABBTree::primitiveBoundingBox(const size_t start,const size_t end) const
```

AST · строки 936–953

```
938 Объявляет — point_t pmin = point_t::Constant(std::numeric_limits<scalar_t>::max());
939 Объявляет — point_t pmax = point_t::Constant(std::numeric_limits<scalar_t>::lowest());
942 Цикл — for (size_t i = start; i < end; i++)
944   Объявляет — const auto f = primitives.row(indices[i]);
945   Цикл — for (size_t d = 0; d < 3; d++)
947     Записывает в pmin значение pmin.cwiseMin(points.row(f[d]))
948     Записывает в pmax значение pmax.cwiseMax(points.row(f[d]))
952 Возвращает { pmin, pmax }
```

<a id="sym-485212"></a>

## NoCompatibility::NoCompatibility

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 21 · function

```
NoCompatibility::NoCompatibility()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-485213"></a>

## NoCompatibility::isCompatible

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 24 · function

```
bool NoCompatibility::isCompatible(const size_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-485214"></a>

## NormalCompatiblityFunction::NormalCompatiblityFunction

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 40 · function

```
NormalCompatiblityFunction::NormalCompatiblityFunction(const Eigen::Ref<const data_t> & normals_)
```

AST · строки 40–41

```
40 Инициализирует — : normals(normals_)
41 Пустое тело функции.
```

<a id="sym-485215"></a>

## NormalCompatiblityFunction::isCompatible

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 43 · function

```
bool NormalCompatiblityFunction::isCompatible(const size_t index,const Eigen::Ref<const value_t> & normal,const scalar_t threshold) const
```

AST · строки 43–46

```
45 Возвращает normal.dot(normals.row(index)) > threshold
```

<a id="sym-485216"></a>

## KdTree::node_t::node_t

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 71 · function

```
KdTree::node_t::node_t(size_t start,size_t end)
```

AST · строки 71–73

```
72 Инициализирует — : range({ start, end })
73 Пустое тело функции.
```

<a id="sym-485217"></a>

## KdTree::KdTree

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 88 · function

```
KdTree::KdTree(const Eigen::Ref<const data_t> & points_,Types &&...args)
```

AST · строки 88–103

```
88 Инициализирует — : points(points_), numPoints(points.rows()), comp(args ...)
94 Вызывает indices.resize(numPoints)
95 Вызывает std::iota(indices.begin(), indices.end(), 0)
98 Вызывает nodes.reserve((numPoints / leafSize) * 4)
99 Вызывает nodes.emplace_back(0, indices.size())
102 Вызывает splitNode(0)
```

<a id="sym-485218"></a>

## KdTree::getReferencePoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 105 · function

```
vector_t KdTree::getReferencePoint(const size_t index) const
```

Возвращает результат points.row с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает points.row(index)
```

<a id="sym-485219"></a>

## KdTree::getClosestPoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 111 · function

```
std::pair<int64_t,scalar_t> KdTree::getClosestPoint(const Eigen::Ref<const vector_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 111–198

```
114 Объявляет — int64_t bestIndex = -1;
115 Объявляет — scalar_t bestDistance = distance * distance;
118 Объявляет — std::array<size_t, 200> stack;
119 Записывает в stack[0] значение 0
120 Объявляет — int stackIndex = 0;
122 Цикл с условием — while (stackIndex >= 0)
125   Объявляет — const node_t& node = nodes[stack[stackIndex]];
126   Операция — stackIndex--
129   Объявляет — scalar_t bbox_dist = 0.0;
130   Цикл — for (size_t d = 0; d < dimension; d++)
132     Если (point[d] < node.bbox.first[d])
134       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
136     Если (point[d] > node.bbox.second[d])
138       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
141   Если (bbox_dist > bestDistance)
143     Переходит к следующей итерации — continue;
147   Если (node.children.first == invalid)
149     Объявляет — const auto numElements = node.range.second - node.range.first;
150     Цикл — for (size_t i = 0; i < numElements; i++)
152       Объявляет — const scalar_t pointDistance = (node.data[i] - point).squaredNorm();
153       Если (pointDistance < bestDistance)
155         Объявляет — const auto index = indices[node.range.first + i];
156         Если (comp.isCompatible(index, args ...))
158           Записывает в bestIndex значение index
159           Записывает в bestDistance значение pointDistance
164   Иначе
167     Объявляет — const scalar_t d = point[node.dim] - node.split;
168     Если (d < scalar_t(0))
173       Если (d * d < bestDistance)
175         Операция — stackIndex++
176         Записывает в stack[stackIndex] значение node.children.second
178       Операция — stackIndex++
179       Записывает в stack[stackIndex] значение node.children.first
181     Иначе
186       Если (d * d < bestDistance)
188         Операция — stackIndex++
189         Записывает в stack[stackIndex] значение node.children.first
191       Операция — stackIndex++
192       Записывает в stack[stackIndex] значение node.children.second
197 Возвращает { bestIndex, bestDistance }
```

<a id="sym-485220"></a>

## KdTree::getPointsInRadius

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 201 · function

```
std::pair<std::vector<int64_t>,std::vector<scalar_t>> KdTree::getPointsInRadius(const Eigen::Ref<const vector_t> & point,const scalar_t & distance,Types &&...args) const
```

AST · строки 201–289

```
205 Объявляет — std::pair<std::vector<int64_t>, std::vector<scalar_t>> result;
206 Объявляет — const scalar_t squaredDistance = distance * distance;
209 Объявляет — std::array<size_t, 200> stack;
210 Записывает в stack[0] значение 0
211 Объявляет — int stackIndex = 0;
213 Цикл с условием — while (stackIndex >= 0)
216   Объявляет — const node_t& node = nodes[stack[stackIndex]];
217   Операция — stackIndex--
220   Объявляет — scalar_t bbox_dist = 0.0;
221   Цикл — for (size_t d = 0; d < dimension; d++)
223     Если (point[d] < node.bbox.first[d])
225       Обновляет bbox_dist операцией += с (point[d] - node.bbox.first[d]) * (point[d] - node.bbox.first[d])
227     Если (point[d] > node.bbox.second[d])
229       Обновляет bbox_dist операцией += с (point[d] - node.bbox.second[d]) * (point[d] - node.bbox.second[d])
232   Если (bbox_dist > squaredDistance)
234     Переходит к следующей итерации — continue;
238   Если (node.children.first == invalid)
240     Объявляет — const auto numElements = node.range.second - node.range.first;
241     Цикл — for (size_t i = 0; i < numElements; i++)
243       Объявляет — const scalar_t pointDistance = (node.data[i] - point).squaredNorm();
244       Если (pointDistance < squaredDistance)
246         Объявляет — const auto index = indices[node.range.first + i];
247         Если (comp.isCompatible(i, args ...))
249           Вызывает result.first.emplace_back(index)
250           Вызывает result.second.emplace_back(pointDistance)
255   Иначе
258     Объявляет — const scalar_t d = point[node.dim] - node.split;
259     Если (d < scalar_t(0))
264       Если (d * d < squaredDistance)
266         Операция — stackIndex++
267         Записывает в stack[stackIndex] значение node.children.second
269       Операция — stackIndex++
270       Записывает в stack[stackIndex] значение node.children.first
272     Иначе
277       Если (d * d < squaredDistance)
279         Операция — stackIndex++
280         Записывает в stack[stackIndex] значение node.children.first
282       Операция — stackIndex++
283       Записывает в stack[stackIndex] значение node.children.second
288 Возвращает result
```

<a id="sym-485221"></a>

## KdTree::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 291 · function

```
void KdTree::Search(const scalar_t * qrs,int numPts,int * resultIndices,scalar_t * distances=nullptr,const scalar_t maxDistance=std::numeric_limits<scalar_t>::max ()) const
```

AST · строки 291–307

```
297 Цикл — for (int i = 0; i < numPts; i++)
299   Объявляет — auto [index, distance] = getClosestPoint(Eigen::Map<const Eigen::RowVector3<scalar_t>>(qrs + 3 * i), maxDistance);
301   Записывает в resultIndices[i] значение int(index)
302   Если (distances)
304     Записывает в distances[i] значение distance
```

<a id="sym-485222"></a>

## KdTree::Search

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 309 · function

```
Eigen::VectorXi KdTree::Search(const scalar_t * qrs,int numPts,const scalar_t maxDistance=std::numeric_limits<scalar_t>::max ()) const
```

AST · строки 309–314

```
311 Объявляет — Eigen::VectorXi resultIndices(numPts);
312 Вызывает Search(qrs, numPts, resultIndices.data(), nullptr, maxDistance)
313 Возвращает resultIndices
```

<a id="sym-485223"></a>

## KdTree::boundingBox

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 317 · function

```
bbox_t KdTree::boundingBox(const size_t start,const size_t end) const
```

AST · строки 317–331

```
319 Объявляет — vector_t pmin = vector_t::Constant(std::numeric_limits<scalar_t>::max());
320 Объявляет — vector_t pmax = vector_t::Constant(-std::numeric_limits<scalar_t>::max());
323 Цикл — for (size_t i = start; i < end; i++)
325   Объявляет — const auto& p = points.row(indices[i]);
326   Записывает в pmin значение pmin.cwiseMin(p)
327   Записывает в pmax значение pmax.cwiseMax(p)
330 Возвращает { pmin, pmax }
```

<a id="sym-485224"></a>

## KdTree::splitNode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 333 · function

```
void KdTree::splitNode(size_t index)
```

AST · строки 333–385

```
336 Объявляет — auto& node = nodes[index];
339 Записывает в node.bbox значение boundingBox(node.range.first, node.range.second)
342 Объявляет — const auto numElements = node.range.second - node.range.first;
343 Если (numElements <= leafSize)
346   Цикл — for (size_t i = 0; i < numElements; i++)
348     Записывает в node.data[i] значение points.row(indices[node.range.first + i])
350   Завершает вызов без значения
354 Объявляет — const auto size = node.bbox.second - node.bbox.first;
355 Вызывает size.maxCoeff(&node.dim)
359 Записывает в node.split значение (node.bbox.first[node.dim] + node.bbox.second[node.dim]) * 0.5f
360 Объявляет — auto it = std::partition(indices.begin() + node.range.first, indices.begin() + node.range.second, [&](size_t i) { return points.row(i)[node.dim] < node.split; });
367 Объявляет — auto splitIndex = it - indices.begin();
369 Если (node.bbox.first[node.dim] == node.bbox.second[node.dim])
374   Записывает в splitIndex значение (node.range.second + node.range.first)/2
378 Записывает в node.children.first значение nodes.size()
379 Вызывает nodes.emplace_back(node.range.first, splitIndex)
380 Вызывает splitNode(node.children.first)
382 Записывает в node.children.second значение nodes.size()
383 Вызывает nodes.emplace_back(splitIndex, node.range.second)
384 Вызывает splitNode(node.children.second)
```

<a id="sym-485225"></a>

## KdTree::splitNode::__anon0327461c0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/geometry/KdTree.h, строка 363 · function

```
KdTree::splitNode::__anon0327461c0102(size_t i)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&]
364 Возвращает points.row(i)[node.dim] < node.split
```

<a id="sym-485226"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0486.md#sym-485707)

<a id="sym-485227"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 31 · prototype

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelJson(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485708)

Комментарий исходника

```
@brief Read Digital Humans Json camera file.
Read Digital Humans Json camera file format with no distortion model - pinhole cameras
(in the case of working with undistorted images, for example).
@param filename
String with file path.
```

<a id="sym-485228"></a>

## WriteOpenCvModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 41 · prototype

```
void WriteOpenCvModelJson(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485709)

Комментарий исходника

```
@brief Write Digital Humans Json camera file.
Write Digital Humans Json camera file format with OpenCV distortion as distortion
model (k1, k2, p1, p2, k3).
@param cameras
Vector of cameras with OpenCV distortion model.
```

<a id="sym-485229"></a>

## WritePinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 50 · prototype

```
void WritePinholeModelJson(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485710)

Комментарий исходника

```
@brief Write Digital Humans Json camera file.
Write Digital Humans Json camera file format with pinhole camera model.
@param cameras
Vector of cameras with pinhole camera model.
```

<a id="sym-485230"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 60 · prototype

```
std::vector<CameraModelOpenCV<T>> ReadOpenCvModelXml(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485711)

Комментарий исходника

```
@brief Read Agisoft Metashape xml camera file.
Read Agisoft Metashape xml camera file format with OpenCV distortion as distortion
model (k1, k2, p1, p2, k3).
@param filename
String with file path.
```

<a id="sym-485231"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 69 · prototype

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelXml(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485712)

Комментарий исходника

```
@brief Read Agisoft Metashape xml camera file.
Read Agisoft Metashape xml camera file format with as Pinhole camera model.
@param filename
String with file path.
```

<a id="sym-485232"></a>

## WriteOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 82 · prototype

```
void WriteOpenCvModelXml(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485713)

<a id="sym-485233"></a>

## WritePinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/CameraIO.h, строка 94 · prototype

```
void WritePinholeModelXml(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485714)

<a id="sym-485234"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 39 · function

```
JsonElement::JsonElement()
```

AST · строки 39–40

```
39 Инициализирует — : m_type(JsonType::Null), m_container()
39 Пустое тело функции.
```

<a id="sym-485235"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 42 · function

```
JsonElement::JsonElement(JsonType type)
```

AST · строки 42–49

```
42 Инициализирует — : m_type(type)
43 Если (IsArray())
44   Записывает в m_container значение std::vector<JsonElement>()
46 Если (IsObject())
47   Записывает в m_container значение std::map<std::string, JsonElement>()
```

<a id="sym-485236"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 51 · function

```
JsonElement::JsonElement(int value)
```

AST · строки 51–52

```
51 Инициализирует — : m_type(JsonType::Int), m_container(static_cast<int64_t>(value))
51 Пустое тело функции.
```

<a id="sym-485237"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 54 · function

```
JsonElement::JsonElement(int64_t value)
```

AST · строки 54–55

```
54 Инициализирует — : m_type(JsonType::Int), m_container(value)
54 Пустое тело функции.
```

<a id="sym-485238"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 57 · function

```
JsonElement::JsonElement(double value)
```

AST · строки 57–58

```
57 Инициализирует — : m_type(JsonType::Double), m_container(value)
57 Пустое тело функции.
```

<a id="sym-485239"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 60 · function

```
JsonElement::JsonElement(const std::string & str)
```

AST · строки 60–61

```
60 Инициализирует — : m_type(JsonType::String), m_container(str)
60 Пустое тело функции.
```

<a id="sym-485240"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 63 · function

```
JsonElement::JsonElement(const char * str)
```

AST · строки 63–64

```
63 Инициализирует — : m_type(JsonType::String), m_container(str)
63 Пустое тело функции.
```

<a id="sym-485241"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 66 · function

```
JsonElement::JsonElement(std::vector<JsonElement> && array)
```

AST · строки 66–67

```
66 Инициализирует — : m_type(JsonType::Array), m_container(std::move(array))
66 Пустое тело функции.
```

<a id="sym-485242"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 69 · function

```
JsonElement::JsonElement(std::map<std::string,JsonElement> && object)
```

AST · строки 69–71

```
69 Инициализирует — : m_type(JsonType::Object), m_container(std::move( object))
70 Пустое тело функции.
```

<a id="sym-485243"></a>

## JsonElement::Obj

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 73 · function

```
JsonElement JsonElement::Obj()
```

Возвращает результат JsonElement с аргументами std::map<std::string, JsonElement>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает JsonElement(std::map<std::string, JsonElement>{})
```

<a id="sym-485244"></a>

## JsonElement::Arr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 74 · function

```
JsonElement JsonElement::Arr()
```

Возвращает результат JsonElement с аргументами std::vector<JsonElement>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает JsonElement(std::vector<JsonElement>{})
```

<a id="sym-485245"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 77 · function

```
JsonElement & JsonElement::Set(const std::string & key,T value)
```

Границы Ctags · строки 77–80

```
78 Вызывает Insert(key, JsonElement(std::move(value)))
79 Возвращает *this
```

<a id="sym-485246"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 82 · function

```
JsonElement && JsonElement::Set(const std::string & key,T value)
```

Границы Ctags · строки 82–85

```
83 Вызывает Insert(key, JsonElement(std::move(value)))
84 Возвращает std::move(*this)
```

<a id="sym-485247"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 87 · function

```
JsonElement & JsonElement::Set(const std::string & key,JsonElement element)
```

Границы Ctags · строки 87–90

```
88 Вызывает Insert(key, std::move(element))
89 Возвращает *this
```

<a id="sym-485248"></a>

## JsonElement::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 91 · function

```
JsonElement && JsonElement::Set(const std::string & key,JsonElement element)
```

Границы Ctags · строки 91–94

```
92 Вызывает Insert(key, std::move(element))
93 Возвращает std::move(*this)
```

<a id="sym-485249"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 97 · function

```
JsonElement & JsonElement::Add(T value)
```

Границы Ctags · строки 97–100

```
98 Вызывает Append(JsonElement(std::move(value)))
99 Возвращает *this
```

<a id="sym-485250"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 102 · function

```
JsonElement && JsonElement::Add(T value)
```

Границы Ctags · строки 102–105

```
103 Вызывает Append(JsonElement(std::move(value)))
104 Возвращает std::move(*this)
```

<a id="sym-485251"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 107 · function

```
JsonElement & JsonElement::Add(JsonElement element)
```

Границы Ctags · строки 107–110

```
108 Вызывает Append(std::move(element))
109 Возвращает *this
```

<a id="sym-485252"></a>

## JsonElement::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 111 · function

```
JsonElement && JsonElement::Add(JsonElement element)
```

Границы Ctags · строки 111–114

```
112 Вызывает Append(std::move(element))
113 Возвращает std::move(*this)
```

<a id="sym-485253"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 116 · function

```
JsonElement::JsonElement(bool value)
```

AST · строки 116–117

```
116 Инициализирует — : m_type(value ? JsonType::True : JsonType::False)
116 Пустое тело функции.
```

<a id="sym-485254"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 120 · function

```
JsonElement::JsonElement(const std::pair<T,T> & pair)
```

AST · строки 120–124

```
120 Инициализирует — : m_type(JsonType::Array)
121 Записывает в m_container значение std::vector<JsonElement>()
122 Вызывает Append(JsonElement(pair.first))
123 Вызывает Append(JsonElement(pair.second))
```

<a id="sym-485255"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 127 · function

```
JsonElement::JsonElement(const std::tuple<Types...> & tuple)
```

AST · строки 127–132

```
127 Инициализирует — : m_type(JsonType::Array)
128 Записывает в m_container значение std::vector<JsonElement>()
129 Вызывает std::apply([&](auto&&... arg) { (Append(JsonElement(arg)), ...); }, tuple)
```

<a id="sym-485256"></a>

## JsonElement::JsonElement::__anonc9400b7b0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 129 · function

```
JsonElement::JsonElement::__anonc9400b7b0102(auto&&... arg)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [&]
130 Операция — (Append(JsonElement(arg)), ...)
```

<a id="sym-485257"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 135 · function

```
JsonElement::JsonElement(const std::vector<T> & vec)
```

AST · строки 135–140

```
135 Инициализирует — : m_type(JsonType::Array)
136 Записывает в m_container значение std::vector<JsonElement>()
137 Перебор — for (const T& item : vec)
138   Вызывает Append(JsonElement(item))
```

<a id="sym-485258"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 143 · function

```
JsonElement::JsonElement(const std::map<std::string,T> & map)
```

AST · строки 143–148

```
143 Инициализирует — : m_type(JsonType::Object)
144 Записывает в m_container значение std::map<std::string, JsonElement>()
145 Перебор — for (const auto& [key, item] : map)
146   Вызывает Insert(key, JsonElement(item))
```

<a id="sym-485259"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 150 · prototype

```
JsonElement::JsonElement(const JsonElement &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485260"></a>

## JsonElement::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 151 · prototype

```
JsonElement & JsonElement::operator =(const JsonElement &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485261"></a>

## JsonElement::JsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 153 · function

```
JsonElement::JsonElement(JsonElement && other)
```

AST · строки 153–155

```
153 Инициализирует — : m_type(other.m_type), m_container(std::move(other.m_container))
154 Записывает в other.m_type значение JsonType::Null
```

<a id="sym-485262"></a>

## JsonElement::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 157 · function

```
JsonElement & JsonElement::operator =(JsonElement && other)
```

Границы Ctags · строки 157–164

```
158 Если (&other != this)
159   Записывает в m_type значение other.m_type
160   Записывает в m_container значение std::move(other.m_container)
161   Записывает в other.m_type значение JsonType::Null
163 Возвращает *this
```

<a id="sym-485263"></a>

## JsonElement::Type

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 166 · function

```
JsonType JsonElement::Type() const
```

AST · строки 166–168

```
167 Возвращает m_type
```

<a id="sym-485264"></a>

## JsonElement::IsNull

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 170 · function

```
bool JsonElement::IsNull() const
```

AST · строки 170–172

```
171 Возвращает (Type() == JsonType::Null)
```

<a id="sym-485265"></a>

## JsonElement::IsTrue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 174 · function

```
bool JsonElement::IsTrue() const
```

AST · строки 174–176

```
175 Возвращает (Type() == JsonType::True)
```

<a id="sym-485266"></a>

## JsonElement::IsFalse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 178 · function

```
bool JsonElement::IsFalse() const
```

AST · строки 178–180

```
179 Возвращает (Type() == JsonType::False)
```

<a id="sym-485267"></a>

## JsonElement::IsInt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 182 · function

```
bool JsonElement::IsInt() const
```

AST · строки 182–184

```
183 Возвращает (Type() == JsonType::Int)
```

<a id="sym-485268"></a>

## JsonElement::IsDouble

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 186 · function

```
bool JsonElement::IsDouble() const
```

AST · строки 186–188

```
187 Возвращает (Type() == JsonType::Double)
```

<a id="sym-485269"></a>

## JsonElement::IsNumber

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 190 · function

```
bool JsonElement::IsNumber() const
```

AST · строки 190–192

```
191 Возвращает IsInt() || IsDouble()
```

<a id="sym-485270"></a>

## JsonElement::IsString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 194 · function

```
bool JsonElement::IsString() const
```

AST · строки 194–196

```
195 Возвращает Type() == JsonType::String
```

<a id="sym-485271"></a>

## JsonElement::IsArray

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 198 · function

```
bool JsonElement::IsArray() const
```

AST · строки 198–200

```
199 Возвращает Type() == JsonType::Array
```

<a id="sym-485272"></a>

## JsonElement::IsObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 202 · function

```
bool JsonElement::IsObject() const
```

AST · строки 202–204

```
203 Возвращает Type() == JsonType::Object
```

<a id="sym-485273"></a>

## JsonElement::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 207 · function

```
T JsonElement::Value() const
```

AST · строки 207–209

```
208 Возвращает IsInt() ? T(std::get<int64_t>(m_container)) : T(std::get<double>(m_container))
```

<a id="sym-485274"></a>

## JsonElement::String

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 211 · function

```
std::string & JsonElement::String()
```

Границы Ctags · строки 211–211

```
211 Возвращает std::get<std::string>(m_container)
```

<a id="sym-485275"></a>

## JsonElement::String

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 212 · function

```
const std::string & JsonElement::String() const
```

Границы Ctags · строки 212–212

```
212 Возвращает std::get<std::string>(m_container)
```

<a id="sym-485276"></a>

## JsonElement::Array

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 214 · function

```
std::vector<JsonElement> & JsonElement::Array()
```

Границы Ctags · строки 214–214

```
214 Возвращает std::get<std::vector<JsonElement> >(m_container)
```

<a id="sym-485277"></a>

## JsonElement::Array

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 215 · function

```
const std::vector<JsonElement> & JsonElement::Array() const
```

Границы Ctags · строки 215–215

```
215 Возвращает std::get<std::vector<JsonElement> >(m_container)
```

<a id="sym-485278"></a>

## JsonElement::Object

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 217 · function

```
std::map<std::string,JsonElement> & JsonElement::Object()
```

Границы Ctags · строки 217–217

```
217 Возвращает std::get<std::map<std::string, JsonElement> >(m_container)
```

<a id="sym-485279"></a>

## JsonElement::Object

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 218 · function

```
const std::map<std::string,JsonElement> & JsonElement::Object() const
```

Границы Ctags · строки 218–218

```
218 Возвращает std::get<std::map<std::string, JsonElement> >(m_container)
```

<a id="sym-485280"></a>

## JsonElement::Boolean

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 220 · function

```
bool JsonElement::Boolean() const
```

AST · строки 220–227

```
221 Если (IsTrue())
222   Возвращает true
223 Иначе
223   Если (IsFalse())
224     Возвращает false
226 Вызывает CARBON_CRITICAL("json element does not represent a boolean value")
```

<a id="sym-485281"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 231 · function

```
T JsonElement::Get() const
```

AST · строки 231–233

```
232 Возвращает Get(typeHelper<T>())
```

<a id="sym-485282"></a>

## JsonElement::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 235 · function

```
size_t JsonElement::Size() const
```

AST · строки 235–243

```
236 Если (IsArray())
237   Возвращает Array().size()
239 Если (IsObject())
240   Возвращает Object().size()
242 Вызывает CARBON_CRITICAL("only array and object have a size")
```

<a id="sym-485283"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 245 · function

```
JsonElement & JsonElement::operator [](size_t index)
```

Границы Ctags · строки 245–253

```
246 Если (!IsArray())
247   Вызывает CARBON_CRITICAL("cannot index into json element as it is not an array")
249 Если (index >= Array().size())
250   Вызывает CARBON_CRITICAL("index out of bounds")
252 Возвращает Array()[index]
```

<a id="sym-485284"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 255 · function

```
const JsonElement & JsonElement::operator [](size_t index) const
```

Границы Ctags · строки 255–263

```
256 Если (!IsArray())
257   Вызывает CARBON_CRITICAL("cannot index into json element as it is not an array")
259 Если (index >= Array().size())
260   Вызывает CARBON_CRITICAL("index out of bounds")
262 Возвращает Array()[index]
```

<a id="sym-485285"></a>

## JsonElement::Append

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 265 · function

```
void JsonElement::Append(JsonElement && element)
```

AST · строки 265–270

```
266 Если (!IsArray())
267   Вызывает CARBON_CRITICAL("can only append elements to an array")
269 Вызывает Array().emplace_back(std::move(element))
```

<a id="sym-485286"></a>

## JsonElement::Contains

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 272 · function

```
bool JsonElement::Contains(const std::string & key) const
```

AST · строки 272–274

```
273 Возвращает (Object().find(key) != Object().end())
```

<a id="sym-485287"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 276 · function

```
const JsonElement & JsonElement::operator [](const std::string & key) const
```

Границы Ctags · строки 276–286

```
277 Если (!IsObject())
278   Вызывает CARBON_CRITICAL("cannot use key \"{}\" for json element as it is not an object", key)
280 Объявляет — auto it = Object().find(key);
281 Если (it != Object().end())
282   Возвращает it->second
283 Иначе
284   Вызывает CARBON_CRITICAL("no element with key \"{}\" in json object", key)
```

<a id="sym-485288"></a>

## JsonElement::operator []

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 288 · function

```
JsonElement & JsonElement::operator [](const std::string & key)
```

Границы Ctags · строки 288–298

```
289 Если (!IsObject())
290   Вызывает CARBON_CRITICAL("cannot use key \"{}\" for json element as it is not an object", key)
292 Объявляет — auto it = Object().find(key);
293 Если (it != Object().end())
294   Возвращает it->second
295 Иначе
296   Вызывает CARBON_CRITICAL("no element with key \"{}\" in json object", key)
```

<a id="sym-485289"></a>

## JsonElement::Map

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 300 · function

```
const std::map<std::string,JsonElement> & JsonElement::Map() const
```

Возвращает результат Object без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 300–302

```
301 Возвращает Object()
```

<a id="sym-485290"></a>

## JsonElement::Insert

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 304 · function

```
void JsonElement::Insert(const std::string & key,JsonElement && element)
```

AST · строки 304–309

```
305 Если (!IsObject())
306   Вызывает CARBON_CRITICAL("can only insert elements into an array")
308 Вызывает Object().try_emplace(key, std::move(element))
```

<a id="sym-485291"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 314 · prototype

```
T JsonElement::Get(typeHelper<T>) const
```

Комментарий исходника

```
! Generic Get function. B
```

<a id="sym-485292"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 318 · function

```
std::pair<S,T> JsonElement::Get(typeHelper<std::pair<S,T>>) const
```

AST · строки 318–326

```
319 Если (!IsArray())
320   Вызывает CARBON_CRITICAL("json element is not an array")
322 Если (Size() != 2)
323   Вызывает CARBON_CRITICAL("json element is not an array of size 2")
325 Возвращает {Array()[0].Get<S>(), Array()[1].Get<T>()}
```

<a id="sym-485293"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 330 · function

```
std::tuple<Types...> JsonElement::Get(typeHelper<std::tuple<Types...>>) const
```

AST · строки 330–344

```
331 Если (!IsArray())
332   Вызывает CARBON_CRITICAL("json element is not an array")
334 Если (Size() != std::tuple_size<std::tuple<Types ...> >::value)
335   Вызывает CARBON_CRITICAL("json element is not an array of size {}", std::tuple_size<std::tuple<Types ...> >::value)
338 Объявляет — std::tuple<Types ...> tupleOut;
339 Вызывает std::apply([&](auto&&... arg) { size_t i(0); ((arg = Array()[i++].Get<typename std::remove_reference<decltype(arg)>::type>()), ...); }, tupleOut)
343 Возвращает tupleOut
```

<a id="sym-485294"></a>

## JsonElement::Get::__anonc9400b7b0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 339 · function

```
JsonElement::Get::__anonc9400b7b0202(auto&&... arg)
```

Лямбда AST · строки 339–342

```
339 Захват лямбды — [&]
340 Объявляет — size_t i(0);
341 Операция — ((arg = Array()[i++].Get<typename std::remove_reference<decltype(arg)>::type>()), ...)
```

<a id="sym-485295"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 348 · function

```
std::vector<S> JsonElement::Get(typeHelper<std::vector<S>>) const
```

AST · строки 348–358

```
349 Если (!IsArray())
350   Вызывает CARBON_CRITICAL("json element is not an array")
352 Объявляет — std::vector<S> out;
353 Вызывает out.reserve(Size())
354 Перебор — for (const JsonElement& element : Array())
355   Вызывает out.push_back(element.template Get<S>())
357 Возвращает out
```

<a id="sym-485296"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 362 · function

```
std::map<std::string,S> JsonElement::Get(typeHelper<std::map<std::string,S>>) const
```

AST · строки 362–371

```
363 Если (!IsObject())
364   Вызывает CARBON_CRITICAL("json element is not an object")
366 Объявляет — std::map<std::string, S> out;
367 Перебор — for (const auto& [keyname, element] : Map())
368   Вызывает out.emplace(keyname, element.template Get<S>())
370 Возвращает out
```

<a id="sym-485297"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 379 · function

```
int JsonElement::Get(typeHelper<int>) const
```

Границы Ctags · строки 379–381

```
380 Возвращает Value<int>()
```

<a id="sym-485298"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 384 · function

```
int64_t JsonElement::Get(typeHelper<int64_t>) const
```

Границы Ctags · строки 384–386

```
385 Возвращает Value<int64_t>()
```

<a id="sym-485299"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 388 · function

```
size_t JsonElement::Get(typeHelper<size_t>) const
```

Границы Ctags · строки 388–390

```
389 Возвращает Value<size_t>()
```

<a id="sym-485300"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 392 · function

```
float JsonElement::Get(typeHelper<float>) const
```

Границы Ctags · строки 392–394

```
393 Возвращает Value<float>()
```

<a id="sym-485301"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 396 · function

```
double JsonElement::Get(typeHelper<double>) const
```

Границы Ctags · строки 396–398

```
397 Возвращает Value<double>()
```

<a id="sym-485302"></a>

## JsonElement::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 400 · function

```
std::string JsonElement::Get(typeHelper<std::string>) const
```

Возвращает результат String без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–402

```
401 Возвращает String()
```

<a id="sym-485303"></a>

## ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 404 · prototype

```
JsonElement ReadJson(const std::string & jsonString)
```

[Разбор связанной реализации](symbols-0486.md#sym-485734)

<a id="sym-485304"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 407 · prototype

```
std::string WriteJson(const JsonElement & json,int tabs=-1)
```

[Разбор связанной реализации](symbols-0486.md#sym-485738)

Комментарий исходника

```
! Write @p json to string. Set @p tabs to 0 or positive to pretty print with tabs and newlines.
```

<a id="sym-485305"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 410 · prototype

```
void WriteJson(std::ostream & stream,const JsonElement & element,int tabs=-1)
```

[Разбор связанной реализации](symbols-0486.md#sym-485737)

Комментарий исходника

```
! Write @p json to @p stream. Set @p tabs to 0 or positive to pretty print with tabs and newlines.
```

<a id="sym-485306"></a>

## DeepCopy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/JsonIO.h, строка 412 · function

```
JsonElement DeepCopy(const JsonElement & src)
```

AST · строки 412–412

```
412 Возвращает ReadJson(WriteJson(src))
```

<a id="sym-485307"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 19 · prototype

```
CARBON_NAMESPACE_BEGIN(CARBON_NPY_NAMESPACE)
```

[Разбор связанной реализации](symbols-0486.md#sym-485739)

<a id="sym-485308"></a>

## NPYHeader::DataTypeSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 29 · prototype

```
int NPYHeader::DataTypeSize() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485744)

<a id="sym-485309"></a>

## NPYHeader::IsType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 31 · function

```
bool NPYHeader::IsType()
```

AST · строки 31–31

```
31 Возвращает m_dataType == NpyTypeName<T>()
```

<a id="sym-485310"></a>

## SaveNPYRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 34 · prototype

```
void SaveNPYRaw(std::ostream & out,const NPYHeader & header,const uint8_t * data,size_t dataSize)
```

[Разбор связанной реализации](symbols-0486.md#sym-485746)

<a id="sym-485311"></a>

## SaveNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 36 · function

```
void SaveNPY(std::ostream & out,const NPYHeader & header,const std::vector<T> & data)
```

AST · строки 36–39

```
38 Вызывает SaveNPYRaw(out, header, (const uint8_t*)data.data(), sizeof(T) * data.size())
```

<a id="sym-485312"></a>

## SaveNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 40 · function

```
void SaveNPY(const std::string & filename,const NPYHeader & header,const std::vector<T> & data)
```

AST · строки 40–44

```
42 Объявляет — std::ofstream out(filename, std::ios::binary);
43 Вызывает SaveNPY(out, header, data)
```

<a id="sym-485313"></a>

## SaveMatrixAsNpy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 47 · function

```
void SaveMatrixAsNpy(std::ostream & out,const Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 47–54

```
49 Объявляет — NPYHeader vertices_header;
50 Записывает в vertices_header.m_dataType значение NpyTypeName<T>()
51 Записывает в vertices_header.m_shape значение { int(matrix.rows()), int(matrix.cols()) }
52 Записывает в vertices_header.m_fortranOrder значение (MatrixOrder == Eigen::ColMajor) ? true : false
53 Вызывает SaveNPYRaw(out, vertices_header, (const uint8_t*)matrix.data(), sizeof(T) * matrix.size())
```

<a id="sym-485314"></a>

## SaveMatrixAsNpy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 57 · function

```
void SaveMatrixAsNpy(const std::string & filename,const Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 57–67

```
59 Объявляет — constexpr size_t kFileIoBufferSize = 256 * 1024;
60 Объявляет — std::vector<char> buffer(kFileIoBufferSize);
62 Объявляет — std::ofstream out(filename, std::ios::binary);
63 Вызывает out.rdbuf()->pubsetbuf(buffer.data(), buffer.size())
64 Вызывает SaveMatrixAsNpy(out, matrix)
65 Вызывает out.close()
```

<a id="sym-485315"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 69 · prototype

```
void LoadNPYRawHeader(const std::vector<char> & htxt,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0486.md#sym-485747)

<a id="sym-485316"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 70 · prototype

```
void LoadNPYRawHeader(std::istream & in,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0486.md#sym-485748)

<a id="sym-485317"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 71 · prototype

```
void LoadNPYRawData(std::istream & in,const NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0486.md#sym-485749)

<a id="sym-485318"></a>

## LoadNPYRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 72 · prototype

```
void LoadNPYRaw(std::istream & in,NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0486.md#sym-485750)

<a id="sym-485319"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 74 · prototype

```
void LoadNPYRawHeader(FILE * pFile,NPYHeader & header)
```

[Разбор связанной реализации](symbols-0486.md#sym-485751)

<a id="sym-485320"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 75 · prototype

```
void LoadNPYRawData(FILE * pFile,const NPYHeader & header,std::vector<uint8_t> & data)
```

[Разбор связанной реализации](symbols-0486.md#sym-485752)

<a id="sym-485321"></a>

## LoadNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 78 · function

```
void LoadNPY(std::istream & in,NPYHeader & header,std::vector<T> & data)
```

AST · строки 78–88

```
80 Объявляет — std::vector<uint8_t> rawData;
81 Вызывает LoadNPYRaw(in, header, rawData)
82 Если (!header.IsType<T>())
84   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
86 Вызывает data.resize(rawData.size() / sizeof(T))
87 Вызывает std::memcpy(data.data(), rawData.data(), rawData.size())
```

<a id="sym-485322"></a>

## LoadNPY

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 91 · function

```
void LoadNPY(const std::string & filename,NPYHeader & header,std::vector<T> & data)
```

AST · строки 91–95

```
93 Объявляет — std::ifstream in(filename, std::ios::binary);
94 Вызывает LoadNPY(in, header, data)
```

<a id="sym-485323"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 98 · function

```
void LoadMatrixFromNpy(std::istream & in,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 98–149

```
100 Объявляет — NPYHeader header;
101 Вызывает LoadNPYRawHeader(in, header)
103 Объявляет — const int rows = header.m_shape[0];
104 Объявляет — int cols = 1;
105 Если (header.m_shape.size() > 1)
107   Записывает в cols значение header.m_shape[1]
109 Если (R >= 0)
111   Если (rows != R)
113     Вызывает CARBON_CRITICAL("Npy error: number of rows expected to be {}, but got {}", R, rows)
116 Если (C >= 0)
118   Если (cols != C)
120     Вызывает CARBON_CRITICAL("Npy error: number of cols expected to be {}, but got {}", C, cols)
124 Если (!header.IsType<T>())
126   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
129 Вызывает matrix.resize(rows, cols)
131 Если ((header.m_fortranOrder && MatrixOrder == Eigen::ColMajor) || (!header.m_fortranOrder && MatrixOrder == Eigen::RowMajor))
134   Вызывает in.read((char*)matrix.data(), rows * cols * sizeof(T))
136 Иначе
136   Если (header.m_fortranOrder)
138     Объявляет — Eigen::Matrix<T, -1, -1> tmpMatrix(rows, cols);
139     Вызывает in.read((char*)tmpMatrix.data(), rows * cols * sizeof(T))
140     Записывает в matrix значение tmpMatrix
142   Иначе
144     Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> tmpMatrix(rows, cols);
145     Вызывает in.read((char*)tmpMatrix.data(), rows * cols * sizeof(T))
146     Записывает в matrix значение tmpMatrix
148 Если (!in)
148   Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
```

<a id="sym-485324"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 153 · function

```
void LoadMatrixFromNpy(FILE * pFile,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

AST · строки 153–203

```
155 Объявляет — NPYHeader header;
156 Вызывает LoadNPYRawHeader(pFile, header)
158 Объявляет — const int rows = header.m_shape[0];
159 Объявляет — int cols = 1;
160 Если (header.m_shape.size() > 1)
162   Записывает в cols значение header.m_shape[1]
164 Если (R >= 0)
166   Если (rows != R)
168     Вызывает CARBON_CRITICAL("Npy error: number of rows expected to be {}, but got {}", R, rows)
171 Если (C >= 0)
173   Если (cols != C)
175     Вызывает CARBON_CRITICAL("Npy error: number of cols expected to be {}, but got {}", C, cols)
179 Если (!header.IsType<T>())
181   Вызывает CARBON_CRITICAL("Incorrect type T: npy contains {}, but {} was requested.", header.m_dataType, NpyTypeName<T>())
184 Вызывает matrix.resize(rows, cols)
186 Если ((header.m_fortranOrder && MatrixOrder == Eigen::ColMajor) || (!header.m_fortranOrder && MatrixOrder == Eigen::RowMajor))
189   Если (fread((char*)matrix.data(), 1, rows * cols * sizeof(T), pFile) != (size_t)rows * cols * sizeof(T))
191     Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
194 Иначе
196   Объявляет — Eigen::Matrix<T, -1, -1, MatrixOrder == Eigen::RowMajor ? Eigen::ColMajor : Eigen::RowMajor> tmpMatrix(rows, cols);
197   Если (fread((char*)tmpMatrix.data(), 1, rows * cols * sizeof(T), pFile) != (size_t)rows * cols * sizeof(T))
199     Вызывает CARBON_CRITICAL("Failed to read matrix from npy")
201   Записывает в matrix значение tmpMatrix
```

<a id="sym-485325"></a>

## LoadMatrixFromNpy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/NpyFileFormat.h, строка 206 · function

```
void LoadMatrixFromNpy(const std::string & filename,Eigen::Matrix<T,R,C,MatrixOrder> & matrix)
```

Текст тела в диапазоне Ctags · строки 206–218

```
208 Строка реализации — FILE* pFile = nullptr;
209 Директива препроцессора — #ifdef _MSC_VER
210 Условие в исходнике — if (fopen_s(&pFile, filename.c_str(), "rb") == 0 && pFile != nullptr) {
211 Директива препроцессора — #else
212 Строка реализации — pFile = fopen(filename.c_str(), "rb");
213 Условие в исходнике — if (pFile) {
214 Директива препроцессора — #endif
215 Строка реализации — LoadMatrixFromNpy(pFile, matrix);
216 Строка реализации — fclose(pFile);
```

<a id="sym-485326"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-485327"></a>

## ReadFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 23 · prototype

```
std::string ReadFile(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485755)

Комментарий исходника

```
@brief Reads all data in @p filename and returns it as std::string.
@return std::string with all data in the file.
@throw std::runtime_error if the file cannot be opened.
```

<a id="sym-485328"></a>

## FileExists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 30 · prototype

```
bool FileExists(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485754)

Комментарий исходника

```
@brief Check if the @p filename exists.
@return bool indicating if the file exists. False if filename is greater than max filename length.
@throw std::filesystem::filesystem_error upon error.
```

<a id="sym-485329"></a>

## WriteFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 36 · prototype

```
void WriteFile(const std::string & filename,const std::string & data)
```

[Разбор связанной реализации](symbols-0486.md#sym-485756)

Комментарий исходника

```
@brief Writes @p data to file @p filename.
@throw std::runtime_error if the file could not be written.
```

<a id="sym-485330"></a>

## ThrowReadFileErrorWithInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 42 · prototype

```
void ThrowReadFileErrorWithInfo(const std::string & filename)
```

[Разбор связанной реализации](symbols-0486.md#sym-485757)

Комментарий исходника

```
@brief Throw file reading error with troubleshooting information if the file reading fails  
@throw std::runtime_error if the file cannot be opened.
```

<a id="sym-485331"></a>

## GetUsername

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/Utils.h, строка 47 · prototype

```
std::string GetUsername()
```

[Разбор связанной реализации](symbols-0486.md#sym-485758)

Комментарий исходника

```
@return The username as read from the environment.
```

<a id="sym-485332"></a>

## XMLElement::XMLElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 22 · function

```
XMLElement::XMLElement(const std::string & name)
```

AST · строки 22–23

```
22 Инициализирует — : m_name(name)
22 Пустое тело функции.
```

<a id="sym-485333"></a>

## XMLElement::AddChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 26 · function

```
XMLElement & XMLElement::AddChild(const std::string & childName)
```

Границы Ctags · строки 26–29

```
27 Вызывает m_children.emplace_back(std::make_unique<XMLElement>(childName))
28 Возвращает *m_children.back()
```

<a id="sym-485334"></a>

## XMLElement::Name

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 31 · function

```
const std::string & XMLElement::Name() const
```

Границы Ctags · строки 31–33

```
32 Возвращает m_name
```

<a id="sym-485335"></a>

## XMLElement::SetText

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 35 · function

```
void XMLElement::SetText(const std::string & text)
```

Выполняет присваивание m_text из text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–37

```
36 Записывает в m_text значение text
```

<a id="sym-485336"></a>

## XMLElement::Text

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 39 · function

```
const std::string & XMLElement::Text() const
```

Границы Ctags · строки 39–41

```
40 Возвращает m_text
```

<a id="sym-485337"></a>

## XMLElement::AddAttribute

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 43 · function

```
void XMLElement::AddAttribute(const std::string & attributeName,const std::string & attributeValue)
```

AST · строки 43–45

```
44 Записывает в m_attributes[attributeName] значение attributeValue
```

<a id="sym-485338"></a>

## XMLElement::Attribute

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 47 · function

```
const std::string & XMLElement::Attribute(const std::string & attributeName) const
```

Границы Ctags · строки 47–54

```
48 Объявляет — auto it = m_attributes.find(attributeName);
49 Если (it != m_attributes.end())
50   Возвращает it->second
51 Иначе
52   Вызывает CARBON_CRITICAL("no attribute {} in element {}", attributeName, m_name)
```

<a id="sym-485339"></a>

## XMLElement::Attributes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 56 · function

```
const std::map<std::string,std::string> & XMLElement::Attributes() const
```

Границы Ctags · строки 56–58

```
57 Возвращает m_attributes
```

<a id="sym-485340"></a>

## XMLElement::Children

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 60 · function

```
const std::vector<std::unique_ptr<XMLElement>> & XMLElement::Children() const
```

Границы Ctags · строки 60–62

```
61 Возвращает m_children
```

<a id="sym-485341"></a>

## XMLElement::ChildrenWithName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 65 · function

```
std::vector<XMLElement * > XMLElement::ChildrenWithName(const std::string & childName)
```

AST · строки 65–73

```
66 Объявляет — std::vector<XMLElement*> elements;
67 Перебор — for (const auto& child : m_children)
68   Если (child->Name() == childName)
69     Вызывает elements.push_back(child.get())
72 Возвращает elements
```

<a id="sym-485342"></a>

## XMLElement::UniqueChild

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 81 · function

```
XMLElement * XMLElement::UniqueChild(const std::string & childName)
```

AST · строки 81–91

```
82 Объявляет — std::vector<XMLElement*> allChildren = ChildrenWithName(childName);
83 Если (allChildren.size() == 1)
84   Возвращает allChildren[0]
86 Если (failIfNotUnique)
87   Вызывает CARBON_CRITICAL("{} is not a single child of {}", childName, m_name)
88 Иначе
89   Возвращает nullptr
```

<a id="sym-485343"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 102 · prototype

```
void WriteXML(std::ostream & out,const XMLElement & element)
```

[Разбор связанной реализации](symbols-0486.md#sym-485802)

Комментарий исходника

```
! Writes the XML element to @p output
```

<a id="sym-485344"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 105 · prototype

```
std::string WriteXML(const XMLElement & element)
```

[Разбор связанной реализации](symbols-0486.md#sym-485803)

Комментарий исходника

```
! Writes the XML element to std::string.
```

<a id="sym-485345"></a>

## ReadXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/io/XmlIO.h, строка 108 · prototype

```
XMLElement ReadXML(const std::string & xmlData)
```

[Разбор связанной реализации](symbols-0486.md#sym-485809)

Комментарий исходника

```
! Reads XML data from @p xmlData and @returns it as XMLElemen.
```

<a id="sym-485346"></a>

## SimdTypeBase::Alignment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 16 · function

```
int SimdTypeBase::Alignment()
```

AST · строки 16–16

```
16 Возвращает sizeof(T) * C
```

<a id="sym-485347"></a>

## SimdTypeBase::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 17 · function

```
int SimdTypeBase::Size()
```

AST · строки 17–17

```
17 Возвращает C
```

<a id="sym-485348"></a>

## SimdTypeBase::Pad

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 18 · function

```
int SimdTypeBase::Pad(int n)
```

AST · строки 18–18

```
18 Возвращает (n % Size()) ? (n + Size() - (n % Size())) : n
```

<a id="sym-485349"></a>

## Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 24 · prototype

```
_SimdType<T,C> Abs(const _SimdType<T,C> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-485350"></a>

## Min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 25 · prototype

```
_SimdType<T,C> Min(const _SimdType<T,C> & value1,const _SimdType<T,C> & value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-485351"></a>

## Max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 26 · prototype

```
_SimdType<T,C> Max(const _SimdType<T,C> & value1,const _SimdType<T,C> & value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-485352"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 27 · prototype

```
_SimdType<T,C> Sqrt(const _SimdType<T,C> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-485353"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 33 · function

```
_SimdType::_SimdType(bool value)
```

AST · строки 33–33

```
33 Инициализирует — : vec(value)
33 Пустое тело функции.
```

<a id="sym-485354"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 34 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 34–34

```
34 Записывает в ptr[0] значение int(vec)
```

<a id="sym-485355"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 35 · function

```
bool _SimdType::Any() const
```

AST · строки 35–35

```
35 Возвращает vec
```

<a id="sym-485356"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 42 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485357"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 43 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 43–43

```
43 Инициализирует — : vec(value)
43 Пустое тело функции.
```

<a id="sym-485358"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 44 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485359"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 45 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485360"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 46 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485361"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 47 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485362"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 48 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485363"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 50 · function

```
_SimdType _SimdType::Zero()
```

Возвращает результат _SimdType с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает _SimdType(0)
```

<a id="sym-485364"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 51 · function

```
void _SimdType::SetZero()
```

Выполняет присваивание vec из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в vec значение 0
```

<a id="sym-485365"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 52 · function

```
void _SimdType::Set(int value)
```

Выполняет присваивание vec из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в vec значение value
```

<a id="sym-485366"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 53 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 53–53

```
53 Записывает в vec значение ptr[0]
```

<a id="sym-485367"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 54 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 54–54

```
54 Записывает в *ptr значение vec
```

<a id="sym-485368"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 55 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 55–55

```
55 Возвращает _SimdType{ vec + other.vec }
```

<a id="sym-485369"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 56 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 56–56

```
56 Возвращает _SimdType{ vec - other.vec }
```

<a id="sym-485370"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 57 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 57–57

```
57 Возвращает _SimdType{ vec * other.vec }
```

<a id="sym-485371"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 58 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 58–58

```
58 Возвращает _SimdType{ vec / other.vec }
```

<a id="sym-485372"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 59 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 59–59

```
59 Обновляет vec операцией += с other.vec
59 Возвращает *this
```

<a id="sym-485373"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 60 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 60–60

```
60 Обновляет vec операцией -= с other.vec
60 Возвращает *this
```

<a id="sym-485374"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 61 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 61–61

```
61 Обновляет vec операцией *= с other.vec
61 Возвращает *this
```

<a id="sym-485375"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 62 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 62–62

```
62 Обновляет vec операцией /= с other.vec
62 Возвращает *this
```

<a id="sym-485376"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 65 · prototype

```
_SimdType<S,1> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485377"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 68 · prototype

```
_SimdType<S,1> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485378"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 76 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485379"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 77 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 77–77

```
77 Инициализирует — : vec(value)
77 Пустое тело функции.
```

<a id="sym-485380"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 78 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485381"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 79 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485382"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 80 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485383"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 81 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485384"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 82 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485385"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 84 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 84–84

```
84 Возвращает _SimdType{ 0.0f }
```

<a id="sym-485386"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 85 · function

```
void _SimdType::SetZero()
```

Выполняет присваивание vec из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в vec значение 0.0f
```

<a id="sym-485387"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 86 · function

```
void _SimdType::Set(float value)
```

Выполняет присваивание vec из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в vec значение value
```

<a id="sym-485388"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 87 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 87–87

```
87 Записывает в vec значение *ptr
```

<a id="sym-485389"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 88 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

AST · строки 88–88

```
88 Записывает в *ptr значение vec
```

<a id="sym-485390"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 89 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec + other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает _SimdType(vec + other.vec)
```

<a id="sym-485391"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 90 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec - other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает _SimdType(vec - other.vec)
```

<a id="sym-485392"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 91 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec * other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает _SimdType(vec * other.vec)
```

<a id="sym-485393"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 92 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

Возвращает результат _SimdType с аргументами vec / other.vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает _SimdType(vec / other.vec)
```

<a id="sym-485394"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 93 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 93–93

```
93 Обновляет vec операцией += с other.vec
93 Возвращает *this
```

<a id="sym-485395"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 94 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 94–94

```
94 Обновляет vec операцией -= с other.vec
94 Возвращает *this
```

<a id="sym-485396"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 95 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 95–95

```
95 Обновляет vec операцией *= с other.vec
95 Возвращает *this
```

<a id="sym-485397"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 96 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 96–96

```
96 Обновляет vec операцией /= с other.vec
96 Возвращает *this
```

<a id="sym-485398"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 97 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 97–97

```
97 Возвращает _SimdType{ 1.0f / vec }
```

<a id="sym-485399"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 98 · function

```
float _SimdType::HorizontalSum() const
```

AST · строки 98–98

```
98 Возвращает vec
```

<a id="sym-485400"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 99 · function

```
_SimdType _SimdType::Square() const
```

AST · строки 99–99

```
99 Возвращает _SimdType{ vec * vec }
```

<a id="sym-485401"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 100 · function

```
_SimdType<float,1> _SimdType::ConditionalMove(const _SimdType<bool,1> & mask) const
```

AST · строки 100–103

```
102 Возвращает mask.vec ? _SimdType<float, 1>{ vec } : _SimdType<float, 1>(0.0f)
```

<a id="sym-485402"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 106 · prototype

```
_SimdType<S,1> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485403"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 109 · prototype

```
_SimdType<S,1> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485404"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 112 · function

```
_SimdType<float,1> _SimdType::ValueCast() const
```

Границы Ctags · строки 112–112

```
112 Возвращает _SimdType<float, 1>{ static_cast<float>(vec) }
```

<a id="sym-485405"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 113 · function

```
_SimdType<int,1> _SimdType::ValueCast() const
```

Границы Ctags · строки 113–113

```
113 Возвращает _SimdType<int, 1>{ static_cast<int>(vec) }
```

<a id="sym-485406"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 119 · function

```
_SimdType<float,1> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 119–119

```
119 Возвращает _SimdType<float, 1>{ *(reinterpret_cast<const float*>(&vec)) }
```

<a id="sym-485407"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 120 · function

```
_SimdType<int,1> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 120–120

```
120 Возвращает _SimdType<int, 1>{ *(reinterpret_cast<const int*>(&vec)) }
```

<a id="sym-485408"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 125 · function

```
_SimdType<bool,1> operator &&(const _SimdType<bool,1> & a,const _SimdType<bool,1> & b)
```

AST · строки 125–125

```
125 Возвращает _SimdType<bool, 1>{ a.vec && b.vec }
```

<a id="sym-485409"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 126 · function

```
_SimdType<bool,1> operator ||(const _SimdType<bool,1> & a,const _SimdType<bool,1> & b)
```

AST · строки 126–126

```
126 Возвращает _SimdType<bool, 1>{ a.vec || b.vec }
```

<a id="sym-485410"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 128 · function

```
_SimdType<bool,1> operator ==(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 128–128

```
128 Возвращает _SimdType<bool, 1>{ a.vec == b.vec }
```

<a id="sym-485411"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 129 · function

```
_SimdType<bool,1> operator !=(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 129–129

```
129 Возвращает _SimdType<bool, 1>{ a.vec != b.vec }
```

<a id="sym-485412"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 130 · function

```
_SimdType<bool,1> operator <=(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 130–130

```
130 Возвращает _SimdType<bool, 1>{ a.vec <= b.vec }
```

<a id="sym-485413"></a>

## operator <

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 131 · function

```
_SimdType<bool,1> operator <(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 131–131

```
131 Возвращает _SimdType<bool, 1>{ a.vec < b.vec }
```

<a id="sym-485414"></a>

## operator >

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 132 · function

```
_SimdType<bool,1> operator >(const _SimdType<T,1> & a,const _SimdType<T,1> & b)
```

AST · строки 132–132

```
132 Возвращает _SimdType<bool, 1>{ a.vec > b.vec }
```

<a id="sym-485415"></a>

## Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 134 · function

```
_SimdType<float,1> Abs(const _SimdType<float,1> & value)
```

AST · строки 134–134

```
134 Возвращает _SimdType<float, 1>{ std::abs(value.vec) }
```

<a id="sym-485416"></a>

## Min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 135 · function

```
_SimdType<float,1> Min(const _SimdType<float,1> & value1,const _SimdType<float,1> & value2)
```

AST · строки 135–140

```
137 Возвращает _SimdType<float, 1>{ std::min( value1.vec, value2.vec) }
```

<a id="sym-485417"></a>

## Max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 142 · function

```
_SimdType<float,1> Max(const _SimdType<float,1> & value1,const _SimdType<float,1> & value2)
```

AST · строки 142–147

```
144 Возвращает _SimdType<float, 1>{ std::max( value1.vec, value2.vec) }
```

<a id="sym-485418"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 149 · function

```
_SimdType<float,1> Sqrt(const _SimdType<float,1> & value)
```

AST · строки 149–149

```
149 Возвращает _SimdType<float, 1>{ std::sqrt(value.vec) }
```

<a id="sym-485419"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 158 · function

```
_SimdType::_SimdType(simde__m128i && vec)
```

AST · строки 158–158

```
158 Инициализирует — : vec(vec)
158 Пустое тело функции.
```

<a id="sym-485420"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 159 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 159–159

```
159 Вызывает simde_mm_store_si128((simde__m128i*)ptr, vec)
```

<a id="sym-485421"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 160 · function

```
bool _SimdType::Any() const
```

AST · строки 160–160

```
160 Возвращает static_cast<bool>(simde_mm_movemask_ps(simde_mm_castsi128_ps(vec)))
```

<a id="sym-485422"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 168 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485423"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 169 · function

```
_SimdType::_SimdType(simde__m128i && vec)
```

AST · строки 169–169

```
169 Инициализирует — : vec(vec)
169 Пустое тело функции.
```

<a id="sym-485424"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 170 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 170–170

```
170 Инициализирует — : vec(simde_mm_set1_epi32(value))
170 Пустое тело функции.
```

<a id="sym-485425"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 171 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485426"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 172 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485427"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 173 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485428"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 174 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 174–174

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485429"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 175 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485430"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 177 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 177–177

```
177 Возвращает { simde_mm_setzero_si128() }
```

<a id="sym-485431"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 178 · function

```
void _SimdType::SetZero()
```

AST · строки 178–178

```
178 Записывает в vec значение simde_mm_setzero_si128()
```

<a id="sym-485432"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 179 · function

```
void _SimdType::Set(int value)
```

AST · строки 179–179

```
179 Записывает в vec значение simde_mm_set1_epi32 (value)
```

<a id="sym-485433"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 180 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 180–180

```
180 Записывает в vec значение simde_mm_load_si128((const simde__m128i*)ptr)
```

<a id="sym-485434"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 181 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 181–181

```
181 Вызывает simde_mm_store_si128((simde__m128i*)ptr, vec)
```

<a id="sym-485435"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 182 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 182–182

```
182 Возвращает { simde_mm_add_epi32(vec, other.vec) }
```

<a id="sym-485436"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 183 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 183–183

```
183 Возвращает { simde_mm_sub_epi32(vec, other.vec) }
```

<a id="sym-485437"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 184 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 184–184

```
184 Возвращает { mul_epi32_sse2(vec, other.vec) }
```

<a id="sym-485438"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 186 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 186–186

```
186 Записывает в vec значение simde_mm_add_epi32(vec, other.vec)
186 Возвращает *this
```

<a id="sym-485439"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 187 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 187–187

```
187 Записывает в vec значение simde_mm_sub_epi32(vec, other.vec)
187 Возвращает *this
```

<a id="sym-485440"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 188 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 188–188

```
188 Записывает в vec значение mul_epi32_sse2(vec, other.vec)
188 Возвращает *this
```

<a id="sym-485441"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 192 · prototype

```
_SimdType<S,4> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485442"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 195 · prototype

```
_SimdType<S,4> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485443"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 203 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485444"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 204 · function

```
_SimdType::_SimdType(simde__m128 && vec)
```

AST · строки 204–204

```
204 Инициализирует — : vec(vec)
204 Пустое тело функции.
```

<a id="sym-485445"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 205 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 205–205

```
205 Инициализирует — : vec(simde_mm_set1_ps(value))
205 Пустое тело функции.
```

<a id="sym-485446"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 206 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485447"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 207 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 207–207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485448"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 208 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485449"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 209 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 209–209

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485450"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 210 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485451"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 212 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 212–212

```
212 Возвращает { simde_mm_setzero_ps() }
```

<a id="sym-485452"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 213 · function

```
void _SimdType::SetZero()
```

AST · строки 213–213

```
213 Записывает в vec значение simde_mm_setzero_ps()
```

<a id="sym-485453"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 214 · function

```
void _SimdType::Set(float value)
```

AST · строки 214–214

```
214 Записывает в vec значение simde_mm_set1_ps(value)
```

<a id="sym-485454"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 215 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 215–215

```
215 Записывает в vec значение simde_mm_load_ps(ptr)
```

<a id="sym-485455"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 216 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

Передаёт управление simde_mm_store_ps с аргументами ptr, vec. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает simde_mm_store_ps(ptr, vec)
```

<a id="sym-485456"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 217 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 217–217

```
217 Возвращает { simde_mm_add_ps(vec, other.vec) }
```

<a id="sym-485457"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 218 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 218–218

```
218 Возвращает { simde_mm_sub_ps(vec, other.vec) }
```

<a id="sym-485458"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 219 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 219–219

```
219 Возвращает { simde_mm_mul_ps(vec, other.vec) }
```

<a id="sym-485459"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 220 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 220–220

```
220 Возвращает { simde_mm_div_ps(vec, other.vec) }
```

<a id="sym-485460"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 221 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 221–221

```
221 Записывает в vec значение simde_mm_add_ps(vec, other.vec)
221 Возвращает *this
```

<a id="sym-485461"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 222 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 222–222

```
222 Записывает в vec значение simde_mm_sub_ps(vec, other.vec)
222 Возвращает *this
```

<a id="sym-485462"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 223 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 223–223

```
223 Записывает в vec значение simde_mm_mul_ps(vec, other.vec)
223 Возвращает *this
```

<a id="sym-485463"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 224 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 224–224

```
224 Записывает в vec значение simde_mm_div_ps(vec, other.vec)
224 Возвращает *this
```

<a id="sym-485464"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 225 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 225–225

```
225 Возвращает { simde_mm_rcp_ps(vec) }
```

<a id="sym-485465"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 226 · function

```
float _SimdType::HorizontalSum() const
```

Возвращает результат TITAN_NAMESPACE::HorizontalSum с аргументами vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TITAN_NAMESPACE::HorizontalSum(vec)
```

<a id="sym-485466"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 227 · function

```
_SimdType _SimdType::Square() const
```

Возвращает результат simde_mm_mul_ps с аргументами vec, vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает simde_mm_mul_ps(vec, vec)
```

<a id="sym-485467"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 228 · function

```
_SimdType<float,4> _SimdType::ConditionalMove(const _SimdType<bool,4> & mask) const
```

AST · строки 228–228

```
228 Возвращает { simde_mm_and_ps(simde_mm_castsi128_ps(mask.vec), vec) }
```

<a id="sym-485468"></a>

## _SimdType::Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 229 · function

```
_SimdType<float,4> _SimdType::Abs() const
```

AST · строки 229–229

```
229 Возвращает _SimdType<float, 4>{ simde_mm_max_ps(simde_mm_sub_ps(simde_mm_setzero_ps(), vec), vec) }
```

<a id="sym-485469"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 232 · prototype

```
_SimdType<S,4> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485470"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 235 · prototype

```
_SimdType<S,4> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485471"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 239 · function

```
_SimdType<float,4> _SimdType::ValueCast() const
```

Границы Ctags · строки 239–239

```
239 Возвращает _SimdType<float, 4>{ simde_mm_cvtepi32_ps(vec) }
```

<a id="sym-485472"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 240 · function

```
_SimdType<int,4> _SimdType::ValueCast() const
```

Границы Ctags · строки 240–244

```
243 Возвращает _SimdType<int, 4>{ simde_mm_cvtps_epi32(((*this) - _SimdType(0.5f)).vec) }
```

<a id="sym-485473"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 246 · function

```
_SimdType<float,4> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 246–246

```
246 Возвращает _SimdType<float, 4>{ simde_mm_castsi128_ps(vec) }
```

<a id="sym-485474"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 247 · function

```
_SimdType<int,4> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 247–247

```
247 Возвращает _SimdType<int, 4>{ simde_mm_castps_si128(vec) }
```

<a id="sym-485475"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 249 · function

```
_SimdType<bool,4> operator &&(const _SimdType<bool,4> & a,const _SimdType<bool,4> & b)
```

AST · строки 249–249

```
249 Возвращает { simde_mm_and_si128(a.vec, b.vec) }
```

<a id="sym-485476"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 250 · function

```
_SimdType<bool,4> operator ||(const _SimdType<bool,4> & a,const _SimdType<bool,4> & b)
```

AST · строки 250–250

```
250 Возвращает { simde_mm_or_si128(a.vec, b.vec) }
```

<a id="sym-485477"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 252 · function

```
_SimdType<bool,4> operator ==(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 252–252

```
252 Возвращает _SimdType<bool, 4>{ simde_mm_cmpeq_epi32(a.vec, b.vec) }
```

<a id="sym-485478"></a>

## operator >

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 253 · function

```
_SimdType<bool,4> operator >(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 253–253

```
253 Возвращает _SimdType<bool, 4>{ simde_mm_cmpgt_epi32(a.vec, b.vec) }
```

<a id="sym-485479"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 254 · function

```
_SimdType<bool,4> operator <=(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 254–254

```
254 Возвращает (b > a) || (a == b)
```

<a id="sym-485480"></a>

## operator <

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 255 · function

```
_SimdType<bool,4> operator <(const _SimdType<int,4> & a,const _SimdType<int,4> & b)
```

AST · строки 255–255

```
255 Возвращает (b > a)
```

<a id="sym-485481"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 257 · function

```
_SimdType<bool,4> operator ==(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 257–259

```
258 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpeq_ps(a.vec, b.vec)) }
```

<a id="sym-485482"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 260 · function

```
_SimdType<bool,4> operator !=(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 260–262

```
261 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpneq_ps(a.vec, b.vec)) }
```

<a id="sym-485483"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 263 · function

```
_SimdType<bool,4> operator <=(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 263–265

```
264 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmple_ps(a.vec, b.vec)) }
```

<a id="sym-485484"></a>

## operator <

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 266 · function

```
_SimdType<bool,4> operator <(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 266–268

```
267 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmplt_ps(a.vec, b.vec)) }
```

<a id="sym-485485"></a>

## operator >

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 269 · function

```
_SimdType<bool,4> operator >(const _SimdType<float,4> & a,const _SimdType<float,4> & b)
```

AST · строки 269–271

```
270 Возвращает _SimdType<bool, 4>{ simde_mm_castps_si128(simde_mm_cmpgt_ps(a.vec, b.vec)) }
```

<a id="sym-485486"></a>

## Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 273 · function

```
_SimdType<float,4> Abs(const _SimdType<float,4> & value)
```

Возвращает результат value.Abs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает value.Abs()
```

<a id="sym-485487"></a>

## Min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 274 · function

```
_SimdType<float,4> Min(const _SimdType<float,4> & value1,const _SimdType<float,4> & value2)
```

AST · строки 274–279

```
276 Возвращает _SimdType<float, 4>{ simde_mm_min_ps( value1.vec, value2.vec) }
```

<a id="sym-485488"></a>

## Max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 281 · function

```
_SimdType<float,4> Max(const _SimdType<float,4> & value1,const _SimdType<float,4> & value2)
```

AST · строки 281–286

```
283 Возвращает _SimdType<float, 4>{ simde_mm_max_ps( value1.vec, value2.vec) }
```

<a id="sym-485489"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 288 · function

```
_SimdType<float,4> Sqrt(const _SimdType<float,4> & value)
```

AST · строки 288–288

```
288 Возвращает _SimdType<float, 4>{ simde_mm_sqrt_ps(value.vec) }
```

<a id="sym-485490"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 298 · function

```
_SimdType::_SimdType(simde__m256i && vec)
```

AST · строки 298–298

```
298 Инициализирует — : vec(vec)
298 Пустое тело функции.
```

<a id="sym-485491"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 299 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 299–299

```
299 Вызывает simde_mm256_store_si256((simde__m256i*)ptr, vec)
```

<a id="sym-485492"></a>

## _SimdType::Any

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 300 · function

```
bool _SimdType::Any() const
```

AST · строки 300–300

```
300 Возвращает simde_mm256_movemask_ps(simde_mm256_castsi256_ps(vec))
```

<a id="sym-485493"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 308 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485494"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 309 · function

```
_SimdType::_SimdType(simde__m256i && vec)
```

AST · строки 309–309

```
309 Инициализирует — : vec(vec)
309 Пустое тело функции.
```

<a id="sym-485495"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 310 · function

```
_SimdType::_SimdType(int value)
```

AST · строки 310–310

```
310 Инициализирует — : vec(simde_mm256_set1_epi32(value))
310 Пустое тело функции.
```

<a id="sym-485496"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 311 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485497"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 312 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 312–312

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485498"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 313 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485499"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 314 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 314–314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485500"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 315 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485501"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 317 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 317–317

```
317 Возвращает { simde_mm256_setzero_si256() }
```

<a id="sym-485502"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 318 · function

```
void _SimdType::SetZero()
```

AST · строки 318–318

```
318 Записывает в vec значение simde_mm256_setzero_si256()
```

<a id="sym-485503"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 319 · function

```
void _SimdType::Set(int value)
```

AST · строки 319–319

```
319 Записывает в vec значение simde_mm256_set1_epi32 (value)
```

<a id="sym-485504"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 320 · function

```
void _SimdType::LoadAligned(const int * ptr)
```

AST · строки 320–320

```
320 Записывает в vec значение simde_mm256_load_si256((const simde__m256i*)ptr)
```

<a id="sym-485505"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 321 · function

```
void _SimdType::StoreAligned(int * ptr) const
```

AST · строки 321–321

```
321 Вызывает simde_mm256_store_si256((simde__m256i*)ptr, vec)
```

<a id="sym-485506"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 322 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 322–322

```
322 Возвращает { simde_mm256_add_epi32(vec, other.vec) }
```

<a id="sym-485507"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 323 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 323–323

```
323 Возвращает { simde_mm256_sub_epi32(vec, other.vec) }
```

<a id="sym-485508"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 324 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 324–324

```
324 Возвращает { simde_mm256_mullo_epi32(vec, other.vec) }
```

<a id="sym-485509"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 326 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 326–326

```
326 Записывает в vec значение simde_mm256_add_epi32(vec, other.vec)
326 Возвращает *this
```

<a id="sym-485510"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 327 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 327–327

```
327 Записывает в vec значение simde_mm256_sub_epi32(vec, other.vec)
327 Возвращает *this
```

<a id="sym-485511"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 328 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 328–328

```
328 Записывает в vec значение simde_mm256_mullo_epi32(vec, other.vec)
328 Возвращает *this
```

<a id="sym-485512"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 332 · prototype

```
_SimdType<S,8> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485513"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 335 · prototype

```
_SimdType<S,8> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485514"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 343 · prototype

```
_SimdType::_SimdType()
```

Явное объявление · строки 343–343

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485515"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 344 · function

```
_SimdType::_SimdType(simde__m256 && vec)
```

AST · строки 344–344

```
344 Инициализирует — : vec(vec)
344 Пустое тело функции.
```

<a id="sym-485516"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 345 · function

```
_SimdType::_SimdType(float value)
```

AST · строки 345–345

```
345 Инициализирует — : vec(simde_mm256_set1_ps(value))
345 Пустое тело функции.
```

<a id="sym-485517"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 346 · prototype

```
_SimdType::_SimdType(const _SimdType & other)
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485518"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 347 · prototype

```
_SimdType & _SimdType::operator =(const _SimdType & other)
```

Явное объявление · строки 347–347

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485519"></a>

## _SimdType::_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 348 · prototype

```
_SimdType::_SimdType(_SimdType && vec)
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485520"></a>

## _SimdType::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 349 · prototype

```
_SimdType & _SimdType::operator =(_SimdType && other)
```

Явное объявление · строки 349–349

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485521"></a>

## _SimdType::~_SimdType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 350 · prototype

```
_SimdType::~_SimdType()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485522"></a>

## _SimdType::Zero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 352 · function

```
_SimdType _SimdType::Zero()
```

AST · строки 352–352

```
352 Возвращает { simde_mm256_setzero_ps() }
```

<a id="sym-485523"></a>

## _SimdType::SetZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 353 · function

```
void _SimdType::SetZero()
```

AST · строки 353–353

```
353 Записывает в vec значение simde_mm256_setzero_ps()
```

<a id="sym-485524"></a>

## _SimdType::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 354 · function

```
void _SimdType::Set(float value)
```

AST · строки 354–354

```
354 Записывает в vec значение simde_mm256_set1_ps(value)
```

<a id="sym-485525"></a>

## _SimdType::LoadAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 355 · function

```
void _SimdType::LoadAligned(const float * ptr)
```

AST · строки 355–355

```
355 Записывает в vec значение simde_mm256_load_ps(ptr)
```

<a id="sym-485526"></a>

## _SimdType::StoreAligned

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 356 · function

```
void _SimdType::StoreAligned(float * ptr) const
```

Передаёт управление simde_mm256_store_ps с аргументами ptr, vec. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает simde_mm256_store_ps(ptr, vec)
```

<a id="sym-485527"></a>

## _SimdType::operator +

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 357 · function

```
_SimdType _SimdType::operator +(const _SimdType & other) const
```

AST · строки 357–357

```
357 Возвращает { simde_mm256_add_ps(vec, other.vec) }
```

<a id="sym-485528"></a>

## _SimdType::operator -

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 358 · function

```
_SimdType _SimdType::operator -(const _SimdType & other) const
```

AST · строки 358–358

```
358 Возвращает { simde_mm256_sub_ps(vec, other.vec) }
```

<a id="sym-485529"></a>

## _SimdType::operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 359 · function

```
_SimdType _SimdType::operator *(const _SimdType & other) const
```

AST · строки 359–359

```
359 Возвращает { simde_mm256_mul_ps(vec, other.vec) }
```

<a id="sym-485530"></a>

## _SimdType::operator /

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 360 · function

```
_SimdType _SimdType::operator /(const _SimdType & other) const
```

AST · строки 360–360

```
360 Возвращает { simde_mm256_div_ps(vec, other.vec) }
```

<a id="sym-485531"></a>

## _SimdType::operator +=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 361 · function

```
_SimdType & _SimdType::operator +=(const _SimdType & other)
```

Границы Ctags · строки 361–361

```
361 Записывает в vec значение simde_mm256_add_ps(vec, other.vec)
361 Возвращает *this
```

<a id="sym-485532"></a>

## _SimdType::operator -=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 362 · function

```
_SimdType & _SimdType::operator -=(const _SimdType & other)
```

Границы Ctags · строки 362–362

```
362 Записывает в vec значение simde_mm256_sub_ps(vec, other.vec)
362 Возвращает *this
```

<a id="sym-485533"></a>

## _SimdType::operator *=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 363 · function

```
_SimdType & _SimdType::operator *=(const _SimdType & other)
```

Границы Ctags · строки 363–363

```
363 Записывает в vec значение simde_mm256_mul_ps(vec, other.vec)
363 Возвращает *this
```

<a id="sym-485534"></a>

## _SimdType::operator /=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 364 · function

```
_SimdType & _SimdType::operator /=(const _SimdType & other)
```

Границы Ctags · строки 364–364

```
364 Записывает в vec значение simde_mm256_div_ps(vec, other.vec)
364 Возвращает *this
```

<a id="sym-485535"></a>

## _SimdType::Reciprocal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 365 · function

```
_SimdType _SimdType::Reciprocal() const
```

AST · строки 365–365

```
365 Возвращает { simde_mm256_rcp_ps(vec) }
```

<a id="sym-485536"></a>

## _SimdType::HorizontalSum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 366 · function

```
float _SimdType::HorizontalSum() const
```

Возвращает результат TITAN_NAMESPACE::HorizontalSum с аргументами vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает TITAN_NAMESPACE::HorizontalSum(vec)
```

<a id="sym-485537"></a>

## _SimdType::Square

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 367 · function

```
_SimdType _SimdType::Square() const
```

Возвращает результат simde_mm256_mul_ps с аргументами vec, vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает simde_mm256_mul_ps(vec, vec)
```

<a id="sym-485538"></a>

## _SimdType::ConditionalMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 368 · function

```
_SimdType<float,8> _SimdType::ConditionalMove(const _SimdType<bool,8> & mask) const
```

AST · строки 368–368

```
368 Возвращает { simde_mm256_and_ps(simde_mm256_castsi256_ps(mask.vec), vec) }
```

<a id="sym-485539"></a>

## _SimdType::Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 369 · function

```
_SimdType<float,8> _SimdType::Abs() const
```

AST · строки 369–369

```
369 Возвращает _SimdType<float, 8>{simde_mm256_max_ps( simde_mm256_sub_ps(simde_mm256_setzero_ps(), vec), vec) }
```

<a id="sym-485540"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 372 · prototype

```
_SimdType<S,8> _SimdType::ValueCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485541"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 375 · prototype

```
_SimdType<S,8> _SimdType::BitwiseCast() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485542"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 378 · function

```
_SimdType<float,8> _SimdType::ValueCast() const
```

Границы Ctags · строки 378–378

```
378 Возвращает _SimdType<float, 8>{ simde_mm256_cvtepi32_ps(vec) }
```

<a id="sym-485543"></a>

## _SimdType::ValueCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 379 · function

```
_SimdType<int,8> _SimdType::ValueCast() const
```

Границы Ctags · строки 379–383

```
382 Возвращает _SimdType<int, 8>{ simde_mm256_cvtps_epi32(((*this) - _SimdType(0.5f)).vec) }
```

<a id="sym-485544"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 385 · function

```
_SimdType<float,8> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 385–385

```
385 Возвращает _SimdType<float, 8>{ simde_mm256_castsi256_ps (vec) }
```

<a id="sym-485545"></a>

## _SimdType::BitwiseCast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 386 · function

```
_SimdType<int,8> _SimdType::BitwiseCast() const
```

Границы Ctags · строки 386–386

```
386 Возвращает _SimdType<int, 8>{ simde_mm256_castps_si256(vec) }
```

<a id="sym-485546"></a>

## operator &&

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 388 · function

```
_SimdType<bool,8> operator &&(const _SimdType<bool,8> & a,const _SimdType<bool,8> & b)
```

AST · строки 388–388

```
388 Возвращает _SimdType<bool, 8>{ simde_mm256_and_si256(a.vec, b.vec) }
```

<a id="sym-485547"></a>

## operator ||

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 389 · function

```
_SimdType<bool,8> operator ||(const _SimdType<bool,8> & a,const _SimdType<bool,8> & b)
```

AST · строки 389–389

```
389 Возвращает _SimdType<bool, 8>{ simde_mm256_or_si256(a.vec, b.vec) }
```

<a id="sym-485548"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 391 · function

```
_SimdType<bool,8> operator ==(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 391–391

```
391 Возвращает _SimdType<bool, 8>{ simde_mm256_cmpeq_epi32(a.vec, b.vec) }
```

<a id="sym-485549"></a>

## operator >

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 392 · function

```
_SimdType<bool,8> operator >(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 392–392

```
392 Возвращает _SimdType<bool, 8>{ simde_mm256_cmpgt_epi32(a.vec, b.vec) }
```

<a id="sym-485550"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 393 · function

```
_SimdType<bool,8> operator <=(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 393–393

```
393 Возвращает ((b > a) || (a == b))
```

<a id="sym-485551"></a>

## operator <

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 394 · function

```
_SimdType<bool,8> operator <(const _SimdType<int,8> & a,const _SimdType<int,8> & b)
```

AST · строки 394–394

```
394 Возвращает (b > a)
```

<a id="sym-485552"></a>

## operator ==

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 396 · function

```
_SimdType<bool,8> operator ==(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 396–398

```
397 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_EQ_OS)) }
```

<a id="sym-485553"></a>

## operator !=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 399 · function

```
_SimdType<bool,8> operator !=(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 399–401

```
400 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_NEQ_OS)) }
```

<a id="sym-485554"></a>

## operator <=

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 402 · function

```
_SimdType<bool,8> operator <=(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 402–404

```
403 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_LE_OS)) }
```

<a id="sym-485555"></a>

## operator <

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 405 · function

```
_SimdType<bool,8> operator <(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 405–407

```
406 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_LT_OS)) }
```

<a id="sym-485556"></a>

## operator >

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 408 · function

```
_SimdType<bool,8> operator >(const _SimdType<float,8> & a,const _SimdType<float,8> & b)
```

AST · строки 408–410

```
409 Возвращает _SimdType<bool, 8>{ simde_mm256_castps_si256(simde_mm256_cmp_ps(a.vec, b.vec, SIMDE_CMP_GT_OS)) }
```

<a id="sym-485557"></a>

## Abs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 412 · function

```
_SimdType<float,8> Abs(const _SimdType<float,8> & value)
```

Возвращает результат value.Abs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает value.Abs()
```

<a id="sym-485558"></a>

## Min

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 413 · function

```
_SimdType<float,8> Min(const _SimdType<float,8> & value1,const _SimdType<float,8> & value2)
```

AST · строки 413–418

```
415 Возвращает _SimdType<float, 8>{ simde_mm256_min_ps( value1.vec, value2.vec) }
```

<a id="sym-485559"></a>

## Max

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 420 · function

```
_SimdType<float,8> Max(const _SimdType<float,8> & value1,const _SimdType<float,8> & value2)
```

AST · строки 420–425

```
422 Возвращает _SimdType<float, 8>{ simde_mm256_max_ps( value1.vec, value2.vec) }
```

<a id="sym-485560"></a>

## Sqrt

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Simd.h, строка 427 · function

```
_SimdType<float,8> Sqrt(const _SimdType<float,8> & value)
```

AST · строки 427–427

```
427 Возвращает _SimdType<float, 8>{ simde_mm256_sqrt_ps(value.vec) }
```

<a id="sym-485561"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Utils.h, строка 19 · function

```
CARBON_DISABLE_SIMDE_WARNINGS CARBON_REENABLE_SIMDE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 19–30

```
25 Объявляет — const simde__m128 perm1 = simde_mm_shuffle_ps(value, value, SIMDE_MM_SHUFFLE(3, 3, 1, 1));
26 Объявляет — const simde__m128 sum1 = simde_mm_add_ps(value, perm1);
27 Объявляет — const simde__m128 perm2 = simde_mm_movehl_ps(perm1, sum1);
28 Объявляет — const simde__m128 sum2 = simde_mm_add_ss(sum1, perm2);
29 Возвращает simde_mm_cvtss_f32(sum2)
```

<a id="sym-485562"></a>

## mul_epi32_sse2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Utils.h, строка 32 · function

```
simde__m128i mul_epi32_sse2(const simde__m128i & a,const simde__m128i & b)
```

AST · строки 32–41

```
34 Ветка препроцессора — #if defined(__clang__) && !defined(__SSE4_1__)
35   Объявляет — simde__m128i tmp1 = simde_mm_mul_epu32(a, b);
36   Объявляет — simde__m128i tmp2 = simde_mm_mul_epu32(simde_mm_srli_si128(a, 4), simde_mm_srli_si128(b, 4));
37   Возвращает simde_mm_unpacklo_epi32(simde_mm_shuffle_epi32(tmp1, SIMDE_MM_SHUFFLE(0, 0, 2, 0)), simde_mm_shuffle_epi32(tmp2, SIMDE_MM_SHUFFLE(0, 0, 2, 0)))
38   Ветка препроцессора — #else
39     Возвращает simde_mm_mullo_epi32(a, b)
```

<a id="sym-485563"></a>

## HorizontalSum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/Utils.h, строка 47 · function

```
float HorizontalSum(simde__m256 value)
```

AST · строки 47–51

```
48 Объявляет — const simde__m128 first = simde_mm256_castps256_ps128(value);
49 Объявляет — const simde__m128 second = simde_mm256_extractf128_ps(value, 1);
50 Возвращает HorizontalSum(simde_mm_add_ps(first, second))
```

<a id="sym-485564"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 27 · function

```
VertexPack128 VertexUnpack(const simde__m128 & v0,const simde__m128 & v1,const simde__m128 & v2)
```

AST · строки 27–49

```
38 Объявляет — const simde__m128 tmp0 = simde_mm_shuffle_ps(v1, v2, SIMDE_MM_SHUFFLE(1, 0, 3, 2));
39 Объявляет — const simde__m128 v0n = simde_mm_shuffle_ps(v0, tmp0, SIMDE_MM_SHUFFLE(3, 0, 3, 0));
41 Объявляет — const simde__m128 tmp1 = simde_mm_shuffle_ps(v0, v1, SIMDE_MM_SHUFFLE(1, 0, 1, 0));
42 Объявляет — const simde__m128 tmp2 = simde_mm_shuffle_ps(v1, v2, SIMDE_MM_SHUFFLE(3, 2, 3, 2));
43 Объявляет — const simde__m128 v1n = simde_mm_shuffle_ps(tmp1, tmp2, SIMDE_MM_SHUFFLE(2, 1, 2, 1));
45 Объявляет — const simde__m128 tmp3 = simde_mm_shuffle_ps(v0, v1, SIMDE_MM_SHUFFLE(1, 0, 3, 2));
46 Объявляет — const simde__m128 v2n = simde_mm_shuffle_ps(tmp3, v2, SIMDE_MM_SHUFFLE(3, 0, 3, 0));
48 Возвращает { v0n, v1n, v2n }
```

<a id="sym-485565"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 70 · function

```
VertexPack256 VertexUnpack(const simde__m256 & v0,const simde__m256 & v1,const simde__m256 & v2)
```

AST · строки 70–97

```
81 Объявляет — const simde__m128 p00 = simde_mm256_extractf128_ps(v0, 0);
82 Объявляет — const simde__m128 p01 = simde_mm256_extractf128_ps(v0, 1);
83 Объявляет — const simde__m128 p10 = simde_mm256_extractf128_ps(v1, 0);
84 Объявляет — const simde__m128 p11 = simde_mm256_extractf128_ps(v1, 1);
85 Объявляет — const simde__m128 p20 = simde_mm256_extractf128_ps(v2, 0);
86 Объявляет — const simde__m128 p21 = simde_mm256_extractf128_ps(v2, 1);
87 Объявляет — auto [r0, r1, r2] = VertexUnpack(p00, p01, p10);
88 Объявляет — auto [r3, r4, r5] = VertexUnpack(p11, p20, p21);
90 Объявляет — simde__m256 c0 = simde_mm256_castps128_ps256(r0);
91 Записывает в c0 значение simde_mm256_insertf128_ps(c0, r3, 1)
92 Объявляет — simde__m256 c1 = simde_mm256_castps128_ps256(r1);
93 Записывает в c1 значение simde_mm256_insertf128_ps(c1, r4, 1)
94 Объявляет — simde__m256 c2 = simde_mm256_castps128_ps256(r2);
95 Записывает в c2 значение simde_mm256_insertf128_ps(c2, r5, 1)
96 Возвращает { c0, c1, c2 }
```

<a id="sym-485566"></a>

## VertexUnpack

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/simd/VertexUnpack.h, строка 102 · function

```
std::tuple<_SimdType<T,C>,_SimdType<T,C>,_SimdType<T,C>> VertexUnpack(const _SimdType<T,C> & v0,const _SimdType<T,C> & v1,const _SimdType<T,C> & v2)
```

AST · строки 102–106

```
104 Объявляет — auto unpacked = TITAN_NAMESPACE::VertexUnpack(v0.vec, v1.vec, v2.vec);
105 Возвращает { _SimdType<T, C>(std::move(unpacked.v0)), _SimdType<T, C>(std::move(unpacked.v1)), _SimdType<T, C>(std::move(unpacked.v2)) }
```

<a id="sym-485567"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Base64.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0486.md#sym-485816)

<a id="sym-485568"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Base64.h, строка 26 · prototype

```
bool Base64Decode(std::string const & encodedString,std::vector<unsigned char> & decodedData)
```

[Разбор связанной реализации](symbols-0486.md#sym-485812)

Комментарий исходника

```
Perform base64 decoding of string to return binary data using base64 alphabet defined in RFC 4648 ( https://en.wikipedia.org/wiki/Base64 )
 @param[in] encodedString: the base64 encoded string (length must be a multiple of 4).
 @param[out] decodedData: the base64 decoded data
 @returns true if decoded successfully, false otherwise (ie encoded string is not valid base64 data)
```

<a id="sym-485569"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Base64.h, строка 34 · prototype

```
std::string Base64Decode(std::string const & encodedString)
```

[Разбор связанной реализации](symbols-0486.md#sym-485813)

Комментарий исходника

```
Perform base64 decoding of string to return binary data using base64 alphabet defined in RFC 4648 ( https://en.wikipedia.org/wiki/Base64 )
 @param[in] encodedString: the base64 encoded string (length must be a multiple of 4).
 @returns The decoded binary string
 @throws exception if string cannot be decoded (ie encoded string is not valid base64 data).
```

<a id="sym-485570"></a>

## IsBase64Data

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Base64.h, строка 37 · prototype

```
bool IsBase64Data(const std::string & encodedString)
```

[Разбор связанной реализации](symbols-0486.md#sym-485814)

Комментарий исходника

```
! @return True if string is base64 data
```

<a id="sym-485571"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Env.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0486.md#sym-485815)

<a id="sym-485572"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/FlattenJson.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0486.md#sym-485816)

<a id="sym-485573"></a>

## FlattenJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/FlattenJson.h, строка 25 · prototype

```
JsonElement FlattenJson(const std::string & fileName)
```

[Разбор связанной реализации](symbols-0486.md#sym-485818)

Комментарий исходника

```
Load the selected file as Json and flatten it, ie for any strings in the Json file, if they exist as a file, if the file extension is .json
 they will be loaded as json, and if not, they will be loaded as binary and converted to a Base64 string and embedded in the output json
 @param[in] fileName: the filename of the Json file to flatten
 @returns the flattened Json
```

<a id="sym-485574"></a>

## ObjectPool::ObjectPool

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 24 · function

```
ObjectPool::ObjectPool()
```

AST · строки 24–24

```
24 Инициализирует — : m_selfPtr(std::make_shared<ObjectPool<T>*>(this))
24 Пустое тело функции.
```

<a id="sym-485575"></a>

## ObjectPool::Aquire

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 26 · function

```
std::shared_ptr<T> ObjectPool::Aquire()
```

AST · строки 26–52

```
28 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
29 Объявляет — T* rawPtr;
30 Если (m_objects.size() > 0)
32   Записывает в rawPtr значение m_objects.top().release()
33   Вызывает m_objects.pop()
35 Иначе
37   Записывает в rawPtr значение new T
38   Операция — m_totalCreatedObjects++
40 Объявляет — std::weak_ptr<ObjectPool<T>*> poolWeakPtr = m_selfPtr;
41 Объявляет — auto releaseFunctor = [poolWeakPtr](T* ptr) { if (auto poolPtr = poolWeakPtr.lock()) { (*poolPtr)->Release(std::unique_ptr<T>(ptr)); } else { std::default_delete<T>()(ptr); } };
51 Возвращает std::shared_ptr<T>(rawPtr, releaseFunctor)
```

<a id="sym-485576"></a>

## ObjectPool::Aquire::__anon6f541a730102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 41 · function

```
ObjectPool::Aquire::__anon6f541a730102(T* ptr)
```

Лямбда AST · строки 41–50

```
41 Захват лямбды — [poolWeakPtr]
42 Если (auto poolPtr = poolWeakPtr.lock())
44   Вызывает (*poolPtr)->Release(std::unique_ptr<T>(ptr))
46 Иначе
48   Вызывает std::default_delete<T>()(ptr)
```

<a id="sym-485577"></a>

## ObjectPool::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 54 · function

```
size_t ObjectPool::Size() const
```

AST · строки 54–58

```
56 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
57 Возвращает m_objects.size()
```

<a id="sym-485578"></a>

## ObjectPool::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 61 · function

```
void ObjectPool::Clear()
```

AST · строки 61–69

```
63 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
64 Цикл с условием — while (m_objects.size() > 0)
66   Вызывает m_objects.pop()
67   Операция — m_totalCreatedObjects--
```

<a id="sym-485579"></a>

## ObjectPool::TotalSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 72 · function

```
size_t ObjectPool::TotalSize() const
```

AST · строки 72–76

```
74 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
75 Возвращает m_totalCreatedObjects
```

<a id="sym-485580"></a>

## ObjectPool::Release

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ObjectPool.h, строка 79 · function

```
void ObjectPool::Release(std::unique_ptr<T> && obj)
```

AST · строки 79–83

```
81 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
82 Вызывает m_objects.push(std::move(obj))
```

<a id="sym-485581"></a>

## AbstractProgressReporter::~AbstractProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 24 · prototype

```
AbstractProgressReporter::~AbstractProgressReporter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485582"></a>

## AbstractProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 31 · prototype

```
void AbstractProgressReporter::StartProgress(const char * message)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-485583"></a>

## AbstractProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 38 · prototype

```
void AbstractProgressReporter::SetProgress(float progress)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-485584"></a>

## AbstractProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 43 · prototype

```
void AbstractProgressReporter::EndProgress()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-485585"></a>

## CLIProgressReporter::CLIProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 66 · prototype

```
CLIProgressReporter::CLIProgressReporter(unsigned int barLength=50,unsigned int barStart=40,char barPin='=')
```

[Разбор связанной реализации](symbols-0486.md#sym-485819)

Комментарий исходника

```
Default Constructor.

@param barLength How many character will there be to represent the 100% process.
@param barStart The offset character count, acting as a TAB character to denote
the offset between the message and progress bar.
@param barPin Character that is used to represent a single pin inside the progress bar.
```

<a id="sym-485586"></a>

## CLIProgressReporter::~CLIProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 68 · prototype

```
CLIProgressReporter::~CLIProgressReporter()
```

[Разбор связанной реализации](symbols-0486.md#sym-485820)

<a id="sym-485587"></a>

## CLIProgressReporter::Silence

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 71 · prototype

```
void CLIProgressReporter::Silence()
```

[Разбор связанной реализации](symbols-0486.md#sym-485823)

Комментарий исходника

```
Silence the reporter output (ignore it's update to the stream)
```

<a id="sym-485588"></a>

## CLIProgressReporter::Unsilence

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 74 · prototype

```
void CLIProgressReporter::Unsilence()
```

[Разбор связанной реализации](symbols-0486.md#sym-485824)

Комментарий исходника

```
Continue pushing printouts to the stream.
```

<a id="sym-485589"></a>

## CLIProgressReporter::SetStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 85 · prototype

```
void CLIProgressReporter::SetStream(std::ostream * stream)
```

[Разбор связанной реализации](symbols-0486.md#sym-485825)

Комментарий исходника

```
Set custom output stream to which the utility prints progress.

By default, constructor sets this field to std::cout.

@warning Stream instance must live as long as it is the lifetime of
this instance. CLIProgressReporter does not take ownership of
the stream instance.
```

<a id="sym-485590"></a>

## CLIProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 87 · prototype

```
void CLIProgressReporter::StartProgress(const char * message)
```

[Разбор связанной реализации](symbols-0486.md#sym-485821)

<a id="sym-485591"></a>

## CLIProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 88 · prototype

```
void CLIProgressReporter::SetProgress(float progress)
```

[Разбор связанной реализации](symbols-0486.md#sym-485829)

<a id="sym-485592"></a>

## CLIProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 89 · prototype

```
void CLIProgressReporter::EndProgress()
```

[Разбор связанной реализации](symbols-0486.md#sym-485822)

<a id="sym-485593"></a>

## CLIProgressReporter::PrintProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 95 · prototype

```
void CLIProgressReporter::PrintProgress()
```

[Разбор связанной реализации](symbols-0486.md#sym-485828)

<a id="sym-485594"></a>

## CLIProgressReporter::PrintProgressEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 96 · prototype

```
void CLIProgressReporter::PrintProgressEnd()
```

[Разбор связанной реализации](symbols-0486.md#sym-485826)

<a id="sym-485595"></a>

## IncrementingProgressReporter::IncrementingProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 106 · function

```
IncrementingProgressReporter::IncrementingProgressReporter(AbstractProgressReporter * progressReporter)
```

AST · строки 106–110

```
107 Инициализирует — : m_progressReporter(progressReporter) , m_numSteps(1) , m_count(0)
110 Пустое тело функции.
```

<a id="sym-485596"></a>

## IncrementingProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 121 · function

```
void IncrementingProgressReporter::StartProgress(const char * message,int numSteps)
```

AST · строки 121–126

```
123 Записывает в m_numSteps значение std::max<int>(1, numSteps)
124 Записывает в m_count значение 0
125 Если (m_progressReporter)
125   Вызывает m_progressReporter->StartProgress(message)
```

<a id="sym-485597"></a>

## IncrementingProgressReporter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 128 · function

```
void IncrementingProgressReporter::Update()
```

AST · строки 128–134

```
130 Если (m_progressReporter)
131   Вызывает m_count.fetch_add(1)
132   Вызывает m_progressReporter->SetProgress((float)m_count/(float)m_numSteps)
```

<a id="sym-485598"></a>

## IncrementingProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/ProgressReporter.h, строка 139 · function

```
void IncrementingProgressReporter::EndProgress()
```

AST · строки 139–144

```
141 Если (m_progressReporter)
142   Вызывает m_progressReporter->EndProgress()
```

<a id="sym-485599"></a>

## Stopwatch::Stopwatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 20 · function

```
Stopwatch::Stopwatch()
```

AST · строки 20–21

```
20 Инициализирует — : m_tick(Timer::now())
20 Пустое тело функции.
```

<a id="sym-485600"></a>

## Stopwatch::~Stopwatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 23 · function

```
Stopwatch::~Stopwatch()
```

AST · строки 23–24

```
23 Пустое тело функции.
```

<a id="sym-485601"></a>

## Stopwatch::Tick

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 31 · function

```
std::chrono::duration<double> Stopwatch::Tick()
```

AST · строки 31–39

```
32 Объявляет — auto const lastTick = m_tick;
33 Записывает в m_tick значение Timer::now()
36 Вызывает m_allTimes.push_back(m_tick - lastTick)
38 Возвращает this->LastTime()
```

<a id="sym-485602"></a>

## Stopwatch::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 44 · function

```
void Stopwatch::Reset()
```

AST · строки 44–47

```
45 Записывает в m_tick значение Timer::now()
46 Вызывает m_allTimes.clear()
```

<a id="sym-485603"></a>

## Stopwatch::LastTime

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 50 · function

```
std::chrono::duration<double> Stopwatch::LastTime()
```

Возвращает результат m_allTimes.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает m_allTimes.back()
```

<a id="sym-485604"></a>

## Stopwatch::ElapsedTime

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 55 · function

```
std::chrono::duration<double> Stopwatch::ElapsedTime()
```

AST · строки 55–60

```
56 Объявляет — auto const lastTick = this->m_tick;
57 Объявляет — auto const nowTick = Timer::now();
59 Возвращает nowTick - lastTick
```

<a id="sym-485605"></a>

## Stopwatch::TotalTime

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 63 · function

```
std::chrono::duration<double> Stopwatch::TotalTime()
```

AST · строки 63–66

```
64 Объявляет — std::chrono::duration<double> duration{};
65 Возвращает std::accumulate(this->m_allTimes.begin(), this->m_allTimes.end(), duration)
```

<a id="sym-485606"></a>

## Stopwatch::AllTimes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 69 · function

```
const std::vector<std::chrono::duration<double>> & Stopwatch::AllTimes() const
```

Границы Ctags · строки 69–71

```
70 Возвращает this->m_allTimes
```

<a id="sym-485607"></a>

## SteadyStopwatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 79 · function

```
Stopwatch<std::chrono::steady_clock> SteadyStopwatch()
```

AST · строки 79–81

```
80 Возвращает Stopwatch<std::chrono::steady_clock>()
```

<a id="sym-485608"></a>

## HighResolutionStopwatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 84 · function

```
Stopwatch<std::chrono::high_resolution_clock> HighResolutionStopwatch()
```

AST · строки 84–86

```
85 Возвращает Stopwatch<std::chrono::high_resolution_clock>()
```

<a id="sym-485609"></a>

## SystemStopwatch

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Stopwatch.h, строка 89 · function

```
Stopwatch<std::chrono::system_clock> SystemStopwatch()
```

AST · строки 89–91

```
90 Возвращает Stopwatch<std::chrono::system_clock>()
```

<a id="sym-485610"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringFormat.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–24

```
16 Объявляет — const size_t size = std::snprintf(nullptr, 0, format.c_str(), args ...) + 1;
17 Если (size <= 0)
19   Вызывает CARBON_CRITICAL("Error during formatting of {}", format)
21 Объявляет — std::unique_ptr<char[]> buf(new char[size]);
22 Вызывает std::snprintf(buf.get(), size, format.c_str(), args ...)
23 Возвращает std::string(buf.get(), buf.get() + size - 1)
```

<a id="sym-485611"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringReplace.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–24

```
13 Если (pattern == replacement)
13   Возвращает input
15 Объявляет — std::string newString = input;
16 Цикл с условием — while (true)
18   Объявляет — auto pos = newString.find(pattern);
19   Если (pos == std::string::npos)
19     Возвращает newString
20   Вызывает newString.erase(pos, pattern.size())
21   Вызывает newString.insert(pos, replacement)
23 Возвращает newString
```

<a id="sym-485612"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–17

```
15 Если (suffix.size() > input.size())
15   Возвращает false
16 Возвращает (input.substr(input.size() - suffix.size()) == suffix)
```

<a id="sym-485613"></a>

## StringStartsWith

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 19 · function

```
bool StringStartsWith(const std::string & input,const std::string & prefix)
```

AST · строки 19–23

```
21 Если (prefix.size() > input.size())
21   Возвращает false
22 Возвращает (input.substr(0, prefix.size()) == prefix)
```

<a id="sym-485614"></a>

## StringToLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 25 · function

```
std::string StringToLower(const std::string & input)
```

AST · строки 25–32

```
27 Объявляет — std::string str = input;
28 Вызывает std::transform(str.begin(), str.end(), str.begin(), [](unsigned char c){ return static_cast<unsigned char>(std::tolower(c)); })
31 Возвращает str
```

<a id="sym-485615"></a>

## StringToLower::__anond1a2a02a0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 28 · function

```
StringToLower::__anond1a2a02a0102(unsigned char c)
```

Лямбда AST · строки 28–30

```
28 Захват лямбды — []
29 Возвращает static_cast<unsigned char>(std::tolower(c))
```

<a id="sym-485616"></a>

## Split

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 34 · function

```
std::vector<std::string> Split(const std::string & str,const std::string & delim)
```

AST · строки 34–58

```
36 Если (delim.empty())
36   Возвращает { str }
37 Объявляет — std::vector<std::string> tokens;
38 Объявляет — size_t start = 0;
39 Цикл с условием — while (start < str.size())
41   Объявляет — size_t pos = str.find(delim, start);
42   Если (pos == std::string::npos)
44     Вызывает tokens.push_back(str.substr(start))
45     Выходит из ближайшего цикла или switch — break;
47   Иначе
49     Вызывает tokens.push_back(str.substr(start, pos - start))
50     Записывает в start значение pos + delim.size()
52   Если (start == str.size())
54     Вызывает tokens.push_back("")
57 Возвращает tokens
```

<a id="sym-485617"></a>

## Trim

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 60 · function

```
std::string Trim(const std::string & s)
```

AST · строки 60–75

```
62 Объявляет — std::string::const_iterator it = s.begin();
63 Цикл с условием — while (it != s.end() && std::isspace(static_cast<unsigned char>(*it)))
65   Операция — ++it
68 Объявляет — std::string::const_reverse_iterator rit = s.rbegin();
69 Цикл с условием — while (rit.base() != it && std::isspace(static_cast<unsigned char>(*rit)))
71   Операция — ++rit
74 Возвращает std::string(it, rit.base())
```

<a id="sym-485618"></a>

## Utf8Path

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/StringUtils.h, строка 77 · function

```
std::filesystem::path Utf8Path(const std::string & utf8)
```

AST · строки 77–79

```
78 Возвращает std::filesystem::path(std::u8string(utf8.begin(), utf8.end()))
```

<a id="sym-485619"></a>

## TaskThreadPoolStd::GlobalInstance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 26 · prototype

```
std::shared_ptr<TaskThreadPoolStd> TaskThreadPoolStd::GlobalInstance(bool createIfNotAvailable,int numThreads=MaxNumThreads ())
```

Реализация для этой записи пока не установлена.

<a id="sym-485620"></a>

## TaskThreadPoolStd::ParallelFor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 27 · prototype

```
void TaskThreadPoolStd::ParallelFor(int number,std::function<void (int)> && Body)
```

[Разбор связанной реализации](symbols-0486.md#sym-485841)

<a id="sym-485621"></a>

## TaskThreadPoolStd::TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 29 · prototype

```
TaskThreadPoolStd::TaskThreadPoolStd(int numThreads)
```

[Разбор связанной реализации](symbols-0486.md#sym-485831)

<a id="sym-485622"></a>

## TaskThreadPoolStd::~TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 30 · prototype

```
TaskThreadPoolStd::~TaskThreadPoolStd()
```

[Разбор связанной реализации](symbols-0486.md#sym-485833)

<a id="sym-485623"></a>

## TaskThreadPoolStd::Stop

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 32 · prototype

```
void TaskThreadPoolStd::Stop()
```

[Разбор связанной реализации](symbols-0486.md#sym-485837)

<a id="sym-485624"></a>

## TaskThreadPoolStd::NumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 34 · function

```
size_t TaskThreadPoolStd::NumThreads() const
```

Возвращает результат m_workerThreads.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает m_workerThreads.size()
```

<a id="sym-485625"></a>

## TaskThreadPoolStd::SetNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 35 · prototype

```
void TaskThreadPoolStd::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0486.md#sym-485835)

<a id="sym-485626"></a>

## TaskThreadPoolStd::MaxNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 36 · prototype

```
size_t TaskThreadPoolStd::MaxNumThreads()
```

[Разбор связанной реализации](symbols-0486.md#sym-485834)

<a id="sym-485627"></a>

## TaskThreadPoolStd::AddTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 38 · prototype

```
TaskFutureStd TaskThreadPoolStd::AddTask(std::function<void ()> && task)
```

[Разбор связанной реализации](symbols-0486.md#sym-485840)

<a id="sym-485628"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 40 · prototype

```
void TaskThreadPoolStd::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0486.md#sym-485843)

<a id="sym-485629"></a>

## TaskThreadPoolStd::RunTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 43 · prototype

```
void TaskThreadPoolStd::RunTask()
```

[Разбор связанной реализации](symbols-0486.md#sym-485839)

Комментарий исходника

```
! explicitly run a task
```

<a id="sym-485630"></a>

## TaskThreadPoolStd::RunWorkerThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 46 · prototype

```
void TaskThreadPoolStd::RunWorkerThread()
```

[Разбор связанной реализации](symbols-0486.md#sym-485838)

<a id="sym-485631"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 59 · function

```
TaskFutureStd::TaskFutureStd()
```

AST · строки 59–59

```
59 Инициализирует — : m_future(), m_pool(nullptr)
59 Пустое тело функции.
```

<a id="sym-485632"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 60 · function

```
TaskFutureStd::TaskFutureStd(std::future<void> && future,TaskThreadPoolStd * pool)
```

AST · строки 60–60

```
60 Инициализирует — : m_future(std::move(future)), m_pool(pool)
60 Пустое тело функции.
```

<a id="sym-485633"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 61 · prototype

```
TaskFutureStd::TaskFutureStd(TaskFutureStd &&)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485634"></a>

## TaskFutureStd::TaskFutureStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 62 · prototype

```
TaskFutureStd::TaskFutureStd(const TaskFutureStd &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485635"></a>

## TaskFutureStd::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 63 · prototype

```
TaskFutureStd & TaskFutureStd::operator =(TaskFutureStd &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485636"></a>

## TaskFutureStd::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 64 · prototype

```
TaskFutureStd & TaskFutureStd::operator =(const TaskFutureStd &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485637"></a>

## TaskFutureStd::Valid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 66 · prototype

```
bool TaskFutureStd::Valid() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485845)

<a id="sym-485638"></a>

## TaskFutureStd::Ready

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 67 · prototype

```
bool TaskFutureStd::Ready() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485846)

<a id="sym-485639"></a>

## TaskFutureStd::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 68 · prototype

```
void TaskFutureStd::Wait()
```

[Разбор связанной реализации](symbols-0486.md#sym-485847)

<a id="sym-485640"></a>

## TaskFuturesStd::TaskFuturesStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 78 · prototype

```
TaskFuturesStd::TaskFuturesStd()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485641"></a>

## TaskFuturesStd::~TaskFuturesStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 79 · prototype

```
TaskFuturesStd::~TaskFuturesStd()
```

[Разбор связанной реализации](symbols-0486.md#sym-485848)

<a id="sym-485642"></a>

## TaskFuturesStd::Reserve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 81 · function

```
void TaskFuturesStd::Reserve(size_t size)
```

Передаёт управление m_futures.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает m_futures.reserve(size)
```

<a id="sym-485643"></a>

## TaskFuturesStd::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 83 · prototype

```
void TaskFuturesStd::Add(TaskFutureStd && future)
```

[Разбор связанной реализации](symbols-0486.md#sym-485849)

<a id="sym-485644"></a>

## TaskFuturesStd::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolStd.h, строка 84 · prototype

```
void TaskFuturesStd::Wait()
```

[Разбор связанной реализации](symbols-0486.md#sym-485850)

<a id="sym-485645"></a>

## TaskThreadPoolUE::GlobalInstance

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 25 · prototype

```
std::shared_ptr<TaskThreadPoolUE> TaskThreadPoolUE::GlobalInstance(bool createIfNotAvailable,int numThreads=MaxNumThreads ())
```

Реализация для этой записи пока не установлена.

<a id="sym-485646"></a>

## TaskThreadPoolUE::ParallelFor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 26 · prototype

```
void TaskThreadPoolUE::ParallelFor(int number,std::function<void (int)> && Body)
```

Реализация для этой записи пока не установлена.

<a id="sym-485647"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 28 · prototype

```
TaskThreadPoolUE::TaskThreadPoolUE()
```

[Разбор связанной реализации](symbols-0486.md#sym-485852)

<a id="sym-485648"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 29 · prototype

```
TaskThreadPoolUE::TaskThreadPoolUE(int numThreads)
```

[Разбор связанной реализации](symbols-0486.md#sym-485853)

<a id="sym-485649"></a>

## TaskThreadPoolUE::~TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 30 · prototype

```
TaskThreadPoolUE::~TaskThreadPoolUE()
```

[Разбор связанной реализации](symbols-0486.md#sym-485854)

<a id="sym-485650"></a>

## TaskThreadPoolUE::MaxNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 32 · prototype

```
size_t TaskThreadPoolUE::MaxNumThreads()
```

[Разбор связанной реализации](symbols-0486.md#sym-485856)

<a id="sym-485651"></a>

## TaskThreadPoolUE::Stop

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 34 · prototype

```
void TaskThreadPoolUE::Stop()
```

[Разбор связанной реализации](symbols-0486.md#sym-485855)

<a id="sym-485652"></a>

## TaskThreadPoolUE::NumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 35 · prototype

```
size_t TaskThreadPoolUE::NumThreads() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485857)

<a id="sym-485653"></a>

## TaskThreadPoolUE::SetNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 36 · prototype

```
void TaskThreadPoolUE::SetNumThreads(int numThreads)
```

[Разбор связанной реализации](symbols-0486.md#sym-485858)

<a id="sym-485654"></a>

## TaskThreadPoolUE::AddTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 37 · prototype

```
TaskFutureUE TaskThreadPoolUE::AddTask(std::function<void ()> && InFunction)
```

[Разбор связанной реализации](symbols-0486.md#sym-485860)

<a id="sym-485655"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 38 · prototype

```
void TaskThreadPoolUE::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0486.md#sym-485861)

<a id="sym-485656"></a>

## TaskThreadPoolUE::RunTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 39 · prototype

```
void TaskThreadPoolUE::RunTask()
```

[Разбор связанной реализации](symbols-0486.md#sym-485859)

<a id="sym-485657"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 48 · prototype

```
TaskFutureUE::TaskFutureUE()
```

[Разбор связанной реализации](symbols-0486.md#sym-485864)

<a id="sym-485658"></a>

## TaskFutureUE::~TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 49 · prototype

```
TaskFutureUE::~TaskFutureUE()
```

[Разбор связанной реализации](symbols-0486.md#sym-485865)

<a id="sym-485659"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 51 · prototype

```
TaskFutureUE::TaskFutureUE(FGraphEventRef Task)
```

[Разбор связанной реализации](symbols-0486.md#sym-485866)

<a id="sym-485660"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 53 · prototype

```
TaskFutureUE::TaskFutureUE(TaskFutureUE &&)
```

[Разбор связанной реализации](symbols-0486.md#sym-485867)

<a id="sym-485661"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 54 · prototype

```
TaskFutureUE::TaskFutureUE(const TaskFutureUE &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485662"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 55 · prototype

```
TaskFutureUE & TaskFutureUE::operator =(TaskFutureUE &&)
```

[Разбор связанной реализации](symbols-0486.md#sym-485868)

<a id="sym-485663"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 56 · prototype

```
TaskFutureUE & TaskFutureUE::operator =(const TaskFutureUE &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485664"></a>

## TaskFutureUE::Valid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 58 · prototype

```
bool TaskFutureUE::Valid() const
```

[Разбор связанной реализации](symbols-0486.md#sym-485869)

<a id="sym-485665"></a>

## TaskFutureUE::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 60 · prototype

```
void TaskFutureUE::Wait()
```

[Разбор связанной реализации](symbols-0486.md#sym-485870)

Комментарий исходника

```
bool Ready() const;
```

<a id="sym-485666"></a>

## TaskFuturesUE::TaskFuturesUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 70 · prototype

```
TaskFuturesUE::TaskFuturesUE()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485667"></a>

## TaskFuturesUE::~TaskFuturesUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 71 · prototype

```
TaskFuturesUE::~TaskFuturesUE()
```

[Разбор связанной реализации](symbols-0486.md#sym-485871)

<a id="sym-485668"></a>

## TaskFuturesUE::Reserve

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 73 · function

```
void TaskFuturesUE::Reserve(size_t size)
```

Передаёт управление m_futures.reserve с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает m_futures.reserve(size)
```

<a id="sym-485669"></a>

## TaskFuturesUE::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 75 · prototype

```
void TaskFuturesUE::Add(TaskFutureUE && future)
```

[Разбор связанной реализации](symbols-0486.md#sym-485872)

<a id="sym-485670"></a>

## TaskFuturesUE::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUE.h, строка 76 · prototype

```
void TaskFuturesUE::Wait()
```

[Разбор связанной реализации](symbols-0486.md#sym-485873)

<a id="sym-485671"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUtils.h, строка 33 · prototype

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(std::shared_ptr<TaskThreadPool> threadPool,int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1)
```

[Разбор связанной реализации](symbols-0486.md#sym-485874)

Комментарий исходника

```
@brief Run the tasks range with the provided thread pool. If the thread pool is not available, run all tasks in one call to processing function

Thread pool will call the processing function (which takes the start and end indices) in parallel until the whole range
of tasks is processed. If the thread pool is not available, the processing function will be called for the whole range in the thread
that called this function

@note It is assumed that the first tasks starts with index 0 and that the last is at index (range - 1)

@param[in] threadPool            - thread pool to use
@param[in] range                 - range of tasks
@param[in] processingFunction    - function that takes start and end index for the tasks to be processed
@param[in] numThreadsToUseHint   - optional, hint on how many threads to use at once (default is -1 which means use max available)
```

<a id="sym-485672"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/TaskThreadPoolUtils.h, строка 52 · prototype

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint=-1,bool createThreadPoolIfNotAvailable=true)
```

[Разбор связанной реализации](symbols-0486.md#sym-485875)

Комментарий исходника

```
@brief Create thread pool (optional) and run the tasks range. If the thread pool is not available, run all tasks in one call to processing function

Thread pool will call the processing function (which takes the start and end indices) in parallel until the whole range
of tasks is processed. If the thread pool is not available (not created or cant be created), the processing function will be called for the whole
range in the thread that called this function

@note It is assumed that the first tasks starts with index 0 and that the last is at index (range - 1)

@param[in] range                             - range of tasks
@param[in] processingFunction                - function that takes start and end index for the tasks to be processed
@param[in] createThreadPoolIfNotAvailable    - optional, indicates should the thread pool be created if not already available (default is true)
@param[in] numThreadsToUseHint               - optional, hint on how many threads to use at once (default is -1 which means use max available)
```

<a id="sym-485673"></a>

## Timecode::Timecode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 18 · prototype

```
Timecode::Timecode()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485674"></a>

## Timecode::Timecode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 20 · function

```
Timecode::Timecode(int hours,int minutes,int seconds,int frames,double fps)
```

AST · строки 20–28

```
21 Инициализирует — : m_hours(hours) , m_minutes(minutes) , m_seconds(seconds) , m_frames(frames) , m_fps(fps)
27 Вызывает MakeCanonical()
```

<a id="sym-485675"></a>

## Timecode::AddSeconds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 30 · function

```
void Timecode::AddSeconds(double seconds)
```

AST · строки 30–34

```
32 Обновляет m_frames операцией += с seconds * m_fps
33 Вызывает MakeCanonical()
```

<a id="sym-485676"></a>

## Timecode::Round

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 36 · function

```
void Timecode::Round()
```

AST · строки 36–40

```
38 Записывает в m_frames значение double(static_cast<int>(m_frames + 0.5))
39 Вызывает MakeCanonical()
```

<a id="sym-485677"></a>

## Timecode::MakeCanonical

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 42 · function

```
void Timecode::MakeCanonical()
```

AST · строки 42–53

```
44 Объявляет — const int additionalSeconds = static_cast<int>(m_frames / m_fps);
45 Записывает в m_frames значение fmod(m_frames, m_fps)
46 Обновляет m_seconds операцией += с additionalSeconds
47 Объявляет — const int additionalMinutes = m_seconds / 60;
48 Записывает в m_seconds значение m_seconds % 60
49 Обновляет m_minutes операцией += с additionalMinutes
50 Объявляет — const int additionalHours = m_minutes / 60;
51 Записывает в m_minutes значение m_minutes % 60
52 Обновляет m_hours операцией += с additionalHours
```

<a id="sym-485678"></a>

## Timecode::to_string

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 55 · function

```
std::string Timecode::to_string() const
```

AST · строки 55–60

```
57 Объявляет — char str[64];
58 Вызывает snprintf(str, 64, "%02i:%02i:%02i:%02i", m_hours, m_minutes, m_seconds, static_cast<int>(m_frames))
59 Возвращает std::string(str)
```

<a id="sym-485679"></a>

## Timecode::GetFps

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timecode.h, строка 62 · function

```
double Timecode::GetFps() const
```

AST · строки 62–62

```
62 Возвращает m_fps
```

<a id="sym-485680"></a>

## Timer::Timer

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timer.h, строка 14 · function

```
Timer::Timer()
```

Передаёт управление Restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Restart()
```

<a id="sym-485681"></a>

## Timer::Restart

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timer.h, строка 19 · function

```
void Timer::Restart()
```

AST · строки 19–19

```
19 Записывает в m_start значение std::chrono::high_resolution_clock::now()
```

<a id="sym-485682"></a>

## Timer::Current

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/include/carbon/utils/Timer.h, строка 21 · function

```
double Timer::Current()
```

AST · строки 21–25

```
23 Объявляет — auto end = std::chrono::high_resolution_clock::now();
24 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>(end - m_start).count() / 1000000.0
```

<a id="sym-485683"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Integration.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–13

```
10 Объявляет — static pma::AlignedMemoryResource mem;
11 Объявляет — static Integration params = {Logger(), &mem};
12 Возвращает params
```

<a id="sym-485684"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Logger.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

Границы Ctags · строки 8–23

```
12 Выбор ветви — switch (logLevel)
14   Ветка LogLevel::DEBUG
14     Возвращает "[DEBUG]:"
15   Ветка LogLevel::INFO
15     Возвращает "[INFO]:"
16   Ветка LogLevel::WARNING
16     Возвращает "[WARNING]:"
17   Ветка LogLevel::CRITICAL
17     Возвращает "[CRITICAL]:"
18   Ветка LogLevel::VERBOSE
18     Возвращает "[VERBOSE]:"
19   Ветка LogLevel::FATAL
19     Возвращает "[FATAL]:"
20   Ветка LogLevel::ERR
21   Ветка default
21     Возвращает "[ERROR]:"
```

<a id="sym-485685"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Logger.cpp, строка 25 · prototype

```
Logger::Logger()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485686"></a>

## Logger::Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Logger.cpp, строка 27 · function

```
Logger::Logger(LogFunction logFunction)
```

AST · строки 27–30

```
27 Инициализирует — : m_logFunction(logFunction)
29 Пустое тело функции.
```

<a id="sym-485687"></a>

## Logger::~Logger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Logger.cpp, строка 32 · prototype

```
Logger::~Logger()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485688"></a>

## Logger::DefaultLogger

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/common/Logger.cpp, строка 34 · function

```
void Logger::DefaultLogger(LogLevel logLevel,const char * format,...)
```

AST · строки 34–49

```
36 Объявляет — static std::mutex mut{};
37 Объявляет — std::lock_guard logGuard(mut);
38 Вызывает printf("%s", LogLevel2String(logLevel))
40 Объявляет — va_list Args;
41 Вызывает va_start(Args, format)
42 Вызывает vprintf(format, Args)
43 Вызывает va_end(Args)
45 Если (logLevel == LogLevel::FATAL)
47   Вызывает exit(-1)
```

<a id="sym-485689"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–10

```
9 Записывает в m_distortion значение Eigen::Vector<T, 5>::Zero()
```

<a id="sym-485690"></a>

## CameraModelOpenCV::~CameraModelOpenCV

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 12 · prototype

```
CameraModelOpenCV::~CameraModelOpenCV()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485691"></a>

## CameraModelOpenCV::GetDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 15 · function

```
const Eigen::Vector<T,5> & CameraModelOpenCV::GetDistortionParams() const
```

Границы Ctags · строки 15–17

```
16 Возвращает m_distortion
```

<a id="sym-485692"></a>

## CameraModelOpenCV::SetDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelOpenCV.cpp, строка 20 · function

```
void CameraModelOpenCV::SetDistortionParams(const Eigen::Vector<T,5> & distortion)
```

Выполняет присваивание m_distortion из distortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–22

```
21 Записывает в m_distortion значение distortion
```

<a id="sym-485693"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–13

```
9 Записывает в m_intrinsics значение Eigen::Matrix<T, 3, 3>::Identity()
10 Записывает в m_extrinsics значение Eigen::Matrix<T, 3, 4>::Identity()
11 Записывает в m_width значение 0
12 Записывает в m_height значение 0
```

<a id="sym-485694"></a>

## CameraModelPinhole::~CameraModelPinhole

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 15 · prototype

```
CameraModelPinhole::~CameraModelPinhole()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485695"></a>

## CameraModelPinhole::GetIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 18 · function

```
const Eigen::Matrix<T,3,3,Eigen::DontAlign> & CameraModelPinhole::GetIntrinsics() const
```

Границы Ctags · строки 18–20

```
19 Возвращает m_intrinsics
```

<a id="sym-485696"></a>

## CameraModelPinhole::SetIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 23 · function

```
void CameraModelPinhole::SetIntrinsics(const Eigen::Matrix<T,3,3,Eigen::DontAlign> & intrinsics)
```

AST · строки 23–28

```
24 Если ((intrinsics(1, 0) != 0) || (intrinsics(2, 0) != 0) || (intrinsics(2, 1) != 0) || (intrinsics(2, 2) != 1))
25   Выбрасывает исключение — throw std::runtime_error("Invalid intrinsics - needs to be an upper triangular matrix with K(2,2) == 1");
27 Записывает в m_intrinsics значение intrinsics
```

<a id="sym-485697"></a>

## CameraModelPinhole::GetExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 31 · function

```
const Eigen::Matrix<T,3,4,Eigen::DontAlign> & CameraModelPinhole::GetExtrinsics() const
```

Границы Ctags · строки 31–33

```
32 Возвращает m_extrinsics
```

<a id="sym-485698"></a>

## CameraModelPinhole::SetExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 36 · function

```
void CameraModelPinhole::SetExtrinsics(const Eigen::Matrix<T,3,4,Eigen::DontAlign> & extrinsics)
```

AST · строки 36–43

```
37 Если (((extrinsics.topLeftCorner(3, 3) * extrinsics.topLeftCorner(3, 3).transpose()) - Eigen::Matrix3<T>::Identity()).norm() > T(1e-3))
40   Выбрасывает исключение — throw std::runtime_error("Invalid extrinsics - Rotation matrix is not orthogonal.");
42 Записывает в m_extrinsics значение extrinsics
```

<a id="sym-485699"></a>

## CameraModelPinhole::GetWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 46 · function

```
int CameraModelPinhole::GetWidth() const
```

AST · строки 46–48

```
47 Возвращает m_width
```

<a id="sym-485700"></a>

## CameraModelPinhole::SetWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 51 · function

```
void CameraModelPinhole::SetWidth(const int width)
```

Выполняет присваивание m_width из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–53

```
52 Записывает в m_width значение width
```

<a id="sym-485701"></a>

## CameraModelPinhole::GetHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 56 · function

```
int CameraModelPinhole::GetHeight() const
```

AST · строки 56–58

```
57 Возвращает m_height
```

<a id="sym-485702"></a>

## CameraModelPinhole::SetHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 61 · function

```
void CameraModelPinhole::SetHeight(const int height)
```

Выполняет присваивание m_height из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–63

```
62 Записывает в m_height значение height
```

<a id="sym-485703"></a>

## CameraModelPinhole::GetLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 66 · function

```
std::string CameraModelPinhole::GetLabel() const
```

AST · строки 66–68

```
67 Возвращает m_label
```

<a id="sym-485704"></a>

## CameraModelPinhole::SetLabel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 71 · function

```
void CameraModelPinhole::SetLabel(const std::string label)
```

Выполняет присваивание m_label из label. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–73

```
72 Записывает в m_label значение label
```

<a id="sym-485705"></a>

## CameraModelPinhole::GetModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 76 · function

```
std::string CameraModelPinhole::GetModel() const
```

AST · строки 76–78

```
77 Возвращает m_model
```

<a id="sym-485706"></a>

## CameraModelPinhole::SetModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 81 · function

```
void CameraModelPinhole::SetModel(const std::string model)
```

Выполняет присваивание m_model из model. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–83

```
82 Записывает в m_model значение model
```

<a id="sym-485707"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–58

```
10 Объявляет — std::string data;
11 Защищённый блок — try
12   Записывает в data значение ReadFile(filename.c_str())
13   Обработчик исключения — catch (std::exception& e)
14     Объявляет — std::string msg = "Failed reading JSON file at given path. Error: {}";
15     Вызывает CARBON_CRITICAL(msg, e.what())
17 Объявляет — JsonElement json = ReadJson(data);
18 Если (!json.IsArray())
19   Вызывает CARBON_CRITICAL("Json camera file should contains an array as top level.")
22 Объявляет — std::vector<CameraModelOpenCV<T> > cameras;
24 Объявляет — int frameWidth, frameHeight;
25 Объявляет — std::string label, model;
26 Объявляет — Eigen::Matrix3<T> intrinsics;
27 Объявляет — Eigen::Matrix<T, 3, 4> extrinsics;
28 Объявляет — Eigen::Vector<T, 5> distortionOpenCV;
30 Перебор — for (const auto& obj : json.Array())
31   Если (!obj.Contains("metadata"))
32     Вызывает CARBON_CRITICAL("Json camera file should contain an array of objects that have a metadata field.")
34   Если (obj["metadata"]["type"].Get<std::string>() == "camera")
35     Объявляет — CameraModelOpenCV<T> camera;
37     Вызывает ReadCameraMetadataJson(obj, label, model, frameWidth, frameHeight)
39     Вызывает camera.SetLabel(label)
40     Вызывает camera.SetModel(model)
41     Вызывает camera.SetWidth(frameWidth)
42     Вызывает camera.SetHeight(frameHeight)
44     Вызывает ReadIntrinsicsJson<T>(obj, intrinsics)
45     Вызывает camera.SetIntrinsics(intrinsics)
47     Вызывает ReadExtrinsicsJson<T>(obj, extrinsics)
48     Вызывает camera.SetExtrinsics(extrinsics)
50     Вызывает ReadDistortionOpenCVJson<T>(obj, distortionOpenCV)
51     Вызывает camera.SetDistortionParams(distortionOpenCV)
53     Вызывает cameras.push_back(camera)
57 Возвращает cameras
```

<a id="sym-485708"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 61 · function

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelJson(const std::string & filename)
```

AST · строки 61–106

```
62 Объявляет — std::string data;
63 Защищённый блок — try
64   Записывает в data значение ReadFile(filename.c_str())
65   Обработчик исключения — catch (std::exception& e)
66     Объявляет — std::string msg = "Failed reading JSON file at given path. Error: {}";
67     Вызывает CARBON_CRITICAL(msg, e.what())
69 Объявляет — JsonElement json = ReadJson(data);
70 Если (!json.IsArray())
71   Вызывает CARBON_CRITICAL("Json camera file should contains an array as top level.")
74 Объявляет — std::vector<CameraModelPinhole<T> > cameras;
76 Объявляет — int frameWidth, frameHeight;
77 Объявляет — std::string label, model;
78 Объявляет — Eigen::Matrix3<T> intrinsics;
79 Объявляет — Eigen::Matrix<T, 3, 4> extrinsics;
81 Перебор — for (const auto& obj : json.Array())
82   Если (!obj.Contains("metadata"))
83     Вызывает CARBON_CRITICAL("Json camera file should contain an array of objects that have a metadata field.")
85   Если (obj["metadata"]["type"].Get<std::string>() == "camera")
86     Объявляет — CameraModelOpenCV<T> camera;
88     Вызывает ReadCameraMetadataJson(obj, label, model, frameWidth, frameHeight)
90     Вызывает camera.SetLabel(label)
91     Вызывает camera.SetModel(model)
92     Вызывает camera.SetWidth(frameWidth)
93     Вызывает camera.SetHeight(frameHeight)
95     Вызывает ReadIntrinsicsJson<T>(obj, intrinsics)
96     Вызывает camera.SetIntrinsics(intrinsics)
98     Вызывает ReadExtrinsicsJson<T>(obj, extrinsics)
99     Вызывает camera.SetExtrinsics(extrinsics)
101     Вызывает cameras.push_back(camera)
105 Возвращает cameras
```

<a id="sym-485709"></a>

## WriteOpenCvModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 109 · function

```
void WriteOpenCvModelJson(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

AST · строки 109–151

```
110 Объявляет — JsonElement j(JsonElement::JsonType::Array);
112 Объявляет — JsonElement metadataObj(JsonElement::JsonType::Object);
113 Объявляет — JsonElement fileinfo = WriteFileinfo();
114 Вызывает metadataObj.Insert("metadata", std::move(fileinfo))
116 Вызывает j.Append(std::move(metadataObj))
118 Объявляет — CameraModelOpenCV<T> camera;
119 Объявляет — Eigen::Matrix<T, 3, 3> K;
120 Объявляет — Eigen::Matrix<T, 3, 4> transform;
121 Объявляет — Eigen::Vector<T, 5> D;
122 Объявляет — std::string label, model;
123 Объявляет — int frameWidth, frameHeight;
125 Цикл — for (size_t i = 0; i < cameras.size(); i++)
126   Объявляет — JsonElement cameraObj(JsonElement::JsonType::Object);
127   Записывает в camera значение cameras[i]
128   Защищённый блок — try
129     Записывает в K значение camera.GetIntrinsics()
130     Записывает в D значение camera.GetDistortionParams()
131     Записывает в transform значение camera.GetExtrinsics()
132     Записывает в label значение camera.GetLabel()
133     Записывает в model значение camera.GetModel()
134     Записывает в frameWidth значение camera.GetWidth()
135     Записывает в frameHeight значение camera.GetHeight()
136     Обработчик исключения — catch (std::exception& e)
137       Объявляет — std::string msg = "Failure to write camera data to json. Cannot load camera data. Error: {}";
138       Вызывает CARBON_CRITICAL(msg, e.what())
141   Вызывает WriteCameraMetadataJson(cameraObj, frameWidth, frameHeight, label, model)
142   Вызывает WriteIntrinsicsJson<T>(cameraObj, K)
143   Вызывает WriteDistortionOpenCVJson<T>(cameraObj, D)
144   Объявляет — JsonElement cameraExtrinsics = WriteExtrinsicsJson<T>(transform);
145   Вызывает cameraObj.Insert("transform", std::move(cameraExtrinsics))
147   Вызывает j.Append(std::move(cameraObj))
150 Вызывает WriteFile(filename, WriteJson(j, /*tabs=*/ 1))
```

<a id="sym-485710"></a>

## WritePinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 154 · function

```
void WritePinholeModelJson(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

AST · строки 154–194

```
155 Объявляет — JsonElement j(JsonElement::JsonType::Array);
157 Объявляет — JsonElement metadataObj(JsonElement::JsonType::Object);
158 Объявляет — JsonElement fileinfo = WriteFileinfo();
159 Вызывает metadataObj.Insert("metadata", std::move(fileinfo))
161 Вызывает j.Append(std::move(metadataObj))
163 Объявляет — CameraModelPinhole<T> camera;
164 Объявляет — Eigen::Matrix<T, 3, 3> K;
165 Объявляет — Eigen::Matrix<T, 3, 4> transform;
166 Объявляет — Eigen::Vector<T, 5> D;
167 Объявляет — std::string label, model;
168 Объявляет — int frameWidth, frameHeight;
170 Цикл — for (size_t i = 0; i < cameras.size(); i++)
171   Объявляет — JsonElement cameraObj(JsonElement::JsonType::Object);
172   Записывает в camera значение cameras[i]
173   Защищённый блок — try
174     Записывает в K значение camera.GetIntrinsics()
175     Записывает в transform значение camera.GetExtrinsics()
176     Записывает в label значение camera.GetLabel()
177     Записывает в model значение camera.GetModel()
178     Записывает в frameWidth значение camera.GetWidth()
179     Записывает в frameHeight значение camera.GetHeight()
180     Обработчик исключения — catch (std::exception& e)
181       Объявляет — std::string msg = "Failure to write camera data to json. Cannot load camera data. Error: {}";
182       Вызывает CARBON_CRITICAL(msg, e.what())
185   Вызывает WriteCameraMetadataJson(cameraObj, frameWidth, frameHeight, label, model)
186   Вызывает WriteIntrinsicsJson<T>(cameraObj, K)
187   Объявляет — JsonElement cameraExtrinsics = WriteExtrinsicsJson<T>(transform);
188   Вызывает cameraObj.Insert("transform", std::move(cameraExtrinsics))
190   Вызывает j.Append(std::move(cameraObj))
193 Вызывает WriteFile(filename, WriteJson(j, /*tabs=*/ 1))
```

<a id="sym-485711"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 197 · function

```
std::vector<CameraModelOpenCV<T>> ReadOpenCvModelXml(const std::string & filename)
```

AST · строки 197–256

```
198 Объявляет — std::vector<CameraModelOpenCV<T> > cameras;
199 Объявляет — std::map<int, CameraModelOpenCV<T> > sensors;
201 Объявляет — XMLElement element = ReadXML(ReadFile(filename.c_str()));
202 Если (element.Name() != "document")
203   Вызывает CARBON_CRITICAL("xml file does not start with root node \"document\", but {}", element.Name())
205 Объявляет — XMLElement* xmlChunk = element.UniqueChild("chunk");
206 Объявляет — XMLElement* xmlSensors = xmlChunk->UniqueChild("sensors");
207 Объявляет — std::vector<XMLElement*> allXmlSensor = xmlSensors->ChildrenWithName("sensor");
209 Перебор — for (auto xmlSensor : allXmlSensor)
210   Объявляет — int id, width, height;
211   Объявляет — Eigen::Matrix3<T> intrinsics;
212   Объявляет — Eigen::Vector<T, 5> distortion;
213   Объявляет — Eigen::Matrix<T, 3, 4> extrinsics;
214   Вызывает ReadSensorMetadataXml(xmlSensor, width, height, id)
215   Объявляет — XMLElement* xmlCalibration = xmlSensor->UniqueChild("calibration");
217   Вызывает ReadIntrinsicsXml<T>(xmlCalibration, intrinsics, width, height)
218   Вызывает ReadDistortionOpenCvXml<T>(xmlCalibration, distortion)
220   Объявляет — CameraModelOpenCV<T> sensor;
221   Вызывает sensor.SetWidth(width)
222   Вызывает sensor.SetHeight(height)
223   Вызывает sensor.SetIntrinsics(intrinsics)
224   Вызывает sensor.SetDistortionParams(distortion)
226   Записывает в sensors[id] значение sensor
229 Объявляет — T scale;
230 Объявляет — Eigen::Matrix4d globalTransform;
231 Объявляет — Eigen::Matrix<T, 3, 4> transform;
232 Вызывает ReadGlobalTransformXml<T>(xmlChunk, globalTransform, scale)
234 Объявляет — XMLElement* xmlCameras = xmlChunk->UniqueChild< /*failIfNotUnique=*/ false>("cameras");
235 Объявляет — std::vector<XMLElement*> allXmlCamera = xmlCameras->ChildrenWithName("camera");
237 Объявляет — std::vector<XMLElement*> allXmlGroup = xmlCameras->ChildrenWithName("group");
238 Перебор — for (XMLElement* xmlGroup : allXmlGroup)
239   Объявляет — std::vector<XMLElement*> allGroupXmlCamera = xmlGroup->ChildrenWithName("camera");
240   Вызывает allXmlCamera.insert(allXmlCamera.end(), allGroupXmlCamera.begin(), allGroupXmlCamera.end())
243 Перебор — for (XMLElement* xmlCamera : allXmlCamera)
244   Объявляет — const int sensorId = std::stoi(xmlCamera->Attribute("sensor_id"));
245   Если (sensors.find(sensorId) == sensors.end())
246     Вызывает CARBON_CRITICAL("sensor id {} does not exist", sensorId)
248   Объявляет — CameraModelOpenCV<T> camera = sensors[sensorId];
249   Вызывает camera.SetLabel(xmlCamera->Attribute("label"))
250   Вызывает ReadExtrinsicsXml<T>(xmlCamera, globalTransform, transform, scale)
251   Вызывает camera.SetExtrinsics(transform)
252   Вызывает cameras.push_back(camera)
255 Возвращает cameras
```

<a id="sym-485712"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 259 · function

```
std::vector<CameraModelPinhole<T>> ReadPinholeModelXml(const std::string & filename)
```

AST · строки 259–313

```
260 Объявляет — std::vector<CameraModelPinhole<T> > cameras;
261 Объявляет — std::map<int, CameraModelPinhole<T> > sensors;
263 Объявляет — XMLElement element = ReadXML(ReadFile(filename.c_str()));
264 Если (element.Name() != "document")
265   Вызывает CARBON_CRITICAL("xml file does not start with root node \"document\", but {}", element.Name())
267 Объявляет — XMLElement* xmlChunk = element.UniqueChild("chunk");
268 Объявляет — XMLElement* xmlSensors = xmlChunk->UniqueChild("sensors");
269 Объявляет — std::vector<XMLElement*> allXmlSensor = xmlSensors->ChildrenWithName("sensor");
271 Перебор — for (auto xmlSensor : allXmlSensor)
272   Объявляет — int id, width, height;
273   Объявляет — Eigen::Matrix3<T> intrinsics;
274   Объявляет — Eigen::Vector<T, 5> distortion;
275   Объявляет — Eigen::Matrix<T, 3, 4> extrinsics;
276   Вызывает ReadSensorMetadataXml(xmlSensor, width, height, id)
277   Объявляет — XMLElement* xmlCalibration = xmlSensor->UniqueChild("calibration");
279   Вызывает ReadIntrinsicsXml<T>(xmlCalibration, intrinsics, width, height)
281   Объявляет — CameraModelPinhole<T> sensor;
282   Вызывает sensor.SetWidth(width)
283   Вызывает sensor.SetHeight(height)
284   Вызывает sensor.SetIntrinsics(intrinsics)
286   Записывает в sensors[id] значение sensor
289 Объявляет — T scale;
290 Объявляет — Eigen::Matrix4d globalTransform;
291 Объявляет — Eigen::Matrix<T, 3, 4> transform;
292 Вызывает ReadGlobalTransformXml<T>(xmlChunk, globalTransform, scale)
294 Объявляет — XMLElement* xmlCameras = xmlChunk->UniqueChild< /*failIfNotUnique=*/ false>("cameras");
295 Объявляет — std::vector<XMLElement*> allXmlCamera = xmlCameras->ChildrenWithName("camera");
297 Перебор — for (XMLElement* xmlCamera : allXmlCamera)
298   Объявляет — const int sensorId = std::stoi(xmlCamera->Attribute("sensor_id"));
299   Если (sensors.find(sensorId) == sensors.end())
300     Вызывает CARBON_CRITICAL("sensor id {} does not exist", sensorId)
303   Объявляет — CameraModelPinhole<T> camera = sensors[sensorId];
304   Вызывает camera.SetLabel(xmlCamera->Attribute("label"))
306   Вызывает ReadExtrinsicsXml<T>(xmlCamera, globalTransform, transform, scale)
307   Вызывает camera.SetExtrinsics(transform)
309   Вызывает cameras.push_back(camera)
312 Возвращает cameras
```

<a id="sym-485713"></a>

## WriteOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 316 · function

```
void WriteOpenCvModelXml(const std::string & filename,const std::vector<CameraModelOpenCV<T>> & cameras)
```

AST · строки 316–338

```
317 Объявляет — XMLElement xmlRoot("document");
318 Объявляет — XMLElement& xmlChunk = xmlRoot.AddChild("chunk");
319 Объявляет — XMLElement& xmlSensors = xmlChunk.AddChild("sensors");
320 Объявляет — XMLElement& xmlCameras = xmlChunk.AddChild("cameras");
322 Цикл — for (int i = 0; i < int(cameras.size()); ++i)
323   Объявляет — const CameraModelOpenCV<T>& camera = cameras[i];
324   Объявляет — XMLElement& xmlSensor = xmlSensors.AddChild("sensor");
325   Вызывает WriteSensorMetadataXml(xmlSensor, camera.GetWidth(), camera.GetHeight(), i)
327   Объявляет — XMLElement& xmlCalibration = xmlSensor.AddChild("calibration");
329   Вызывает WriteIntrinsicsXml<T>(xmlCalibration, camera.GetIntrinsics(), camera.GetWidth(), camera.GetHeight())
330   Вызывает WriteDistortionOpenCVXml<T>(xmlCalibration, camera.GetDistortionParams())
332   Объявляет — XMLElement& xmlCamera = xmlCameras.AddChild("camera");
333   Вызывает WriteCameraMetadataXml(xmlCamera, camera.GetLabel(), i)
334   Вызывает WriteExtrinsicsXml<T>(xmlCamera, camera.GetExtrinsics())
337 Вызывает WriteFile(filename, WriteXML(xmlRoot))
```

<a id="sym-485714"></a>

## WritePinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 341 · function

```
void WritePinholeModelXml(const std::string & filename,const std::vector<CameraModelPinhole<T>> & cameras)
```

AST · строки 341–362

```
342 Объявляет — XMLElement xmlRoot("document");
343 Объявляет — XMLElement& xmlChunk = xmlRoot.AddChild("chunk");
344 Объявляет — XMLElement& xmlSensors = xmlChunk.AddChild("sensors");
345 Объявляет — XMLElement& xmlCameras = xmlChunk.AddChild("cameras");
347 Цикл — for (int i = 0; i < int(cameras.size()); ++i)
348   Объявляет — const CameraModelPinhole<T>& camera = cameras[i];
349   Объявляет — XMLElement& xmlSensor = xmlSensors.AddChild("sensor");
350   Вызывает WriteSensorMetadataXml(xmlSensor, camera.GetWidth(), camera.GetHeight(), i)
352   Объявляет — XMLElement& xmlCalibration = xmlSensor.AddChild("calibration");
354   Вызывает WriteIntrinsicsXml<T>(xmlCalibration, camera.GetIntrinsics(), camera.GetWidth(), camera.GetHeight())
356   Объявляет — XMLElement& xmlCamera = xmlCameras.AddChild("camera");
357   Вызывает WriteCameraMetadataXml(xmlCamera, camera.GetLabel(), i)
358   Вызывает WriteExtrinsicsXml<T>(xmlCamera, camera.GetExtrinsics())
361 Вызывает WriteFile(filename, WriteXML(xmlRoot))
```

<a id="sym-485715"></a>

## ReadOpenCvModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 364 · prototype

```
std::vector ReadOpenCvModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485716"></a>

## ReadOpenCvModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 365 · prototype

```
std::vector ReadOpenCvModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485717"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 366 · prototype

```
std::vector ReadPinholeModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485718"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 367 · prototype

```
std::vector ReadPinholeModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485719"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 369 · prototype

```
std::vector ReadOpenCvModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485720"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 370 · prototype

```
std::vector ReadOpenCvModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485721"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 371 · prototype

```
std::vector ReadPinholeModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485722"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/CameraIO.cpp, строка 372 · prototype

```
std::vector ReadPinholeModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-485723"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–14

```
13 Возвращает (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\0')
```

<a id="sym-485724"></a>

## IsDigit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 17 · function

```
bool IsDigit(const char c)
```

AST · строки 17–19

```
18 Возвращает (c >= '0' && c <= '9')
```

<a id="sym-485725"></a>

## SkipWhitespace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 22 · function

```
void SkipWhitespace(const char * buf,size_t & pos,size_t end)
```

AST · строки 22–26

```
23 Цикл с условием — while (pos < end && IsWhitespace(buf[pos]))
24   Операция — pos++
```

<a id="sym-485726"></a>

## ParseAndExpectString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 30 · function

```
void ParseAndExpectString(const char * buf,size_t & pos,size_t end,const char (& expectedString)[N])
```

AST · строки 30–41

```
31 Объявляет — constexpr size_t N1 = N - 1;
32 Если (pos + N1 <= end)
33   Если (strncmp(buf + pos, expectedString, N1))
34     Вызывает CARBON_CRITICAL("json parser: expecting '{}', but got '{}'", std::string(expectedString, N1), std::string(buf + pos, N1))
37   Обновляет pos операцией += с N1
38 Иначе
39   Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for '{}'", std::string(expectedString, N1))
```

<a id="sym-485727"></a>

## IsEndOfNumber

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 46 · function

```
bool IsEndOfNumber(const char * buf,size_t pos,size_t end)
```

AST · строки 46–52

```
47 Если (pos < end)
48   Объявляет — const char c = buf[pos];
49   Возвращает IsWhitespace(c) || c == ',' || c == ']' || c == '}'
51 Возвращает true
```

<a id="sym-485728"></a>

## ReadNumberJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 55 · function

```
JsonElement ReadNumberJsonElement(const char * buf,size_t & pos,size_t end)
```

AST · строки 55–137

```
56 Если (pos < end)
57   Объявляет — const size_t startPos = pos;
59   Объявляет — const bool isNegative = (buf[pos] == '-');
60   Если (isNegative)
61     Операция — pos++
64   Если (pos >= end)
65     Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for number")
67   Если (!IsDigit(buf[pos]))
68     Вызывает CARBON_CRITICAL("json parser: syntax error while parsing number; expected digit but read {}", buf[pos])
70   Операция — pos++
71   Цикл с условием — while (pos < end && IsDigit(buf[pos]))
72     Операция — pos++
75   Если (IsEndOfNumber(buf, pos, end))
77     Возвращает JsonElement((int64_t)std::stoll(std::string(buf + startPos, pos - startPos)))
80   Вызывает CARBON_ASSERT(pos < end, "we should not be at the end of the stream")
83   Объявляет — bool hasFraction = (buf[pos] == '.');
84   Если (hasFraction)
85     Операция — pos++
86     Если (pos < end)
87       Если (!IsDigit(buf[pos]))
88         Вызывает CARBON_CRITICAL( "json parser: syntax error while parsing number; expected digit after '.' but read {}", buf[pos])
92       Цикл с условием — while (pos < end && IsDigit(buf[pos]))
93         Операция — pos++
95     Иначе
96       Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for fractional part of number")
100   Если (IsEndOfNumber(buf, pos, end))
102     Возвращает JsonElement(std::stod(std::string(buf + startPos, pos - startPos)))
105   Вызывает CARBON_ASSERT(pos < end, "we should not be at the end of the stream")
108   Объявляет — const char c = buf[pos];
109   Если ((c == 'e') || (c == 'E'))
110     Операция — pos++
111     Если (pos < end)
112       Если ((buf[pos] == '+') || (buf[pos] == '-'))
113         Операция — pos++
116     Если (pos < end)
117       Если (!IsDigit(buf[pos]))
118         Вызывает CARBON_CRITICAL( "json parser: syntax error while parsing number; expected digit after 'e' but read {}", buf[pos])
122       Цикл с условием — while (pos < end && IsDigit(buf[pos]))
123         Операция — pos++
126       Возвращает JsonElement(std::stod(std::string(buf + startPos, pos - startPos)))
127     Иначе
128       Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for exponential part of number")
130   Иначе
131     Вызывает CARBON_CRITICAL("json parser: unexpected symbol '{}' while parsing for exponential part of number {}", c, std::string(buf + startPos, pos + 1 - startPos))
134 Иначе
135   Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for number")
```

<a id="sym-485729"></a>

## ReadStringJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 140 · function

```
JsonElement ReadStringJsonElement(const char * buf,size_t & pos,size_t end)
```

AST · строки 140–169

```
141 Вызывает CARBON_ASSERT(pos < end, "json parser: ReadStringJsonElement expects at least one character to read")
142 Вызывает CARBON_ASSERT(buf[pos] == '\"', "json parser: ReadStringJsonElement expects first character to be '\"'")
143 Операция — pos++
144 Объявляет — std::string result;
145 Объявляет — bool escape = false;
146 Цикл с условием — while (true)
147   Если (pos >= end)
148     Вызывает CARBON_CRITICAL("json parser: unexpected of end of stream while parsing for closing quote")
150   Объявляет — char c = buf[pos++];
151   Если (escape)
152     Выбор ветви — switch (c)
153       Ветка '"'
153         Обновляет result операцией += с '"'
153         Выходит из ближайшего цикла или switch — break;
154       Ветка '\\'
154         Обновляет result операцией += с '\\'
154         Выходит из ближайшего цикла или switch — break;
155       Ветка 'n'
155         Обновляет result операцией += с '\n'
155         Выходит из ближайшего цикла или switch — break;
156       Ветка 'r'
156         Обновляет result операцией += с '\r'
156         Выходит из ближайшего цикла или switch — break;
157       Ветка 't'
157         Обновляет result операцией += с '\t'
157         Выходит из ближайшего цикла или switch — break;
158       Ветка default
158         Обновляет result операцией += с c
158         Выходит из ближайшего цикла или switch — break;
160     Записывает в escape значение false
161   Иначе
161     Если (c == '\\')
162       Записывает в escape значение true
163     Иначе
163       Если (c == '\"')
164         Возвращает JsonElement(std::move(result))
165       Иначе
166         Обновляет result операцией += с c
```

<a id="sym-485730"></a>

## ReadJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 171 · prototype

```
JsonElement ReadJsonElement(const char * buf,size_t & pos,size_t end)
```

[Разбор связанной реализации](symbols-0486.md#sym-485733)

<a id="sym-485731"></a>

## ReadArrayJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 174 · function

```
JsonElement ReadArrayJsonElement(const char * buf,size_t & pos,size_t end)
```

AST · строки 174–200

```
175 Вызывает CARBON_ASSERT(pos < end, "json parser: ReadArrayJsonElement expects at least one character to read")
176 Вызывает CARBON_ASSERT(buf[pos] == '[', "json parser: ReadArrayJsonElement expects first character to be '['")
177 Операция — pos++
178 Объявляет — std::vector<JsonElement> arrayElements;
179 Цикл с условием — while (true)
180   Вызывает SkipWhitespace(buf, pos, end)
181   Если (pos < end)
182     Если (buf[pos] == ']')
183       Операция — pos++
185       Возвращает JsonElement(std::move(arrayElements))
186     Иначе
187       Вызывает arrayElements.emplace_back(ReadJsonElement(buf, pos, end))
188       Вызывает SkipWhitespace(buf, pos, end)
189       Если (pos < end)
190         Если (buf[pos] == ',')
191           Операция — pos++
192           Вызывает SkipWhitespace(buf, pos, end)
196   Иначе
197     Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing array")
```

<a id="sym-485732"></a>

## ReadObjectJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 203 · function

```
JsonElement ReadObjectJsonElement(const char * buf,size_t & pos,size_t end)
```

AST · строки 203–246

```
204 Вызывает CARBON_ASSERT(pos < end, "json parser: ReadObjectJsonElement expects at least one character to read")
205 Вызывает CARBON_ASSERT(buf[pos] == '{', "json parser: ReadObjectJsonElement expects first character to be '{'")
206 Операция — pos++
207 Объявляет — std::map<std::string, JsonElement> objectElements;
208 Цикл с условием — while (true)
209   Вызывает SkipWhitespace(buf, pos, end)
210   Если (pos < end)
211     Если (buf[pos] == '}')
212       Операция — pos++
214       Возвращает JsonElement(std::move(objectElements))
215     Иначе
216       Объявляет — JsonElement keyElement = ReadJsonElement(buf, pos, end);
217       Если (!keyElement.IsString())
218         Вызывает CARBON_CRITICAL("json parser: object does not contain a string key")
220       Объявляет — const std::string key = keyElement.String();
221       Если (objectElements.find(key) != objectElements.end())
222         Вызывает CARBON_CRITICAL("json parser: object already contains key \"{}\"", key)
224       Вызывает SkipWhitespace(buf, pos, end)
225       Если (pos >= end)
226         Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing for ':'")
228       Если (buf[pos] != ':')
229         Вызывает CARBON_CRITICAL("json parser: unexpected symbol '{}' while parsing for ':'", buf[pos])
231       Операция — pos++
232       Объявляет — JsonElement element = ReadJsonElement(buf, pos, end);
233       Вызывает objectElements.try_emplace(key, std::move(element))
234       Вызывает SkipWhitespace(buf, pos, end)
235       Если (pos < end)
236         Если (buf[pos] == ',')
237           Операция — pos++
238           Вызывает SkipWhitespace(buf, pos, end)
242   Иначе
243     Вызывает CARBON_CRITICAL("json parser: unexpected end of stream while parsing array")
```

<a id="sym-485733"></a>

## ReadJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 248 · function

```
JsonElement ReadJsonElement(const char * buf,size_t & pos,size_t end)
```

AST · строки 248–283

```
249 Вызывает SkipWhitespace(buf, pos, end)
250 Если (pos < end)
251   Объявляет — const char c = buf[pos];
252   Если (c == '{')
254     Возвращает ReadObjectJsonElement(buf, pos, end)
255   Иначе
255     Если (c == '[')
257       Возвращает ReadArrayJsonElement(buf, pos, end)
258     Иначе
258       Если (c == '\"')
260         Возвращает ReadStringJsonElement(buf, pos, end)
261       Иначе
261         Если (c == 'f')
263           Вызывает ParseAndExpectString(buf, pos, end, "false")
264           Возвращает JsonElement(JsonElement::JsonType::False)
265         Иначе
265           Если (c == 't')
267             Вызывает ParseAndExpectString(buf, pos, end, "true")
268             Возвращает JsonElement(JsonElement::JsonType::True)
269           Иначе
269             Если (c == 'n')
271               Вызывает ParseAndExpectString(buf, pos, end, "null")
272               Возвращает JsonElement(JsonElement::JsonType::Null)
273             Иначе
273               Если (c == '-')
274                 Возвращает ReadNumberJsonElement(buf, pos, end)
275               Иначе
275                 Если (IsDigit(c))
276                   Возвращает ReadNumberJsonElement(buf, pos, end)
277                 Иначе
278                   Вызывает CARBON_CRITICAL("json parser: unexpected character '{}' as start token", c)
280 Иначе
281   Вызывает CARBON_CRITICAL("json parser: unexpected end of stream")
```

<a id="sym-485734"></a>

## ReadJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 285 · function

```
JsonElement ReadJson(const std::string & jsonString)
```

AST · строки 285–297

```
286 Объявляет — const char* buf = jsonString.data();
287 Объявляет — size_t pos = 0;
288 Объявляет — size_t end = jsonString.size();
289 Объявляет — JsonElement element = ReadJsonElement(buf, pos, end);
290 Вызывает SkipWhitespace(buf, pos, end)
291 Если (pos != end)
292   Вызывает CARBON_CRITICAL( "json parser: expected end of input, but found additional text '{}'... at the end of the json file", std::string(buf + pos, std::min<size_t>(10, end - pos)))
296 Возвращает element
```

<a id="sym-485735"></a>

## WriteTabs

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 299 · function

```
void WriteTabs(std::ostream & s,int tabs)
```

AST · строки 299–303

```
300 Цикл — for (int i = 0; i < tabs; ++i)
301   Операция — s << '\t'
```

<a id="sym-485736"></a>

## WriteJsonElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 305 · function

```
void WriteJsonElement(std::ostream & s,const JsonElement & jsonElement,int tabs)
```

AST · строки 305–386

```
306 Выбор ветви — switch (jsonElement.Type())
307   Ветка JsonElement::JsonType::Null
308     Операция — s << "null"
309     Выходит из ближайшего цикла или switch — break;
310   Ветка JsonElement::JsonType::False
311     Операция — s << "false"
312     Выходит из ближайшего цикла или switch — break;
313   Ветка JsonElement::JsonType::True
314     Операция — s << "true"
315     Выходит из ближайшего цикла или switch — break;
316   Ветка JsonElement::JsonType::Int
317     Операция — s << fmt::to_string(jsonElement.Value<int64_t>())
318     Выходит из ближайшего цикла или switch — break;
319   Ветка JsonElement::JsonType::Double
320     Операция — s << fmt::to_string(jsonElement.Value<double>())
321     Выходит из ближайшего цикла или switch — break;
322   Ветка JsonElement::JsonType::String
323     Операция — s << '\"'
324     Перебор — for (unsigned char c : jsonElement.String())
325       Выбор ветви — switch (c)
326         Ветка '\"'
326           Операция — s << "\\\""
326           Выходит из ближайшего цикла или switch — break;
327         Ветка '\\'
327           Операция — s << "\\\\"
327           Выходит из ближайшего цикла или switch — break;
328         Ветка '\n'
328           Операция — s << "\\n"
328           Выходит из ближайшего цикла или switch — break;
329         Ветка '\r'
329           Операция — s << "\\r"
329           Выходит из ближайшего цикла или switch — break;
330         Ветка '\t'
330           Операция — s << "\\t"
330           Выходит из ближайшего цикла или switch — break;
331         Ветка default
332           Если (c < 0x20)
333             Объявляет — char buf[7];
334             Вызывает std::snprintf(buf, sizeof(buf), "\\u%04x", c)
335             Операция — s << buf
336           Иначе
337             Операция — s << static_cast<char>(c)
341     Операция — s << '\"'
342     Выходит из ближайшего цикла или switch — break;
343   Ветка JsonElement::JsonType::Array
344     Операция — s << '['
345     Объявляет — int counter = 0;
346     Перебор — for (const JsonElement& value : jsonElement.Array())
347       Если (counter++ != 0)
348         Операция — s << ','
350       Если (tabs >= 0)
351         Операция — s << '\n'
352         Вызывает WriteTabs(s, tabs > 0 ? tabs + 1 : tabs)
354       Вызывает WriteJsonElement(s, value, tabs > 0 ? tabs + 1 : tabs)
356     Если ((tabs >= 0) && (jsonElement.Size() > 0))
357       Операция — s << '\n'
358       Вызывает WriteTabs(s, tabs - 1)
360     Операция — s << ']'
361     Выходит из ближайшего цикла или switch — break;
362   Ветка JsonElement::JsonType::Object
363     Операция — s << '{'
364     Объявляет — int counter = 0;
365     Перебор — for (const auto& [key, value] : jsonElement.Map())
366       Если (counter++ != 0)
367         Операция — s << ','
369       Если (tabs >= 0)
370         Операция — s << '\n'
371         Вызывает WriteTabs(s, tabs)
373       Операция — s << '\"' << key << "\":"
374       Если (tabs >= 0)
375         Операция — s << " "
377       Вызывает WriteJsonElement(s, value, tabs > 0 ? tabs + 1 : tabs)
379     Если ((tabs >= 0) && (jsonElement.Size() > 0))
380       Операция — s << '\n'
381       Вызывает WriteTabs(s, tabs - 1)
383     Операция — s << '}'
384     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-485737"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 388 · function

```
void WriteJson(std::ostream & stream,const JsonElement & jsonElement,int tabs)
```

Передаёт управление WriteJsonElement с аргументами stream, jsonElement, tabs. Сам вызов записан как отдельная инструкция.

AST · строки 388–390

```
389 Вызывает WriteJsonElement(stream, jsonElement, tabs)
```

<a id="sym-485738"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/JsonIO.cpp, строка 392 · function

```
std::string WriteJson(const JsonElement & jsonElement,int tabs)
```

AST · строки 392–396

```
393 Объявляет — std::ostringstream s;
394 Вызывает WriteJson(s, jsonElement, tabs)
395 Возвращает s.str()
```

<a id="sym-485739"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(CARBON_NPY_NAMESPACE)
```

Границы Ctags · строки 8–10

```
10 Возвращает "<i4"
```

<a id="sym-485740"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 11 · function

```
std::string NpyTypeName()
```

AST · строки 11–11

```
11 Возвращает "<f4"
```

<a id="sym-485741"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 12 · function

```
std::string NpyTypeName()
```

AST · строки 12–12

```
12 Возвращает "<f8"
```

<a id="sym-485742"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 13 · function

```
std::string NpyTypeName()
```

AST · строки 13–13

```
13 Возвращает "<u1"
```

<a id="sym-485743"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 14 · function

```
std::string NpyTypeName()
```

AST · строки 14–14

```
14 Возвращает "<u2"
```

<a id="sym-485744"></a>

## NPYHeader::DataTypeSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 16 · function

```
int NPYHeader::DataTypeSize() const
```

AST · строки 16–39

```
18 Если (m_dataType == "<i4")
20   Возвращает 4
22 Иначе
22   Если (m_dataType == "<f4")
24     Возвращает 4
26   Иначе
26     Если (m_dataType == "<f8")
28       Возвращает 8
30     Иначе
30       Если (m_dataType == "<u1" || m_dataType == "|b1" || m_dataType == "|u1")
32         Возвращает 1
34       Иначе
34         Если (m_dataType == "<u2")
36           Возвращает 2
38         Иначе
38           Вызывает CARBON_CRITICAL("Unsupported dtype")
```

<a id="sym-485745"></a>

## readStringInQuotes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 44 · function

```
std::vector<char> readStringInQuotes(const std::vector<char> & htxt,int & cnt,int headerLen)
```

AST · строки 44–55

```
46 Объявляет — std::vector<char> result;
47 Объявляет — const char openingQuote = htxt[cnt++];
48 Цикл с условием — while (cnt < headerLen && htxt[cnt] != openingQuote)
50   Вызывает result.push_back(htxt[cnt++])
52 Вызывает result.push_back(0)
53 Операция — cnt++
54 Возвращает result
```

<a id="sym-485746"></a>

## SaveNPYRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 57 · function

```
void SaveNPYRaw(std::ostream & out,const NPYHeader & header,const uint8_t * data,size_t dataSize)
```

AST · строки 57–80

```
59 Объявляет — std::string htxt = std::string(magicString) + "    {\'descr\': \'" + header.m_dataType + "\', 'fortran_order': " + boolString[header.m_fortranOrder] + ", \'shape\': (";
61 Цикл — for (size_t i = 0; i < header.m_shape.size(); i++)
63   Обновляет htxt операцией += с std::to_string(header.m_shape[i])
64   Если (i != header.m_shape.size() - 1)
64     Обновляет htxt операцией += с ", "
66 Обновляет htxt операцией += с "), }"
67 Объявляет — const size_t htxtLen = htxt.size();
68 Объявляет — size_t hbufLen = (htxtLen + 63) & (~63);
69 Записывает в htxt[6] значение '\x01'
70 Записывает в htxt[7] значение '\x00'
71 Записывает в htxt[8] значение (hbufLen - 10) & 255
72 Записывает в htxt[9] значение ((hbufLen - 10) >> 8) & 255
74 Объявляет — std::string hbuf;
75 Вызывает hbuf.insert(0, hbufLen, ' ')
76 Вызывает hbuf.replace(0, htxtLen, htxt)
78 Вызывает out.write(&hbuf[0], hbufLen)
79 Вызывает out.write((const char*)data, dataSize)
```

<a id="sym-485747"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 82 · function

```
void LoadNPYRawHeader(const std::vector<char> & htxt,NPYHeader & header)
```

AST · строки 82–182

```
84 Записывает в header значение {}
86 Объявляет — const int headerLen = (int)htxt.size();
88 Объявляет — int cnt = 1;
89 Объявляет — unsigned char checks = 0;
90 Цикл — for (;;)
92   Если (cnt >= headerLen)
92     Выходит из ближайшего цикла или switch — break;
93   Если (htxt[cnt] == '}')
93     Выходит из ближайшего цикла или switch — break;
94   Если ((htxt[cnt] == ' ') || (htxt[cnt] == ','))
96     Операция — cnt++
97     Переходит к следующей итерации — continue;
99   Если ((htxt[cnt] == '\'') || (htxt[cnt] == '\"') || (htxt[cnt] == '`'))
101     Объявляет — const std::vector<char> str = readStringInQuotes(htxt, cnt, headerLen);
103     Цикл с условием — while (cnt < headerLen && (htxt[cnt] == ':' || htxt[cnt] == ' '))
105       Операция — cnt++
107     Если (std::strcmp(str.data(), "descr") == 0)
109       Объявляет — const std::vector<char> str2 = readStringInQuotes(htxt, cnt, headerLen);
110       Записывает в header.m_dataType значение std::string(&str2[0])
111       Обновляет checks операцией |= с 1
113     Иначе
113       Если (std::strcmp(str.data(), "fortran_order") == 0)
115         Объявляет — std::vector<char> str3;
116         Цикл с условием — while (cnt < headerLen && htxt[cnt] != ' ' && htxt[cnt] != ',')
118           Вызывает str3.push_back(htxt[cnt++])
120         Вызывает str3.push_back(0)
121         Операция — cnt++
122         Если (std::strcmp(str3.data(), "True") == 0)
124           Записывает в header.m_fortranOrder значение true
125           Обновляет checks операцией |= с 2
127         Иначе
127           Если (std::strcmp(str3.data(), "False") == 0)
129             Записывает в header.m_fortranOrder значение false
130             Обновляет checks операцией |= с 2
132           Иначе
132             Вызывает CARBON_CRITICAL("Unrecognized value for fortran_order")
134       Иначе
134         Если (std::strcmp(str.data(), "shape") == 0)
136           Если ((cnt >= headerLen) || (htxt[cnt++] != '('))
136             Вызывает CARBON_CRITICAL("Header parsing error")
137           Объявляет — bool numberStarted = false;
138           Объявляет — int number = 0;
139           Цикл — for (;;)
141             Если (cnt >= headerLen)
141               Выходит из ближайшего цикла или switch — break;
142             Если (!numberStarted)
144               Если (std::isdigit(static_cast<unsigned char>(htxt[cnt])))
146                 Записывает в numberStarted значение true
147                 Записывает в number значение htxt[cnt] - '0'
148                 Операция — cnt++
150               Иначе
150                 Если (htxt[cnt] == ')')
150                   Выходит из ближайшего цикла или switch — break;
151                 Иначе
151                   Если (htxt[cnt] == ' ')
151                     Операция — cnt++
152                   Иначе
152                     Вызывает CARBON_CRITICAL("Header parsing error")
154             Иначе
156               Если (std::isdigit(static_cast<unsigned char>(htxt[cnt])))
158                 Записывает в number значение 10 * number + (htxt[cnt] - '0')
159                 Операция — cnt++
161               Иначе
161                 Если ((htxt[cnt] == ',') || (htxt[cnt] == ' ') || (htxt[cnt] == ')'))
163                   Вызывает header.m_shape.push_back(number)
164                   Записывает в numberStarted значение false
165                   Обновляет checks операцией |= с 4
166                   Если (htxt[cnt++] == ')')
166                     Выходит из ближайшего цикла или switch — break;
167                   Если (cnt < headerLen && htxt[cnt] == ')')
167                     Операция — cnt++
167                     Выходит из ближайшего цикла или switch — break;
169                 Иначе
169                   Если (htxt[cnt] == 'L')
171                     Операция — cnt++
173                   Иначе
173                     Вызывает CARBON_CRITICAL("Header parsing error")
177         Иначе
177           Вызывает CARBON_CRITICAL("Unrecognized key in header")
179   Иначе
179     Вызывает CARBON_CRITICAL("Header parsing error")
181 Если (checks != 7)
181   Вызывает CARBON_CRITICAL("Header parsing error")
```

<a id="sym-485748"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 184 · function

```
void LoadNPYRawHeader(std::istream & in,NPYHeader & header)
```

AST · строки 184–208

```
186 Записывает в header значение {}
188 Объявляет — char preHeader[10];
189 Вызывает in.read(preHeader, 10)
190 Если (!in)
190   Вызывает CARBON_CRITICAL("Failed to read NumPy header")
191 Записывает в preHeader[9] значение '\0'
192 Если (std::strncmp(preHeader, magicString, 6) != 0)
192   Вызывает CARBON_CRITICAL("Not a NumPy file")
193 Если ((preHeader[6] != '\x01') || (preHeader[7] != '\x00'))
193   Вызывает CARBON_CRITICAL("Unsupported NPY version")
195 Объявляет — int headerLen = (unsigned char)preHeader[8] + ((unsigned char)preHeader[9] << 8);
196 Если ((headerLen + 10) % 64 != 0)
202 Объявляет — std::vector<char> htxt(headerLen);
203 Вызывает in.read(htxt.data(), headerLen)
204 Если (!in)
204   Вызывает CARBON_CRITICAL("Failed loading header")
206 Вызывает LoadNPYRawHeader(htxt, header)
```

<a id="sym-485749"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 210 · function

```
void LoadNPYRawData(std::istream & in,const NPYHeader & header,std::vector<uint8_t> & data)
```

AST · строки 210–221

```
212 Объявляет — size_t scalarsCount = 1;
213 Перебор — for (auto x : header.m_shape)
215   Обновляет scalarsCount операцией *= с x
218 Вызывает data.resize(scalarsCount * header.DataTypeSize())
219 Вызывает in.read((char*)data.data(), header.DataTypeSize() * scalarsCount)
220 Если (!in)
220   Вызывает CARBON_CRITICAL("Data read error")
```

<a id="sym-485750"></a>

## LoadNPYRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 223 · function

```
void LoadNPYRaw(std::istream & in,NPYHeader & header,std::vector<uint8_t> & data)
```

AST · строки 223–227

```
225 Вызывает LoadNPYRawHeader(in, header)
226 Вызывает LoadNPYRawData(in, header, data)
```

<a id="sym-485751"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 229 · function

```
void LoadNPYRawHeader(FILE * pFile,NPYHeader & header)
```

AST · строки 229–254

```
231 Объявляет — char preHeader[10];
232 Если (fread(preHeader, 1, 10, pFile) != 10)
234   Вызывает CARBON_CRITICAL("Failed to read NumPy preheader")
236 Записывает в preHeader[9] значение '\0'
237 Если (std::strncmp(preHeader, magicString, 6) != 0)
237   Вызывает CARBON_CRITICAL("Not a NumPy file")
238 Если ((preHeader[6] != '\x01') || (preHeader[7] != '\x00'))
238   Вызывает CARBON_CRITICAL("Unsupported NPY version")
240 Объявляет — int headerLen = (unsigned char)preHeader[8] + ((unsigned char)preHeader[9] << 8);
241 Если ((headerLen + 10) % 64 != 0)
247 Объявляет — std::vector<char> htxt(headerLen);
248 Если (fread(htxt.data(), 1, headerLen, pFile) != (size_t)headerLen)
250   Вызывает CARBON_CRITICAL("Failed to read NumPy header")
253 Вызывает LoadNPYRawHeader(htxt, header)
```

<a id="sym-485752"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 256 · function

```
void LoadNPYRawData(FILE * pFile,const NPYHeader & header,std::vector<uint8_t> & data)
```

AST · строки 256–268

```
258 Объявляет — size_t scalarsCount = 1;
259 Перебор — for (auto x : header.m_shape)
261   Обновляет scalarsCount операцией *= с x
264 Вызывает data.resize(scalarsCount * header.DataTypeSize())
265 Если (fread(data.data(), 1, data.size(), pFile) != data.size())
266   Вызывает CARBON_CRITICAL("failed to read data")
```

<a id="sym-485753"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 24 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 24–37

```
28 Объявляет — std::u8string u8str(utf8Path.begin(), utf8Path.end());
29 Объявляет — std::filesystem::path path(u8str);
31 Объявляет — std::wstring wPath = path.native();
32 Объявляет — std::wstring wMode(mode, mode + strlen(mode));
34 Объявляет — FILE* file = nullptr;
35 Вызывает _wfopen_s(&file, wPath.c_str(), wMode.c_str())
36 Возвращает file
```

<a id="sym-485754"></a>

## FileExists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 44 · function

```
bool FileExists(const std::string & filename)
```

AST · строки 44–47

```
46 Возвращает filename.length() < MAX_PATH_LENGTH && std::filesystem::exists(filename)
```

<a id="sym-485755"></a>

## ReadFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 49 · function

```
std::string ReadFile(const std::string & utf8Path)
```

AST · строки 49–66

```
50 Объявляет — FILE* file = OpenUtf8File(utf8Path, "rb");
51 Если (!file)
52   Вызывает CARBON_CRITICAL("Failed to open file: " + utf8Path)
54 Вызывает fseek(file, 0, SEEK_END)
55 Объявляет — long size = ftell(file);
56 Вызывает fseek(file, 0, SEEK_SET)
58 Объявляет — std::string data(size, '\0');
59 Если (fread(data.data(), 1, size, file) != static_cast<size_t>(size))
60   Вызывает fclose(file)
61   Вызывает CARBON_CRITICAL("Failed to read file: " + utf8Path)
64 Вызывает fclose(file)
65 Возвращает data
```

<a id="sym-485756"></a>

## WriteFile

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 68 · function

```
void WriteFile(const std::string & filename,const std::string & data)
```

AST · строки 68–79

```
69 Объявляет — std::ofstream out(filename.c_str(), std::ios::out | std::ios::binary);
70 Если (out)
71   Вызывает out.write(data.c_str(), data.size())
72   Если (!out)
73     Вызывает CARBON_CRITICAL("Cannot write to file at \"{}\"", filename)
75   Вызывает out.close()
76   Завершает вызов без значения
78 Вызывает CARBON_CRITICAL("Cannot write to file at \"{}\"", filename)
```

<a id="sym-485757"></a>

## ThrowReadFileErrorWithInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 81 · function

```
void ThrowReadFileErrorWithInfo(const std::string & filename)
```

AST · строки 81–102

```
82 Операция — namespace fs = std::filesystem;
83 Защищённый блок — try
84   Объявляет — const auto isFile = fs::exists(filename) && !fs::is_directory(filename);
85   Объявляет — const auto fileSize = fs::file_size(filename);
86   Если (isFile && fileSize < (size_t(1) << 30))
87     Объявляет — std::string data;
88     Вызывает data.resize(fileSize)
89     Объявляет — std::ifstream ifs(filename, std::ios::in | std::ios::binary);
90     Вызывает ifs.read(data.data(), fileSize)
92   Вызывает CARBON_CRITICAL("failed to read file: {}, exists: {}, size: {}", filename, isFile, fileSize)
94   Обработчик исключения — catch (std::filesystem::filesystem_error& e)
96     Вызывает CARBON_CRITICAL("filesystem exception: path: {}, code: {}, err: {}", filename, e.code(), e.what())
98   Обработчик исключения — catch (std::ios_base::failure& e)
100     Вызывает CARBON_CRITICAL("file read exception: path: {}, code: {}, err: {}", filename, e.code(), e.what())
```

<a id="sym-485758"></a>

## GetUsername

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 104 · function

```
std::string GetUsername()
```

AST · строки 104–120

```
105 Объявляет — std::string key;
106 Ветка препроцессора — #if defined(_WIN32)
107   Записывает в key значение "USERNAME"
108   Ветка препроцессора — #else
109     Записывает в key значение "USER"
112 Ветка препроцессора — #ifdef _MSC_VER
113   Операция — #pragma warning(push)
114   Операция — #pragma warning(disable:4996)
116 Возвращает std::getenv(key.c_str())
117 Ветка препроцессора — #ifdef _MSC_VER
118   Операция — #pragma warning(pop)
```

<a id="sym-485759"></a>

## WriteFileinfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 122 · function

```
JsonElement WriteFileinfo()
```

AST · строки 122–152

```
123 Объявляет — std::string username, currentTime;
124 Защищённый блок — try
125   Объявляет — auto ctime = std::chrono::system_clock::now();
126   Объявляет — std::time_t timet = std::chrono::system_clock::to_time_t(ctime);
127   Ветка препроцессора — #ifdef _MSC_VER
128     Операция — #pragma warning(push)
129     Операция — #pragma warning(disable : 4996)
131   Записывает в currentTime значение std::ctime(&timet)
132   Ветка препроцессора — #ifdef _MSC_VER
133     Операция — #pragma warning(pop)
135   Вызывает currentTime.pop_back()
136   Записывает в username значение GetUsername()
137   Обработчик исключения — catch (std::exception& e)
138     Объявляет — std::string errmsg = "Failure to write camera data to json. Cannot Get username and/or current time. Error: " + std::string(e.what());
140     Выбрасывает исключение — throw std::runtime_error(errmsg);
143 Объявляет — JsonElement fileinfo(JsonElement::JsonType::Object);
144 Вызывает fileinfo.Insert("type", JsonElement("file"))
145 Вызывает fileinfo.Insert("created", JsonElement(currentTime))
146 Вызывает fileinfo.Insert("user", JsonElement(username))
151 Возвращает fileinfo
```

<a id="sym-485760"></a>

## CreateAndAddElementXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 155 · function

```
void CreateAndAddElementXml(XMLElement & parent,const char * name,T value)
```

AST · строки 155–158

```
156 Объявляет — XMLElement& p = parent.AddChild(name);
157 Вызывает p.SetText(fmt::to_string(value))
```

<a id="sym-485761"></a>

## GetDoubleValueFromElementIfExists

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 160 · function

```
double GetDoubleValueFromElementIfExists(XMLElement * node,const std::string & name)
```

AST · строки 160–167

```
161 Объявляет — double value = 0;
162 Объявляет — XMLElement* child = node->UniqueChild< /*failIfNotUnique=*/ false>(name);
163 Если (child)
164   Записывает в value значение std::stod(child->Text())
166 Возвращает value
```

<a id="sym-485762"></a>

## ReadCameraMetadataJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 169 · function

```
void ReadCameraMetadataJson(const JsonElement & json,std::string & label,std::string & model,int & width,int & height)
```

AST · строки 169–178

```
170 Если (!json.Contains("image_size_x") || !json.Contains("image_size_y") || !json.Contains("metadata"))
171   Выбрасывает исключение — throw std::runtime_error("Camera calibration is missing camera information (name, size, width, height).");
174 Записывает в label значение json["metadata"]["name"].Get<std::string>()
175 Записывает в model значение json["metadata"]["camera"].Get<std::string>()
176 Записывает в width значение json["image_size_x"].Get<int>()
177 Записывает в height значение json["image_size_y"].Get<int>()
```

<a id="sym-485763"></a>

## ReadSensorMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 180 · function

```
void ReadSensorMetadataXml(XMLElement * xmlSensor,int & width,int & height,int & id)
```

AST · строки 180–185

```
181 Записывает в id значение std::stoi(xmlSensor->Attribute("id"))
182 Объявляет — XMLElement* xmlResolution = xmlSensor->UniqueChild("resolution");
183 Записывает в width значение std::stoi(xmlResolution->Attribute("width"))
184 Записывает в height значение std::stoi(xmlResolution->Attribute("height"))
```

<a id="sym-485764"></a>

## WriteCameraMetadataJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 187 · function

```
void WriteCameraMetadataJson(JsonElement & json,int width,int height,const std::string & label,const std::string & model)
```

AST · строки 187–197

```
188 Объявляет — JsonElement cameraInfo(JsonElement::JsonType::Object);
190 Вызывает cameraInfo.Insert("type", JsonElement("camera"))
191 Вызывает cameraInfo.Insert("version", JsonElement("0"))
192 Вызывает cameraInfo.Insert("name", JsonElement(label))
193 Вызывает cameraInfo.Insert("camera", JsonElement(model))
194 Вызывает json.Insert("image_size_x", JsonElement(width))
195 Вызывает json.Insert("image_size_y", JsonElement(height))
196 Вызывает json.Insert("metadata", std::move(cameraInfo))
```

<a id="sym-485765"></a>

## WriteSensorMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 199 · function

```
void WriteSensorMetadataXml(XMLElement & xmlSensor,int width,int height,int id)
```

AST · строки 199–204

```
200 Вызывает xmlSensor.AddAttribute("id", fmt::to_string(id))
201 Объявляет — XMLElement& xmlResolution = xmlSensor.AddChild("resolution");
202 Вызывает xmlResolution.AddAttribute("width", fmt::to_string(width))
203 Вызывает xmlResolution.AddAttribute("height", fmt::to_string(height))
```

<a id="sym-485766"></a>

## WriteCameraMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 206 · function

```
void WriteCameraMetadataXml(XMLElement & xmlCamera,const std::string & label,int id)
```

AST · строки 206–210

```
207 Вызывает xmlCamera.AddAttribute("sensor_id", fmt::to_string(id))
208 Вызывает xmlCamera.AddAttribute("label", label)
209 Вызывает xmlCamera.AddAttribute("id", fmt::to_string(id))
```

<a id="sym-485767"></a>

## WriteIntrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 213 · function

```
void WriteIntrinsicsJson(JsonElement & json,const Eigen::Matrix3<T> & intrinsics)
```

AST · строки 213–218

```
214 Вызывает json.Insert("fx", JsonElement(intrinsics(0, 0)))
215 Вызывает json.Insert("fy", JsonElement(intrinsics(1, 1)))
216 Вызывает json.Insert("cx", JsonElement(intrinsics(0, 2)))
217 Вызывает json.Insert("cy", JsonElement(intrinsics(1, 2)))
```

<a id="sym-485768"></a>

## WriteIntrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 221 · function

```
void WriteIntrinsicsXml(XMLElement & xmlCalibration,const Eigen::Matrix3<T> & intrinsics,int width,int height)
```

AST · строки 221–227

```
222 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "f", intrinsics(1, 1))
223 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "cx", intrinsics(0, 2) - width / T(2))
224 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "cy", intrinsics(1, 2) - height / T(2))
225 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "b1", intrinsics(0, 0) - intrinsics(1, 1))
226 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "b2", intrinsics(0, 1))
```

<a id="sym-485769"></a>

## ReadIntrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 230 · function

```
void ReadIntrinsicsJson(const JsonElement & json,Eigen::Matrix3<T> & intrinsics)
```

AST · строки 230–241

```
231 Записывает в intrinsics значение Eigen::Matrix<T, 3, 3>::Identity()
233 Если (!json.Contains("fx") || !json.Contains("fy") || !json.Contains("cx") || !json.Contains("cy"))
234   Выбрасывает исключение — throw std::runtime_error("Camera calibration is missing one of fx, fy, cx, cy");
237 Записывает в intrinsics(0, 0) значение json["fx"].Get<T>()
238 Записывает в intrinsics(1, 1) значение json["fy"].Get<T>()
239 Записывает в intrinsics(0, 2) значение json["cx"].Get<T>()
240 Записывает в intrinsics(1, 2) значение json["cy"].Get<T>()
```

<a id="sym-485770"></a>

## ReadIntrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 244 · function

```
void ReadIntrinsicsXml(XMLElement * xmlCalibration,Eigen::Matrix3<T> & intrinsics,int width,int height)
```

AST · строки 244–258

```
245 Записывает в intrinsics значение Eigen::Matrix<T, 3, 3>::Identity()
247 Объявляет — const double f = GetDoubleValueFromElementIfExists(xmlCalibration, "f");
248 Объявляет — const double cx = GetDoubleValueFromElementIfExists(xmlCalibration, "cx");
249 Объявляет — const double cy = GetDoubleValueFromElementIfExists(xmlCalibration, "cy");
250 Объявляет — const double b1 = GetDoubleValueFromElementIfExists(xmlCalibration, "b1");
251 Объявляет — const double b2 = GetDoubleValueFromElementIfExists(xmlCalibration, "b2");
253 Записывает в intrinsics(0, 0) значение T(f + b1)
254 Записывает в intrinsics(1, 1) значение T(f)
255 Записывает в intrinsics(0, 1) значение T(b2)
256 Записывает в intrinsics(0, 2) значение T(width) / T(2) + T(cx)
257 Записывает в intrinsics(1, 2) значение T(height) / T(2) + T(cy)
```

<a id="sym-485771"></a>

## WriteExtrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 261 · function

```
JsonElement WriteExtrinsicsJson(const Eigen::Matrix<T,3,4> & transform)
```

AST · строки 261–272

```
262 Объявляет — JsonElement cameraTransform(JsonElement::JsonType::Array);
263 Объявляет — Eigen::Matrix<T, 4, 4> aff = Eigen::Matrix<T, 4, 4>::Identity();
264 Записывает в aff.topLeftCorner(3, 4) значение transform
266 Цикл — for (int r = 0; r < 4; ++r)
267   Цикл — for (int c = 0; c < 4; ++c)
268     Вызывает cameraTransform.Append(JsonElement(aff(r, c)))
271 Возвращает cameraTransform
```

<a id="sym-485772"></a>

## WriteExtrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 275 · function

```
void WriteExtrinsicsXml(XMLElement & xmlCamera,const Eigen::Matrix<T,3,4> & transform)
```

AST · строки 275–289

```
276 Объявляет — XMLElement& xmlTransform = xmlCamera.AddChild("transform");
277 Объявляет — Eigen::Matrix4d aff = Eigen::Matrix4d::Identity();
278 Объявляет — auto cExtr = transform.template cast<double>();
279 Записывает в aff.topLeftCorner(3, 4) значение cExtr
280 Объявляет — auto affInverse = aff.inverse();
282 Объявляет — std::stringstream ss;
283 Цикл — for (int j = 0; j < 4; ++j)
284   Цикл — for (int k = 0; k < 4; ++k)
285     Операция — ss << std::scientific << std::setprecision(12) << affInverse(j, k) << " "
288 Вызывает xmlTransform.SetText(ss.str())
```

<a id="sym-485773"></a>

## ReadExtrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 292 · function

```
void ReadExtrinsicsJson(const JsonElement & json,Eigen::Matrix<T,3,4> & transform)
```

AST · строки 292–301

```
293 Если (!json.Contains("transform"))
294   Выбрасывает исключение — throw std::runtime_error("Camera calibration is missing extrinsic matrix.");
296 Цикл — for (size_t c = 0; c < 4; ++c)
297   Цикл — for (size_t r = 0; r < 3; ++r)
298     Записывает в transform(r, c) значение json["transform"][4 * r + c].Get<T>()
```

<a id="sym-485774"></a>

## ReadGlobalTransformXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 304 · function

```
void ReadGlobalTransformXml(XMLElement * xmlChunk,Eigen::Matrix4d & transform,T & scale)
```

AST · строки 304–339

```
305 Записывает в scale значение T(1)
306 Записывает в transform значение Eigen::Matrix4d::Identity()
308 Объявляет — XMLElement* transformElement = xmlChunk->UniqueChild< /*failIfNotUnique=*/ false>("transform");
309 Если (transformElement)
310   Объявляет — XMLElement* rotationElement = transformElement->UniqueChild< /*failIfNotUnique=*/ false>("rotation");
311   Если (rotationElement)
312     Объявляет — std::stringstream ss;
313     Операция — ss << rotationElement->Text()
314     Цикл — for (int j = 0; j < 3; j++)
315       Цикл — for (int i = 0; i < 3; i++)
316         Объявляет — double t;
317         Операция — ss >> t
318         Записывает в transform(j, i) значение t
322   Объявляет — XMLElement* translationElement = transformElement->UniqueChild< /*failIfNotUnique=*/ false>("translation");
324   Если (translationElement)
325     Объявляет — std::stringstream ss;
326     Операция — ss << translationElement->Text()
327     Объявляет — Eigen::Vector3d translation;
328     Цикл — for (int j = 0; j < 3; j++)
329       Объявляет — double t;
330       Операция — ss >> t
331       Записывает в transform(j, 3) значение t
334   Объявляет — XMLElement* scaleElement = transformElement->UniqueChild< /*failIfNotUnique=*/ false>("scale");
335   Если (scaleElement)
336     Записывает в scale значение T(std::stod(scaleElement->Text()))
```

<a id="sym-485775"></a>

## ReadExtrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 342 · function

```
void ReadExtrinsicsXml(XMLElement * xmlCamera,const Eigen::Matrix4d & globalTransform,Eigen::Matrix<T,3,4> & cameraExtrinsics,T scale)
```

AST · строки 342–367

```
346 Объявляет — XMLElement* cameraTransformElement = xmlCamera->UniqueChild< /*failIfNotUnique=*/ false>("transform");
347 Если (cameraTransformElement)
348   Объявляет — std::stringstream ss;
349   Операция — ss << cameraTransformElement->Text()
350   Объявляет — Eigen::Matrix4d transform;
351   Цикл — for (int j = 0; j < 4; j++)
352     Цикл — for (int i = 0; i < 4; i++)
353       Объявляет — double t;
354       Операция — ss >> t
355       Записывает в transform(j, i) значение t
359   Обновляет transform(0, 3) операцией *= с scale
360   Обновляет transform(1, 3) операцией *= с scale
361   Обновляет transform(2, 3) операцией *= с scale
362   Записывает в transform значение globalTransform * transform
365   Записывает в cameraExtrinsics значение transform.inverse().topLeftCorner(3, 4).cast<T>()
```

<a id="sym-485776"></a>

## WriteDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 370 · function

```
void WriteDistortionOpenCVJson(JsonElement & json,const Eigen::Vector<T,5> & distortion)
```

AST · строки 370–377

```
371 Вызывает json.Insert("distortion_model", JsonElement("opencv"))
372 Вызывает json.Insert("k1", JsonElement(distortion[0]))
373 Вызывает json.Insert("k2", JsonElement(distortion[1]))
374 Вызывает json.Insert("p1", JsonElement(distortion[2]))
375 Вызывает json.Insert("p2", JsonElement(distortion[3]))
376 Вызывает json.Insert("k3", JsonElement(distortion[4]))
```

<a id="sym-485777"></a>

## WriteDistortionOpenCVXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 380 · function

```
void WriteDistortionOpenCVXml(XMLElement & xmlCalibration,const Eigen::Vector<T,5> & distortion)
```

AST · строки 380–386

```
381 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "k1", distortion(0))
382 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "k2", distortion(1))
383 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "k3", distortion(4))
384 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "p1", distortion(2))
385 Вызывает CreateAndAddElementXml<T>(xmlCalibration, "p2", distortion(3))
```

<a id="sym-485778"></a>

## ReadDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 389 · function

```
void ReadDistortionOpenCVJson(const JsonElement & json,Eigen::Vector<T,5> & distortion)
```

AST · строки 389–417

```
390 Если (!json.Contains("distortion_model"))
391   Выбрасывает исключение — throw std::runtime_error("Camera calibration does not contain distortion model.");
394 Если (json["distortion_model"].Get<std::string>() == "opencv")
395   Объявляет — auto valueOrNull = [](const JsonElement& j, const char* label) { return j.Contains(label) ? j[label].Get<T>() : T(0); };
398   Объявляет — const T k1 = valueOrNull(json, "k1");
399   Объявляет — const T k2 = valueOrNull(json, "k2");
400   Объявляет — const T k3 = valueOrNull(json, "k3");
401   Объявляет — const T k4 = valueOrNull(json, "k4");
402   Объявляет — const T k5 = valueOrNull(json, "k5");
403   Объявляет — const T k6 = valueOrNull(json, "k6");
404   Объявляет — const T p1 = valueOrNull(json, "p1");
405   Объявляет — const T p2 = valueOrNull(json, "p2");
406   Если ((k4 != T(0)) || (k5 != T(0)) || (k6 != T(0)))
407     Выбрасывает исключение — throw std::runtime_error("Currently, camera model does not support k4, k5, and k6 parameter.");
409   Записывает в distortion[0] значение k1
410   Записывает в distortion[1] значение k2
411   Записывает в distortion[2] значение p1
412   Записывает в distortion[3] значение p2
413   Записывает в distortion[4] значение k3
414 Иначе
415   Выбрасывает исключение — throw std::runtime_error("Distortion model is not OpenCV.");
```

<a id="sym-485779"></a>

## ReadDistortionOpenCVJson::__anon25db0cf50102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 395 · function

```
ReadDistortionOpenCVJson::__anon25db0cf50102(const JsonElement& j, const char* label)
```

Лямбда AST · строки 395–397

```
395 Захват лямбды — []
396 Возвращает j.Contains(label) ? j[label].Get<T>() : T(0)
```

<a id="sym-485780"></a>

## ReadDistortionOpenCvXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.cpp, строка 420 · function

```
void ReadDistortionOpenCvXml(XMLElement * xmlCalibration,Eigen::Vector<T,5> & distortion)
```

AST · строки 420–432

```
421 Объявляет — const double k1 = GetDoubleValueFromElementIfExists(xmlCalibration, "k1");
422 Объявляет — const double k2 = GetDoubleValueFromElementIfExists(xmlCalibration, "k2");
423 Объявляет — const double k3 = GetDoubleValueFromElementIfExists(xmlCalibration, "k3");
424 Объявляет — const double p1 = GetDoubleValueFromElementIfExists(xmlCalibration, "p1");
425 Объявляет — const double p2 = GetDoubleValueFromElementIfExists(xmlCalibration, "p2");
427 Записывает в distortion[0] значение T(k1)
428 Записывает в distortion[1] значение T(k2)
429 Записывает в distortion[2] значение T(p1)
430 Записывает в distortion[3] значение T(p2)
431 Записывает в distortion[4] значение T(k3)
```

<a id="sym-485781"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 14 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-485782"></a>

## ReadCameraMetadataJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 18 · prototype

```
void ReadCameraMetadataJson(const JsonElement & json,std::string & label,std::string & model,int & width,int & height)
```

[Разбор связанной реализации](symbols-0486.md#sym-485762)

<a id="sym-485783"></a>

## ReadSensorMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 19 · prototype

```
void ReadSensorMetadataXml(XMLElement * xmlSensor,int & width,int & height,int & id)
```

[Разбор связанной реализации](symbols-0486.md#sym-485763)

<a id="sym-485784"></a>

## WriteCameraMetadataJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 21 · prototype

```
void WriteCameraMetadataJson(JsonElement & json,int width,int height,const std::string & label,const std::string & model)
```

[Разбор связанной реализации](symbols-0486.md#sym-485764)

<a id="sym-485785"></a>

## WriteSensorMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 22 · prototype

```
void WriteSensorMetadataXml(XMLElement & xmlSensor,int width,int height,int id)
```

[Разбор связанной реализации](symbols-0486.md#sym-485765)

<a id="sym-485786"></a>

## WriteCameraMetadataXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 23 · prototype

```
void WriteCameraMetadataXml(XMLElement & xmlCamera,const std::string & label,int id)
```

[Разбор связанной реализации](symbols-0486.md#sym-485766)

<a id="sym-485787"></a>

## WriteIntrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 26 · prototype

```
void WriteIntrinsicsJson(JsonElement & json,const Eigen::Matrix3<T> & intrinsics)
```

[Разбор связанной реализации](symbols-0486.md#sym-485767)

<a id="sym-485788"></a>

## WriteIntrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 29 · prototype

```
void WriteIntrinsicsXml(XMLElement & xmlCalibration,const Eigen::Matrix3<T> & intrinsics,int width,int height)
```

[Разбор связанной реализации](symbols-0486.md#sym-485768)

<a id="sym-485789"></a>

## ReadIntrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 32 · prototype

```
void ReadIntrinsicsJson(const JsonElement & json,Eigen::Matrix3<T> & intrinsics)
```

[Разбор связанной реализации](symbols-0486.md#sym-485769)

<a id="sym-485790"></a>

## ReadIntrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 35 · prototype

```
void ReadIntrinsicsXml(XMLElement * xmlCalibration,Eigen::Matrix3<T> & intrinsics,int width,int height)
```

[Разбор связанной реализации](symbols-0486.md#sym-485770)

<a id="sym-485791"></a>

## WriteExtrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 38 · prototype

```
JsonElement WriteExtrinsicsJson(const Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0486.md#sym-485771)

<a id="sym-485792"></a>

## WriteExtrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 41 · prototype

```
void WriteExtrinsicsXml(XMLElement & xmlCamera,const Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0486.md#sym-485772)

<a id="sym-485793"></a>

## ReadExtrinsicsJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 44 · prototype

```
void ReadExtrinsicsJson(const JsonElement & json,Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0486.md#sym-485773)

<a id="sym-485794"></a>

## ReadGlobalTransformXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 47 · prototype

```
void ReadGlobalTransformXml(XMLElement * xmlChunk,Eigen::Matrix4d & transform,T & scale)
```

[Разбор связанной реализации](symbols-0486.md#sym-485774)

<a id="sym-485795"></a>

## ReadExtrinsicsXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 50 · prototype

```
void ReadExtrinsicsXml(XMLElement * xmlCamera,const Eigen::Matrix4d & globalTransform,Eigen::Matrix<T,3,4> & cameraExtrinsics,T scale)
```

[Разбор связанной реализации](symbols-0486.md#sym-485775)

<a id="sym-485796"></a>

## WriteDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 56 · prototype

```
void WriteDistortionOpenCVJson(JsonElement & json,const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485776)

<a id="sym-485797"></a>

## WriteDistortionOpenCVXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 59 · prototype

```
void WriteDistortionOpenCVXml(XMLElement & json,const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485777)

<a id="sym-485798"></a>

## ReadDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 62 · prototype

```
void ReadDistortionOpenCVJson(const JsonElement & json,Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485778)

<a id="sym-485799"></a>

## ReadDistortionOpenCvXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/Utils.h, строка 65 · prototype

```
void ReadDistortionOpenCvXml(XMLElement * xmlCalibration,Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485780)

<a id="sym-485800"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-485801"></a>

## WriteElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 11 · function

```
void WriteElement(std::ostream & out,const XMLElement & element,const std::string & tabSpace)
```

AST · строки 11–42

```
14 Операция — out << tabSpace << "<" << element.Name()
16 Перебор — for (const auto&[key, value] : element.Attributes())
17   Операция — out << " " << key << "=\"" << value << "\""
19 Если (element.Children().size() == 0 && element.Text().empty())
21   Операция — out << "/>" << std::endl
22   Завершает вызов без значения
25 Операция — out << ">"
27 Объявляет — const bool oneLiner = (element.Children().size() == 0);
28 Если (!oneLiner)
28   Операция — out << std::endl
30 Если (!element.Text().empty())
31   Если (!oneLiner)
31     Операция — out << tabSpace
32   Операция — out << element.Text()
33   Если (!oneLiner)
33     Операция — out << std::endl
36 Перебор — for (const auto& child : element.Children())
37   Вызывает WriteElement(out, *child, tabSpace + TAB)
39 Если (!oneLiner)
39   Операция — out << tabSpace
41 Операция — out << "</" << element.Name() << ">" << std::endl
```

<a id="sym-485802"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 44 · function

```
void WriteXML(std::ostream & out,const XMLElement & element)
```

AST · строки 44–49

```
47 Операция — out << "<?xml version=\"1.0\" encoding=\"UTF-8\"?>" << std::endl
48 Вызывает WriteElement(out, element, "")
```

<a id="sym-485803"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 51 · function

```
std::string WriteXML(const XMLElement & element)
```

AST · строки 51–56

```
53 Объявляет — std::stringstream out;
54 Вызывает WriteXML(out, element)
55 Возвращает out.str()
```

<a id="sym-485804"></a>

## IsWhitespace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 59 · function

```
bool IsWhitespace(const char c)
```

AST · строки 59–62

```
61 Возвращает (c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r')
```

<a id="sym-485805"></a>

## SkipWhitespace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 65 · function

```
void SkipWhitespace(const char * buf,size_t & pos,size_t end)
```

AST · строки 65–70

```
67 Цикл с условием — while (pos < end && IsWhitespace(buf[pos]))
68   Операция — pos++
```

<a id="sym-485806"></a>

## ExpectToken

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 73 · function

```
void ExpectToken(const char * buf,size_t & pos,size_t end,const char expectedToken)
```

AST · строки 73–82

```
74 Если (pos < end)
75   Если (buf[pos] != expectedToken)
76     Вызывает CARBON_CRITICAL("unexpected token: {} instead of {}", buf[pos], expectedToken)
78   Операция — pos++
79 Иначе
80   Вызывает CARBON_CRITICAL("end of stream, but expected token {}", expectedToken)
```

<a id="sym-485807"></a>

## ParseName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 85 · function

```
std::string ParseName(const char * buf,size_t & pos,size_t end)
```

AST · строки 85–97

```
87 Объявляет — size_t startPos = pos;
88 Цикл с условием — while (pos < end)
89   Объявляет — const char c = buf[pos];
90   Если (!IsWhitespace(c) && c != '>' && c != '/' && c != '=')
91     Операция — pos++
92   Иначе
93     Выходит из ближайшего цикла или switch — break;
96 Возвращает std::string(buf + startPos, pos - startPos)
```

<a id="sym-485808"></a>

## ReadXMLElement

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 99 · function

```
void ReadXMLElement(XMLElement & element,const std::string & xmlData,size_t & pos,const size_t end)
```

AST · строки 99–161

```
101 Объявляет — const char* buf = xmlData.data();
103 Вызывает SkipWhitespace(buf, pos, end)
105 Если (pos < end)
106   Цикл с условием — while (true)
108     Если (buf[pos] == '/' || buf[pos] == '>')
108       Выходит из ближайшего цикла или switch — break;
109     Объявляет — const std::string attributeName = ParseName(buf, pos, end);
110     Операция — pos++
111     Вызывает SkipWhitespace(buf, pos, end)
112     Объявляет — const char delim = buf[pos];
113     Операция — pos++
114     Объявляет — size_t prevPos = pos;
115     Записывает в pos значение xmlData.find(delim, pos)
116     Объявляет — const std::string attributeValue = xmlData.substr(prevPos, pos - prevPos);
117     Операция — pos++
118     Вызывает element.AddAttribute(attributeName, attributeValue)
120     Вызывает SkipWhitespace(buf, pos, end)
122   Если (buf[pos] == '/')
124     Операция — pos++
125     Вызывает ExpectToken(buf, pos, end, '>')
127   Иначе
127     Если (buf[pos] == '>')
128       Операция — pos++
130       Цикл с условием — while (true)
131         Вызывает SkipWhitespace(xmlData.data(), pos, end)
132         Если (pos + 1 >= end)
133           Вызывает CARBON_CRITICAL("unexpected end of stream")
135         Если (buf[pos] == '<')
136           Операция — pos++
137           Если (buf[pos] == '/')
139             Операция — pos++
140             Объявляет — const std::string endOfElementName = ParseName(buf, pos, end);
141             Если (endOfElementName != element.Name())
142               Вызывает CARBON_CRITICAL("end of element name is different from start: {} vs {}", element.Name(), endOfElementName)
144             Вызывает SkipWhitespace(buf, pos, end)
145             Вызывает ExpectToken(buf, pos, end, '>')
146             Выходит из ближайшего цикла или switch — break;
147           Иначе
149             Объявляет — const std::string childName = ParseName(buf, pos, end);
150             Вызывает ReadXMLElement(element.AddChild(childName), xmlData, pos, end)
152         Иначе
154           Объявляет — size_t prev_pos = pos;
155           Записывает в pos значение xmlData.find("<", pos)
156           Вызывает element.SetText(element.Text() + xmlData.substr(prev_pos, pos - prev_pos))
```

<a id="sym-485809"></a>

## ReadXML

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/io/XmlIO.cpp, строка 163 · function

```
XMLElement ReadXML(const std::string & xmlData)
```

AST · строки 163–190

```
165 Объявляет — const char* buf = xmlData.data();
166 Объявляет — size_t end = xmlData.length();
167 Объявляет — size_t pos = 0;
169 Вызывает SkipWhitespace(xmlData.data(), pos, end)
170 Вызывает ExpectToken(buf, pos, end, '<')
172 Объявляет — size_t pos_tmp = pos;
173 Объявляет — std::string name = ParseName(buf, pos_tmp, end);
174 Если (name == "?xml")
176   Записывает в pos значение xmlData.find("?>", pos)
177   Если (pos == std::string::npos)
178     Вызывает CARBON_CRITICAL("failed to find end of xml prolog")
180   Обновляет pos операцией += с 2
182   Вызывает SkipWhitespace(xmlData.data(), pos, end)
183   Вызывает ExpectToken(buf, pos, end, '<')
186 Записывает в name значение ParseName(buf, pos, end)
187 Объявляет — XMLElement element(name);
188 Вызывает ReadXMLElement(element, xmlData, pos, end)
189 Возвращает element
```

<a id="sym-485810"></a>

## __anon50a0f9220111::__anon50a0f9220202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Base64.cpp, строка 20 · function

```
__anon50a0f9220111::__anon50a0f9220202()
```

Лямбда AST · строки 20–27

```
19 Захват лямбды — []
21 Объявляет — std::map<char, unsigned char> out;
22 Цикл — for (unsigned i = 0; i < 64; i++)
24   Записывает в out[base64Chars[i]] значение (unsigned char)i
26 Возвращает out
```

<a id="sym-485811"></a>

## Base64Encode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Base64.cpp, строка 31 · function

```
std::string Base64Encode(const unsigned char * data,size_t length)
```

AST · строки 31–70

```
33 Объявляет — const size_t outputSize = 4 * ((length + 2) / 3);
34 Объявляет — std::string encodedString(outputSize, ' ');
37 Объявляет — size_t j = 0;
38 Цикл — for (size_t i = 0; i < length;)
41   Объявляет — unsigned char threeBytes[3] = { 0, 0, 0 };
42   Цикл — for (unsigned k = 0; k < 3; k++)
44     Если (i < length)
46       Записывает в threeBytes[k] значение data[i++]
51   Объявляет — const unsigned triple = (threeBytes[0] << 0x10) + (threeBytes[1] << 0x08) + threeBytes[2];
52   Цикл — for (unsigned k = 0; k < 4; k++)
54     Записывает в encodedString[j++] значение base64Chars[(triple >> (3 - k) * 6) & 0x3F]
59 Если (length % 3 == 1)
61   Записывает в encodedString[encodedString.size() - 2] значение '='
62   Записывает в encodedString[encodedString.size() - 1] значение '='
64 Иначе
64   Если (length % 3 == 2)
66     Записывает в encodedString[encodedString.size() - 1] значение '='
69 Возвращает encodedString
```

<a id="sym-485812"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Base64.cpp, строка 72 · function

```
bool Base64Decode(std::string const & encodedString,std::vector<unsigned char> & decodedData)
```

AST · строки 72–133

```
75 Если (encodedString.size() % 4 != 0)
77   Возвращает false
81 Объявляет — size_t outputDataLength = encodedString.size() / 4 * 3;
83 Если (encodedString[encodedString.size() - 1] == '=')
85   Операция — outputDataLength--
87 Если (encodedString[encodedString.size() - 2] == '=')
89   Операция — outputDataLength--
92 Вызывает decodedData.resize(outputDataLength)
94 Цикл — for (size_t i = 0, j = 0; i < encodedString.size();)
97   Объявляет — unsigned char sixbits[4] = { 0, 0, 0, 0 };
98   Цикл — for (unsigned k = 0; k < 4; k++)
100     Если (encodedString[i] == '=')
102       Записывает в sixbits[k] значение 0 & i++
104     Иначе
107       Объявляет — auto it = decodingLookup.find(encodedString[i]);
108       Если (it == decodingLookup.end())
110         Возвращает false
112       Записывает в sixbits[k] значение it->second
113       Операция — i++
118   Объявляет — unsigned threeBytes = (sixbits[0] << 3 * 6) + (sixbits[1] << 2 * 6) + (sixbits[2] << 1 * 6) + (sixbits[3] << 0 * 6);
123   Цикл — for (unsigned k = 0; k < 3; k++)
125     Если (j < outputDataLength)
127       Записывает в decodedData[j++] значение (threeBytes >> (2 - k) * 8) & 0xFF
132 Возвращает true
```

<a id="sym-485813"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Base64.cpp, строка 135 · function

```
std::string Base64Decode(std::string const & encodedString)
```

AST · строки 135–143

```
137 Объявляет — std::vector<uint8_t> decodedData;
138 Если (!Base64Decode(encodedString, decodedData))
140   Вызывает CARBON_CRITICAL("failed to decode base64 data")
142 Возвращает std::string(decodedData.begin(), decodedData.end())
```

<a id="sym-485814"></a>

## IsBase64Data

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Base64.cpp, строка 145 · function

```
bool IsBase64Data(const std::string & encodedString)
```

AST · строки 145–170

```
148 Если (encodedString.empty())
148   Возвращает true
151 Если (encodedString.size() % 4 != 0)
153   Возвращает false
156 Объявляет — size_t sizeToCheck = encodedString.size();
158 Если (encodedString[encodedString.size() - 1] == '=')
158   Операция — sizeToCheck--
159 Если (encodedString[encodedString.size() - 2] == '=')
159   Операция — sizeToCheck--
161 Цикл — for (size_t i = 0; i < sizeToCheck; ++i)
163   Если (decodingLookup.find(encodedString[i]) == decodingLookup.end())
165     Возвращает false
169 Возвращает true
```

<a id="sym-485815"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/Env.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–22

```
12 Ветка препроцессора — #ifdef _MSC_VER
13   Объявляет — const int err = _putenv_s(varname, value);
14   Ветка препроцессора — #else
15     Объявляет — const int err = setenv(varname, value, /*overwrite=*/1);
17 Если (err)
19   Вызывает LOG_ERROR("error setting environment variable \"{}\"=\"{}\": error {}", varname, value, err)
21 Возвращает (err == 0)
```

<a id="sym-485816"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/FlattenJson.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–86

```
14 Объявляет — auto makeAbsolute = [&](const std::string& filename) { if (std::filesystem::path(filename).is_relative()) { return baseDir + "/" + filename; } else { return filename; } };
26 Выбор ветви — switch (jsonIn.Type())
28   Ветка default
29   Ветка JsonElement::JsonType::False
30   Ветка JsonElement::JsonType::Null
31   Ветка JsonElement::JsonType::True
33     Возвращает JsonElement(jsonIn.Type())
35   Ветка JsonElement::JsonType::Object
37     Объявляет — JsonElement out(JsonElement::JsonType::Object);
38     Перебор — for (const auto& [key, value] : jsonIn.Map())
40       Вызывает out.Insert(key, FlattenJson(value, baseDir))
42     Возвращает out
44   Ветка JsonElement::JsonType::Array
46     Объявляет — JsonElement out(JsonElement::JsonType::Array);
47     Перебор — for (const auto& value : jsonIn.Array())
49       Вызывает out.Append(FlattenJson(value, baseDir))
51     Возвращает out
53   Ветка JsonElement::JsonType::Int
55     Возвращает JsonElement(jsonIn.Value<int>())
57   Ветка JsonElement::JsonType::Double
59     Возвращает JsonElement(jsonIn.Value<double>())
61   Ветка JsonElement::JsonType::String
63     Объявляет — const std::string possibleFilename = makeAbsolute(jsonIn.String());
64     Если (!jsonIn.String().empty() && FileExists(possibleFilename))
66       Объявляет — const std::string fileContent = ReadFile(possibleFilename);
67       Если (StringEndsWith(possibleFilename, ".json"))
69         Объявляет — const std::string newBaseDir = std::filesystem::absolute(std::filesystem::path(possibleFilename)).parent_path().string();
71         Возвращает FlattenJson(ReadJson(fileContent), newBaseDir)
73       Иначе
76         Вызывает LOG_INFO("converting content of {} to base64", possibleFilename)
77         Возвращает JsonElement(Base64Encode((const unsigned char*)fileContent.data(), fileContent.size()))
80     Иначе
82       Возвращает JsonElement(jsonIn.String())
```

<a id="sym-485817"></a>

## CARBON_NAMESPACE_BEGIN::__anon468b22c50102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/FlattenJson.cpp, строка 15 · function

```
CARBON_NAMESPACE_BEGIN::__anon468b22c50102(const std::string& filename)
```

Лямбда AST · строки 15–24

```
14 Захват лямбды — [&]
16 Если (std::filesystem::path(filename).is_relative())
18   Возвращает baseDir + "/" + filename
20 Иначе
22   Возвращает filename
```

<a id="sym-485818"></a>

## FlattenJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/FlattenJson.cpp, строка 88 · function

```
JsonElement FlattenJson(const std::string & fileName)
```

AST · строки 88–93

```
90 Объявляет — const std::string baseDir = std::filesystem::absolute(std::filesystem::path(fileName)).parent_path().string();
91 Объявляет — JsonElement json = ReadJson(ReadFile(fileName));
92 Возвращает FlattenJson(json, baseDir)
```

<a id="sym-485819"></a>

## CLIProgressReporter::CLIProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 30 · function

```
CLIProgressReporter::CLIProgressReporter(unsigned int barLength,unsigned int barStart,char barPin)
```

AST · строки 30–37

```
31 Инициализирует — : m_pimpl(new CLIProgressReporter::Impl)
32 Записывает в m_pimpl->isSilent значение false
33 Записывает в m_pimpl->barLength значение barLength
34 Записывает в m_pimpl->barStart значение barStart
35 Записывает в m_pimpl->barPin значение barPin
36 Записывает в m_pimpl->stream значение &std::cout
```

<a id="sym-485820"></a>

## CLIProgressReporter::~CLIProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 39 · prototype

```
CLIProgressReporter::~CLIProgressReporter()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485821"></a>

## CLIProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 41 · function

```
void CLIProgressReporter::StartProgress(const char * message)
```

AST · строки 41–50

```
42 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
43 Записывает в m_pimpl->message значение message
44 Записывает в m_pimpl->progress значение 0.f
46 Вызывает this->PrintProgress()
49 Вызывает m_pimpl->stopwatch.Tick()
```

<a id="sym-485822"></a>

## CLIProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 52 · function

```
void CLIProgressReporter::EndProgress()
```

AST · строки 52–60

```
53 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
54 Вызывает m_pimpl->stopwatch.Tick()
56 Записывает в m_pimpl->progress значение 1.f
58 Вызывает this->PrintProgress()
59 Вызывает this->PrintProgressEnd()
```

<a id="sym-485823"></a>

## CLIProgressReporter::Silence

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 62 · function

```
void CLIProgressReporter::Silence()
```

Выполняет присваивание m_pimpl->isSilent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в m_pimpl->isSilent значение true
```

<a id="sym-485824"></a>

## CLIProgressReporter::Unsilence

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 66 · function

```
void CLIProgressReporter::Unsilence()
```

Выполняет присваивание m_pimpl->isSilent из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–68

```
67 Записывает в m_pimpl->isSilent значение false
```

<a id="sym-485825"></a>

## CLIProgressReporter::SetStream

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 70 · function

```
void CLIProgressReporter::SetStream(std::ostream * stream)
```

AST · строки 70–74

```
71 Вызывает CARBON_PRECONDITION(stream, "Given stream must not be nullptr.")
72 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
73 Записывает в m_pimpl->stream значение stream
```

<a id="sym-485826"></a>

## CLIProgressReporter::PrintProgressEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 76 · function

```
void CLIProgressReporter::PrintProgressEnd()
```

AST · строки 76–80

```
77 Если (!m_pimpl->isSilent)
78   Операция — *(m_pimpl->stream) << ", done in " << m_pimpl->stopwatch.LastTime().count() << " seconds." << std::endl
```

<a id="sym-485827"></a>

## ClockFromSeconds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 82 · function

```
std::string ClockFromSeconds(int seconds)
```

AST · строки 82–107

```
83 Объявляет — int minutes = seconds / 60;
84 Обновляет seconds операцией %= с 60
85 Объявляет — int hours = minutes / 60;
86 Обновляет minutes операцией %= с 60
88 Объявляет — std::string clockStr;
89 Вызывает clockStr.reserve(8)
91 Если (hours < 10)
92   Обновляет clockStr операцией += с "0"
94 Обновляет clockStr операцией += с std::to_string(hours)
95 Обновляет clockStr операцией += с ":"
96 Если (minutes < 10)
97   Обновляет clockStr операцией += с "0"
99 Обновляет clockStr операцией += с std::to_string(minutes)
100 Обновляет clockStr операцией += с ":"
101 Если (seconds < 10)
102   Обновляет clockStr операцией += с "0"
104 Обновляет clockStr операцией += с std::to_string(seconds)
106 Возвращает clockStr
```

<a id="sym-485828"></a>

## CLIProgressReporter::PrintProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 109 · function

```
void CLIProgressReporter::PrintProgress()
```

AST · строки 109–145

```
110 Если (m_pimpl->isSilent)
111   Завершает вызов без значения
114 Объявляет — int barFilled = static_cast<int>(m_pimpl->barLength * m_pimpl->progress);
115 Объявляет — int barEmpty = m_pimpl->barLength - barFilled;
117 Объявляет — std::string bar(barFilled, m_pimpl->barPin);
118 Объявляет — std::string empty(barEmpty, ' ');
120 Объявляет — std::string percentStr = std::to_string(static_cast<int>(std::ceil(m_pimpl->progress * 100.f)));
122 Если (percentStr.length() != 3)
123   Записывает в percentStr значение std::string(3 - static_cast<int>(percentStr.length()), ' ') + percentStr
126 Объявляет — int barSpacing = static_cast<int>(m_pimpl->barStart) - static_cast<int>(m_pimpl->message.length());
127 Объявляет — std::string barSpacingStr;
128 Если (barSpacing > 0)
129   Записывает в barSpacingStr значение std::string(barSpacing, ' ')
132 Операция — *(m_pimpl->stream) << "\r" << m_pimpl->message << barSpacingStr << "|" << bar << empty << "| " << percentStr << "%"
136 Объявляет — const double elapsedTime = m_pimpl->stopwatch.ElapsedTime().count();
137 Если ((m_pimpl->progress > 1e-3f) && (m_pimpl->progress < 1.f) && (elapsedTime > 1.0))
138   Объявляет — double timePerUpdate = elapsedTime / m_pimpl->progress;
139   Объявляет — int timeRemaining = static_cast<int>((1.f - m_pimpl->progress) * timePerUpdate);
140   Объявляет — std::string clockStr = ClockFromSeconds(timeRemaining);
141   Операция — *(m_pimpl->stream) << " (ETA " << clockStr << ")"
144 Вызывает m_pimpl->stream->flush()
```

<a id="sym-485829"></a>

## CLIProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 147 · function

```
void CLIProgressReporter::SetProgress(float progress)
```

AST · строки 147–152

```
149 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
150 Записывает в m_pimpl->progress значение std::clamp(progress, 0.f, 1.0f)
151 Вызывает this->PrintProgress()
```

<a id="sym-485830"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–19

```
9 Объявляет — static std::mutex mutex;
10 Объявляет — static std::weak_ptr<TaskThreadPoolStd> weakPtr;
11 Объявляет — std::unique_lock<std::mutex> lock(mutex);
12 Объявляет — auto ptr = weakPtr.lock();
13 Если (!ptr && createIfNotAvailable)
15   Записывает в ptr значение std::make_shared<TaskThreadPoolStd>(numThreads)
16   Записывает в weakPtr значение ptr
18 Возвращает ptr
```

<a id="sym-485831"></a>

## TaskThreadPoolStd::TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 21 · function

```
TaskThreadPoolStd::TaskThreadPoolStd(int numThreads)
```

AST · строки 21–41

```
21 Инициализирует — : m_stop(false)
23 Если (numThreads <= 0 || numThreads > (int)MaxNumThreads())
23   Записывает в numThreads значение (int)MaxNumThreads()
25 Вызывает LOG_VERBOSE("Creating thread pool with {} threads.", numThreads)
26 Цикл — for (int i = 0; i < numThreads; ++i)
28   Вызывает m_workerThreads.emplace_back(std::thread([&](int threadNum) { #if defined(__APPLE__) std::string threadName = std::string("TaskThread ") + std::to_string(threadNum); pthread_setname_np(threadName.c_str()); #elif !defined(_MSC_VER) std::string threadName = std::string("TaskThread ") + std::to_string(threadNum); pthread_setname_np(pthread_self(), threadName.c_str()); #else (void)threadNum; #endif RunWorkerThread(); }, i))
```

<a id="sym-485832"></a>

## TaskThreadPoolStd::TaskThreadPoolStd::__anon6434fe4d0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 28 · function

```
TaskThreadPoolStd::TaskThreadPoolStd::__anon6434fe4d0102(int threadNum)
```

Лямбда AST · строки 28–39

```
28 Захват лямбды — [&]
29 Ветка препроцессора — #if defined(__APPLE__)
30   Объявляет — std::string threadName = std::string("TaskThread ") + std::to_string(threadNum);
31   Вызывает pthread_setname_np(threadName.c_str())
32   Ветка препроцессора — #elif !defined(_MSC_VER)
33     Объявляет — std::string threadName = std::string("TaskThread ") + std::to_string(threadNum);
34     Вызывает pthread_setname_np(pthread_self(), threadName.c_str())
35     Ветка препроцессора — #else
36       Операция — (void)threadNum
38 Вызывает RunWorkerThread()
```

<a id="sym-485833"></a>

## TaskThreadPoolStd::~TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 43 · function

```
TaskThreadPoolStd::~TaskThreadPoolStd()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Stop()
```

<a id="sym-485834"></a>

## TaskThreadPoolStd::MaxNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 48 · function

```
size_t TaskThreadPoolStd::MaxNumThreads()
```

Возвращает результат std::thread::hardware_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает std::thread::hardware_concurrency()
```

<a id="sym-485835"></a>

## TaskThreadPoolStd::SetNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 53 · function

```
void TaskThreadPoolStd::SetNumThreads(int numThreads)
```

AST · строки 53–75

```
55 Если (numThreads <= 0 || numThreads > (int)MaxNumThreads())
55   Записывает в numThreads значение (int)MaxNumThreads()
57 Вызывает Stop()
58 Записывает в m_stop значение false
59 Вызывает m_workerThreads.clear()
60 Цикл — for (int i = 0; i < numThreads; ++i)
62   Вызывает m_workerThreads.emplace_back(std::thread([&](int threadNum) { #if defined(__APPLE__) std::string threadName = std::string("TaskThread ") + std::to_string(threadNum); pthread_setname_np(threadName.c_str()); #elif !defined(_MSC_VER) std::string threadName = std::string("TaskThread ") + std::to_string(threadNum); pthread_setname_np(pthread_self(), threadName.c_str()); #else (void)threadNum; #endif RunWorkerThread(); }, i))
```

<a id="sym-485836"></a>

## TaskThreadPoolStd::SetNumThreads::__anon6434fe4d0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 62 · function

```
TaskThreadPoolStd::SetNumThreads::__anon6434fe4d0202(int threadNum)
```

Лямбда AST · строки 62–73

```
62 Захват лямбды — [&]
63 Ветка препроцессора — #if defined(__APPLE__)
64   Объявляет — std::string threadName = std::string("TaskThread ") + std::to_string(threadNum);
65   Вызывает pthread_setname_np(threadName.c_str())
66   Ветка препроцессора — #elif !defined(_MSC_VER)
67     Объявляет — std::string threadName = std::string("TaskThread ") + std::to_string(threadNum);
68     Вызывает pthread_setname_np(pthread_self(), threadName.c_str())
69     Ветка препроцессора — #else
70       Операция — (void)threadNum
72 Вызывает RunWorkerThread()
```

<a id="sym-485837"></a>

## TaskThreadPoolStd::Stop

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 77 · function

```
void TaskThreadPoolStd::Stop()
```

AST · строки 77–98

```
79 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
80 Если (m_stop || m_workerThreads.empty())
80   Завершает вызов без значения
82 Записывает в m_stop значение true
83 Вызывает lock.unlock()
84 Вызывает m_conditionVariable.notify_all()
85 Цикл — for (size_t i = 0; i < m_workerThreads.size(); ++i)
87   Если (m_workerThreads[i].joinable())
90     Вызывает m_workerThreads[i].join()
92   Иначе
94     Вызывает LOG_ERROR("thread {} is not joinable", i)
97 Вызывает m_workerThreads.clear()
```

<a id="sym-485838"></a>

## TaskThreadPoolStd::RunWorkerThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 100 · function

```
void TaskThreadPoolStd::RunWorkerThread()
```

AST · строки 100–124

```
102 Цикл с условием — while (true)
104   Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
105   Если (m_tasks.size() > 0)
107     Объявляет — std::packaged_task<void()> packagedTask = std::move(m_tasks.front());
108     Вызывает m_tasks.pop_front()
109     Вызывает lock.unlock()
110     Если (packagedTask.valid())
112       Вызывает packagedTask()
115   Иначе
115     Если (m_stop)
117       Завершает вызов без значения
119     Иначе
121       Вызывает m_conditionVariable.wait(lock)
```

<a id="sym-485839"></a>

## TaskThreadPoolStd::RunTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 126 · function

```
void TaskThreadPoolStd::RunTask()
```

AST · строки 126–139

```
128 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
129 Если (m_tasks.size() > 0)
131   Объявляет — std::packaged_task<void()> packagedTask = std::move(m_tasks.front());
132   Вызывает m_tasks.pop_front()
133   Вызывает lock.unlock()
134   Если (packagedTask.valid())
136     Вызывает packagedTask()
```

<a id="sym-485840"></a>

## TaskThreadPoolStd::AddTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 141 · function

```
TaskFutureStd TaskThreadPoolStd::AddTask(std::function<void ()> && task)
```

AST · строки 141–159

```
143 Если (m_stop)
145   Вызывает CARBON_CRITICAL("no tasks should be added when the thread pool has been stopped")
147 Если (!task)
149   Возвращает TaskFutureStd(std::future<void>(), this)
151 Объявляет — std::packaged_task<void()> packagedTask(std::move(task));
152 Объявляет — std::future<void> future = packagedTask.get_future();
154 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
155 Вызывает m_tasks.emplace_back(std::move(packagedTask))
157 Вызывает m_conditionVariable.notify_one()
158 Возвращает TaskFutureStd(std::move(future), this)
```

<a id="sym-485841"></a>

## TaskThreadPoolStd::ParallelFor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 161 · function

```
void TaskThreadPoolStd::ParallelFor(int numTasks,std::function<void (int)> && processFunction)
```

AST · строки 161–181

```
164 Объявляет — auto threadPool = GlobalInstance(/*createIfNotAvailable=*/false);
165 Если (threadPool)
167   Вызывает threadPool->AddTaskRangeAndWait(numTasks, [&processFunction](int start, int end) { for (int i = start; i < end; ++i) { processFunction(i); } })
174 Иначе
176   Цикл — for (int i = 0; i < numTasks; ++i)
178     Вызывает processFunction(i)
```

<a id="sym-485842"></a>

## TaskThreadPoolStd::ParallelFor::__anon6434fe4d0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 167 · function

```
TaskThreadPoolStd::ParallelFor::__anon6434fe4d0302(int start, int end)
```

Лямбда AST · строки 167–172

```
167 Захват лямбды — [&processFunction]
168 Цикл — for (int i = start; i < end; ++i)
170   Вызывает processFunction(i)
```

<a id="sym-485843"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 183 · function

```
void TaskThreadPoolStd::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint)
```

AST · строки 183–239

```
185 Если (m_stop)
187   Вызывает CARBON_CRITICAL("no tasks should be added when the thread pool has been stopped")
189 Если (numTasks == 0)
189   Завершает вызов без значения
190 Если (numTasks == 1)
192   Вызывает processFunction(0, numTasks)
193   Завершает вызов без значения
196 Объявляет — const int maxNumThreads = static_cast<int>(NumThreads());
197 Объявляет — const int numThreadsToUse = std::min<int>(numTasks, (numThreadsToUseHint > 0 && numThreadsToUseHint < maxNumThreads) ? numThreadsToUseHint : maxNumThreads);
198 Объявляет — const int tasksPerThread = numTasks / numThreadsToUse;
199 Объявляет — const int additionalTasks = numTasks - tasksPerThread * numThreadsToUse;
200 Объявляет — std::vector<std::future<void>> futures;
201 Вызывает futures.reserve(numThreadsToUse)
202 Объявляет — std::vector<std::packaged_task<void()>> tasks;
203 Объявляет — int taskIndex = 0;
205 Цикл — for (int k = 0; k < numThreadsToUse; ++k)
207   Объявляет — const int numTasksForThisThread = (k < additionalTasks) ? (tasksPerThread + 1) : tasksPerThread;
209   Объявляет — std::packaged_task<void()> packagedTask(std::bind([](const std::function<void(int, int)>& processFunction, int start, int size){ processFunction(start, start + size); }, processFunction, taskIndex, numTasksForThisThread));
212   Вызывает futures.emplace_back(packagedTask.get_future())
213   Вызывает tasks.emplace_back(std::move(packagedTask))
214   Обновляет taskIndex операцией += с numTasksForThisThread
218 Объявляет — std::unique_lock<std::mutex> lock(m_mutex);
219 Перебор — for (auto&& task : tasks)
221   Вызывает m_tasks.emplace_back(std::move(task))
224 Вызывает m_conditionVariable.notify_all()
226 Перебор — for (auto& future : futures)
228   Цикл с условием — while (future.wait_for(std::chrono::seconds(0)) == std::future_status::timeout)
231     Вызывает RunTask()
233   Вызывает future.get()
235 Если (taskIndex != numTasks)
237   Вызывает CARBON_CRITICAL("incorrect parallel call")
```

<a id="sym-485844"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait::__anon6434fe4d0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 209 · function

```
TaskThreadPoolStd::AddTaskRangeAndWait::__anon6434fe4d0402(const std::function<void(int, int)>& processFunction, int start, int size)
```

Лямбда AST · строки 209–211

```
209 Захват лямбды — []
210 Вызывает processFunction(start, start + size)
```

<a id="sym-485845"></a>

## TaskFutureStd::Valid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 241 · function

```
bool TaskFutureStd::Valid() const
```

Возвращает результат m_future.valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает m_future.valid()
```

<a id="sym-485846"></a>

## TaskFutureStd::Ready

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 246 · function

```
bool TaskFutureStd::Ready() const
```

AST · строки 246–249

```
248 Возвращает (m_future.wait_for(std::chrono::seconds(0)) == std::future_status::ready)
```

<a id="sym-485847"></a>

## TaskFutureStd::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 251 · function

```
void TaskFutureStd::Wait()
```

AST · строки 251–261

```
253 Если (Valid())
255   Цикл с условием — while (!Ready())
257     Вызывает m_pool->RunTask()
259   Вызывает m_future.get()
```

<a id="sym-485848"></a>

## TaskFuturesStd::~TaskFuturesStd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 263 · function

```
TaskFuturesStd::~TaskFuturesStd()
```

Передаёт управление Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает Wait()
```

<a id="sym-485849"></a>

## TaskFuturesStd::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 268 · function

```
void TaskFuturesStd::Add(TaskFutureStd && future)
```

AST · строки 268–268

```
268 Вызывает m_futures.emplace_back(std::move(future))
```

<a id="sym-485850"></a>

## TaskFuturesStd::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 270 · function

```
void TaskFuturesStd::Wait()
```

AST · строки 270–277

```
272 Цикл — for (size_t i = 0; i < m_futures.size(); ++i)
274   Вызывает m_futures[i].Wait()
276 Вызывает m_futures.clear()
```

<a id="sym-485851"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–17

```
16 Возвращает std::make_shared<TaskThreadPoolUE>(numThreads)
```

<a id="sym-485852"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 19 · function

```
TaskThreadPoolUE::TaskThreadPoolUE()
```

AST · строки 19–22

```
21 Записывает в m_numThreads значение FTaskGraphInterface::Get().GetNumBackgroundThreads()
```

<a id="sym-485853"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 24 · function

```
TaskThreadPoolUE::TaskThreadPoolUE(int numThreads)
```

AST · строки 24–27

```
26 Записывает в m_numThreads значение std::min<int>((numThreads > 0 ? numThreads : MaxNumThreads()), MaxNumThreads())
```

<a id="sym-485854"></a>

## TaskThreadPoolUE::~TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 29 · function

```
TaskThreadPoolUE::~TaskThreadPoolUE()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Stop()
```

<a id="sym-485855"></a>

## TaskThreadPoolUE::Stop

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 34 · function

```
void TaskThreadPoolUE::Stop()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-485856"></a>

## TaskThreadPoolUE::MaxNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 36 · function

```
size_t TaskThreadPoolUE::MaxNumThreads()
```

AST · строки 36–39

```
38 Возвращает FTaskGraphInterface::Get().GetNumBackgroundThreads()
```

<a id="sym-485857"></a>

## TaskThreadPoolUE::NumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 41 · function

```
size_t TaskThreadPoolUE::NumThreads() const
```

AST · строки 41–44

```
43 Возвращает m_numThreads
```

<a id="sym-485858"></a>

## TaskThreadPoolUE::SetNumThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 46 · function

```
void TaskThreadPoolUE::SetNumThreads(int numThreads)
```

AST · строки 46–49

```
48 Записывает в m_numThreads значение std::clamp<int>(numThreads, 1, (int)MaxNumThreads())
```

<a id="sym-485859"></a>

## TaskThreadPoolUE::RunTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 51 · function

```
void TaskThreadPoolUE::RunTask()
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-485860"></a>

## TaskThreadPoolUE::AddTask

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 56 · function

```
TaskFutureUE TaskThreadPoolUE::AddTask(std::function<void ()> && Function)
```

AST · строки 56–60

```
58 Объявляет — FGraphEventRef task = FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Function), TStatId(), nullptr, ENamedThreads::AnyBackgroundThreadNormalTask);
59 Возвращает task
```

<a id="sym-485861"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 62 · function

```
void TaskThreadPoolUE::AddTaskRangeAndWait(int numTasks,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint)
```

AST · строки 62–100

```
64 Объявляет — using namespace UE::Tasks;
66 Если (numTasks == 0)
68   Завершает вызов без значения
71 Если (numTasks == 1)
73   Вызывает processFunction(0, numTasks)
74   Завершает вызов без значения
77 Объявляет — const int maxNumThreads = static_cast<int>(NumThreads());
78 Объявляет — const int numThreadsToUse = std::min<int>(numTasks, (numThreadsToUseHint > 0 && numThreadsToUseHint < maxNumThreads) ? numThreadsToUseHint : maxNumThreads);
79 Объявляет — const int tasksPerThread = numTasks / numThreadsToUse;
80 Объявляет — const int additionalTasks = numTasks - tasksPerThread * numThreadsToUse;
82 Объявляет — FGraphEventArray tasks;
83 Вызывает tasks.Reserve(numThreadsToUse)
84 Объявляет — int taskIndex = 0;
86 Цикл — for (int threadIndex = 0; threadIndex < numThreadsToUse; ++threadIndex)
88   Объявляет — const int numTasksForThisThread = (threadIndex < additionalTasks) ? (tasksPerThread + 1) : tasksPerThread;
90   Вызывает tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [this, &processFunction, taskIndex, numTasksForThisThread]() { processFunction(taskIndex, taskIndex + numTasksForThisThread); }, TStatId(), nullptr, ENamedThreads::AnyBackgroundThreadNormalTask))
96   Обновляет taskIndex операцией += с numTasksForThisThread
99 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(tasks, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-485862"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait::__anon97a94e7c0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 92 · function

```
TaskThreadPoolUE::AddTaskRangeAndWait::__anon97a94e7c0102()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this, &processFunction, taskIndex, numTasksForThisThread]
93 Вызывает processFunction(taskIndex, taskIndex + numTasksForThisThread)
```

<a id="sym-485863"></a>

## TaskThreadPoolUE::ParallelFor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 102 · function

```
void TaskThreadPoolUE::ParallelFor(int number,std::function<void (int32)> && Body)
```

AST · строки 102–104

```
103 Вызывает ::ParallelFor(static_cast<int32>(number), MoveTemp(Body), EParallelForFlags::None)
```

<a id="sym-485864"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 111 · function

```
TaskFutureUE::TaskFutureUE()
```

AST · строки 111–112

```
111 Инициализирует — : m_data(std::make_unique<Data>())
112 Пустое тело функции.
```

<a id="sym-485865"></a>

## TaskFutureUE::~TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 114 · function

```
TaskFutureUE::~TaskFutureUE()
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-485866"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 117 · function

```
TaskFutureUE::TaskFutureUE(FGraphEventRef Task)
```

AST · строки 117–120

```
117 Инициализирует — : m_data(std::make_unique<Data>())
119 Записывает в m_data->m_task значение Task
```

<a id="sym-485867"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 122 · function

```
TaskFutureUE::TaskFutureUE(TaskFutureUE && other)
```

AST · строки 122–125

```
124 Записывает в m_data значение std::move(other.m_data)
```

<a id="sym-485868"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 127 · function

```
TaskFutureUE & TaskFutureUE::operator =(TaskFutureUE && other)
```

Границы Ctags · строки 127–132

```
129 Записывает в m_data значение std::move(other.m_data)
131 Возвращает *this
```

<a id="sym-485869"></a>

## TaskFutureUE::Valid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 134 · function

```
bool TaskFutureUE::Valid() const
```

Возвращает результат m_data->m_task.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает m_data->m_task.IsValid()
```

<a id="sym-485870"></a>

## TaskFutureUE::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 139 · function

```
void TaskFutureUE::Wait()
```

AST · строки 139–140

```
139 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete({ m_data->m_task }, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-485871"></a>

## TaskFuturesUE::~TaskFuturesUE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 142 · function

```
TaskFuturesUE::~TaskFuturesUE()
```

Передаёт управление Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает Wait()
```

<a id="sym-485872"></a>

## TaskFuturesUE::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 147 · function

```
void TaskFuturesUE::Add(TaskFutureUE && future)
```

AST · строки 147–147

```
147 Вызывает m_futures.emplace_back(std::move(future))
```

<a id="sym-485873"></a>

## TaskFuturesUE::Wait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 149 · function

```
void TaskFuturesUE::Wait()
```

AST · строки 149–156

```
151 Цикл — for (size_t i = 0; i < m_futures.size(); ++i)
153   Вызывает m_futures[i].Wait()
155 Вызывает m_futures.clear()
```

<a id="sym-485874"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUtils.cpp, строка 22 · function

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(std::shared_ptr<TaskThreadPool> threadPool,int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint)
```

AST · строки 22–35

```
27 Если (threadPool)
29   Вызывает threadPool->AddTaskRangeAndWait(range, processFunction, numThreadsToUseHint)
31 Иначе
33   Вызывает processFunction(0, range)
```

<a id="sym-485875"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/carbon/src/utils/TaskThreadPoolUtils.cpp, строка 51 · function

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint,bool createThreadPoolIfNotAvailable)
```

AST · строки 51–59

```
56 Объявляет — auto threadPool = TaskThreadPool::GlobalInstance(createThreadPoolIfNotAvailable);
58 Вызывает RunTaskRangeAndWait(threadPool, range, processFunction, numThreadsToUseHint)
```

<a id="sym-485876"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 25 · prototype

```
BlockJacobian::BlockJacobian()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485877"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 31 · prototype

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const SparseMatrixType> & sparseMatrix,int startCol)
```

Комментарий исходника

```
@brief Create a block jacobian with a sparse matrix of size [rows, cols].
       The block jacobian then has size [rows, cols].
       @p startCol should be the first non-zero column of the sparse matrix.
```

<a id="sym-485878"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 33 · prototype

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const DenseMatrixType> & denseMatrix,int startCol)
```

[Разбор связанной реализации](symbols-0488.md#sym-487022)

Комментарий исходника

```
! Create a block jacobian with a dense matrix of size [rows, cols]. The block jacobian then has size [rows, startCol + cols]
```

<a id="sym-485879"></a>

## BlockJacobian::~BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 34 · prototype

```
BlockJacobian::~BlockJacobian()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485880"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 35 · prototype

```
BlockJacobian::BlockJacobian(BlockJacobian &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485881"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 36 · prototype

```
BlockJacobian::BlockJacobian(const BlockJacobian &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485882"></a>

## BlockJacobian::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 37 · prototype

```
BlockJacobian & BlockJacobian::operator =(BlockJacobian &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485883"></a>

## BlockJacobian::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 38 · prototype

```
BlockJacobian & BlockJacobian::operator =(const BlockJacobian &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485884"></a>

## BlockJacobian::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 41 · prototype

```
int BlockJacobian::Rows() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487023)

Комментарий исходника

```
! @returns the number of rows of the Jacobian matrix
```

<a id="sym-485885"></a>

## BlockJacobian::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 44 · prototype

```
int BlockJacobian::Cols() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487024)

Комментарий исходника

```
! @returns the number of columns of the Jacobian matrix
```

<a id="sym-485886"></a>

## BlockJacobian::StartCol

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 47 · prototype

```
int BlockJacobian::StartCol() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487025)

Комментарий исходника

```
! @returns the first non-zero column of the Jacobian matrix
```

<a id="sym-485887"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 50 · prototype

```
int BlockJacobian::NonZeros() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487026)

Комментарий исходника

```
! @returns the total number of non zeros
```

<a id="sym-485888"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 53 · prototype

```
int BlockJacobian::NonZeros(int r) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487027)

Комментарий исходника

```
! @returns the number of non zeros for row @p r
```

<a id="sym-485889"></a>

## BlockJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 56 · prototype

```
std::shared_ptr<const SparseMatrixType> BlockJacobian::AsSparseMatrix() const
```

Комментарий исходника

```
! @returns the block jacobian as a sparse matrix of size [Rows(), Cols()]
```

<a id="sym-485890"></a>

## BlockJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 59 · prototype

```
void BlockJacobian::CopyToDenseMatrix(Eigen::Ref<DenseMatrixType> dense) const
```

Комментарий исходника

```
! Copies the block jacobian to dense matrix @p dense (of size [Rows(), Cols() - StartCol()])
```

<a id="sym-485891"></a>

## BlockJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 61 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Premultiply(const SparseMatrixType & sparseMat) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485892"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 63 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Add(const BlockJacobian<T> & other) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 256](symbols-0488.md#sym-487032)

<a id="sym-485893"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 64 · function

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Add(const std::shared_ptr<const BlockJacobian<T>> & other) const
```

Возвращает результат Add с аргументами *other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Add(*other)
```

<a id="sym-485894"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 66 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Subtract(const BlockJacobian<T> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485895"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 67 · function

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Subtract(const std::shared_ptr<const BlockJacobian<T>> & other) const
```

Возвращает результат Subtract с аргументами *other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Subtract(*other)
```

<a id="sym-485896"></a>

## BlockJacobian::Scale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 69 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Scale(T scale) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485897"></a>

## BlockJacobian::RowGather

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 71 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485898"></a>

## BlockJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 73 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485899"></a>

## BlockJacobian::Repeat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 75 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Repeat(int N) const
```

Реализация для этой записи пока не установлена.

<a id="sym-485900"></a>

## BlockJacobian::Row

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 77 · prototype

```
Eigen::SparseVector<T> BlockJacobian::Row(int row) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487037)

<a id="sym-485901"></a>

## BlockJacobian::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 80 · prototype

```
void BlockJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487038)

Комментарий исходника

```
! result += scale * Jacobian() * vec
```

<a id="sym-485902"></a>

## BlockJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 83 · prototype

```
void BlockJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487039)

Комментарий исходника

```
! result += scale * Jacobian().transpose() * vec
```

<a id="sym-485903"></a>

## BlockJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 86 · prototype

```
void BlockJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487040)

Комментарий исходника

```
! JtJ += scale * Jacobian().transpose() * Jacobian()
```

<a id="sym-485904"></a>

## BlockJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BlockJacobian.h, строка 89 · prototype

```
void BlockJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487041)

Комментарий исходника

```
! JtJ += scale * Jacobian().transpose() * Jacobian()
```

<a id="sym-485905"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 19 · function

```
BoundedVectorVariable::BoundedVectorVariable(int size)
```

AST · строки 19–23

```
19 Инициализирует — : VectorVariable<T>(size), m_enforceBounds(true)
21 Вызывает SetUnbounded()
22 Вызывает SetRegularizationScaling(Eigen::VectorX<T>::Ones(size))
```

<a id="sym-485906"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 25 · function

```
BoundedVectorVariable::BoundedVectorVariable(const Vector<T> & vector)
```

AST · строки 25–29

```
25 Инициализирует — : VectorVariable<T>(vector), m_enforceBounds(true)
27 Вызывает SetUnbounded()
28 Вызывает SetRegularizationScaling(Eigen::VectorX<T>::Ones(vector.size()))
```

<a id="sym-485907"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 31 · prototype

```
BoundedVectorVariable::BoundedVectorVariable(BoundedVectorVariable && other)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485908"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 32 · prototype

```
BoundedVectorVariable::BoundedVectorVariable(const BoundedVectorVariable & other)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485909"></a>

## BoundedVectorVariable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 33 · prototype

```
BoundedVectorVariable & BoundedVectorVariable::operator =(BoundedVectorVariable && other)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485910"></a>

## BoundedVectorVariable::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 34 · prototype

```
BoundedVectorVariable & BoundedVectorVariable::operator =(const BoundedVectorVariable & other)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485911"></a>

## BoundedVectorVariable::EnforceBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 39 · function

```
void BoundedVectorVariable::EnforceBounds(bool enforce)
```

AST · строки 39–47

```
41 Записывает в m_enforceBounds значение enforce
42 Если (m_enforceBounds)
45   Вызывает this->Set(this->Value())
```

<a id="sym-485912"></a>

## BoundedVectorVariable::BoundsAreEnforced

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 50 · function

```
bool BoundedVectorVariable::BoundsAreEnforced() const
```

AST · строки 50–50

```
50 Возвращает m_enforceBounds
```

<a id="sym-485913"></a>

## BoundedVectorVariable::Bounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 52 · function

```
const Eigen::Matrix<T,2,-1> BoundedVectorVariable::Bounds() const
```

AST · строки 52–52

```
52 Возвращает m_bounds
```

<a id="sym-485914"></a>

## BoundedVectorVariable::SetBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 54 · function

```
void BoundedVectorVariable::SetBounds(const Eigen::Matrix<T,2,-1> & bounds)
```

AST · строки 54–66

```
56 Если (bounds.cols() != m_bounds.cols())
58   Вызывает CARBON_CRITICAL("bounds matrix does not have the correct size")
60 Записывает в m_bounds значение bounds
61 Если (m_enforceBounds)
64   Вызывает this->Set(this->Value())
```

<a id="sym-485915"></a>

## BoundedVectorVariable::SetBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 68 · function

```
void BoundedVectorVariable::SetBounds(int index,T minValue,T maxValue)
```

AST · строки 68–80

```
70 Если ((index < 0) || (index >= this->Size()))
72   Вызывает CARBON_CRITICAL("index out of bounds")
74 Если (minValue > maxValue)
76   Вызывает CARBON_CRITICAL("minimum bounds value needs to be smaller or equal to the maximum value")
78 Записывает в m_bounds(0, index) значение minValue
79 Записывает в m_bounds(1, index) значение maxValue
```

<a id="sym-485916"></a>

## BoundedVectorVariable::SetRegularizationScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 82 · function

```
void BoundedVectorVariable::SetRegularizationScaling(const Eigen::VectorX<T> & regularizationScaling)
```

AST · строки 82–89

```
84 Если ((int)regularizationScaling.size() != this->Size())
86   Вызывает CARBON_CRITICAL("regularization scaling does not match variable size: {} instead of {}", regularizationScaling.size(), this->Size())
88 Записывает в m_regularizationScaling значение regularizationScaling
```

<a id="sym-485917"></a>

## BoundedVectorVariable::RegularizationScaling

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 91 · function

```
const Eigen::VectorX<T> & BoundedVectorVariable::RegularizationScaling() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_regularizationScaling
```

<a id="sym-485918"></a>

## BoundedVectorVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 95 · function

```
void BoundedVectorVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 95–104

```
97 Если (m_enforceBounds)
99   Цикл — for (int i = 0; i < this->Size(); i++)
101     Записывает в value[i] значение clamp<T>(value[i], m_bounds(0, i), m_bounds(1, i))
```

<a id="sym-485919"></a>

## BoundedVectorVariable::SetUnbounded

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 107 · function

```
void BoundedVectorVariable::SetUnbounded()
```

AST · строки 107–112

```
109 Вызывает m_bounds.resize(2, this->Size())
110 Вызывает m_bounds.row(0).setConstant(std::numeric_limits<T>::lowest())
111 Вызывает m_bounds.row(1).setConstant(std::numeric_limits<T>::max())
```

<a id="sym-485920"></a>

## Context::Context

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 48 · function

```
Context::Context()
```

AST · строки 48–48

```
48 Инициализирует — : m_valueSize(0), m_updateSize(0), m_variableMap()
48 Пустое тело функции.
```

<a id="sym-485921"></a>

## Context::Clear

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 50 · function

```
void Context::Clear()
```

AST · строки 50–55

```
52 Записывает в m_valueSize значение 0
53 Записывает в m_updateSize значение 0
54 Вызывает m_variableMap.clear()
```

<a id="sym-485922"></a>

## Context::Next

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 57 · function

```
void Context::Next()
```

AST · строки 57–63

```
59 Перебор — for (auto& keyValue: m_variableMap)
61   Записывает в keyValue.second.queries значение 0
```

<a id="sym-485923"></a>

## Context::Map

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 65 · function

```
JacobianConstPtr<T> Context::Map(Variable<T> * var,const SparseMatrixConstPtr<T> & localJacobian)
```

AST · строки 65–108

```
67 Вызывает CARBON_PRECONDITION(localJacobian, "jacobian should be valid")
68 Вызывает CARBON_PRECONDITION(localJacobian->isCompressed(), "jacobian needs to be compressed")
70 Если (!localJacobian)
72   Возвращает JacobianConstPtr<T>()
75 Объявляет — auto varIter = m_variableMap.find(var);
76 Если (varIter == m_variableMap.end())
79   Объявляет — const int cols = int(localJacobian->cols());
80   Объявляет — const int rows = int(localJacobian->rows());
81   Объявляет — const int colOffset = m_updateSize;
82   Объявляет — const int rowOffset = m_valueSize;
83   Обновляет m_updateSize операцией += с cols
84   Обновляет m_valueSize операцией += с rows
86   Объявляет — const JacobianConstPtr<T> globalJacobian = LocalToGlobalJacobian(localJacobian, colOffset);
87   Записывает в m_variableMap[var] значение VariableInfo{ localJacobian, globalJacobian, rows, cols, rowOffset, colOffset, /*queries=*/1 }
89   Возвращает globalJacobian
91 Иначе
93   Объявляет — VariableInfo& info = varIter->second;
94   Если (localJacobian != info.localJacobian)
99     Вызывает CARBON_ASSERT(info.queries == 0, "the jacobian should not change for multiple queries")
100     Вызывает CARBON_ASSERT(localJacobian->cols() == info.localJacobian->cols(), "size of variable should not change")
101     Вызывает CARBON_ASSERT(localJacobian->rows() == info.localJacobian->rows(), "size of variable should not change")
102     Записывает в info.localJacobian значение localJacobian
103     Записывает в info.globalJacobian значение LocalToGlobalJacobian(localJacobian, info.colOffset)
105   Операция — info.queries++
106   Возвращает info.globalJacobian
```

<a id="sym-485924"></a>

## Context::Set

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 110 · function

```
void Context::Set(const Vector<T> & x)
```

AST · строки 110–126

```
112 Если (x.size() != m_valueSize)
114   Вызывает CARBON_CRITICAL("x size and value size do not match: {} vs {}", x.size(), m_valueSize)
117 Перебор — for (auto& keyValue: m_variableMap)
119   Объявляет — Variable<T>* var = keyValue.first;
120   Объявляет — const VariableInfo& info = keyValue.second;
121   Вызывает CARBON_ASSERT(info.rowOffset + info.rows <= x.size(), "vector size does not match variable placement in context")
122   Вызывает var->Set(x.segment(info.rowOffset, info.rows))
125 Вызывает Next()
```

<a id="sym-485925"></a>

## Context::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 129 · function

```
Vector<T> Context::Value()
```

AST · строки 129–142

```
131 Объявляет — Vector<T> value(m_valueSize);
132 Вызывает value.setZero()
134 Перебор — for (auto& keyValue: m_variableMap)
136   Объявляет — Variable<T>* var = keyValue.first;
137   Объявляет — const VariableInfo& info = keyValue.second;
138   Вызывает CARBON_ASSERT(info.rowOffset + info.rows <= value.size(), "vector size does not match variable placement in context")
139   Записывает в value.segment(info.rowOffset, info.rows) значение var->Value()
141 Возвращает value
```

<a id="sym-485926"></a>

## Context::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 144 · function

```
void Context::Update(const Vector<T> & dx)
```

AST · строки 144–160

```
146 Если (dx.size() != UpdateSize())
148   Вызывает CARBON_CRITICAL("dx size and update size do not match: {} vs {}", dx.size(), UpdateSize())
151 Перебор — for (auto& keyValue: m_variableMap)
153   Объявляет — Variable<T>* var = keyValue.first;
154   Объявляет — const VariableInfo& info = keyValue.second;
155   Вызывает CARBON_ASSERT(info.colOffset + info.cols <= dx.size(), "update vector size does not match variable placement in context")
156   Вызывает var->Update(dx.segment(info.colOffset, info.cols))
159 Вызывает Next()
```

<a id="sym-485927"></a>

## Context::Variables

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 162 · function

```
std::vector<Variable<T> * > Context::Variables()
```

AST · строки 162–171

```
164 Объявляет — std::vector<Variable<T>*> vars;
165 Вызывает vars.reserve(m_variableMap.size())
166 Перебор — for (auto& keyValue: m_variableMap)
168   Вызывает vars.push_back(keyValue.first)
170 Возвращает vars
```

<a id="sym-485928"></a>

## Context::ValueSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 173 · function

```
int Context::ValueSize() const
```

AST · строки 173–173

```
173 Возвращает m_valueSize
```

<a id="sym-485929"></a>

## Context::UpdateSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 174 · function

```
int Context::UpdateSize() const
```

AST · строки 174–174

```
174 Возвращает m_updateSize
```

<a id="sym-485930"></a>

## Context::GetVariableInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 177 · function

```
const VariableInfo & Context::GetVariableInfo(const Variable<T> * var) const
```

Границы Ctags · строки 177–188

```
179 Объявляет — auto it = m_variableMap.find(const_cast<Variable<T>*>(var));
180 Если (it != m_variableMap.end())
182   Возвращает it->second
184 Иначе
186   Вызывает CARBON_CRITICAL("Variable is not mapped by context")
```

<a id="sym-485931"></a>

## Context::LocalToGlobalJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Context.h, строка 191 · function

```
JacobianConstPtr<T> Context::LocalToGlobalJacobian(const SparseMatrixConstPtr<T> & localJacobian,int columnIndex)
```

AST · строки 191–208

```
193 Операция — static_assert(SparseMatrix<T>::IsRowMajor, "context only works with row major sparse matrices");
194 Вызывает CARBON_PRECONDITION(localJacobian, "jacobian needs to be valid")
195 Вызывает CARBON_PRECONDITION(localJacobian->isCompressed(), "jacobian needs to be compressed")
196 Объявляет — SparseMatrixPtr<T> globalJacobian = std::make_shared<SparseMatrix<T>>(*localJacobian);
197 Вызывает CARBON_ASSERT(globalJacobian->isCompressed(), "global jacobian needs to be compressed")
198 Вызывает CARBON_PRECONDITION(columnIndex + localJacobian->cols() <= m_updateSize, "column index exceeds global jacobian size")
201 Вызывает globalJacobian->conservativeResize(localJacobian->rows(), columnIndex + localJacobian->cols())
202 Объявляет — int* columnIndices = globalJacobian->innerIndexPtr();
203 Цикл — for (int i = 0; i < globalJacobian->nonZeros(); i++)
205   Обновляет columnIndices[i] операцией += с columnIndex
207 Возвращает std::make_shared<SparseJacobian<T>>(globalJacobian, columnIndex)
```

<a id="sym-485932"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 20 · prototype

```
Cost::Cost()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485933"></a>

## Cost::~Cost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 21 · prototype

```
Cost::~Cost()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485934"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 22 · prototype

```
Cost::Cost(Cost &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485935"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 23 · prototype

```
Cost::Cost(const Cost &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485936"></a>

## Cost::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 24 · prototype

```
Cost & Cost::operator =(Cost &&)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485937"></a>

## Cost::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 25 · prototype

```
Cost & Cost::operator =(const Cost &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485938"></a>

## Cost::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 35 · function

```
void Cost::Add(DiffData<T> && fx,T weight,const std::string & name=std::string (),bool average=false)
```

AST · строки 35–42

```
37 Если ((fx.Size() > 0) && (weight > 0))
39   Записывает в weight значение average ? weight / T(fx.Size()) : weight
40   Вызывает m_costTerms.push_back({ weight, std::move(fx), name })
```

<a id="sym-485939"></a>

## Cost::Add

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 51 · function

```
void Cost::Add(Cost && other,T weight=T (1),bool average=false)
```

AST · строки 51–61

```
53 Если ((other.NumTerms() > 0) && (weight > 0))
55   Записывает в weight значение average ? weight / T(other.Size()) : weight
56   Цикл — for (int i = 0; i < other.NumTerms(); ++i)
58     Вызывает m_costTerms.push_back({ weight* other.m_costTerms[i].weight, std::move(other.m_costTerms[i].diffdata), other.m_costTerms[i].name })
```

<a id="sym-485940"></a>

## Cost::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 63 · prototype

```
Eigen::VectorX<T> Cost::Value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-485941"></a>

## Cost::CostToDiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 65 · prototype

```
DiffData<T> Cost::CostToDiffData() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487043)

<a id="sym-485942"></a>

## Cost::NumTerms

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 67 · function

```
int Cost::NumTerms() const
```

AST · строки 67–67

```
67 Возвращает static_cast<int>(m_costTerms.size())
```

<a id="sym-485943"></a>

## Cost::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 69 · function

```
int Cost::Size() const
```

AST · строки 69–77

```
71 Объявляет — int size = 0;
72 Перебор — for (const auto& costTerm : m_costTerms)
74   Обновляет size операцией += с costTerm.diffdata.Size()
76 Возвращает size
```

<a id="sym-485944"></a>

## Cost::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 79 · function

```
int Cost::Rows() const
```

Возвращает результат Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Size()
```

<a id="sym-485945"></a>

## Cost::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 82 · prototype

```
int Cost::Cols() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487045)

Комментарий исходника

```
! @returns the number of columns of the Jacobian. @pre HasJacobian() is True.
```

<a id="sym-485946"></a>

## Cost::AddJx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 85 · prototype

```
void Cost::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487046)

Комментарий исходника

```
! result += scale * cost.Jacobian() * vec
```

<a id="sym-485947"></a>

## Cost::AddJtx

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 88 · prototype

```
void Cost::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487047)

Комментарий исходника

```
! result += scale * cost.Jacobian().transpose() * vec
```

<a id="sym-485948"></a>

## Cost::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 91 · prototype

```
void Cost::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487048)

Комментарий исходника

```
! Calculates JtJ of the cost term and accumulates it into JtJ with additional scaling @p scale.
```

<a id="sym-485949"></a>

## Cost::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 94 · prototype

```
void Cost::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

[Разбор связанной реализации](symbols-0488.md#sym-487049)

Комментарий исходника

```
! Calculates sparse JtJ of the cost term and accumulates it as triplets with additional scaling @p scale.
```

<a id="sym-485950"></a>

## Cost::HasJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/Cost.h, строка 97 · prototype

```
bool Cost::HasJacobian() const
```

[Разбор связанной реализации](symbols-0488.md#sym-487044)

Комментарий исходника

```
! @returns True if all cost terms have a Jacobian.
```

<a id="sym-485951"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 20 · function

```
DiffData::DiffData(Vector<T> && value,JacobianConstPtr<T> && jacobian)
```

AST · строки 20–23

```
20 Инициализирует — : m_value(std::move(value)), m_jacobian(std::move(jacobian))
22 Вызывает SanityCheck()
```

<a id="sym-485952"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 25 · function

```
DiffData::DiffData(Vector<T> && value,const JacobianConstPtr<T> & jacobian)
```

AST · строки 25–28

```
25 Инициализирует — : m_value(std::move(value)), m_jacobian(jacobian)
27 Вызывает SanityCheck()
```

<a id="sym-485953"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 30 · function

```
DiffData::DiffData(Vector<T> && value)
```

AST · строки 30–30

```
30 Инициализирует — : DiffData(std::move(value), JacobianConstPtr<T>())
30 Пустое тело функции.
```

<a id="sym-485954"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 32 · function

```
DiffData::DiffData(const Vector<T> & value,const JacobianConstPtr<T> & jacobian)
```

AST · строки 32–35

```
32 Инициализирует — : m_value(value), m_jacobian(jacobian)
34 Вызывает SanityCheck()
```

<a id="sym-485955"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 37 · function

```
DiffData::DiffData(const Vector<T> & value)
```

AST · строки 37–37

```
37 Инициализирует — : DiffData(value, JacobianConstPtr<T>())
37 Пустое тело функции.
```

<a id="sym-485956"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 40 · function

```
DiffData::DiffData(const T * values,int size)
```

AST · строки 40–40

```
40 Инициализирует — : DiffData(Eigen::Map<const Vector<T>>(values, size))
40 Пустое тело функции.
```

<a id="sym-485957"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 41 · function

```
DiffData::DiffData(const T * values,int size,const JacobianConstPtr<T> & jacobian)
```

AST · строки 41–41

```
41 Инициализирует — : DiffData(Eigen::Map<const Vector<T>>(values, size), jacobian)
41 Пустое тело функции.
```

<a id="sym-485958"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 45 · function

```
DiffData::DiffData(const Eigen::Matrix<S,R,C> & mat)
```

AST · строки 45–45

```
45 Инициализирует — : DiffData((const T*)mat.data(), (int)mat.size())
45 Пустое тело функции.
```

<a id="sym-485959"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 49 · function

```
DiffData::DiffData(const Eigen::Matrix<S,R,C> & mat,const JacobianConstPtr<T> & jacobian)
```

AST · строки 49–49

```
49 Инициализирует — : DiffData((const T*)mat.data(), (int)mat.size(), jacobian)
49 Пустое тело функции.
```

<a id="sym-485960"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 51 · prototype

```
DiffData::DiffData(const DiffData &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-485961"></a>

## DiffData::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 52 · prototype

```
DiffData & DiffData::operator =(const DiffData &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-485962"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 53 · prototype

```
DiffData::DiffData(DiffData &&)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-485963"></a>

## DiffData::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 54 · prototype

```
DiffData & DiffData::operator =(DiffData &&)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-485964"></a>

## DiffData::SanityCheck

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 56 · function

```
void DiffData::SanityCheck() const
```

AST · строки 56–62

```
58 Если (m_jacobian)
60   Вызывает CARBON_PRECONDITION(m_jacobian->Rows() == int(m_value.size()), "jacobian needs to match value vector size")
```

<a id="sym-485965"></a>

## DiffData::Clone

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 65 · function

```
DiffData<T> DiffData::Clone() const
```

AST · строки 65–65

```
65 Возвращает DiffData<T>(Value(), m_jacobian)
```

<a id="sym-485966"></a>

## DiffData::Size

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 67 · function

```
int DiffData::Size() const
```

AST · строки 67–67

```
67 Возвращает int(Value().size())
```

<a id="sym-485967"></a>

## DiffData::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 68 · function

```
const Vector<T> & DiffData::Value() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_value
```

<a id="sym-485968"></a>

## DiffData::HasJacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 70 · function

```
bool DiffData::HasJacobian() const
```

AST · строки 70–70

```
70 Возвращает bool(m_jacobian.get())
```

<a id="sym-485969"></a>

## DiffData::JacobianPtr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 71 · function

```
const JacobianConstPtr<T> & DiffData::JacobianPtr() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_jacobian
```

<a id="sym-485970"></a>

## DiffData::Jacobian

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 72 · function

```
const TITAN_NAMESPACE::Jacobian<T> & DiffData::Jacobian() const
```

Границы Ctags · строки 72–72

```
72 Возвращает *m_jacobian
```

<a id="sym-485971"></a>

## DiffData::SetJacobianPtr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 74 · function

```
void DiffData::SetJacobianPtr(const JacobianConstPtr<T> & jacobian)
```

Выполняет присваивание m_jacobian из jacobian. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в m_jacobian значение jacobian
```

<a id="sym-485972"></a>

## DiffData::MutableValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 80 · function

```
Vector<T> & DiffData::MutableValue()
```

Границы Ctags · строки 80–80

```
80 Возвращает m_value
```

<a id="sym-485973"></a>

## DiffData::MutableJacobianPtr

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 85 · function

```
JacobianConstPtr<T> & DiffData::MutableJacobianPtr()
```

Границы Ctags · строки 85–85

```
85 Возвращает m_jacobian
```

<a id="sym-485974"></a>

## operator *

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffData.h, строка 94 · function

```
DiffData<T> operator *(const SparseMatrix<T> & A,const DiffData<T> & x)
```

AST · строки 94–98

```
96 Вызывает CARBON_PRECONDITION((int)A.cols() == x.Size(), "mismatch of dimensions: {} vs {}", A.cols(), x.Size())
97 Возвращает DiffData<T>(A * x.Value(), x.HasJacobian() ? x.Jacobian().Premultiply(A) : nullptr)
```

<a id="sym-485975"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 21 · function

```
DiffDataMatrix::DiffDataMatrix(DiffData<T> && o,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 21–29

```
22 Инициализирует — : DiffData<T>(std::move(o)) , m_rows(R) , m_cols(C)
26 Вызывает CARBON_PRECONDITION(m_rows >= 0, "invalid row size")
27 Вызывает CARBON_PRECONDITION(m_cols >= 0, "invalid column size")
28 Вызывает CARBON_PRECONDITION(m_rows * m_cols == int(this->Value().size()), "the number of rows and columns need to match the DiffData size")
```

<a id="sym-485976"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 31 · function

```
DiffDataMatrix::DiffDataMatrix(int rows,int cols,DiffData<T> && o)
```

AST · строки 31–39

```
32 Инициализирует — : DiffData<T>(std::move(o)) , m_rows(rows) , m_cols(cols)
36 Вызывает CARBON_PRECONDITION(m_rows >= 0 && (m_rows == R || R < 0), "invalid row size")
37 Вызывает CARBON_PRECONDITION(m_cols >= 0 && (m_cols == C || C < 0), "invalid column size")
38 Вызывает CARBON_PRECONDITION(m_rows * m_cols == int(this->Value().size()), "the number of rows and columns need to match the DiffData size")
```

<a id="sym-485977"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 42 · function

```
DiffDataMatrix::DiffDataMatrix(const Eigen::Matrix<T,R,C> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 42–45

```
45 Инициализирует — : DiffDataMatrix(DiffData<T>(mat.data(), int(mat.size()), jacobian))
45 Пустое тело функции.
```

<a id="sym-485978"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 48 · function

```
DiffDataMatrix::DiffDataMatrix(const Eigen::Matrix<T,R,C> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 48–51

```
51 Инициализирует — : DiffDataMatrix(int(mat.rows()), int(mat.cols()), DiffData<T>(mat.data(), int(mat.size()), jacobian))
51 Пустое тело функции.
```

<a id="sym-485979"></a>

## DiffDataMatrix::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 53 · function

```
int DiffDataMatrix::Rows() const
```

AST · строки 53–53

```
53 Возвращает m_rows
```

<a id="sym-485980"></a>

## DiffDataMatrix::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 54 · function

```
int DiffDataMatrix::Cols() const
```

AST · строки 54–54

```
54 Возвращает m_cols
```

<a id="sym-485981"></a>

## DiffDataMatrix::Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 57 · function

```
Eigen::Map<const Eigen::Matrix<T,R,C>> DiffDataMatrix::Matrix() const
```

AST · строки 57–60

```
59 Возвращает Eigen::Map<const Eigen::Matrix<T, R, C>>(this->Value().data(), Rows(), Cols())
```

<a id="sym-485982"></a>

## DiffDataMatrix::MutableMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 66 · function

```
Eigen::Map<Eigen::Matrix<T,R,C>> DiffDataMatrix::MutableMatrix()
```

AST · строки 66–66

```
66 Возвращает Eigen::Map<Eigen::Matrix<T, R, C>>(this->MutableValue().data(), Rows(), Cols())
```

<a id="sym-485983"></a>

## DiffDataMatrix::Multiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 70 · function

```
DiffDataMatrix<T,R,C2> DiffDataMatrix::Multiply(const DiffDataMatrix<T,C,C2> & B) const
```

AST · строки 70–74

```
72 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
73 Возвращает multiplyFunction.DenseMatrixMatrixMultiply(*this, B)
```

<a id="sym-485984"></a>

## DiffDataMatrix::Multiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataMatrix.h, строка 77 · function

```
DiffData<T> DiffDataMatrix::Multiply(const DiffData<T> & b) const
```

AST · строки 77–81

```
79 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
80 Возвращает multiplyFunction.DenseMatrixVectorMultiply(*this, b)
```

<a id="sym-485985"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 27 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(DiffData<T> && o,const Eigen::VectorX<int> & outerIndices,const Eigen::VectorX<int> & innerIndices,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 27–41

```
29 Инициализирует — : DiffData<T>(std::move(o)) , m_rows(R) , m_cols(C) , m_outerIndices(outerIndices) , m_innerIndices(innerIndices)
35 Вызывает CARBON_PRECONDITION(m_rows >= 0, "invalid row size")
36 Вызывает CARBON_PRECONDITION(m_cols >= 0, "invalid column size")
37 Вызывает CARBON_PRECONDITION(int(outerIndices.size()) == int(Rows()) + 1, "the number of outer indices needs to equal Rows + 1")
38 Вызывает CARBON_PRECONDITION(int(innerIndices.size()) == int(this->Size()), "the number of inner indices needs to match DiffData size")
```

<a id="sym-485986"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 43 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(int rows,int cols,DiffData<T> && o,const Eigen::VectorX<int> & outerIndices,const Eigen::VectorX<int> & innerIndices)
```

AST · строки 43–56

```
44 Инициализирует — : DiffData<T>(std::move(o)) , m_rows(rows) , m_cols(cols) , m_outerIndices(outerIndices) , m_innerIndices(innerIndices)
50 Вызывает CARBON_PRECONDITION(m_rows >= 0 && (m_rows == R || R < 0), "invalid row size")
51 Вызывает CARBON_PRECONDITION(m_cols >= 0 && (m_cols == C || C < 0), "invalid column size")
52 Вызывает CARBON_PRECONDITION(int(outerIndices.size()) == int(Rows()) + 1, "the number of outer indices needs to equal Rows + 1")
53 Вызывает CARBON_PRECONDITION(int(innerIndices.size()) == int(this->Size()), "the number of inner indices needs to match DiffData size")
```

<a id="sym-485987"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 62 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(DiffData<T> && o,const SparseMatrix<T> & mat,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 62–67

```
65 Инициализирует — : DiffDataSparseMatrix(std::move(o), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
67 Пустое тело функции.
```

<a id="sym-485988"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 73 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(DiffData<T> && o,const SparseMatrix<T> & mat,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 73–80

```
76 Инициализирует — : DiffDataSparseMatrix(int(mat.rows()), int(mat.cols()), std::move(o), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
80 Пустое тело функции.
```

<a id="sym-485989"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 83 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(const SparseMatrix<T> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 83–88

```
86 Инициализирует — : DiffDataSparseMatrix(DiffData<T>(mat.valuePtr(), int(mat.nonZeros()), jacobian), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
88 Пустое тело функции.
```

<a id="sym-485990"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 91 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(const SparseMatrix<T> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 91–98

```
94 Инициализирует — : DiffDataSparseMatrix(int(mat.rows()), int(mat.cols()), DiffData<T>(mat.valuePtr(),int(mat.nonZeros()), jacobian), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
98 Пустое тело функции.
```

<a id="sym-485991"></a>

## DiffDataSparseMatrix::Rows

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 101 · function

```
int DiffDataSparseMatrix::Rows() const
```

AST · строки 101–101

```
101 Возвращает m_rows
```

<a id="sym-485992"></a>

## DiffDataSparseMatrix::Cols

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 102 · function

```
int DiffDataSparseMatrix::Cols() const
```

AST · строки 102–102

```
102 Возвращает m_cols
```

<a id="sym-485993"></a>

## DiffDataSparseMatrix::OuterIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 104 · function

```
const Eigen::VectorX<int> & DiffDataSparseMatrix::OuterIndices() const
```

Границы Ctags · строки 104–104

```
104 Возвращает m_outerIndices
```

<a id="sym-485994"></a>

## DiffDataSparseMatrix::InnerIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 105 · function

```
const Eigen::VectorX<int> & DiffDataSparseMatrix::InnerIndices() const
```

Границы Ctags · строки 105–105

```
105 Возвращает m_innerIndices
```

<a id="sym-485995"></a>

## DiffDataSparseMatrix::Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 108 · function

```
Eigen::Map<const SparseMatrix<T>> DiffDataSparseMatrix::Matrix() const
```

AST · строки 108–111

```
110 Возвращает Eigen::Map<const SparseMatrix<T>>(Rows(), Cols(), this->Size(), m_outerIndices.data(), m_innerIndices.data(), this->Value().data())
```

<a id="sym-485996"></a>

## DiffDataSparseMatrix::MutableMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 117 · function

```
Eigen::Map<SparseMatrix<T>> DiffDataSparseMatrix::MutableMatrix()
```

AST · строки 117–120

```
119 Возвращает Eigen::Map<SparseMatrix<T>>(Rows(), Cols(), this->Size(), m_outerIndices.data(), m_innerIndices.data(), this->Value().data())
```

<a id="sym-485997"></a>

## DiffDataSparseMatrix::Multiply

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 123 · function

```
DiffData<T> DiffDataSparseMatrix::Multiply(const DiffData<T> & b) const
```

AST · строки 123–127

```
125 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
126 Возвращает multiplyFunction.SparseMatrixVectorMultiply(*this, b)
```

<a id="sym-485998"></a>

## DiffScalar::DiffScalar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 24 · function

```
DiffScalar::DiffScalar(const T value,const Eigen::SparseVector<T> & jacobian)
```

AST · строки 24–25

```
24 Инициализирует — : m_value(value), m_jacobian(jacobian)
25 Пустое тело функции.
```

<a id="sym-485999"></a>

## DiffScalar::DiffScalar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 27 · function

```
DiffScalar::DiffScalar(const T value)
```

AST · строки 27–27

```
27 Инициализирует — : m_value(value), m_jacobian()
27 Пустое тело функции.
```

<a id="sym-486000"></a>

## DiffScalar::Value

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/nls/include/nls/DiffScalar.h, строка 29 · function

```
const T DiffScalar::Value() const
```

AST · строки 29–29

```
29 Возвращает m_value
```

