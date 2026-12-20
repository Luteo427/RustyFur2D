# Записи 498001–499000

[По модулям](README.md) · [Предыдущий том](symbols-0498.md) · [Следующий том](symbols-0500.md)

<a id="sym-498001"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 5 · function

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

<a id="sym-498002"></a>

## CameraModelPinhole::~CameraModelPinhole

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 15 · prototype

```
CameraModelPinhole::~CameraModelPinhole()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498003"></a>

## CameraModelPinhole::GetIntrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 18 · function

```
const Eigen::Matrix<T,3,3,Eigen::DontAlign> & CameraModelPinhole::GetIntrinsics() const
```

Границы Ctags · строки 18–20

```
19 Возвращает m_intrinsics
```

<a id="sym-498004"></a>

## CameraModelPinhole::SetIntrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 23 · function

```
void CameraModelPinhole::SetIntrinsics(const Eigen::Matrix<T,3,3,Eigen::DontAlign> & intrinsics)
```

AST · строки 23–28

```
24 Если ((intrinsics(1, 0) != 0) || (intrinsics(2, 0) != 0) || (intrinsics(2, 1) != 0) || (intrinsics(2, 2) != 1))
25   Выбрасывает исключение — throw std::runtime_error("Invalid intrinsics - needs to be an upper triangular matrix with K(2,2) == 1");
27 Записывает в m_intrinsics значение intrinsics
```

<a id="sym-498005"></a>

## CameraModelPinhole::GetExtrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 31 · function

```
const Eigen::Matrix<T,3,4,Eigen::DontAlign> & CameraModelPinhole::GetExtrinsics() const
```

Границы Ctags · строки 31–33

```
32 Возвращает m_extrinsics
```

<a id="sym-498006"></a>

## CameraModelPinhole::SetExtrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 36 · function

```
void CameraModelPinhole::SetExtrinsics(const Eigen::Matrix<T,3,4,Eigen::DontAlign> & extrinsics)
```

AST · строки 36–43

```
37 Если (((extrinsics.topLeftCorner(3, 3) * extrinsics.topLeftCorner(3, 3).transpose()) - Eigen::Matrix3<T>::Identity()).norm() > T(1e-3))
40   Выбрасывает исключение — throw std::runtime_error("Invalid extrinsics - Rotation matrix is not orthogonal.");
42 Записывает в m_extrinsics значение extrinsics
```

<a id="sym-498007"></a>

## CameraModelPinhole::GetWidth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 46 · function

```
int CameraModelPinhole::GetWidth() const
```

AST · строки 46–48

```
47 Возвращает m_width
```

<a id="sym-498008"></a>

## CameraModelPinhole::SetWidth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 51 · function

```
void CameraModelPinhole::SetWidth(const int width)
```

Выполняет присваивание m_width из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–53

```
52 Записывает в m_width значение width
```

<a id="sym-498009"></a>

## CameraModelPinhole::GetHeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 56 · function

```
int CameraModelPinhole::GetHeight() const
```

AST · строки 56–58

```
57 Возвращает m_height
```

<a id="sym-498010"></a>

## CameraModelPinhole::SetHeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 61 · function

```
void CameraModelPinhole::SetHeight(const int height)
```

Выполняет присваивание m_height из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–63

```
62 Записывает в m_height значение height
```

<a id="sym-498011"></a>

## CameraModelPinhole::GetLabel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 66 · function

```
std::string CameraModelPinhole::GetLabel() const
```

AST · строки 66–68

```
67 Возвращает m_label
```

<a id="sym-498012"></a>

## CameraModelPinhole::SetLabel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 71 · function

```
void CameraModelPinhole::SetLabel(const std::string label)
```

Выполняет присваивание m_label из label. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–73

```
72 Записывает в m_label значение label
```

<a id="sym-498013"></a>

## CameraModelPinhole::GetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 76 · function

```
std::string CameraModelPinhole::GetModel() const
```

AST · строки 76–78

```
77 Возвращает m_model
```

<a id="sym-498014"></a>

## CameraModelPinhole::SetModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/data/CameraModelPinhole.cpp, строка 81 · function

```
void CameraModelPinhole::SetModel(const std::string model)
```

Выполняет присваивание m_model из model. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–83

```
82 Записывает в m_model значение model
```

<a id="sym-498015"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 6 · function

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

<a id="sym-498016"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 61 · function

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

<a id="sym-498017"></a>

## WriteOpenCvModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 109 · function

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

<a id="sym-498018"></a>

## WritePinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 154 · function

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

<a id="sym-498019"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 197 · function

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

<a id="sym-498020"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 259 · function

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

<a id="sym-498021"></a>

## WriteOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 316 · function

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

<a id="sym-498022"></a>

## WritePinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 341 · function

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

<a id="sym-498023"></a>

## ReadOpenCvModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 364 · prototype

```
std::vector ReadOpenCvModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498024"></a>

## ReadOpenCvModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 365 · prototype

```
std::vector ReadOpenCvModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498025"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 366 · prototype

```
std::vector ReadPinholeModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498026"></a>

## ReadPinholeModelJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 367 · prototype

```
std::vector ReadPinholeModelJson(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498027"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 369 · prototype

```
std::vector ReadOpenCvModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498028"></a>

## ReadOpenCvModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 370 · prototype

```
std::vector ReadOpenCvModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498029"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 371 · prototype

```
std::vector ReadPinholeModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498030"></a>

## ReadPinholeModelXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/CameraIO.cpp, строка 372 · prototype

```
std::vector ReadPinholeModelXml(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-498031"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–14

```
13 Возвращает (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\0')
```

<a id="sym-498032"></a>

## IsDigit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 17 · function

```
bool IsDigit(const char c)
```

AST · строки 17–19

```
18 Возвращает (c >= '0' && c <= '9')
```

<a id="sym-498033"></a>

## SkipWhitespace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 22 · function

```
void SkipWhitespace(const char * buf,size_t & pos,size_t end)
```

AST · строки 22–26

```
23 Цикл с условием — while (pos < end && IsWhitespace(buf[pos]))
24   Операция — pos++
```

<a id="sym-498034"></a>

## ParseAndExpectString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 30 · function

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

<a id="sym-498035"></a>

## IsEndOfNumber

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 46 · function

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

<a id="sym-498036"></a>

## ReadNumberJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 55 · function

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

<a id="sym-498037"></a>

## ReadStringJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 140 · function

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

<a id="sym-498038"></a>

## ReadJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 171 · prototype

```
JsonElement ReadJsonElement(const char * buf,size_t & pos,size_t end)
```

[Разбор связанной реализации](symbols-0499.md#sym-498041)

<a id="sym-498039"></a>

## ReadArrayJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 174 · function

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

<a id="sym-498040"></a>

## ReadObjectJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 203 · function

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

<a id="sym-498041"></a>

## ReadJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 248 · function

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

<a id="sym-498042"></a>

## ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 285 · function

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

<a id="sym-498043"></a>

## WriteTabs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 299 · function

```
void WriteTabs(std::ostream & s,int tabs)
```

AST · строки 299–303

```
300 Цикл — for (int i = 0; i < tabs; ++i)
301   Операция — s << '\t'
```

<a id="sym-498044"></a>

## WriteJsonElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 305 · function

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

<a id="sym-498045"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 388 · function

```
void WriteJson(std::ostream & stream,const JsonElement & jsonElement,int tabs)
```

Передаёт управление WriteJsonElement с аргументами stream, jsonElement, tabs. Сам вызов записан как отдельная инструкция.

AST · строки 388–390

```
389 Вызывает WriteJsonElement(stream, jsonElement, tabs)
```

<a id="sym-498046"></a>

## WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/JsonIO.cpp, строка 392 · function

```
std::string WriteJson(const JsonElement & jsonElement,int tabs)
```

AST · строки 392–396

```
393 Объявляет — std::ostringstream s;
394 Вызывает WriteJson(s, jsonElement, tabs)
395 Возвращает s.str()
```

<a id="sym-498047"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(CARBON_NPY_NAMESPACE)
```

Границы Ctags · строки 8–10

```
10 Возвращает "<i4"
```

<a id="sym-498048"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 11 · function

```
std::string NpyTypeName()
```

AST · строки 11–11

```
11 Возвращает "<f4"
```

<a id="sym-498049"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 12 · function

```
std::string NpyTypeName()
```

AST · строки 12–12

```
12 Возвращает "<f8"
```

<a id="sym-498050"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 13 · function

```
std::string NpyTypeName()
```

AST · строки 13–13

```
13 Возвращает "<u1"
```

<a id="sym-498051"></a>

## NpyTypeName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 14 · function

```
std::string NpyTypeName()
```

AST · строки 14–14

```
14 Возвращает "<u2"
```

<a id="sym-498052"></a>

## NPYHeader::DataTypeSize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 16 · function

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

<a id="sym-498053"></a>

## readStringInQuotes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 44 · function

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

<a id="sym-498054"></a>

## SaveNPYRaw

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 57 · function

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

<a id="sym-498055"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 82 · function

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

<a id="sym-498056"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 184 · function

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

<a id="sym-498057"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 210 · function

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

<a id="sym-498058"></a>

## LoadNPYRaw

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 223 · function

```
void LoadNPYRaw(std::istream & in,NPYHeader & header,std::vector<uint8_t> & data)
```

AST · строки 223–227

```
225 Вызывает LoadNPYRawHeader(in, header)
226 Вызывает LoadNPYRawData(in, header, data)
```

<a id="sym-498059"></a>

## LoadNPYRawHeader

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 229 · function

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

<a id="sym-498060"></a>

## LoadNPYRawData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/NpyFileFormat.cpp, строка 256 · function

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

<a id="sym-498061"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 24 · function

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

<a id="sym-498062"></a>

## FileExists

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 44 · function

```
bool FileExists(const std::string & filename)
```

AST · строки 44–47

```
46 Возвращает filename.length() < MAX_PATH_LENGTH && std::filesystem::exists(filename)
```

<a id="sym-498063"></a>

## ReadFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 49 · function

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

<a id="sym-498064"></a>

## WriteFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 68 · function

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

<a id="sym-498065"></a>

## ThrowReadFileErrorWithInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 81 · function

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

<a id="sym-498066"></a>

## GetUsername

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 104 · function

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

<a id="sym-498067"></a>

## WriteFileinfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 122 · function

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

<a id="sym-498068"></a>

## CreateAndAddElementXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 155 · function

```
void CreateAndAddElementXml(XMLElement & parent,const char * name,T value)
```

AST · строки 155–158

```
156 Объявляет — XMLElement& p = parent.AddChild(name);
157 Вызывает p.SetText(fmt::to_string(value))
```

<a id="sym-498069"></a>

## GetDoubleValueFromElementIfExists

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 160 · function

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

<a id="sym-498070"></a>

## ReadCameraMetadataJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 169 · function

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

<a id="sym-498071"></a>

## ReadSensorMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 180 · function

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

<a id="sym-498072"></a>

## WriteCameraMetadataJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 187 · function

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

<a id="sym-498073"></a>

## WriteSensorMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 199 · function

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

<a id="sym-498074"></a>

## WriteCameraMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 206 · function

```
void WriteCameraMetadataXml(XMLElement & xmlCamera,const std::string & label,int id)
```

AST · строки 206–210

```
207 Вызывает xmlCamera.AddAttribute("sensor_id", fmt::to_string(id))
208 Вызывает xmlCamera.AddAttribute("label", label)
209 Вызывает xmlCamera.AddAttribute("id", fmt::to_string(id))
```

<a id="sym-498075"></a>

## WriteIntrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 213 · function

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

<a id="sym-498076"></a>

## WriteIntrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 221 · function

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

<a id="sym-498077"></a>

## ReadIntrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 230 · function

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

<a id="sym-498078"></a>

## ReadIntrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 244 · function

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

<a id="sym-498079"></a>

## WriteExtrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 261 · function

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

<a id="sym-498080"></a>

## WriteExtrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 275 · function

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

<a id="sym-498081"></a>

## ReadExtrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 292 · function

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

<a id="sym-498082"></a>

## ReadGlobalTransformXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 304 · function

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

<a id="sym-498083"></a>

## ReadExtrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 342 · function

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

<a id="sym-498084"></a>

## WriteDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 370 · function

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

<a id="sym-498085"></a>

## WriteDistortionOpenCVXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 380 · function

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

<a id="sym-498086"></a>

## ReadDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 389 · function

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

<a id="sym-498087"></a>

## ReadDistortionOpenCVJson::__anon3092ac190102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 395 · function

```
ReadDistortionOpenCVJson::__anon3092ac190102(const JsonElement& j, const char* label)
```

Лямбда AST · строки 395–397

```
395 Захват лямбды — []
396 Возвращает j.Contains(label) ? j[label].Get<T>() : T(0)
```

<a id="sym-498088"></a>

## ReadDistortionOpenCvXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.cpp, строка 420 · function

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

<a id="sym-498089"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 14 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-498090"></a>

## ReadCameraMetadataJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 18 · prototype

```
void ReadCameraMetadataJson(const JsonElement & json,std::string & label,std::string & model,int & width,int & height)
```

[Разбор связанной реализации](symbols-0499.md#sym-498070)

<a id="sym-498091"></a>

## ReadSensorMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 19 · prototype

```
void ReadSensorMetadataXml(XMLElement * xmlSensor,int & width,int & height,int & id)
```

[Разбор связанной реализации](symbols-0499.md#sym-498071)

<a id="sym-498092"></a>

## WriteCameraMetadataJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 21 · prototype

```
void WriteCameraMetadataJson(JsonElement & json,int width,int height,const std::string & label,const std::string & model)
```

[Разбор связанной реализации](symbols-0499.md#sym-498072)

<a id="sym-498093"></a>

## WriteSensorMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 22 · prototype

```
void WriteSensorMetadataXml(XMLElement & xmlSensor,int width,int height,int id)
```

[Разбор связанной реализации](symbols-0499.md#sym-498073)

<a id="sym-498094"></a>

## WriteCameraMetadataXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 23 · prototype

```
void WriteCameraMetadataXml(XMLElement & xmlCamera,const std::string & label,int id)
```

[Разбор связанной реализации](symbols-0499.md#sym-498074)

<a id="sym-498095"></a>

## WriteIntrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 26 · prototype

```
void WriteIntrinsicsJson(JsonElement & json,const Eigen::Matrix3<T> & intrinsics)
```

[Разбор связанной реализации](symbols-0499.md#sym-498075)

<a id="sym-498096"></a>

## WriteIntrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 29 · prototype

```
void WriteIntrinsicsXml(XMLElement & xmlCalibration,const Eigen::Matrix3<T> & intrinsics,int width,int height)
```

[Разбор связанной реализации](symbols-0499.md#sym-498076)

<a id="sym-498097"></a>

## ReadIntrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 32 · prototype

```
void ReadIntrinsicsJson(const JsonElement & json,Eigen::Matrix3<T> & intrinsics)
```

[Разбор связанной реализации](symbols-0499.md#sym-498077)

<a id="sym-498098"></a>

## ReadIntrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 35 · prototype

```
void ReadIntrinsicsXml(XMLElement * xmlCalibration,Eigen::Matrix3<T> & intrinsics,int width,int height)
```

[Разбор связанной реализации](symbols-0499.md#sym-498078)

<a id="sym-498099"></a>

## WriteExtrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 38 · prototype

```
JsonElement WriteExtrinsicsJson(const Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0499.md#sym-498079)

<a id="sym-498100"></a>

## WriteExtrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 41 · prototype

```
void WriteExtrinsicsXml(XMLElement & xmlCamera,const Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0499.md#sym-498080)

<a id="sym-498101"></a>

## ReadExtrinsicsJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 44 · prototype

```
void ReadExtrinsicsJson(const JsonElement & json,Eigen::Matrix<T,3,4> & transform)
```

[Разбор связанной реализации](symbols-0499.md#sym-498081)

<a id="sym-498102"></a>

## ReadGlobalTransformXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 47 · prototype

```
void ReadGlobalTransformXml(XMLElement * xmlChunk,Eigen::Matrix4d & transform,T & scale)
```

[Разбор связанной реализации](symbols-0499.md#sym-498082)

<a id="sym-498103"></a>

## ReadExtrinsicsXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 50 · prototype

```
void ReadExtrinsicsXml(XMLElement * xmlCamera,const Eigen::Matrix4d & globalTransform,Eigen::Matrix<T,3,4> & cameraExtrinsics,T scale)
```

[Разбор связанной реализации](symbols-0499.md#sym-498083)

<a id="sym-498104"></a>

## WriteDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 56 · prototype

```
void WriteDistortionOpenCVJson(JsonElement & json,const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0499.md#sym-498084)

<a id="sym-498105"></a>

## WriteDistortionOpenCVXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 59 · prototype

```
void WriteDistortionOpenCVXml(XMLElement & json,const Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0499.md#sym-498085)

<a id="sym-498106"></a>

## ReadDistortionOpenCVJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 62 · prototype

```
void ReadDistortionOpenCVJson(const JsonElement & json,Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0499.md#sym-498086)

<a id="sym-498107"></a>

## ReadDistortionOpenCvXml

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/Utils.h, строка 65 · prototype

```
void ReadDistortionOpenCvXml(XMLElement * xmlCalibration,Eigen::Vector<T,5> & distortion)
```

[Разбор связанной реализации](symbols-0499.md#sym-498088)

<a id="sym-498108"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-498109"></a>

## WriteElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 11 · function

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

<a id="sym-498110"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 44 · function

```
void WriteXML(std::ostream & out,const XMLElement & element)
```

AST · строки 44–49

```
47 Операция — out << "<?xml version=\"1.0\" encoding=\"UTF-8\"?>" << std::endl
48 Вызывает WriteElement(out, element, "")
```

<a id="sym-498111"></a>

## WriteXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 51 · function

```
std::string WriteXML(const XMLElement & element)
```

AST · строки 51–56

```
53 Объявляет — std::stringstream out;
54 Вызывает WriteXML(out, element)
55 Возвращает out.str()
```

<a id="sym-498112"></a>

## IsWhitespace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 59 · function

```
bool IsWhitespace(const char c)
```

AST · строки 59–62

```
61 Возвращает (c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r')
```

<a id="sym-498113"></a>

## SkipWhitespace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 65 · function

```
void SkipWhitespace(const char * buf,size_t & pos,size_t end)
```

AST · строки 65–70

```
67 Цикл с условием — while (pos < end && IsWhitespace(buf[pos]))
68   Операция — pos++
```

<a id="sym-498114"></a>

## ExpectToken

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 73 · function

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

<a id="sym-498115"></a>

## ParseName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 85 · function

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

<a id="sym-498116"></a>

## ReadXMLElement

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 99 · function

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

<a id="sym-498117"></a>

## ReadXML

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/io/XmlIO.cpp, строка 163 · function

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

<a id="sym-498118"></a>

## __anon1e9b8a460111::__anon1e9b8a460202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Base64.cpp, строка 20 · function

```
__anon1e9b8a460111::__anon1e9b8a460202()
```

Лямбда AST · строки 20–27

```
19 Захват лямбды — []
21 Объявляет — std::map<char, unsigned char> out;
22 Цикл — for (unsigned i = 0; i < 64; i++)
24   Записывает в out[base64Chars[i]] значение (unsigned char)i
26 Возвращает out
```

<a id="sym-498119"></a>

## Base64Encode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Base64.cpp, строка 31 · function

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

<a id="sym-498120"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Base64.cpp, строка 72 · function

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

<a id="sym-498121"></a>

## Base64Decode

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Base64.cpp, строка 135 · function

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

<a id="sym-498122"></a>

## IsBase64Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Base64.cpp, строка 145 · function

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

<a id="sym-498123"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/Env.cpp, строка 8 · function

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

<a id="sym-498124"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/FlattenJson.cpp, строка 10 · function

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

<a id="sym-498125"></a>

## CARBON_NAMESPACE_BEGIN::__anon70c20a690102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/FlattenJson.cpp, строка 15 · function

```
CARBON_NAMESPACE_BEGIN::__anon70c20a690102(const std::string& filename)
```

Лямбда AST · строки 15–24

```
14 Захват лямбды — [&]
16 Если (std::filesystem::path(filename).is_relative())
18   Возвращает baseDir + "/" + filename
20 Иначе
22   Возвращает filename
```

<a id="sym-498126"></a>

## FlattenJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/FlattenJson.cpp, строка 88 · function

```
JsonElement FlattenJson(const std::string & fileName)
```

AST · строки 88–93

```
90 Объявляет — const std::string baseDir = std::filesystem::absolute(std::filesystem::path(fileName)).parent_path().string();
91 Объявляет — JsonElement json = ReadJson(ReadFile(fileName));
92 Возвращает FlattenJson(json, baseDir)
```

<a id="sym-498127"></a>

## CLIProgressReporter::CLIProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 30 · function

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

<a id="sym-498128"></a>

## CLIProgressReporter::~CLIProgressReporter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 39 · prototype

```
CLIProgressReporter::~CLIProgressReporter()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498129"></a>

## CLIProgressReporter::StartProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 41 · function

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

<a id="sym-498130"></a>

## CLIProgressReporter::EndProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 52 · function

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

<a id="sym-498131"></a>

## CLIProgressReporter::Silence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 62 · function

```
void CLIProgressReporter::Silence()
```

Выполняет присваивание m_pimpl->isSilent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в m_pimpl->isSilent значение true
```

<a id="sym-498132"></a>

## CLIProgressReporter::Unsilence

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 66 · function

```
void CLIProgressReporter::Unsilence()
```

Выполняет присваивание m_pimpl->isSilent из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–68

```
67 Записывает в m_pimpl->isSilent значение false
```

<a id="sym-498133"></a>

## CLIProgressReporter::SetStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 70 · function

```
void CLIProgressReporter::SetStream(std::ostream * stream)
```

AST · строки 70–74

```
71 Вызывает CARBON_PRECONDITION(stream, "Given stream must not be nullptr.")
72 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
73 Записывает в m_pimpl->stream значение stream
```

<a id="sym-498134"></a>

## CLIProgressReporter::PrintProgressEnd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 76 · function

```
void CLIProgressReporter::PrintProgressEnd()
```

AST · строки 76–80

```
77 Если (!m_pimpl->isSilent)
78   Операция — *(m_pimpl->stream) << ", done in " << m_pimpl->stopwatch.LastTime().count() << " seconds." << std::endl
```

<a id="sym-498135"></a>

## ClockFromSeconds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 82 · function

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

<a id="sym-498136"></a>

## CLIProgressReporter::PrintProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 109 · function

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

<a id="sym-498137"></a>

## CLIProgressReporter::SetProgress

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/ProgressReporter.cpp, строка 147 · function

```
void CLIProgressReporter::SetProgress(float progress)
```

AST · строки 147–152

```
149 Объявляет — std::lock_guard<std::mutex> lock(m_pimpl->mutex);
150 Записывает в m_pimpl->progress значение std::clamp(progress, 0.f, 1.0f)
151 Вызывает this->PrintProgress()
```

<a id="sym-498138"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 5 · function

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

<a id="sym-498139"></a>

## TaskThreadPoolStd::TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 21 · function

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

<a id="sym-498140"></a>

## TaskThreadPoolStd::TaskThreadPoolStd::__anonfc0c10f10102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 28 · function

```
TaskThreadPoolStd::TaskThreadPoolStd::__anonfc0c10f10102(int threadNum)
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

<a id="sym-498141"></a>

## TaskThreadPoolStd::~TaskThreadPoolStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 43 · function

```
TaskThreadPoolStd::~TaskThreadPoolStd()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Stop()
```

<a id="sym-498142"></a>

## TaskThreadPoolStd::MaxNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 48 · function

```
size_t TaskThreadPoolStd::MaxNumThreads()
```

Возвращает результат std::thread::hardware_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает std::thread::hardware_concurrency()
```

<a id="sym-498143"></a>

## TaskThreadPoolStd::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 53 · function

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

<a id="sym-498144"></a>

## TaskThreadPoolStd::SetNumThreads::__anonfc0c10f10202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 62 · function

```
TaskThreadPoolStd::SetNumThreads::__anonfc0c10f10202(int threadNum)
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

<a id="sym-498145"></a>

## TaskThreadPoolStd::Stop

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 77 · function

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

<a id="sym-498146"></a>

## TaskThreadPoolStd::RunWorkerThread

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 100 · function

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

<a id="sym-498147"></a>

## TaskThreadPoolStd::RunTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 126 · function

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

<a id="sym-498148"></a>

## TaskThreadPoolStd::AddTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 141 · function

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

<a id="sym-498149"></a>

## TaskThreadPoolStd::ParallelFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 161 · function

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

<a id="sym-498150"></a>

## TaskThreadPoolStd::ParallelFor::__anonfc0c10f10302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 167 · function

```
TaskThreadPoolStd::ParallelFor::__anonfc0c10f10302(int start, int end)
```

Лямбда AST · строки 167–172

```
167 Захват лямбды — [&processFunction]
168 Цикл — for (int i = start; i < end; ++i)
170   Вызывает processFunction(i)
```

<a id="sym-498151"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 183 · function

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

<a id="sym-498152"></a>

## TaskThreadPoolStd::AddTaskRangeAndWait::__anonfc0c10f10402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 209 · function

```
TaskThreadPoolStd::AddTaskRangeAndWait::__anonfc0c10f10402(const std::function<void(int, int)>& processFunction, int start, int size)
```

Лямбда AST · строки 209–211

```
209 Захват лямбды — []
210 Вызывает processFunction(start, start + size)
```

<a id="sym-498153"></a>

## TaskFutureStd::Valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 241 · function

```
bool TaskFutureStd::Valid() const
```

Возвращает результат m_future.valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает m_future.valid()
```

<a id="sym-498154"></a>

## TaskFutureStd::Ready

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 246 · function

```
bool TaskFutureStd::Ready() const
```

AST · строки 246–249

```
248 Возвращает (m_future.wait_for(std::chrono::seconds(0)) == std::future_status::ready)
```

<a id="sym-498155"></a>

## TaskFutureStd::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 251 · function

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

<a id="sym-498156"></a>

## TaskFuturesStd::~TaskFuturesStd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 263 · function

```
TaskFuturesStd::~TaskFuturesStd()
```

Передаёт управление Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает Wait()
```

<a id="sym-498157"></a>

## TaskFuturesStd::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 268 · function

```
void TaskFuturesStd::Add(TaskFutureStd && future)
```

AST · строки 268–268

```
268 Вызывает m_futures.emplace_back(std::move(future))
```

<a id="sym-498158"></a>

## TaskFuturesStd::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolStd.cpp, строка 270 · function

```
void TaskFuturesStd::Wait()
```

AST · строки 270–277

```
272 Цикл — for (size_t i = 0; i < m_futures.size(); ++i)
274   Вызывает m_futures[i].Wait()
276 Вызывает m_futures.clear()
```

<a id="sym-498159"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–17

```
16 Возвращает std::make_shared<TaskThreadPoolUE>(numThreads)
```

<a id="sym-498160"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 19 · function

```
TaskThreadPoolUE::TaskThreadPoolUE()
```

AST · строки 19–22

```
21 Записывает в m_numThreads значение FTaskGraphInterface::Get().GetNumBackgroundThreads()
```

<a id="sym-498161"></a>

## TaskThreadPoolUE::TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 24 · function

```
TaskThreadPoolUE::TaskThreadPoolUE(int numThreads)
```

AST · строки 24–27

```
26 Записывает в m_numThreads значение std::min<int>((numThreads > 0 ? numThreads : MaxNumThreads()), MaxNumThreads())
```

<a id="sym-498162"></a>

## TaskThreadPoolUE::~TaskThreadPoolUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 29 · function

```
TaskThreadPoolUE::~TaskThreadPoolUE()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Stop()
```

<a id="sym-498163"></a>

## TaskThreadPoolUE::Stop

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 34 · function

```
void TaskThreadPoolUE::Stop()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-498164"></a>

## TaskThreadPoolUE::MaxNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 36 · function

```
size_t TaskThreadPoolUE::MaxNumThreads()
```

AST · строки 36–39

```
38 Возвращает FTaskGraphInterface::Get().GetNumBackgroundThreads()
```

<a id="sym-498165"></a>

## TaskThreadPoolUE::NumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 41 · function

```
size_t TaskThreadPoolUE::NumThreads() const
```

AST · строки 41–44

```
43 Возвращает m_numThreads
```

<a id="sym-498166"></a>

## TaskThreadPoolUE::SetNumThreads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 46 · function

```
void TaskThreadPoolUE::SetNumThreads(int numThreads)
```

AST · строки 46–49

```
48 Записывает в m_numThreads значение std::clamp<int>(numThreads, 1, (int)MaxNumThreads())
```

<a id="sym-498167"></a>

## TaskThreadPoolUE::RunTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 51 · function

```
void TaskThreadPoolUE::RunTask()
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-498168"></a>

## TaskThreadPoolUE::AddTask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 56 · function

```
TaskFutureUE TaskThreadPoolUE::AddTask(std::function<void ()> && Function)
```

AST · строки 56–60

```
58 Объявляет — FGraphEventRef task = FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Function), TStatId(), nullptr, ENamedThreads::AnyBackgroundThreadNormalTask);
59 Возвращает task
```

<a id="sym-498169"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 62 · function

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

<a id="sym-498170"></a>

## TaskThreadPoolUE::AddTaskRangeAndWait::__anone9d69ca00102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 92 · function

```
TaskThreadPoolUE::AddTaskRangeAndWait::__anone9d69ca00102()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this, &processFunction, taskIndex, numTasksForThisThread]
93 Вызывает processFunction(taskIndex, taskIndex + numTasksForThisThread)
```

<a id="sym-498171"></a>

## TaskThreadPoolUE::ParallelFor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 102 · function

```
void TaskThreadPoolUE::ParallelFor(int number,std::function<void (int32)> && Body)
```

AST · строки 102–104

```
103 Вызывает ::ParallelFor(static_cast<int32>(number), MoveTemp(Body), EParallelForFlags::None)
```

<a id="sym-498172"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 111 · function

```
TaskFutureUE::TaskFutureUE()
```

AST · строки 111–112

```
111 Инициализирует — : m_data(std::make_unique<Data>())
112 Пустое тело функции.
```

<a id="sym-498173"></a>

## TaskFutureUE::~TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 114 · function

```
TaskFutureUE::~TaskFutureUE()
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-498174"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 117 · function

```
TaskFutureUE::TaskFutureUE(FGraphEventRef Task)
```

AST · строки 117–120

```
117 Инициализирует — : m_data(std::make_unique<Data>())
119 Записывает в m_data->m_task значение Task
```

<a id="sym-498175"></a>

## TaskFutureUE::TaskFutureUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 122 · function

```
TaskFutureUE::TaskFutureUE(TaskFutureUE && other)
```

AST · строки 122–125

```
124 Записывает в m_data значение std::move(other.m_data)
```

<a id="sym-498176"></a>

## TaskFutureUE::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 127 · function

```
TaskFutureUE & TaskFutureUE::operator =(TaskFutureUE && other)
```

Границы Ctags · строки 127–132

```
129 Записывает в m_data значение std::move(other.m_data)
131 Возвращает *this
```

<a id="sym-498177"></a>

## TaskFutureUE::Valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 134 · function

```
bool TaskFutureUE::Valid() const
```

Возвращает результат m_data->m_task.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает m_data->m_task.IsValid()
```

<a id="sym-498178"></a>

## TaskFutureUE::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 139 · function

```
void TaskFutureUE::Wait()
```

AST · строки 139–140

```
139 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete({ m_data->m_task }, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-498179"></a>

## TaskFuturesUE::~TaskFuturesUE

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 142 · function

```
TaskFuturesUE::~TaskFuturesUE()
```

Передаёт управление Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает Wait()
```

<a id="sym-498180"></a>

## TaskFuturesUE::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 147 · function

```
void TaskFuturesUE::Add(TaskFutureUE && future)
```

AST · строки 147–147

```
147 Вызывает m_futures.emplace_back(std::move(future))
```

<a id="sym-498181"></a>

## TaskFuturesUE::Wait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUE.cpp, строка 149 · function

```
void TaskFuturesUE::Wait()
```

AST · строки 149–156

```
151 Цикл — for (size_t i = 0; i < m_futures.size(); ++i)
153   Вызывает m_futures[i].Wait()
155 Вызывает m_futures.clear()
```

<a id="sym-498182"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUtils.cpp, строка 22 · function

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

<a id="sym-498183"></a>

## TaskThreadPoolUtils::RunTaskRangeAndWait

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/carbon/src/utils/TaskThreadPoolUtils.cpp, строка 51 · function

```
void TaskThreadPoolUtils::RunTaskRangeAndWait(int range,const std::function<void (int,int)> & processFunction,int numThreadsToUseHint,bool createThreadPoolIfNotAvailable)
```

AST · строки 51–59

```
56 Объявляет — auto threadPool = TaskThreadPool::GlobalInstance(createThreadPoolIfNotAvailable);
58 Вызывает RunTaskRangeAndWait(threadPool, range, processFunction, numThreadsToUseHint)
```

<a id="sym-498184"></a>

## BrowLandmarksGenerator::BrowLandmarksGenerator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 16 · prototype

```
BrowLandmarksGenerator::BrowLandmarksGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-498185"></a>

## BrowLandmarksGenerator::~BrowLandmarksGenerator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 17 · prototype

```
BrowLandmarksGenerator::~BrowLandmarksGenerator()
```

[Разбор связанной реализации](symbols-0499.md#sym-498409)

<a id="sym-498186"></a>

## BrowLandmarksGenerator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 19 · prototype

```
void BrowLandmarksGenerator::Init(const TemplateDescription & templateDesc)
```

[Разбор связанной реализации](symbols-0499.md#sym-498410)

<a id="sym-498187"></a>

## BrowLandmarksGenerator::SetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 21 · prototype

```
void BrowLandmarksGenerator::SetLandmarks(const std::pair<LandmarkInstance<T,2>,Camera<T>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498411)

<a id="sym-498188"></a>

## BrowLandmarksGenerator::Generate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 23 · prototype

```
MeshLandmarks<T> BrowLandmarksGenerator::Generate(const Eigen::Matrix<T,3,-1> & vertices,const Affine<T,3,3> & mesh2scanTransform,const T mesh2scanScale,float & fractionLandmarksInBrowRegion,bool concatenate=false)
```

[Разбор связанной реализации](symbols-0499.md#sym-498413)

<a id="sym-498189"></a>

## BrowLandmarksGenerator::CheckLandmarkInBrowsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/BrowLandmarksGenerator.h, строка 35 · prototype

```
bool BrowLandmarksGenerator::CheckLandmarkInBrowsMask(const Eigen::Matrix<T,3,-1> & vertices,const Camera<T> & camera,const Affine<T,3,3> & mesh2scanTransform,const T mesh2ScanScale,const Mesh<T> & browMesh,const Eigen::Matrix<T,2,-1> & curvePts,int ptIndex,BarycentricCoordinates<T> & landmarkBarycentricCoordinates)
```

[Разбор связанной реализации](symbols-0499.md#sym-498412)

<a id="sym-498190"></a>

## EyeFittingHelper::UpdateScanMaskBasedOnLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/EyeFittingHelper.h, строка 16 · prototype

```
bool EyeFittingHelper::UpdateScanMaskBasedOnLandmarks(const Eigen::Matrix2X<T> & lowerLid,const Eigen::Matrix2X<T> & upperLid,const Eigen::Matrix2X<T> & iris,const Camera<T> & camera,const std::shared_ptr<const Mesh<T>> & scanMesh,Eigen::VectorX<T> & mask)
```

[Разбор связанной реализации](symbols-0499.md#sym-498417)

<a id="sym-498191"></a>

## EyeFittingHelper::CalculateIrisInliers

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/EyeFittingHelper.h, строка 23 · prototype

```
const std::vector<int> EyeFittingHelper::CalculateIrisInliers(const Eigen::Matrix2X<T> & lowerLid,const Eigen::Matrix2X<T> & upperLid,const Eigen::Matrix2X<T> & iris,const Camera<T> & camera)
```

[Разбор связанной реализации](symbols-0499.md#sym-498416)

<a id="sym-498192"></a>

## FaceFitting::FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 49 · prototype

```
FaceFitting::FaceFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498422)

<a id="sym-498193"></a>

## FaceFitting::~FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 50 · prototype

```
FaceFitting::~FaceFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498423)

<a id="sym-498194"></a>

## FaceFitting::FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 51 · prototype

```
FaceFitting::FaceFitting(FaceFitting && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498424)

<a id="sym-498195"></a>

## FaceFitting::FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 52 · prototype

```
FaceFitting::FaceFitting(const FaceFitting & o)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498196"></a>

## FaceFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 53 · prototype

```
FaceFitting & FaceFitting::operator =(FaceFitting && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498197"></a>

## FaceFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 54 · prototype

```
FaceFitting & FaceFitting::operator =(const FaceFitting & o)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498198"></a>

## FaceFitting::RigidRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 57 · function

```
const Configuration & FaceFitting::RigidRegistrationConfiguration() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_rigidFittingConfig
```

<a id="sym-498199"></a>

## FaceFitting::RigidRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 58 · function

```
Configuration & FaceFitting::RigidRegistrationConfiguration()
```

Границы Ctags · строки 58–58

```
58 Возвращает m_rigidFittingConfig
```

<a id="sym-498200"></a>

## FaceFitting::ModelRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 61 · function

```
const Configuration & FaceFitting::ModelRegistrationConfiguration() const
```

Границы Ctags · строки 61–61

```
61 Возвращает m_modelFittingConfig
```

<a id="sym-498201"></a>

## FaceFitting::ModelRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 62 · function

```
Configuration & FaceFitting::ModelRegistrationConfiguration()
```

Границы Ctags · строки 62–62

```
62 Возвращает m_modelFittingConfig
```

<a id="sym-498202"></a>

## FaceFitting::FineRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 65 · function

```
const Configuration & FaceFitting::FineRegistrationConfiguration() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_fineFittingConfig
```

<a id="sym-498203"></a>

## FaceFitting::FineRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 66 · function

```
Configuration & FaceFitting::FineRegistrationConfiguration()
```

Границы Ctags · строки 66–66

```
66 Возвращает m_fineFittingConfig
```

<a id="sym-498204"></a>

## FaceFitting::SetGlobalUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 68 · prototype

```
void FaceFitting::SetGlobalUserDefinedLandmarkAndCurveWeights(const std::map<std::string,T> & userDefinedLandmarkAndCurveWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498439)

<a id="sym-498205"></a>

## FaceFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 70 · prototype

```
void FaceFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights(const std::vector<std::map<std::string,T>> & perInstanceUserDefinedLandmarkAndCurveWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498440)

<a id="sym-498206"></a>

## FaceFitting::SetupEyeballConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 73 · prototype

```
void FaceFitting::SetupEyeballConstraint(const Eigen::Matrix<T,3,-1> & leftEyeballVertices,const Eigen::Matrix<T,3,-1> & rightEyeballVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498462)

Комментарий исходника

```
! Setup rest pose for eyeball constraint with current deformed mesh
```

<a id="sym-498207"></a>

## FaceFitting::SetFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 76 · prototype

```
void FaceFitting::SetFixedCorrespondenceData(const std::vector<std::shared_ptr<const fitting_tools::CorrespondenceData<T>>> & correspondenceData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498459)

Комментарий исходника

```
! Set fixed correspondence data which will disable ICP when fitting.
```

<a id="sym-498208"></a>

## FaceFitting::ClearFixedCorrespondeceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 79 · prototype

```
void FaceFitting::ClearFixedCorrespondeceData()
```

[Разбор связанной реализации](symbols-0499.md#sym-498460)

Комментарий исходника

```
! Clear fixed correspondence data to enable ICP.
```

<a id="sym-498209"></a>

## FaceFitting::HasFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 82 · prototype

```
bool FaceFitting::HasFixedCorrespondenceData() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498461)

Комментарий исходника

```
! Check if the object has fixed correspondence data.
```

<a id="sym-498210"></a>

## FaceFitting::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 85 · prototype

```
void FaceFitting::SetTopology(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498432)

Комментарий исходника

```
! Set the source mesh.
```

<a id="sym-498211"></a>

## FaceFitting::SetSourceMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 88 · prototype

```
void FaceFitting::SetSourceMesh(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498433)

Комментарий исходника

```
! Set the source mesh.
```

<a id="sym-498212"></a>

## FaceFitting::SetEyeballMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 91 · prototype

```
void FaceFitting::SetEyeballMesh(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498458)

Комментарий исходника

```
! Set the source mesh.
```

<a id="sym-498213"></a>

## FaceFitting::SetSourceAndDeformedMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 93 · prototype

```
void FaceFitting::SetSourceAndDeformedMesh(const Mesh<T> & baseMesh,const Mesh<T> & deformedMesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498434)

<a id="sym-498214"></a>

## FaceFitting::SetEyeConstraintVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 96 · prototype

```
void FaceFitting::SetEyeConstraintVertexWeights(const VertexWeights<T> & vertexWeightsLeftEye,const VertexWeights<T> & vertexWeightsRightEye)
```

[Разбор связанной реализации](symbols-0499.md#sym-498441)

Комментарий исходника

```
! Sets the eyeball constraint vertex weights
```

<a id="sym-498215"></a>

## FaceFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 99 · prototype

```
void FaceFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

[Разбор связанной реализации](symbols-0499.md#sym-498442)

Комментарий исходника

```
! Sets the lip closure constraint masks
```

<a id="sym-498216"></a>

## FaceFitting::SetSelfCollisionVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 102 · prototype

```
void FaceFitting::SetSelfCollisionVertices(const std::vector<std::pair<std::vector<int>,std::vector<int>>> & selfCollisionMasks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498443)

Комментарий исходника

```
! Sets the collision constraint masks
```

<a id="sym-498217"></a>

## FaceFitting::SetStaticCollisionMasks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 105 · prototype

```
void FaceFitting::SetStaticCollisionMasks(const std::vector<std::tuple<std::vector<int>,Mesh<T>,std::vector<int>>> & staticCollisions)
```

[Разбор связанной реализации](symbols-0499.md#sym-498444)

Комментарий исходника

```
! Sets the static collision constraints
```

<a id="sym-498218"></a>

## FaceFitting::SetStaticCollisionVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 107 · prototype

```
void FaceFitting::SetStaticCollisionVertices(const std::vector<Eigen::Matrix<T,3,-1>> & staticVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498445)

<a id="sym-498219"></a>

## FaceFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 110 · prototype

```
void FaceFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498446)

Комментарий исходника

```
! Sets the mesh landmarks that are use for registration
```

<a id="sym-498220"></a>

## FaceFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 113 · prototype

```
void FaceFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498447)

Комментарий исходника

```
! Set the target meshes from multiple frames
```

<a id="sym-498221"></a>

## FaceFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 115 · prototype

```
void FaceFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

[Разбор связанной реализации](symbols-0499.md#sym-498448)

<a id="sym-498222"></a>

## FaceFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 118 · prototype

```
void FaceFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498449)

Комментарий исходника

```
! Set the target 2D landmarks
```

<a id="sym-498223"></a>

## FaceFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 121 · prototype

```
void FaceFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498450)

Комментарий исходника

```
! Set the target 3D landmarks
```

<a id="sym-498224"></a>

## FaceFitting::SetModelFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 124 · prototype

```
void FaceFitting::SetModelFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498435)

Комментарий исходника

```
! Set model flow constraints
```

<a id="sym-498225"></a>

## FaceFitting::HasModelFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 125 · prototype

```
bool FaceFitting::HasModelFlowConstraints() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498436)

<a id="sym-498226"></a>

## FaceFitting::SetUVFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 128 · prototype

```
void FaceFitting::SetUVFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498437)

Комментарий исходника

```
! Set uv flow constraints
```

<a id="sym-498227"></a>

## FaceFitting::HasUVFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 129 · prototype

```
bool FaceFitting::HasUVFlowConstraints() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498438)

<a id="sym-498228"></a>

## FaceFitting::SetFixedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 132 · prototype

```
void FaceFitting::SetFixedVertices(const std::vector<int> & fixedVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498429)

Комментарий исходника

```
! Set the fixed vertices
```

<a id="sym-498229"></a>

## FaceFitting::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 135 · prototype

```
void FaceFitting::LoadModel(const std::string & identityModelFileOrData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498431)

Комментарий исходника

```
! @see PatchBlendModel::LoadModel() load model from filename or data as Json string
```

<a id="sym-498230"></a>

## FaceFitting::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 138 · prototype

```
void FaceFitting::LoadModelBinary(const std::string & patchModelBinaryFilepath)
```

[Разбор связанной реализации](symbols-0499.md#sym-498430)

Комментарий исходника

```
! @see PatchBlendModel::LoadModelBinary() load model from filename
```

<a id="sym-498231"></a>

## FaceFitting::SetCurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 141 · prototype

```
void FaceFitting::SetCurrentDeformedVertices(const Eigen::Matrix<T,3,-1> & deformedVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498453)

Комментарий исходника

```
! Set the current deformed vertices
```

<a id="sym-498232"></a>

## FaceFitting::SetCurrentModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 144 · prototype

```
void FaceFitting::SetCurrentModelParameters(const Eigen::VectorXf & modelParameters)
```

[Разбор связанной реализации](symbols-0499.md#sym-498454)

Комментарий исходника

```
! Set the current model state
```

<a id="sym-498233"></a>

## FaceFitting::CurrentModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 146 · prototype

```
const Eigen::VectorX<T> & FaceFitting::CurrentModelParameters() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498455)

<a id="sym-498234"></a>

## FaceFitting::CurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 149 · prototype

```
const Eigen::Matrix<T,3,-1> & FaceFitting::CurrentDeformedVertices() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498456)

Комментарий исходника

```
! @return the current deformed vertices
```

<a id="sym-498235"></a>

## FaceFitting::CurrentMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 152 · prototype

```
const std::map<std::string,Eigen::Vector3<T>> FaceFitting::CurrentMeshLandmarks() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498451)

Комментарий исходника

```
! @return the current mesh landmarks world position
```

<a id="sym-498236"></a>

## FaceFitting::CurrentMeshCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 155 · prototype

```
const std::map<std::string,std::vector<Eigen::Vector3<T>>> FaceFitting::CurrentMeshCurves() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498452)

Комментарий исходника

```
! @return the current mesh curve points world position
```

<a id="sym-498237"></a>

## FaceFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 162 · prototype

```
Affine<T,3,3> FaceFitting::RegisterRigid(const Affine<T,3,3> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10,int scanFrame=0)
```

[Разбор связанной реализации](symbols-0499.md#sym-498463)

Комментарий исходника

```
Run rigid registration.
@param sourceAffine                    The (current) affine transformation of the source mesh to the target mesh.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498238"></a>

## FaceFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 164 · prototype

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterRigid(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498465)

<a id="sym-498239"></a>

## FaceFitting::ResetNonrigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 168 · prototype

```
void FaceFitting::ResetNonrigid()
```

[Разбор связанной реализации](symbols-0499.md#sym-498466)

Комментарий исходника

```
! Resets the identity model parameters as well as the per vertex offsets
```

<a id="sym-498240"></a>

## FaceFitting::RegisterNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 175 · prototype

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterNonRigid(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498470)

Комментарий исходника

```
Nonrigid registration using the identity model (discard the per-vertex offsets)
@param sourceAffine                    The (current) affine transformation of the source mesh to the target mesh.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498241"></a>

## FaceFitting::ResetFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 181 · prototype

```
void FaceFitting::ResetFine()
```

[Разбор связанной реализации](symbols-0499.md#sym-498473)

Комментарий исходника

```
! Resets the fine registration (per vertex offsets)
```

<a id="sym-498242"></a>

## FaceFitting::RegisterFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 188 · prototype

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterFine(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498474)

Комментарий исходника

```
Nonrigid registration with per-vertex displacement
@param source2target                   The (current) affine transformation of the source mesh to the target mesh.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498243"></a>

## FaceFitting::CurrentDebugConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 192 · prototype

```
std::shared_ptr<const FaceFittingConstraintsDebugInfo<T>> FaceFitting::CurrentDebugConstraints(const Affine<T,3,3> & source2target,int frame)
```

[Разбор связанной реализации](symbols-0499.md#sym-498476)

Комментарий исходника

```
! @return debug information to visualize the data constraints such as ICP and landmarks
```

<a id="sym-498244"></a>

## FaceFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 195 · prototype

```
void FaceFitting::InitIcpConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498426)

<a id="sym-498245"></a>

## FaceFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 196 · prototype

```
void FaceFitting::Init2DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498427)

<a id="sym-498246"></a>

## FaceFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 197 · prototype

```
void FaceFitting::Init3DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498428)

<a id="sym-498247"></a>

## FaceFitting::LoadInitialCorrespondencesVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 200 · prototype

```
void FaceFitting::LoadInitialCorrespondencesVertices(const Eigen::Matrix<T,3,-1> & sourceVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498457)

Комментарий исходника

```
! Loads the vertices that are used for the initial correspondences search. It does *not* update the deformation model.
```

<a id="sym-498248"></a>

## FaceFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 202 · prototype

```
void FaceFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498477)

<a id="sym-498249"></a>

## FaceFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 203 · prototype

```
void FaceFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498478)

<a id="sym-498250"></a>

## FaceFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 204 · prototype

```
void FaceFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498480)

<a id="sym-498251"></a>

## FaceFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 205 · prototype

```
void FaceFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498479)

<a id="sym-498252"></a>

## FaceFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FaceFitting.h, строка 206 · prototype

```
void FaceFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498481)

<a id="sym-498253"></a>

## FittingInitializer::FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 32 · prototype

```
FittingInitializer::FittingInitializer()
```

[Разбор связанной реализации](symbols-0499.md#sym-498482)

<a id="sym-498254"></a>

## FittingInitializer::~FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 33 · prototype

```
FittingInitializer::~FittingInitializer()
```

[Разбор связанной реализации](symbols-0499.md#sym-498483)

<a id="sym-498255"></a>

## FittingInitializer::FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 34 · prototype

```
FittingInitializer::FittingInitializer(FittingInitializer && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498484)

<a id="sym-498256"></a>

## FittingInitializer::FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 35 · prototype

```
FittingInitializer::FittingInitializer(const FittingInitializer & o)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498257"></a>

## FittingInitializer::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 36 · prototype

```
FittingInitializer & FittingInitializer::operator =(FittingInitializer && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498258"></a>

## FittingInitializer::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 37 · prototype

```
FittingInitializer & FittingInitializer::operator =(const FittingInitializer & o)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498259"></a>

## FittingInitializer::SetTargetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 39 · prototype

```
void FittingInitializer::SetTargetLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498486)

<a id="sym-498260"></a>

## FittingInitializer::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 41 · prototype

```
void FittingInitializer::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & mesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498487)

<a id="sym-498261"></a>

## FittingInitializer::SetToScanTransforms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 43 · prototype

```
void FittingInitializer::SetToScanTransforms(const std::vector<Affine<T,3,3>> & transforms)
```

[Разбор связанной реализации](symbols-0499.md#sym-498488)

<a id="sym-498262"></a>

## FittingInitializer::InitializeEyes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 45 · prototype

```
bool FittingInitializer::InitializeEyes(Affine<T,3,3> & leftEyeToHead,Affine<T,3,3> & rightEyeToHead,const std::map<std::string,std::vector<Eigen::Vector3<T>>> & leftCurves,const std::map<std::string,std::vector<Eigen::Vector3<T>>> & rightCurves,int frame) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498491)

<a id="sym-498263"></a>

## FittingInitializer::InitializeTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 51 · prototype

```
bool FittingInitializer::InitializeTeeth(Affine<T,3,3> & teethToHead,const std::map<std::string,Eigen::Vector3<T>> & currentMeshLandmarks,int frame) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498490)

<a id="sym-498264"></a>

## FittingInitializer::InitializeFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 53 · prototype

```
bool FittingInitializer::InitializeFace(std::vector<Affine<T,3,3>> & toScanTransform,std::vector<T> & toScanScale,const std::map<std::string,Eigen::Vector3<T>> & currentMeshLandmarks,bool withScale=false) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498489)

<a id="sym-498265"></a>

## fitting_tools::CorrespondenceData::EvaluateTargetBCs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 72 · prototype

```
Eigen::Matrix<T,3,-1> fitting_tools::CorrespondenceData::EvaluateTargetBCs(const Eigen::Matrix<T,3,-1> & inputPoints) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498493)

<a id="sym-498266"></a>

## fitting_tools::CorrespondenceData::SaveToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 74 · prototype

```
TITAN_NAMESPACE::JsonElement fitting_tools::CorrespondenceData::SaveToJson() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498495)

<a id="sym-498267"></a>

## fitting_tools::CorrespondenceData::LoadFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 75 · prototype

```
bool fitting_tools::CorrespondenceData::LoadFromJson(const TITAN_NAMESPACE::JsonElement & json)
```

Реализация для этой записи пока не установлена.

<a id="sym-498268"></a>

## fitting_tools::FindClosestCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/FittingInitializer.h, строка 80 · prototype

```
std::shared_ptr<const CorrespondenceData<T>> fitting_tools::FindClosestCorrespondences(const std::shared_ptr<const Mesh<T>> & src,const std::shared_ptr<const Mesh<T>> & tgt,const VertexWeights<T> & srcWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498492)

<a id="sym-498269"></a>

## GeometryConstraints::GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 25 · prototype

```
GeometryConstraints::GeometryConstraints()
```

[Разбор связанной реализации](symbols-0499.md#sym-498498)

<a id="sym-498270"></a>

## GeometryConstraints::~GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 26 · prototype

```
GeometryConstraints::~GeometryConstraints()
```

[Разбор связанной реализации](symbols-0499.md#sym-498499)

<a id="sym-498271"></a>

## GeometryConstraints::GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 27 · prototype

```
GeometryConstraints::GeometryConstraints(GeometryConstraints && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498500)

<a id="sym-498272"></a>

## GeometryConstraints::GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 28 · prototype

```
GeometryConstraints::GeometryConstraints(const GeometryConstraints & o)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498273"></a>

## GeometryConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 29 · prototype

```
GeometryConstraints & GeometryConstraints::operator =(GeometryConstraints && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498274"></a>

## GeometryConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 30 · prototype

```
GeometryConstraints & GeometryConstraints::operator =(const GeometryConstraints & o)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498275"></a>

## GeometryConstraints::SetSourceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 33 · prototype

```
void GeometryConstraints::SetSourceWeights(const VertexWeights<T> & vertexWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498505)

Комментарий исходника

```
! Sets the correspondence search vertex weights
```

<a id="sym-498276"></a>

## GeometryConstraints::SetTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 36 · prototype

```
void GeometryConstraints::SetTargetMesh(const std::shared_ptr<const Mesh<T>> & targetMesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498506)

Комментарий исходника

```
! Set the target mesh
```

<a id="sym-498277"></a>

## GeometryConstraints::AddTargetDepthAndNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 39 · prototype

```
void GeometryConstraints::AddTargetDepthAndNormals(const std::shared_ptr<const DepthmapData<T>> & depthData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498507)

Комментарий исходника

```
! Set the target depthmap and normals
```

<a id="sym-498278"></a>

## GeometryConstraints::SetTargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 42 · prototype

```
void GeometryConstraints::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498508)

Комментарий исходника

```
! Set custom target vertex weights for the target mesh.
```

<a id="sym-498279"></a>

## GeometryConstraints::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 44 · prototype

```
const Configuration & GeometryConstraints::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498503)

<a id="sym-498280"></a>

## GeometryConstraints::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 46 · prototype

```
void GeometryConstraints::SetConfiguration(const Configuration & config,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0499.md#sym-498504)

<a id="sym-498281"></a>

## GeometryConstraints::ClearPreviousCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 49 · prototype

```
void GeometryConstraints::ClearPreviousCorrespondences()
```

[Разбор связанной реализации](symbols-0499.md#sym-498509)

Комментарий исходника

```
! Clears any correspondences.
```

<a id="sym-498282"></a>

## GeometryConstraints::HasCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 52 · prototype

```
bool GeometryConstraints::HasCorrespondences() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498510)

Комментарий исходника

```
! @returns True if ICP correspondences have been set up using SetupCorrespondences() or EvaluateICP()
```

<a id="sym-498283"></a>

## GeometryConstraints::SetupCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 55 · prototype

```
void GeometryConstraints::SetupCorrespondences(const Mesh<T> & sourceMesh,bool useTarget2Source)
```

[Разбор связанной реализации](symbols-0499.md#sym-498512)

Комментарий исходника

```
! Find the correspondences and store the result internally (which is then used for EvaluateICP)
```

<a id="sym-498284"></a>

## GeometryConstraints::EvaluateICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 61 · prototype

```
Cost<T> GeometryConstraints::EvaluateICP(const DiffDataMatrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498511)

Комментарий исходника

```
Evaluate the ICP constraint.
@param[in] vertices  The differentiable input vertices.
```

<a id="sym-498285"></a>

## GeometryConstraints::FindCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 64 · prototype

```
void GeometryConstraints::FindCorrespondences(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,typename MeshCorrespondenceSearch<T>::Result & correspondences) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498513)

Комментарий исходника

```
! Finds the correspondences and stores the result in @p correspondences
```

<a id="sym-498286"></a>

## GeometryConstraints::SetupConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 69 · prototype

```
void GeometryConstraints::SetupConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,VertexConstraints<T,1,1> & point2SurfaceVertexConstraints,VertexConstraints<T,3,1> & point2PointVertexConstraints)
```

[Разбор связанной реализации](symbols-0499.md#sym-498519)

Комментарий исходника

```
! Creates the constraints
```

<a id="sym-498287"></a>

## GeometryConstraints::TargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 75 · prototype

```
const std::shared_ptr<const Mesh<T>> GeometryConstraints::TargetMesh() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498502)

<a id="sym-498288"></a>

## GeometryConstraints::FindTarget2SourceCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/GeometryConstraints.h, строка 78 · prototype

```
void GeometryConstraints::FindTarget2SourceCorrespondences(const Mesh<T> & sourceMesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498516)

<a id="sym-498289"></a>

## IdentityModelFitting::IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 34 · prototype

```
IdentityModelFitting::IdentityModelFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498523)

<a id="sym-498290"></a>

## IdentityModelFitting::~IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 35 · prototype

```
IdentityModelFitting::~IdentityModelFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498524)

<a id="sym-498291"></a>

## IdentityModelFitting::IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 36 · prototype

```
IdentityModelFitting::IdentityModelFitting(IdentityModelFitting && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498525)

<a id="sym-498292"></a>

## IdentityModelFitting::IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 37 · prototype

```
IdentityModelFitting::IdentityModelFitting(const IdentityModelFitting & o)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498293"></a>

## IdentityModelFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 38 · prototype

```
IdentityModelFitting & IdentityModelFitting::operator =(IdentityModelFitting && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498294"></a>

## IdentityModelFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 39 · prototype

```
IdentityModelFitting & IdentityModelFitting::operator =(const IdentityModelFitting & o)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498295"></a>

## IdentityModelFitting::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 41 · prototype

```
void IdentityModelFitting::LoadModel(const std::string & identityModelFileOrString)
```

[Разбор связанной реализации](symbols-0499.md#sym-498531)

<a id="sym-498296"></a>

## IdentityModelFitting::RigidRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 44 · function

```
const Configuration & IdentityModelFitting::RigidRegistrationConfiguration() const
```

Границы Ctags · строки 44–44

```
44 Возвращает m_rigidFittingConfig
```

<a id="sym-498297"></a>

## IdentityModelFitting::RigidRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 45 · function

```
Configuration & IdentityModelFitting::RigidRegistrationConfiguration()
```

Границы Ctags · строки 45–45

```
45 Возвращает m_rigidFittingConfig
```

<a id="sym-498298"></a>

## IdentityModelFitting::ModelRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 48 · function

```
const Configuration & IdentityModelFitting::ModelRegistrationConfiguration() const
```

Границы Ctags · строки 48–48

```
48 Возвращает m_modelFittingConfig
```

<a id="sym-498299"></a>

## IdentityModelFitting::ModelRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 49 · function

```
Configuration & IdentityModelFitting::ModelRegistrationConfiguration()
```

Границы Ctags · строки 49–49

```
49 Возвращает m_modelFittingConfig
```

<a id="sym-498300"></a>

## IdentityModelFitting::FineRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 52 · function

```
const Configuration & IdentityModelFitting::FineRegistrationConfiguration() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_fineFittingConfig
```

<a id="sym-498301"></a>

## IdentityModelFitting::FineRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 53 · function

```
Configuration & IdentityModelFitting::FineRegistrationConfiguration()
```

Границы Ctags · строки 53–53

```
53 Возвращает m_fineFittingConfig
```

<a id="sym-498302"></a>

## IdentityModelFitting::SetSourceMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 56 · prototype

```
void IdentityModelFitting::SetSourceMesh(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0499.md#sym-498530)

Комментарий исходника

```
! Set the source mesh.
```

<a id="sym-498303"></a>

## IdentityModelFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 59 · prototype

```
void IdentityModelFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights,bool alignedInputs=false)
```

[Разбор связанной реализации](symbols-0499.md#sym-498533)

Комментарий исходника

```
! Set the target meshes
```

<a id="sym-498304"></a>

## IdentityModelFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 64 · prototype

```
void IdentityModelFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

[Разбор связанной реализации](symbols-0499.md#sym-498534)

Комментарий исходника

```
! Set the target depth
```

<a id="sym-498305"></a>

## IdentityModelFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 67 · prototype

```
void IdentityModelFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498532)

Комментарий исходника

```
! Sets the mesh landmarks that are use for registration
```

<a id="sym-498306"></a>

## IdentityModelFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 70 · prototype

```
void IdentityModelFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498535)

Комментарий исходника

```
! Set the target 2D landmarks
```

<a id="sym-498307"></a>

## IdentityModelFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 73 · prototype

```
void IdentityModelFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498536)

Комментарий исходника

```
! Set the target 3D landmarks
```

<a id="sym-498308"></a>

## IdentityModelFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 76 · prototype

```
void IdentityModelFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights(const std::vector<std::map<std::string,T>> & perInstanceUserDefinedLandmarkAndCurveWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498539)

Комментарий исходника

```
! Set per instance user confidences for landmarks and curves
```

<a id="sym-498309"></a>

## IdentityModelFitting::SetGlobalUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 79 · prototype

```
void IdentityModelFitting::SetGlobalUserDefinedLandmarkAndCurveWeights(const std::map<std::string,T> & userDefinedLandmarkAndCurveWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498538)

Комментарий исходника

```
! Set global provided user confidences for landmarks and curves
```

<a id="sym-498310"></a>

## IdentityModelFitting::SetCollisionMasks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 82 · prototype

```
void IdentityModelFitting::SetCollisionMasks(const VertexWeights<T> & maskSource,const VertexWeights<T> & maskTarget)
```

[Разбор связанной реализации](symbols-0499.md#sym-498537)

Комментарий исходника

```
! Sets the collision constraint masks
```

<a id="sym-498311"></a>

## IdentityModelFitting::CurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 85 · prototype

```
const Eigen::Matrix<T,3,-1> & IdentityModelFitting::CurrentDeformedVertices() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498540)

Комментарий исходника

```
! @return the current deformed vertices
```

<a id="sym-498312"></a>

## IdentityModelFitting::CurrentMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 88 · prototype

```
const std::map<std::string,Eigen::Vector3<T>> IdentityModelFitting::CurrentMeshLandmarks() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498552)

Комментарий исходника

```
! @return the current mesh landmarks world position
```

<a id="sym-498313"></a>

## IdentityModelFitting::CurrentMeshCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 91 · prototype

```
const std::map<std::string,std::vector<Eigen::Vector3<T>>> IdentityModelFitting::CurrentMeshCurves() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498553)

Комментарий исходника

```
! @return the current mesh curve points world position
```

<a id="sym-498314"></a>

## IdentityModelFitting::ResetNonrigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 94 · prototype

```
void IdentityModelFitting::ResetNonrigid()
```

[Разбор связанной реализации](symbols-0499.md#sym-498544)

Комментарий исходника

```
! Resets the identity model parameters as well as the per vertex offsets
```

<a id="sym-498315"></a>

## IdentityModelFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 101 · prototype

```
Affine<T,3,3> IdentityModelFitting::RegisterRigid(const Affine<T,3,3> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10,int scanFrame=0)
```

[Разбор связанной реализации](symbols-0499.md#sym-498541)

Комментарий исходника

```
Run rigid registration.
@param sourceAffine                    The (current) affine transformation of the source mesh to the target mesh.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498316"></a>

## IdentityModelFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 103 · prototype

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterRigid(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498543)

<a id="sym-498317"></a>

## IdentityModelFitting::RegisterNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 112 · prototype

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterNonRigid(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498546)

Комментарий исходника

```
Nonrigid registration using the identity model (discard the per-vertex offsets)
@param source2target                    The (current) affine transformation from source to target.
@param numIterations                   The number of iterations for registration.
```

<a id="sym-498318"></a>

## IdentityModelFitting::RegisterNonRigidAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 124 · prototype

```
Affine<T,3,3> IdentityModelFitting::RegisterNonRigidAsset(const std::vector<Affine<T,3,3>> & head2Scan,const Affine<T,3,3> & assetToHead,const std::vector<VertexWeights<T>> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498548)

Комментарий исходника

```
Nonrigid registration using the identity model (discard the per-vertex offsets)
@param head2Scan                    The (current) affine transformation from head to target scan (for each frame).
@param assetToHead                  The (current) affine transformation from fitting asset to head.
@param searchWeights                Vertices to include in fitting.
@param numIterations                The number of iterations for registration.
@return                             Estimated affine transform from fitting asset to head.
```

<a id="sym-498319"></a>

## IdentityModelFitting::ResetFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 130 · prototype

```
void IdentityModelFitting::ResetFine()
```

[Разбор связанной реализации](symbols-0499.md#sym-498545)

Комментарий исходника

```
! Resets the fine registration (per vertex offsets)
```

<a id="sym-498320"></a>

## IdentityModelFitting::RegisterFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 137 · prototype

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterFine(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498550)

Комментарий исходника

```
Nonrigid registration with per-vertex displacement
@param source2target                   The (current) affine transformation of the source mesh to the target mesh.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498321"></a>

## IdentityModelFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 142 · prototype

```
void IdentityModelFitting::InitIcpConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498527)

<a id="sym-498322"></a>

## IdentityModelFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 143 · prototype

```
void IdentityModelFitting::Init2DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498528)

<a id="sym-498323"></a>

## IdentityModelFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 144 · prototype

```
void IdentityModelFitting::Init3DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498529)

<a id="sym-498324"></a>

## IdentityModelFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 146 · prototype

```
void IdentityModelFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498554)

<a id="sym-498325"></a>

## IdentityModelFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 147 · prototype

```
void IdentityModelFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498555)

<a id="sym-498326"></a>

## IdentityModelFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 148 · prototype

```
void IdentityModelFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498556)

<a id="sym-498327"></a>

## IdentityModelFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/IdentityModelFitting.h, строка 149 · prototype

```
void IdentityModelFitting::UpdateIcpWeights(const std::vector<VertexWeights<T>> & weights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498557)

<a id="sym-498328"></a>

## PcaRigFitting::PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 39 · prototype

```
PcaRigFitting::PcaRigFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498558)

<a id="sym-498329"></a>

## PcaRigFitting::~PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 40 · prototype

```
PcaRigFitting::~PcaRigFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498559)

<a id="sym-498330"></a>

## PcaRigFitting::PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 41 · prototype

```
PcaRigFitting::PcaRigFitting(PcaRigFitting && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498560)

<a id="sym-498331"></a>

## PcaRigFitting::PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 42 · prototype

```
PcaRigFitting::PcaRigFitting(const PcaRigFitting & o)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498332"></a>

## PcaRigFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 43 · prototype

```
PcaRigFitting & PcaRigFitting::operator =(PcaRigFitting && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498333"></a>

## PcaRigFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 44 · prototype

```
PcaRigFitting & PcaRigFitting::operator =(const PcaRigFitting & o)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498334"></a>

## PcaRigFitting::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 46 · prototype

```
void PcaRigFitting::LoadRig(dna::Reader * dnaReader)
```

[Разбор связанной реализации](symbols-0499.md#sym-498566)

<a id="sym-498335"></a>

## PcaRigFitting::SaveRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 48 · prototype

```
void PcaRigFitting::SaveRig(dna::Writer * dnaWriter)
```

[Разбор связанной реализации](symbols-0499.md#sym-498567)

<a id="sym-498336"></a>

## PcaRigFitting::IsRigLoaded

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 50 · prototype

```
bool PcaRigFitting::IsRigLoaded() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498568)

<a id="sym-498337"></a>

## PcaRigFitting::HasNeckPCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 51 · prototype

```
bool PcaRigFitting::HasNeckPCA() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498569)

<a id="sym-498338"></a>

## PcaRigFitting::SetFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 53 · prototype

```
void PcaRigFitting::SetFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498562)

<a id="sym-498339"></a>

## PcaRigFitting::HasFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 54 · prototype

```
bool PcaRigFitting::HasFlowConstraints() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498563)

<a id="sym-498340"></a>

## PcaRigFitting::GetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 56 · prototype

```
rt::PCARig PcaRigFitting::GetRig()
```

[Разбор связанной реализации](symbols-0499.md#sym-498570)

<a id="sym-498341"></a>

## PcaRigFitting::PcaRigFittingRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 59 · function

```
const Configuration & PcaRigFitting::PcaRigFittingRegistrationConfiguration() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_pcaRigFittingConfig
```

<a id="sym-498342"></a>

## PcaRigFitting::PcaRigFittingRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 60 · function

```
Configuration & PcaRigFitting::PcaRigFittingRegistrationConfiguration()
```

Границы Ctags · строки 60–60

```
60 Возвращает m_pcaRigFittingConfig
```

<a id="sym-498343"></a>

## PcaRigFitting::ResetPcaRigFittingRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 61 · function

```
void PcaRigFitting::ResetPcaRigFittingRegistrationConfiguration()
```

Выполняет присваивание m_pcaRigFittingConfig из s_defaultPcaRigFittingConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в m_pcaRigFittingConfig значение s_defaultPcaRigFittingConfig
```

<a id="sym-498344"></a>

## PcaRigFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 64 · prototype

```
void PcaRigFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498575)

Комментарий исходника

```
! Set the target mesh
```

<a id="sym-498345"></a>

## PcaRigFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 67 · prototype

```
void PcaRigFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

[Разбор связанной реализации](symbols-0499.md#sym-498573)

Комментарий исходника

```
! Set the target depth
```

<a id="sym-498346"></a>

## PcaRigFitting::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 69 · prototype

```
void PcaRigFitting::SetTopology(const Mesh<T> & topology)
```

[Разбор связанной реализации](symbols-0499.md#sym-498574)

<a id="sym-498347"></a>

## PcaRigFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 71 · prototype

```
void PcaRigFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

[Разбор связанной реализации](symbols-0499.md#sym-498571)

<a id="sym-498348"></a>

## PcaRigFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 74 · prototype

```
void PcaRigFitting::SetMeshLandmarks(const MeshLandmarks<T> & headMeshLandmarks,const MeshLandmarks<T> & teethMeshLandmarks,const MeshLandmarks<T> & eyeLeftMeshLandmarks,const MeshLandmarks<T> & eyeRightMeshLandmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498572)

Комментарий исходника

```
! Sets the mesh landmarks that are use for registration
```

<a id="sym-498349"></a>

## PcaRigFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 80 · prototype

```
void PcaRigFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498576)

Комментарий исходника

```
! Set the target 2D landmarks
```

<a id="sym-498350"></a>

## PcaRigFitting::SetCurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 83 · prototype

```
void PcaRigFitting::SetCurrentVertices(const Eigen::Matrix<T,3,-1> & headVertices)
```

[Разбор связанной реализации](symbols-0499.md#sym-498577)

Комментарий исходника

```
! Sets the current face vertices and estimate the pca coefficients
```

<a id="sym-498351"></a>

## PcaRigFitting::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 86 · prototype

```
Eigen::Matrix<T,3,-1> PcaRigFitting::CurrentVertices(const int meshId=0)
```

[Разбор связанной реализации](symbols-0499.md#sym-498578)

Комментарий исходника

```
! @return the estimated vertices
```

<a id="sym-498352"></a>

## PcaRigFitting::RegisterPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 91 · prototype

```
std::vector<Affine<T,3,3>> PcaRigFitting::RegisterPcaRig(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & faceSearchWeights,const VertexWeights<T> & neckSearchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498579)

Комментарий исходника

```
PCA rig registration using the PCA rig model
```

<a id="sym-498353"></a>

## PcaRigFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 97 · prototype

```
void PcaRigFitting::InitIcpConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498564)

<a id="sym-498354"></a>

## PcaRigFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 98 · prototype

```
void PcaRigFitting::Init2DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498565)

<a id="sym-498355"></a>

## PcaRigFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 100 · prototype

```
void PcaRigFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498581)

<a id="sym-498356"></a>

## PcaRigFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 101 · prototype

```
void PcaRigFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498582)

<a id="sym-498357"></a>

## PcaRigFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 102 · prototype

```
void PcaRigFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498583)

<a id="sym-498358"></a>

## PcaRigFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/PcaFittingWrapper.h, строка 103 · prototype

```
void PcaRigFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498584)

<a id="sym-498359"></a>

## RigLogicFitting::RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 38 · prototype

```
RigLogicFitting::RigLogicFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498585)

<a id="sym-498360"></a>

## RigLogicFitting::~RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 39 · prototype

```
RigLogicFitting::~RigLogicFitting()
```

[Разбор связанной реализации](symbols-0499.md#sym-498586)

<a id="sym-498361"></a>

## RigLogicFitting::RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 40 · prototype

```
RigLogicFitting::RigLogicFitting(RigLogicFitting && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498587)

<a id="sym-498362"></a>

## RigLogicFitting::RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 41 · prototype

```
RigLogicFitting::RigLogicFitting(const RigLogicFitting & o)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498363"></a>

## RigLogicFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 42 · prototype

```
RigLogicFitting & RigLogicFitting::operator =(RigLogicFitting && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498364"></a>

## RigLogicFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 43 · prototype

```
RigLogicFitting & RigLogicFitting::operator =(const RigLogicFitting & o)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498365"></a>

## RigLogicFitting::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 45 · prototype

```
void RigLogicFitting::LoadRig(dna::Reader * dnaRig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498592)

<a id="sym-498366"></a>

## RigLogicFitting::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 47 · prototype

```
void RigLogicFitting::SetRig(const std::shared_ptr<const Rig<T>> & rig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498597)

<a id="sym-498367"></a>

## RigLogicFitting::RigLogicRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 50 · function

```
const Configuration & RigLogicFitting::RigLogicRegistrationConfiguration() const
```

Границы Ctags · строки 50–50

```
50 Возвращает m_rigLogicFittingConfig
```

<a id="sym-498368"></a>

## RigLogicFitting::RigLogicRegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 51 · function

```
Configuration & RigLogicFitting::RigLogicRegistrationConfiguration()
```

Границы Ctags · строки 51–51

```
51 Возвращает m_rigLogicFittingConfig
```

<a id="sym-498369"></a>

## RigLogicFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 54 · prototype

```
void RigLogicFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498600)

Комментарий исходника

```
! Set the target mesh
```

<a id="sym-498370"></a>

## RigLogicFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 57 · prototype

```
void RigLogicFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

[Разбор связанной реализации](symbols-0499.md#sym-498599)

Комментарий исходника

```
! Set the target depth
```

<a id="sym-498371"></a>

## RigLogicFitting::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 60 · prototype

```
void RigLogicFitting::SetGuiControls(const Eigen::VectorX<T> & currentControls)
```

[Разбор связанной реализации](symbols-0499.md#sym-498601)

Комментарий исходника

```
! Set starting controls
```

<a id="sym-498372"></a>

## RigLogicFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 63 · prototype

```
void RigLogicFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498598)

Комментарий исходника

```
! Sets the mesh landmarks that are use for registration
```

<a id="sym-498373"></a>

## RigLogicFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 66 · prototype

```
void RigLogicFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498602)

Комментарий исходника

```
! Set the target 2D landmarks
```

<a id="sym-498374"></a>

## RigLogicFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 69 · prototype

```
void RigLogicFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

[Разбор связанной реализации](symbols-0499.md#sym-498603)

Комментарий исходника

```
! Set the target 3D landmarks
```

<a id="sym-498375"></a>

## RigLogicFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 72 · prototype

```
void RigLogicFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

[Разбор связанной реализации](symbols-0499.md#sym-498596)

Комментарий исходника

```
! Set the lip collision vertices mask
```

<a id="sym-498376"></a>

## RigLogicFitting::SetFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 75 · prototype

```
void RigLogicFitting::SetFixedCorrespondenceData(const std::vector<std::shared_ptr<const fitting_tools::CorrespondenceData<T>>> & correspondenceData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498593)

Комментарий исходника

```
! Set fixed correspondence data which will disable ICP when fitting.
```

<a id="sym-498377"></a>

## RigLogicFitting::ClearFixedCorrespondeceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 78 · prototype

```
void RigLogicFitting::ClearFixedCorrespondeceData()
```

[Разбор связанной реализации](symbols-0499.md#sym-498594)

Комментарий исходника

```
! Clear fixed correspondence data to enable ICP.
```

<a id="sym-498378"></a>

## RigLogicFitting::HasFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 81 · prototype

```
bool RigLogicFitting::HasFixedCorrespondenceData() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498595)

Комментарий исходника

```
! Check if the object has fixed correspondence data.
```

<a id="sym-498379"></a>

## RigLogicFitting::CurrentGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 84 · prototype

```
Eigen::VectorX<T> RigLogicFitting::CurrentGuiControls() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498604)

Комментарий исходника

```
! @return the estimated gui riglogic controls
```

<a id="sym-498380"></a>

## RigLogicFitting::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 87 · prototype

```
Eigen::Matrix<T,3,-1> RigLogicFitting::CurrentVertices(const int meshId=0)
```

[Разбор связанной реализации](symbols-0499.md#sym-498605)

Комментарий исходника

```
! @return the estimated vertices
```

<a id="sym-498381"></a>

## RigLogicFitting::RegisterRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 96 · prototype

```
std::vector<Affine<T,3,3>> RigLogicFitting::RegisterRigLogic(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498606)

Комментарий исходника

```
Nonrigid registration using the identity model (discard the per-vertex offsets)
@param initialCorrespondencesVertices  The vertices that should be used for the initial correspondences search.
@param sourceAffine                    The (current) affine transformation of the source mesh.
@param targetAffine                    The target affine transformation of the target mesh.
@param numIterations                   The number of iterations for registration.
```

<a id="sym-498382"></a>

## RigLogicFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 101 · prototype

```
void RigLogicFitting::InitIcpConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498589)

<a id="sym-498383"></a>

## RigLogicFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 102 · prototype

```
void RigLogicFitting::Init2DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498590)

<a id="sym-498384"></a>

## RigLogicFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 103 · prototype

```
void RigLogicFitting::Init3DLandmarksConstraints(int numOfObservations)
```

[Разбор связанной реализации](symbols-0499.md#sym-498591)

<a id="sym-498385"></a>

## RigLogicFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 105 · prototype

```
void RigLogicFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498608)

<a id="sym-498386"></a>

## RigLogicFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 106 · prototype

```
void RigLogicFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498609)

<a id="sym-498387"></a>

## RigLogicFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 107 · prototype

```
void RigLogicFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498610)

<a id="sym-498388"></a>

## RigLogicFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 108 · prototype

```
void RigLogicFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498611)

<a id="sym-498389"></a>

## RigLogicFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/RigLogicFitting.h, строка 109 · prototype

```
void RigLogicFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

[Разбор связанной реализации](symbols-0499.md#sym-498612)

<a id="sym-498390"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TargetLandmarksHandler.h, строка 9 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

[Разбор связанной реализации](symbols-0499.md#sym-498613)

<a id="sym-498391"></a>

## TeethAlignment::TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 30 · prototype

```
TeethAlignment::TeethAlignment()
```

[Разбор связанной реализации](symbols-0499.md#sym-498617)

<a id="sym-498392"></a>

## TeethAlignment::~TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 31 · prototype

```
TeethAlignment::~TeethAlignment()
```

[Разбор связанной реализации](symbols-0499.md#sym-498618)

<a id="sym-498393"></a>

## TeethAlignment::TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 32 · prototype

```
TeethAlignment::TeethAlignment(TeethAlignment && o)
```

[Разбор связанной реализации](symbols-0499.md#sym-498619)

<a id="sym-498394"></a>

## TeethAlignment::TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 33 · prototype

```
TeethAlignment::TeethAlignment(const TeethAlignment & o)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498395"></a>

## TeethAlignment::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 34 · prototype

```
TeethAlignment & TeethAlignment::operator =(TeethAlignment && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-498396"></a>

## TeethAlignment::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 35 · prototype

```
TeethAlignment & TeethAlignment::operator =(const TeethAlignment & o)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498397"></a>

## TeethAlignment::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 37 · prototype

```
void TeethAlignment::LoadRig(dna::Reader * referentRig,dna::Reader * targetRig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498622)

<a id="sym-498398"></a>

## TeethAlignment::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 38 · prototype

```
void TeethAlignment::SetRig(const std::shared_ptr<Rig<T>> & referentRig,const std::shared_ptr<Rig<T>> & targetRig)
```

[Разбор связанной реализации](symbols-0499.md#sym-498621)

<a id="sym-498399"></a>

## TeethAlignment::RegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 41 · function

```
const Configuration & TeethAlignment::RegistrationConfiguration() const
```

Границы Ctags · строки 41–41

```
41 Возвращает m_teethPlacementConfig
```

<a id="sym-498400"></a>

## TeethAlignment::RegistrationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 42 · function

```
Configuration & TeethAlignment::RegistrationConfiguration()
```

Границы Ctags · строки 42–42

```
42 Возвращает m_teethPlacementConfig
```

<a id="sym-498401"></a>

## TeethAlignment::SetControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 44 · prototype

```
void TeethAlignment::SetControlsToEvaluate(const std::vector<Eigen::VectorX<T>> & controls)
```

[Разбор связанной реализации](symbols-0499.md#sym-498625)

<a id="sym-498402"></a>

## TeethAlignment::SetControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 45 · prototype

```
void TeethAlignment::SetControlsToEvaluate(const std::vector<std::map<std::string,float>> & controls)
```

[Разбор связанной реализации](symbols-0499.md#sym-498626)

<a id="sym-498403"></a>

## TeethAlignment::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 46 · prototype

```
bool TeethAlignment::CheckControlsConfig(const std::string & configFilenameOrData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498623)

<a id="sym-498404"></a>

## TeethAlignment::LoadControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 47 · prototype

```
void TeethAlignment::LoadControlsToEvaluate(const std::string & InConfigurationFilenameOrData)
```

[Разбор связанной реализации](symbols-0499.md#sym-498624)

<a id="sym-498405"></a>

## TeethAlignment::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 49 · prototype

```
const Eigen::Matrix<T,3,-1> TeethAlignment::CurrentVertices() const
```

[Разбор связанной реализации](symbols-0499.md#sym-498627)

<a id="sym-498406"></a>

## TeethAlignment::SetInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 51 · prototype

```
void TeethAlignment::SetInterfaceVertices(const VertexWeights<T> & mask)
```

[Разбор связанной реализации](symbols-0499.md#sym-498628)

<a id="sym-498407"></a>

## TeethAlignment::Align

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/include/conformer/TeethAlignment.h, строка 59 · prototype

```
std::pair<T,Affine<T,3,3>> TeethAlignment::Align(const Affine<T,3,3> & inAffine,T inScale=T (1),int numIterations=10)
```

[Разбор связанной реализации](symbols-0499.md#sym-498629)

Комментарий исходника

```
Run rigid registration.
@param inAffine                        The (current) affine transformation of the source to target.
@param inScale                         The (current) scale of the source to target.
@param numIterations                   The number of iterations for rigid registration.
```

<a id="sym-498408"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–10

```
10 Пустое тело функции.
```

<a id="sym-498409"></a>

## BrowLandmarksGenerator::~BrowLandmarksGenerator

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 12 · prototype

```
BrowLandmarksGenerator::~BrowLandmarksGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498410"></a>

## BrowLandmarksGenerator::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 15 · function

```
void BrowLandmarksGenerator::Init(const TemplateDescription & templateDesc)
```

AST · строки 15–25

```
17 Записывает в m_topology значение templateDesc.Topology()
18 Записывает в m_templateMeshLandmarks значение templateDesc.GetMeshLandmarks()
19 Объявляет — const SymmetryMapping& symmetryMapping = templateDesc.GetSymmetryMapping();
20 Записывает в m_browMaskL значение templateDesc.GetVertexWeights("brow_mask_l").NonzeroVertices()
21 Перебор — for (int vID : m_browMaskL)
23   Вызывает m_browMaskR.push_back(symmetryMapping.Map(vID))
```

<a id="sym-498411"></a>

## BrowLandmarksGenerator::SetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 28 · function

```
void BrowLandmarksGenerator::SetLandmarks(const std::pair<LandmarkInstance<T,2>,Camera<T>> & landmarks)
```

Выполняет присваивание m_landmarks из landmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в m_landmarks значение landmarks
```

<a id="sym-498412"></a>

## BrowLandmarksGenerator::CheckLandmarkInBrowsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 31 · function

```
bool BrowLandmarksGenerator::CheckLandmarkInBrowsMask(const Eigen::Matrix<T,3,-1> & vertices,const Camera<T> & camera,const Affine<T,3,3> & mesh2scanTransform,const T mesh2ScanScale,const Mesh<T> & browMesh,const Eigen::Matrix<T,2,-1> & curvePts,int ptIndex,BarycentricCoordinates<T> & landmarkBarycentricCoordinates)
```

AST · строки 31–96

```
34 Если (curvePts.cols() == 0)
36   Возвращает false
39 Объявляет — Eigen::Matrix<T, 2, 1> actualLandmark = curvePts.col(ptIndex);
40 Объявляет — const Eigen::Vector3<T> actualLandmark3D{ actualLandmark(0), actualLandmark(1), 0};
42 Объявляет — const Eigen::Matrix<int, 4, -1>& browQuads = browMesh.Quads();
43 Объявляет — const Eigen::Matrix<int, 3, -1>& browTriangles = browMesh.Triangles();
45 Объявляет — Eigen::Matrix<int, 3, -1> allBrowTriangles(3, browTriangles.cols() + browQuads.cols() * 2);
46 Записывает в allBrowTriangles.leftCols(browTriangles.cols()) значение browTriangles
49 Объявляет — int col = static_cast<int>(browTriangles.cols());
50 Цикл — for (int quad = 0; quad < browQuads.cols(); ++quad)
52   Записывает в allBrowTriangles(0, col) значение browQuads(0, quad)
53   Записывает в allBrowTriangles(1, col) значение browQuads(1, quad)
54   Записывает в allBrowTriangles(2, col) значение browQuads(2, quad)
56   Записывает в allBrowTriangles(0, col + 1) значение browQuads(2, quad)
57   Записывает в allBrowTriangles(1, col + 1) значение browQuads(3, quad)
58   Записывает в allBrowTriangles(2, col + 1) значение browQuads(0, quad)
60   Обновляет col операцией += с 2
65 Цикл — for (int tri = 0; tri < allBrowTriangles.cols(); ++tri)
67   Объявляет — const Eigen::Vector2<T> pix0 = camera.Project(Eigen::Vector3<T>(mesh2ScanScale * mesh2scanTransform.Transform(vertices.col(allBrowTriangles(0, tri)))), /*withExtrinsics=*/true);
69   Объявляет — const Eigen::Vector2<T> pix1 = camera.Project(Eigen::Vector3<T>(mesh2ScanScale * mesh2scanTransform.Transform(vertices.col(allBrowTriangles(1, tri)))), /*withExtrinsics=*/true);
71   Объявляет — const Eigen::Vector2<T> pix2 = camera.Project(Eigen::Vector3<T>(mesh2ScanScale * mesh2scanTransform.Transform(vertices.col(allBrowTriangles(2, tri)))), /*withExtrinsics=*/true);
75   Объявляет — const Eigen::Vector3<T> pix03D{ pix0(0), pix0(1), 0 };
76   Объявляет — const Eigen::Vector3<T> pix13D{ pix1(0), pix1(1), 0 };
77   Объявляет — const Eigen::Vector3<T> pix23D{ pix2(0), pix2(1), 0 };
79   Объявляет — Eigen::Vector<int, 3> indices = { 0, 1, 2 };
80   Объявляет — Eigen::Matrix<T, 3, -1> triVerts(3, 3);
81   Записывает в triVerts.col(0) значение pix03D
82   Записывает в triVerts.col(1) значение pix13D
83   Записывает в triVerts.col(2) значение pix23D
85   Объявляет — Eigen::Vector<T, 3> bcWeights = BarycentricCoordinates<T, 3>::ComputeBarycentricCoordinates(actualLandmark3D, indices, triVerts);
86   Если (bcWeights[0] >= 0 && bcWeights[0] <= 1 && bcWeights[1] >= 0 && bcWeights[1] <= 1 && bcWeights[2] >= 0 && bcWeights[2] <= 1)
90     Записывает в landmarkBarycentricCoordinates значение BarycentricCoordinates<T>{ allBrowTriangles.col(tri), bcWeights}
91     Возвращает true
95 Возвращает false
```

<a id="sym-498413"></a>

## BrowLandmarksGenerator::Generate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/BrowLandmarksGenerator.cpp, строка 99 · function

```
MeshLandmarks<T> BrowLandmarksGenerator::Generate(const Eigen::Matrix<T,3,-1> & vertices,const Affine<T,3,3> & mesh2scanTransform,const T mesh2ScanScale,float & fractionLandmarksInBrowRegion,bool concatenate)
```

AST · строки 99–230

```
105 Объявляет — const std::vector<std::pair<int, int>> browEdgesL = m_topology.GetEdges(m_browMaskL);
106 Объявляет — const std::vector<std::pair<int, int>> browEdgesR = m_topology.GetEdges(m_browMaskR);
107 Объявляет — Mesh<T> browMeshL = m_topology;
108 Вызывает browMeshL.Mask(m_browMaskL)
109 Объявляет — Mesh<T> browMeshR = m_topology;
110 Вызывает browMeshR.Mask(m_browMaskR)
112 Объявляет — const auto& landmarks = m_landmarks.first;
113 Объявляет — const auto& camera = m_landmarks.second;
114 Объявляет — std::shared_ptr<const LandmarkConfiguration> landmarkConfiguration = landmarks.GetLandmarkConfiguration();
116 Объявляет — MeshLandmarks<T> browLandmarks;
117 Объявляет — MeshLandmarks<T> allHeadMeshLandmarks = m_templateMeshLandmarks;
118 Объявляет — unsigned totalPoints = 0;
119 Объявляет — unsigned validPoints = 0;
121 Операция — struct CurveNameAndLandmarks { std::string CurveName; std::string LandmarkNameStart; std::string LandmarkNameEnd; }
128 Объявляет — std::vector<CurveNameAndLandmarks> curveAndLandmarkNamesVec { { "crv_brow_lower", "", ""}, { "crv_brow_upper", "", "pt_brow_outer"}, { "crv_brow_intermediate", "pt_brow_inner", "pt_brow_intermediate"}, };
135 Перебор — for (bool left : { true, false })
137   Объявляет — const std::vector<std::pair<int, int>>& browEdges = left ? browEdgesL : browEdgesR;
138   Объявляет — const Mesh<T>& browMesh = left ? browMeshL : browMeshR;
140   Перебор — for (const CurveNameAndLandmarks& curveAndLandmarkNames : curveAndLandmarkNamesVec)
142     Объявляет — const std::string extCurveName = curveAndLandmarkNames.CurveName + (left ? "_l" : "_r");
144     Если (landmarkConfiguration->HasCurve(extCurveName))
146       Объявляет — const Eigen::Matrix<T, 2, -1> curvePts = landmarks.Points(landmarkConfiguration->IndicesForCurve(extCurveName));
147       Объявляет — const Polyline<T, 2> polyline(curvePts);
148       Объявляет — std::vector<bool> controlPointUsed(static_cast<unsigned>(polyline.NumControlPoints()), false);
149       Объявляет — std::vector<BarycentricCoordinates<T>> barycentricCoordinates;
150       Перебор — for (const auto& [vID0, vID1] : browEdges)
152         Объявляет — const Eigen::Vector2<T> pix0 = camera.Project(Eigen::Vector3<T>(mesh2ScanScale * mesh2scanTransform.Transform(vertices.col(vID0))), /*withExtrinsics=*/true);
154         Объявляет — const Eigen::Vector2<T> pix1 = camera.Project(Eigen::Vector3<T>(mesh2ScanScale * mesh2scanTransform.Transform(vertices.col(vID1))), /*withExtrinsics=*/true);
157         Объявляет — const std::vector<std::pair<T, int>> intersections = polyline.FindIntersections(pix0, pix1);
158         Если (intersections.size() > 0)
160           Объявляет — const T alpha = intersections[0].first;
161           Записывает в controlPointUsed[static_cast<unsigned>(intersections[0].second)] значение true
162           Записывает в controlPointUsed[static_cast<unsigned>(intersections[0].second + 1)] значение true
163           Вызывает barycentricCoordinates.push_back(BarycentricCoordinates<T>(Eigen::Vector3i(vID0, vID1, vID1), Eigen::Vector3<T>((1.0f - alpha), alpha, 0)))
167       Обновляет totalPoints операцией += с polyline.NumControlPoints()
168       Перебор — for (const bool& pointFlag : controlPointUsed)
170         Если (pointFlag)
172           Операция — validPoints ++
175       Вызывает browLandmarks.AddCurve(extCurveName, barycentricCoordinates)
176       Если (allHeadMeshLandmarks.HasCurve(extCurveName))
178         Вызывает LOG_WARNING("Template mesh landmarks already contain curve {}", extCurveName)
180       Вызывает allHeadMeshLandmarks.AddCurve(extCurveName, barycentricCoordinates)
184       Объявляет — BarycentricCoordinates<T> landmarkBarycentricCoordinates;
186       Если (!curveAndLandmarkNames.LandmarkNameStart.empty())
188         Объявляет — const std::string extLandmarkName = curveAndLandmarkNames.LandmarkNameStart + (left ? "_l" : "_r");
189         Объявляет — const bool foundStartLandmark = CheckLandmarkInBrowsMask(vertices, camera, mesh2scanTransform, mesh2ScanScale, browMesh, curvePts, 0, landmarkBarycentricCoordinates);
190         Операция — totalPoints++
191         Если (foundStartLandmark)
193           Вызывает browLandmarks.AddLandmark(extLandmarkName, landmarkBarycentricCoordinates)
194           Если (allHeadMeshLandmarks.HasLandmark(extLandmarkName))
196             Вызывает LOG_WARNING("Template mesh landmarks already contain landmark {}", extLandmarkName)
198           Вызывает allHeadMeshLandmarks.AddLandmark(extLandmarkName, landmarkBarycentricCoordinates)
199           Операция — validPoints++
203       Если (!curveAndLandmarkNames.LandmarkNameEnd.empty())
205         Объявляет — const std::string extLandmarkName = curveAndLandmarkNames.LandmarkNameEnd + (left ? "_l" : "_r");
206         Объявляет — const bool foundEndLandmark = CheckLandmarkInBrowsMask(vertices, camera, mesh2scanTransform, mesh2ScanScale, browMesh, curvePts, static_cast<int>(curvePts.cols() - 1), landmarkBarycentricCoordinates);
207         Операция — totalPoints++
208         Если (foundEndLandmark)
210           Вызывает browLandmarks.AddLandmark(extLandmarkName, landmarkBarycentricCoordinates)
211           Если (allHeadMeshLandmarks.HasLandmark(extLandmarkName))
213             Вызывает LOG_WARNING("Template mesh landmarks already contain landmark {}", extLandmarkName)
215           Вызывает allHeadMeshLandmarks.AddLandmark(extLandmarkName, landmarkBarycentricCoordinates)
216           Операция — validPoints++
224 Записывает в fractionLandmarksInBrowRegion значение 1.0f
225 Если (totalPoints > 0)
227   Записывает в fractionLandmarksInBrowRegion значение static_cast<float>(validPoints) / static_cast<float>(totalPoints)
229 Возвращает concatenate ? allHeadMeshLandmarks : browLandmarks
```

<a id="sym-498414"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/EyeFittingHelper.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–9

```
9 Возвращает T(-1) + a * x + b * y + c * x * y + d * x * x + e * y * y
```

<a id="sym-498415"></a>

## CalculateEllipses

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/EyeFittingHelper.cpp, строка 13 · function

```
void CalculateEllipses(const Camera<T> & camera,const Eigen::Matrix2X<T> & lowerLid,const Eigen::Matrix2X<T> & upperLid,const Eigen::Matrix2X<T> & iris,Eigen::Vector2<T> & dataCenter,Eigen::VectorX<T> & lidEllipseParameters,Eigen::VectorX<T> & irisEllipseParameters)
```

AST · строки 13–44

```
21 Записывает в dataCenter значение Eigen::Vector2<T>(T(camera.Width()) / T(2), T(camera.Height()) / T(2))
22 Объявляет — Eigen::Matrix2X<T> lidsCombined = Eigen::Matrix2X<T>(2, lowerLid.cols() + upperLid.cols());
23 Цикл — for (int i = 0; i < lowerLid.cols(); ++i)
25   Записывает в lidsCombined.col(i) значение lowerLid.col(i)
27 Цикл — for (int i = 0; i < upperLid.cols(); ++i)
29   Записывает в lidsCombined.col(lowerLid.cols() + i) значение upperLid.col(i)
32 Объявляет — Eigen::Matrix2<T> linearDataTransform = Eigen::Matrix2<T>::Identity();
33 Обновляет linearDataTransform операцией *= с T(1) / T(camera.Width())
34 Объявляет — Affine<T, 2, 2> dataTransform;
36 Вызывает dataTransform.SetLinear(linearDataTransform)
37 Вызывает dataTransform.SetTranslation(-linearDataTransform * dataCenter)
39 Объявляет — const auto irisPointsTransformed = dataTransform.Transform(iris);
40 Объявляет — const auto lidPointsTransformed = dataTransform.Transform(lidsCombined);
42 Записывает в lidEllipseParameters значение geoutils::FitEllipse(lidPointsTransformed)
43 Записывает в irisEllipseParameters значение geoutils::FitEllipse(irisPointsTransformed)
```

<a id="sym-498416"></a>

## EyeFittingHelper::CalculateIrisInliers

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/EyeFittingHelper.cpp, строка 47 · function

```
const std::vector<int> EyeFittingHelper::CalculateIrisInliers(const Eigen::Matrix2X<T> & lowerLid,const Eigen::Matrix2X<T> & upperLid,const Eigen::Matrix2X<T> & iris,const Camera<T> & camera)
```

AST · строки 47–80

```
52 Объявляет — std::vector<int> inliers;
54 Объявляет — Eigen::Vector2<T> dataCenter;
55 Объявляет — Eigen::VectorX<T> lidEllipseParameters, irisEllipseParameters;
57 Вызывает CalculateEllipses<T>(camera, lowerLid, upperLid, iris, dataCenter, lidEllipseParameters, irisEllipseParameters)
59 Цикл — for (int i = 0; i < iris.cols(); ++i)
61   Объявляет — Eigen::Vector2<T> irisPoint = iris.col(i);
62   Объявляет — const T x = (irisPoint(0) - dataCenter(0)) / T(camera.Width());
63   Объявляет — const T y = (irisPoint(1) - dataCenter(1)) / T(camera.Width());
65   Объявляет — const T distanceToLids = DistanceToEllipse<T>(x, y, lidEllipseParameters(0), lidEllipseParameters(1), lidEllipseParameters(2), lidEllipseParameters(3), lidEllipseParameters(4));
72   Объявляет — bool isInsideLids = distanceToLids > 0 ? true : false;
73   Если (isInsideLids)
75     Вызывает inliers.push_back(i)
79 Возвращает inliers
```

<a id="sym-498417"></a>

## EyeFittingHelper::UpdateScanMaskBasedOnLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/EyeFittingHelper.cpp, строка 83 · function

```
bool EyeFittingHelper::UpdateScanMaskBasedOnLandmarks(const Eigen::Matrix2X<T> & lowerLid,const Eigen::Matrix2X<T> & upperLid,const Eigen::Matrix2X<T> & iris,const Camera<T> & camera,const std::shared_ptr<const Mesh<T>> & mesh,Eigen::VectorX<T> & mask)
```

AST · строки 83–131

```
90 Вызывает CARBON_ASSERT((int)mask.size() == (int)mesh->NumVertices(), "Input mask size does not match number of scan vertices.")
92 Объявляет — Eigen::Vector2<T> dataCenter;
93 Объявляет — Eigen::VectorX<T> lidEllipseParameters, irisEllipseParameters;
95 Вызывает CalculateEllipses<T>(camera, lowerLid, upperLid, iris, dataCenter, lidEllipseParameters, irisEllipseParameters)
96 Объявляет — int inliersCount = 0;
98 Цикл — for (int i = 0; i < mesh->NumVertices(); ++i)
100   Объявляет — Eigen::Vector2<T> projection = camera.Project(Eigen::Vector3<T>(mesh->Vertices().col(i)), true);
101   Объявляет — const T x = (projection(0) - dataCenter(0)) / T(camera.Width());
102   Объявляет — const T y = (projection(1) - dataCenter(1)) / T(camera.Width());
104   Объявляет — const T distanceToLids = DistanceToEllipse<T>(x, y, lidEllipseParameters(0), lidEllipseParameters(1), lidEllipseParameters(2), lidEllipseParameters(3), lidEllipseParameters(4));
111   Объявляет — const T distanceToIris = DistanceToEllipse<T>(x, y, irisEllipseParameters(0), irisEllipseParameters(1), irisEllipseParameters(2), irisEllipseParameters(3), irisEllipseParameters(4));
120   Объявляет — bool isInsideIris = distanceToIris > 0 ? true : false;
121   Объявляет — bool isInsideLids = distanceToLids > 0 ? true : false;
123   Если (!isInsideIris && isInsideLids)
125     Записывает в mask(i) значение T(1)
126     Операция — inliersCount++
130 Возвращает inliersCount > 0 ? true : false
```

<a id="sym-498418"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 38 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 38–42

```
42 Возвращает (fabs(affine.Linear().norm() - std::sqrt(T(3))) > eps)
```

<a id="sym-498419"></a>

## FaceFitting::Private::CurrentBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 97 · function

```
Eigen::Matrix<T,3,-1> FaceFitting::Private::CurrentBase()
```

AST · строки 97–107

```
99 Если ((patchBlendModelState.NumParameters() > 0) && isIdentityFit)
101   Возвращает patchBlendModel.DeformedVertices(patchBlendModelState)
103 Иначе
105   Возвращает sourceBase
```

<a id="sym-498420"></a>

## FaceFitting::Private::UpdateDeformed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 110 · function

```
void FaceFitting::Private::UpdateDeformed()
```

AST · строки 110–117

```
112 Если (sourceOffsets.cols() > 0)
114   Записывает в sourceDeformed значение CurrentBase() + sourceOffsets
116 Вызывает constraintsDebugInfo.reset()
```

<a id="sym-498421"></a>

## FaceFitting::Private::CurrentDeformed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 119 · function

```
const Eigen::Matrix<T,3,-1> & FaceFitting::Private::CurrentDeformed() const
```

Границы Ctags · строки 119–122

```
121 Возвращает sourceDeformed
```

<a id="sym-498422"></a>

## FaceFitting::FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 134 · function

```
FaceFitting::FaceFitting()
```

AST · строки 134–136

```
135 Инициализирует — : m(new Private)
136 Пустое тело функции.
```

<a id="sym-498423"></a>

## FaceFitting::~FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 138 · prototype

```
FaceFitting::~FaceFitting()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498424"></a>

## FaceFitting::FaceFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 139 · prototype

```
FaceFitting::FaceFitting(FaceFitting && other)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498425"></a>

## FaceFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 141 · prototype

```
FaceFitting<T> & FaceFitting::operator =(FaceFitting && other)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498426"></a>

## FaceFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 144 · function

```
void FaceFitting::InitIcpConstraints(int numOfObservations)
```

AST · строки 144–157

```
146 Вызывает m->icpConstraints.clear()
148 Если (int(m->icpConstraints.size()) != numOfObservations)
150   Вызывает m->icpConstraints.resize(numOfObservations)
153 Цикл — for (int i = 0; i < numOfObservations; i++)
155   Записывает в m->icpConstraints[i] значение std::make_shared<GeometryConstraints<T>>()
```

<a id="sym-498427"></a>

## FaceFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 160 · function

```
void FaceFitting::Init2DLandmarksConstraints(int numOfObservations)
```

AST · строки 160–178

```
162 Вызывает m->landmarkConstraints2d.clear()
163 Вызывает m->lipClosure.clear()
164 Вызывает m->lipClosureConstraints.clear()
166 Если (int(m->landmarkConstraints2d.size()) != numOfObservations)
168   Вызывает m->landmarkConstraints2d.resize(numOfObservations)
169   Вызывает m->lipClosure.resize(numOfObservations)
170   Вызывает m->lipClosureConstraints.resize(numOfObservations)
173 Цикл — for (int i = 0; i < numOfObservations; i++)
175   Записывает в m->landmarkConstraints2d[i] значение std::make_shared<LandmarkConstraints2D<T>>()
176   Записывает в m->lipClosureConstraints[i] значение std::make_shared<LipClosureConstraints<T>>()
```

<a id="sym-498428"></a>

## FaceFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 181 · function

```
void FaceFitting::Init3DLandmarksConstraints(int numOfObservations)
```

AST · строки 181–194

```
183 Вызывает m->landmarkConstraints3d.clear()
185 Если (int(m->landmarkConstraints3d.size()) != numOfObservations)
187   Вызывает m->landmarkConstraints3d.resize(numOfObservations)
190 Цикл — for (int i = 0; i < numOfObservations; i++)
192   Записывает в m->landmarkConstraints3d[i] значение std::make_shared<LandmarkConstraints3D<T>>()
```

<a id="sym-498429"></a>

## FaceFitting::SetFixedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 197 · function

```
void FaceFitting::SetFixedVertices(const std::vector<int> & fixedVertices)
```

Выполняет присваивание m->fixedVertices из fixedVertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–197

```
197 Записывает в m->fixedVertices значение fixedVertices
```

<a id="sym-498430"></a>

## FaceFitting::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 200 · function

```
void FaceFitting::LoadModelBinary(const std::string & patchModelBinaryFilepath)
```

AST · строки 200–209

```
202 Вызывает m->patchBlendModel.LoadModelBinary(patchModelBinaryFilepath)
203 Записывает в m->patchBlendModelState значение m->patchBlendModel.CreateOptimizationState()
204 Записывает в m->sourceBase значение Eigen::Matrix<T, 3, -1>::Zero(3, m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols())
205 Записывает в m->sourceOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols())
207 Записывает в m->isIdentityFit значение true
208 Вызывает m->UpdateDeformed()
```

<a id="sym-498431"></a>

## FaceFitting::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 212 · function

```
void FaceFitting::LoadModel(const std::string & identityModelFileOrData)
```

AST · строки 212–232

```
214 Объявляет — const bool isValidFile = FileExists(identityModelFileOrData);
215 Объявляет — std::string jsonString;
216 Если (isValidFile)
218   Записывает в jsonString значение ReadFile(identityModelFileOrData)
220 Иначе
222   Записывает в jsonString значение identityModelFileOrData
225 Вызывает m->patchBlendModel.LoadModel(jsonString)
226 Записывает в m->patchBlendModelState значение m->patchBlendModel.CreateOptimizationState()
227 Записывает в m->sourceBase значение Eigen::Matrix<T, 3, -1>::Zero(3, m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols())
228 Записывает в m->sourceOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols())
230 Записывает в m->isIdentityFit значение true
231 Вызывает m->UpdateDeformed()
```

<a id="sym-498432"></a>

## FaceFitting::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 235 · function

```
void FaceFitting::SetTopology(const Mesh<T> & mesh)
```

AST · строки 235–241

```
237 Вызывает CARBON_ASSERT(mesh.NumVertices() == m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols(), "input  mesh not compatible with identity model.")
239 Записывает в m->sourceMesh значение mesh
240 Вызывает m->sourceMesh.Triangulate()
```

<a id="sym-498433"></a>

## FaceFitting::SetSourceMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 244 · function

```
void FaceFitting::SetSourceMesh(const Mesh<T> & mesh)
```

AST · строки 244–257

```
246 Вызывает CARBON_ASSERT(mesh.NumVertices() == m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols(), "input source mesh not compatible with identity model.")
248 Записывает в m->sourceMesh значение mesh
249 Вызывает m->sourceMesh.Triangulate()
250 Записывает в m->isIdentityFit значение false
252 Записывает в m->sourceBase значение m->sourceMesh.Vertices()
253 Записывает в m->sourceOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, m->sourceMesh.NumVertices())
254 Вызывает m->UpdateDeformed()
256 Вызывает m->patchBlendModelState.ResetParameters(m->patchBlendModel)
```

<a id="sym-498434"></a>

## FaceFitting::SetSourceAndDeformedMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 260 · function

```
void FaceFitting::SetSourceAndDeformedMesh(const Mesh<T> & baseMesh,const Mesh<T> & deformedMesh)
```

AST · строки 260–275

```
262 Вызывает CARBON_ASSERT(baseMesh.NumVertices() == m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols(), "input base mesh not compatible with identity model.")
264 Вызывает CARBON_ASSERT(deformedMesh.NumVertices() == m->patchBlendModel.DeformedVertices(m->patchBlendModelState).cols(), "input base mesh not compatible with identity model.")
266 Записывает в m->sourceMesh значение baseMesh
267 Вызывает m->sourceMesh.Triangulate()
268 Записывает в m->isIdentityFit значение false
270 Записывает в m->sourceBase значение m->sourceMesh.Vertices()
271 Записывает в m->sourceOffsets значение deformedMesh.Vertices() - baseMesh.Vertices()
272 Вызывает m->UpdateDeformed()
274 Вызывает m->patchBlendModelState.ResetParameters(m->patchBlendModel)
```

<a id="sym-498435"></a>

## FaceFitting::SetModelFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 278 · function

```
void FaceFitting::SetModelFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

AST · строки 278–284

```
281 Вызывает m_fineFittingConfig["useModelOpticalFlow"].Set(true)
282 Вызывает m->modelFlowConstraints.SetFlowData(flowConstraintsData)
283 Вызывает m->modelFlowConstraints.SetFlowWeight(m_fineFittingConfig["modelFlowWeight"].template Value<T>())
```

<a id="sym-498436"></a>

## FaceFitting::HasModelFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 287 · function

```
bool FaceFitting::HasModelFlowConstraints() const
```

AST · строки 287–290

```
289 Возвращает m->modelFlowConstraints.FlowData().size() > 0
```

<a id="sym-498437"></a>

## FaceFitting::SetUVFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 293 · function

```
void FaceFitting::SetUVFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

AST · строки 293–299

```
296 Вызывает m_fineFittingConfig["useUVOpticalFlow"].Set(true)
297 Вызывает m->uvFlowConstraints.SetFlowData(flowConstraintsData)
298 Вызывает m->uvFlowConstraints.SetFlowWeight(m_fineFittingConfig["uvFlowWeight"].template Value<T>())
```

<a id="sym-498438"></a>

## FaceFitting::HasUVFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 302 · function

```
bool FaceFitting::HasUVFlowConstraints() const
```

AST · строки 302–305

```
304 Возвращает m->uvFlowConstraints.FlowData().size() > 0
```

<a id="sym-498439"></a>

## FaceFitting::SetGlobalUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 308 · function

```
void FaceFitting::SetGlobalUserDefinedLandmarkAndCurveWeights(const std::map<std::string,T> & userDefinedLandmarkAndCurveWeights)
```

AST · строки 308–319

```
311 Цикл — for (int i = 0; i < int(m->landmarkConstraints2d.size()); ++i)
313   Вызывает m->landmarkConstraints2d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights)
315 Цикл — for (int i = 0; i < int(m->landmarkConstraints3d.size()); ++i)
317   Вызывает m->landmarkConstraints3d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights)
```

<a id="sym-498440"></a>

## FaceFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 322 · function

```
void FaceFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights(const std::vector<std::map<std::string,T>> & userDefinedLandmarkAndCurveWeights)
```

AST · строки 322–338

```
325 Вызывает CARBON_ASSERT(m->landmarkConstraints2d.size() == userDefinedLandmarkAndCurveWeights.size(), "number of input weight instances does not align with number of landmark constraints")
327 Вызывает CARBON_ASSERT(m->landmarkConstraints3d.size() == userDefinedLandmarkAndCurveWeights.size(), "number of input weight instances does not align with number of landmark constraints")
330 Цикл — for (int i = 0; i < int(m->landmarkConstraints2d.size()); ++i)
332   Вызывает m->landmarkConstraints2d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights[i])
334 Цикл — for (int i = 0; i < int(m->landmarkConstraints3d.size()); ++i)
336   Вызывает m->landmarkConstraints3d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights[i])
```

<a id="sym-498441"></a>

## FaceFitting::SetEyeConstraintVertexWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 341 · function

```
void FaceFitting::SetEyeConstraintVertexWeights(const VertexWeights<T> & vertexWeightsLeftEye,const VertexWeights<T> & vertexWeightsRightEye)
```

AST · строки 341–345

```
343 Вызывает m->leftEyeballConstraints.SetInterfaceVertices(vertexWeightsLeftEye)
344 Вызывает m->rightEyeballConstraints.SetInterfaceVertices(vertexWeightsRightEye)
```

<a id="sym-498442"></a>

## FaceFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 348 · function

```
void FaceFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

AST · строки 348–352

```
350 Записывает в m->upperInnerLip значение maskUpperLip
351 Записывает в m->lowerInnerLip значение maskLowerLip
```

<a id="sym-498443"></a>

## FaceFitting::SetSelfCollisionVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 355 · function

```
void FaceFitting::SetSelfCollisionVertices(const std::vector<std::pair<std::vector<int>,std::vector<int>>> & selfCollisionMasks)
```

AST · строки 355–365

```
358 Вызывает m->selfCollisionConstraints.clear()
359 Перебор — for (const auto& [mask1, mask2] : selfCollisionMasks)
361   Вызывает m->selfCollisionConstraints.emplace_back(CollisionConstraints<T>())
362   Вызывает m->selfCollisionConstraints.back().SetSourceTopology(m->sourceMesh, mask1)
363   Вызывает m->selfCollisionConstraints.back().SetTargetTopology(m->sourceMesh, mask2)
```

<a id="sym-498444"></a>

## FaceFitting::SetStaticCollisionMasks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 368 · function

```
void FaceFitting::SetStaticCollisionMasks(const std::vector<std::tuple<std::vector<int>,Mesh<T>,std::vector<int>>> & staticCollisions)
```

AST · строки 368–379

```
371 Вызывает m->staticCollisionConstraints.clear()
372 Вызывает m->staticCollisionVertices.clear()
373 Перебор — for (const auto&[srcMask, targetMesh, targetMask] : staticCollisions)
375   Вызывает m->staticCollisionConstraints.emplace_back(CollisionConstraints<T>())
376   Вызывает m->staticCollisionConstraints.back().SetSourceTopology(m->sourceMesh, srcMask)
377   Вызывает m->staticCollisionConstraints.back().SetTargetTopology(targetMesh, targetMask)
```

<a id="sym-498445"></a>

## FaceFitting::SetStaticCollisionVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 382 · function

```
void FaceFitting::SetStaticCollisionVertices(const std::vector<Eigen::Matrix<T,3,-1>> & staticCollisionVertices)
```

AST · строки 382–389

```
384 Если (staticCollisionVertices.size() != m->staticCollisionConstraints.size())
386   Вызывает CARBON_CRITICAL("size of static collision vertices does not match nmber of static collision constraints")
388 Записывает в m->staticCollisionVertices значение staticCollisionVertices
```

<a id="sym-498446"></a>

## FaceFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 392 · function

```
void FaceFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

Выполняет присваивание m->meshLandmarks из meshLandmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–392

```
392 Записывает в m->meshLandmarks значение meshLandmarks
```

<a id="sym-498447"></a>

## FaceFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 395 · function

```
void FaceFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

AST · строки 395–408

```
397 Вызывает InitIcpConstraints(int(targetMeshes.size()))
399 Цикл — for (int i = 0; i < int(targetMeshes.size()); ++i)
401   Вызывает m->icpConstraints[i]->SetTargetMesh(targetMeshes[i])
402   Если (targetWeights.size() > 0)
404     Вызывает m->icpConstraints[i]->SetTargetWeights(targetWeights[i])
407 Вызывает m->constraintsDebugInfo.reset()
```

<a id="sym-498448"></a>

## FaceFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 411 · function

```
void FaceFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

AST · строки 411–423

```
413 Вызывает InitIcpConstraints(int(targetDepths.size()))
415 Цикл — for (size_t i = 0; i < targetDepths.size(); ++i)
417   Цикл — for (size_t j = 0; j < targetDepths[i].size(); ++j)
419     Вызывает m->icpConstraints[i]->AddTargetDepthAndNormals(targetDepths[i][j])
422 Вызывает m->constraintsDebugInfo.reset()
```

<a id="sym-498449"></a>

## FaceFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 426 · function

```
void FaceFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

AST · строки 426–452

```
429 Вызывает Init2DLandmarksConstraints(int(landmarks.size()))
431 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
433   Вызывает m->landmarkConstraints2d[i]->SetMeshLandmarks(m->meshLandmarks)
434   Вызывает m->landmarkConstraints2d[i]->SetTargetLandmarks(landmarks[i])
436   Перебор — for (const auto& [landmarkInstance, camera] : landmarks[i])
438     Вызывает m->lipClosure[i].Add(landmarkInstance, camera)
440   Если (m->lipClosure[i].Valid())
442     Вызывает m->lipClosureConstraints[i]->SetTopology(m->sourceMesh, m->upperInnerLip.NonzeroVertices(), m->meshLandmarks.InnerUpperLipContourLines(), m->lowerInnerLip.NonzeroVertices(), m->meshLandmarks.InnerLowerLipContourLines())
447     Вызывает m->lipClosureConstraints[i]->SetLipClosure(m->lipClosure[i])
451 Вызывает m->constraintsDebugInfo.reset()
```

<a id="sym-498450"></a>

## FaceFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 455 · function

```
void FaceFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

AST · строки 455–465

```
457 Вызывает Init3DLandmarksConstraints(int(landmarks.size()))
459 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
461   Вызывает m->landmarkConstraints3d[i]->SetMeshLandmarks(m->meshLandmarks)
462   Вызывает m->landmarkConstraints3d[i]->SetTargetLandmarks(landmarks[i])
464 Вызывает m->constraintsDebugInfo.reset()
```

<a id="sym-498451"></a>

## FaceFitting::CurrentMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 468 · function

```
const std::map<std::string,Eigen::Vector3<T>> FaceFitting::CurrentMeshLandmarks() const
```

AST · строки 468–479

```
470 Объявляет — const auto currentVertices = m->CurrentDeformed();
471 Объявляет — std::map<std::string, Eigen::Vector3<T>> meshPositions;
473 Перебор — for (const auto& [landmarkName, bc] : m->meshLandmarks.LandmarksBarycentricCoordinates())
475   Вызывает meshPositions.emplace(landmarkName, bc.template Evaluate<3>(currentVertices))
478 Возвращает meshPositions
```

<a id="sym-498452"></a>

## FaceFitting::CurrentMeshCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 482 · function

```
const std::map<std::string,std::vector<Eigen::Vector3<T>>> FaceFitting::CurrentMeshCurves() const
```

AST · строки 482–496

```
484 Объявляет — const auto currentVertices = m->CurrentDeformed();
485 Объявляет — std::map<std::string, std::vector<Eigen::Vector3<T>>> meshPositions;
486 Перебор — for (const auto& [curveName, bc] : m->meshLandmarks.MeshCurvesBarycentricCoordinates())
488   Объявляет — std::vector<Eigen::Vector3<T>> currentPoints;
489   Цикл — for (size_t i = 0; i < bc.size(); ++i)
491     Вызывает currentPoints.push_back(bc[i].template Evaluate<3>(currentVertices))
493   Вызывает meshPositions.emplace(curveName, currentPoints)
495 Возвращает meshPositions
```

<a id="sym-498453"></a>

## FaceFitting::SetCurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 499 · function

```
void FaceFitting::SetCurrentDeformedVertices(const Eigen::Matrix<T,3,-1> & deformedVertices)
```

AST · строки 499–505

```
501 Вызывает CARBON_ASSERT(deformedVertices.cols() == m->CurrentBase().cols(), "input deformed vertices must be compatible with identity model")
503 Записывает в m->sourceOffsets значение deformedVertices - m->CurrentBase()
504 Вызывает m->UpdateDeformed()
```

<a id="sym-498454"></a>

## FaceFitting::SetCurrentModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 508 · function

```
void FaceFitting::SetCurrentModelParameters(const Eigen::VectorXf & modelParameters)
```

AST · строки 508–515

```
510 Вызывает CARBON_ASSERT(m->patchBlendModelState.NumParameters() == modelParameters.size(), "input model parameters must be compatible with the identity model")
512 Записывает в m->isIdentityFit значение true
513 Вызывает m->patchBlendModelState.SetModelParameters(modelParameters)
514 Вызывает m->UpdateDeformed()
```

<a id="sym-498455"></a>

## FaceFitting::CurrentModelParameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 518 · function

```
const Eigen::VectorX<T> & FaceFitting::CurrentModelParameters() const
```

Возвращает результат m->patchBlendModelState.GetModelParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 518–521

```
520 Возвращает m->patchBlendModelState.GetModelParameters()
```

<a id="sym-498456"></a>

## FaceFitting::CurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 524 · function

```
const Eigen::Matrix<T,3,-1> & FaceFitting::CurrentDeformedVertices() const
```

Возвращает результат m->CurrentDeformed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 524–527

```
526 Возвращает m->CurrentDeformed()
```

<a id="sym-498457"></a>

## FaceFitting::LoadInitialCorrespondencesVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 530 · function

```
void FaceFitting::LoadInitialCorrespondencesVertices(const Eigen::Matrix<T,3,-1> & sourceVertices)
```

AST · строки 530–541

```
532 Если (sourceVertices.cols() > 0)
534   Если (sourceVertices.cols() != m->sourceMesh.NumVertices())
536     Вызывает CARBON_CRITICAL("incompatible number of vertices with source mesh")
539   Вызывает m->sourceMesh.SetVertices(sourceVertices)
```

<a id="sym-498458"></a>

## FaceFitting::SetEyeballMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 544 · function

```
void FaceFitting::SetEyeballMesh(const Mesh<T> & mesh)
```

AST · строки 544–548

```
546 Вызывает m->rightEyeballConstraints.SetEyeballMesh(mesh)
547 Вызывает m->leftEyeballConstraints.SetEyeballMesh(mesh)
```

<a id="sym-498459"></a>

## FaceFitting::SetFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 551 · function

```
void FaceFitting::SetFixedCorrespondenceData(const std::vector<std::shared_ptr<const fitting_tools::CorrespondenceData<T>>> & correspondenceData)
```

Выполняет присваивание m->fixedCorrespondenceData из correspondenceData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в m->fixedCorrespondenceData значение correspondenceData
```

<a id="sym-498460"></a>

## FaceFitting::ClearFixedCorrespondeceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 557 · function

```
void FaceFitting::ClearFixedCorrespondeceData()
```

Передаёт управление m->fixedCorrespondenceData.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает m->fixedCorrespondenceData.clear()
```

<a id="sym-498461"></a>

## FaceFitting::HasFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 563 · function

```
bool FaceFitting::HasFixedCorrespondenceData() const
```

AST · строки 563–566

```
565 Возвращает !m->fixedCorrespondenceData.empty()
```

<a id="sym-498462"></a>

## FaceFitting::SetupEyeballConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 569 · function

```
void FaceFitting::SetupEyeballConstraint(const Eigen::Matrix<T,3,-1> & leftEyeballVertices,const Eigen::Matrix<T,3,-1> & rightEyeballVertices)
```

AST · строки 569–581

```
571 Вызывает m->rightEyeballConstraints.SetRestPose(rightEyeballVertices, CurrentDeformedVertices())
572 Вызывает m->leftEyeballConstraints.SetRestPose(leftEyeballVertices, CurrentDeformedVertices())
574 Объявляет — const T eyeballWeight = m_fineFittingConfig["eyeballWeight"].template Value<T>();
575 Объявляет — Configuration config = m->leftEyeballConstraints.GetConfiguration();
576 Вызывает config["eyeball"].Set(eyeballWeight)
578 Вызывает m->leftEyeballConstraints.SetConfiguration(config)
579 Вызывает m->rightEyeballConstraints.SetConfiguration(config)
580 Вызывает m_fineFittingConfig["useEyeballConstraint"].Set(true)
```

<a id="sym-498463"></a>

## FaceFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 584 · function

```
Affine<T,3,3> FaceFitting::RegisterRigid(const Affine<T,3,3> & source2target,const VertexWeights<T> & searchWeights,int numIterations,int scanFrame)
```

AST · строки 584–677

```
586 Вызывает CARBON_PRECONDITION(!source2target.HasScaling(), "the source2target transformation cannot contain any scaling component")
588 Объявляет — std::vector<Eigen::VectorX<T>> knownCorrespondencesWeights;
589 Если (!m->fixedCorrespondenceData.empty())
591   Цикл — for (int i = 0; i < (int)m->fixedCorrespondenceData.size(); ++i)
593     Вызывает knownCorrespondencesWeights.push_back(Eigen::VectorX<T>::Ones(m->fixedCorrespondenceData[i]->srcIDs.size()))
597 Объявляет — DeformationModelRigid<T> deformationModelRigid;
599 Вызывает deformationModelRigid.SetRigidTransformation(source2target)
600 Вызывает deformationModelRigid.SetVertices(m->CurrentDeformed())
602 Вызывает UpdateIcpConfiguration(m_rigidFittingConfig)
603 Объявляет — const T landmarksWeights2D = m_rigidFittingConfig["landmarksWeight"].template Value<T>();
604 Объявляет — const T landmarksWeights3D = m_rigidFittingConfig["3DlandmarksWeight"].template Value<T>();
606 Вызывает m->icpConstraints[scanFrame]->SetSourceWeights(searchWeights)
607 Вызывает m->icpConstraints[scanFrame]->ClearPreviousCorrespondences()
609 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
610 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
612 Если (!use3dLandmarks && !use2dLandmarks)
614   Вызывает LOG_WARNING("No landmark constraints set for rigid face fitting.")
617 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
619 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context); if (m->fixedCorrespondenceData.empty()) { if (context || !m->icpConstraints[scanFrame]->HasCorrespondences()) { currentMesh.SetVertices(transformedVertices.Matrix()); currentMesh.CalculateVertexNormals(); } m->icpConstraints[scanFrame]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false); cost.Add(m->icpConstraints[scanFrame]->EvaluateICP(transformedVertices), T(1)); } else { if (m->fixedCorrespondenceData[scanFrame]) { DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices, m->fixedCorrespondenceData[scanFrame]->srcIDs); Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[scanFrame]->EvaluateTargetBCs(m->icpConstraints[scanFrame]->TargetMesh()->Vertices()); cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[scanFrame], T(1)), T(1)); } else { LOG_ERROR("No set correspondences for frame {}", scanFrame); } } if (use2dLandmarks && (landmarksWeights2D > 0)) { cost.Add(m->landmarkConstraints2d[scanFrame]->EvaluateLandmarks(transformedVertices), landmarksWeights2D); } if (use3dLandmarks && (landmarksWeights3D > 0)) { cost.Add(m->landmarkConstraints3d[scanFrame]->EvaluateLandmarks(transformedVertices), landmarksWeights3D); } return cost.CostToDiffData(); };
664 Объявляет — GaussNewtonSolver<T> solver;
665 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
666 Если (solver.Solve(evaluationFunction, numIterations))
668   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
669   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
670   Вызывает m->constraintsDebugInfo.reset()
672 Иначе
674   Вызывает LOG_WARNING("could not solve optimization problem")
676 Возвращает deformationModelRigid.RigidTransformation()
```

<a id="sym-498464"></a>

## FaceFitting::RegisterRigid::__anon2e1217db0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 620 · function

```
FaceFitting::RegisterRigid::__anon2e1217db0102(Context<T>* context)
```

Лямбда AST · строки 620–662

```
619 Захват лямбды — [&]
621 Объявляет — Cost<T> cost;
623 Объявляет — const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context);
625 Если (m->fixedCorrespondenceData.empty())
627   Если (context || !m->icpConstraints[scanFrame]->HasCorrespondences())
629     Вызывает currentMesh.SetVertices(transformedVertices.Matrix())
630     Вызывает currentMesh.CalculateVertexNormals()
632   Вызывает m->icpConstraints[scanFrame]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false)
633   Вызывает cost.Add(m->icpConstraints[scanFrame]->EvaluateICP(transformedVertices), T(1))
635 Иначе
637   Если (m->fixedCorrespondenceData[scanFrame])
639     Объявляет — DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices, m->fixedCorrespondenceData[scanFrame]->srcIDs);
640     Объявляет — Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[scanFrame]->EvaluateTargetBCs(m->icpConstraints[scanFrame]->TargetMesh()->Vertices());
641     Вызывает cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[scanFrame], T(1)), T(1))
646   Иначе
648     Вызывает LOG_ERROR("No set correspondences for frame {}", scanFrame)
652 Если (use2dLandmarks && (landmarksWeights2D > 0))
654   Вызывает cost.Add(m->landmarkConstraints2d[scanFrame]->EvaluateLandmarks(transformedVertices), landmarksWeights2D)
656 Если (use3dLandmarks && (landmarksWeights3D > 0))
658   Вызывает cost.Add(m->landmarkConstraints3d[scanFrame]->EvaluateLandmarks(transformedVertices), landmarksWeights3D)
661 Возвращает cost.CostToDiffData()
```

<a id="sym-498465"></a>

## FaceFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 680 · function

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterRigid(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations)
```

AST · строки 680–693

```
684 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
686 Объявляет — std::vector<Affine<T, 3, 3>> outSource2Target(source2target.size());
687 Цикл — for (int frame = 0; frame < int(m->icpConstraints.size()); ++frame)
689   Записывает в outSource2Target[frame] значение RegisterRigid(source2target[frame], searchWeights, numIterations, frame)
692 Возвращает outSource2Target
```

<a id="sym-498466"></a>

## FaceFitting::ResetNonrigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 696 · function

```
void FaceFitting::ResetNonrigid()
```

AST · строки 696–700

```
698 Вызывает m->patchBlendModelState.ResetParameters(m->patchBlendModel)
699 Вызывает ResetFine()
```

<a id="sym-498467"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 703 · function

```
void ParallelAtALowerAdd(Eigen::Matrix<T,-1,-1> & AtA,const SparseMatrix<T> & A,int offset,TaskThreadPool * threadPool)
```

AST · строки 703–747

```
705 Если (threadPool && (A.rows() > 1000))
707   Объявляет — const int numSplits = int(threadPool->NumThreads());
708   Объявляет — std::vector<Eigen::Matrix<T, -1, -1>> AtA_vec(numSplits);
709   Объявляет — auto sparseAtA = [&](int start, int end) { for (int split = start; split < end; ++split) { AtA_vec[split] = Eigen::Matrix<T, -1, -1>::Zero(A.cols(), A.cols()); const Eigen::Index rstart = A.rows() / numSplits * split; const Eigen::Index rend = (split < numSplits - 1) ? (rstart + A.rows() / numSplits) : A.rows(); for (Eigen::Index r = rstart; r < rend; ++r) { for (typename SparseMatrix<T>::InnerIterator it(A, r); it; ++it) { for (typename SparseMatrix<T>::InnerIterator it2 = it; it2; ++it2) { AtA_vec[split](it2.col(), it.col()) += it.value() * it2.value(); } } } } };
728   Вызывает threadPool->AddTaskRangeAndWait(numSplits, sparseAtA)
729   Цикл — for (int k = 0; k < numSplits; ++k)
731     Обновляет AtA.block(offset, offset, A.cols(), A.cols()).noalias() операцией += с AtA_vec[k]
734 Иначе
736   Цикл — for (Eigen::Index r = 0; r < A.rows(); ++r)
738     Цикл — for (typename SparseMatrix<T>::InnerIterator it(A, r); it; ++it)
740       Цикл — for (typename SparseMatrix<T>::InnerIterator it2 = it; it2; ++it2)
742         Обновляет AtA(it2.col() + offset, it.col() + offset) операцией += с it.value() * it2.value()
```

<a id="sym-498468"></a>

## ParallelAtALowerAdd::__anon2e1217db0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 710 · function

```
ParallelAtALowerAdd::__anon2e1217db0202(int start, int end)
```

Лямбда AST · строки 710–727

```
709 Захват лямбды — [&]
711 Цикл — for (int split = start; split < end; ++split)
713   Записывает в AtA_vec[split] значение Eigen::Matrix<T, -1, -1>::Zero(A.cols(), A.cols())
714   Объявляет — const Eigen::Index rstart = A.rows() / numSplits * split;
715   Объявляет — const Eigen::Index rend = (split < numSplits - 1) ? (rstart + A.rows() / numSplits) : A.rows();
716   Цикл — for (Eigen::Index r = rstart; r < rend; ++r)
718     Цикл — for (typename SparseMatrix<T>::InnerIterator it(A, r); it; ++it)
720       Цикл — for (typename SparseMatrix<T>::InnerIterator it2 = it; it2; ++it2)
722         Обновляет AtA_vec[split](it2.col(), it.col()) операцией += с it.value() * it2.value()
```

<a id="sym-498469"></a>

## ApplyVertexConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 750 · function

```
void ApplyVertexConstraints(const VertexConstraints<T,ResidualSize,NumConstraintVertices> & vertexContraints,const rt::LinearVertexModel<T> & vertices,const SparseMatrix<T> & verticesModelJacobian,Eigen::Matrix<T,-1,-1> & AtA,Eigen::VectorX<T> & Atb,int rigidIndex,TaskThreadPool * threadPool)
```

AST · строки 750–783

```
758 Если (vertexContraints.NumberOfConstraints() > 0)
761   Объявляет — const int numModelParams = int(verticesModelJacobian.cols());
762   Объявляет — SparseMatrix<T> jacobian;
763   Вызывает SparseMatrixMultiply(vertexContraints.SparseJacobian(vertices.NumVertices()), false, verticesModelJacobian, false, jacobian)
768   Вызывает ParallelAtALowerAdd(AtA, jacobian, /*offset=*/0, threadPool)
769   Обновляет Atb.segment(0, numModelParams).noalias() операцией += с -jacobian.transpose() * vertexContraints.Residual()
772   Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> vertexContraintsJacobian;
773   Объявляет — const auto rmJacobian = vertexContraints.EvaluateJacobian(vertices.Modes(rt::LinearVertexModel<T>::EvaluationMode::RIGID), vertexContraintsJacobian);
775   Обновляет AtA.block(numModelParams + 6 * rigidIndex, numModelParams + 6 * rigidIndex, 6, 6).template triangularView<Eigen::Lower>() операцией += с rmJacobian.transpose() * rmJacobian
777   Обновляет Atb.segment(numModelParams + 6 * rigidIndex, 6).noalias() операцией += с -rmJacobian.transpose() * vertexContraints.Residual()
781   Обновляет AtA.block(numModelParams + 6 * rigidIndex, 0, 6, numModelParams) операцией += с (jacobian.transpose() * rmJacobian).transpose()
```

<a id="sym-498470"></a>

## FaceFitting::RegisterNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 786 · function

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterNonRigid(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations)
```

AST · строки 786–1083

```
790 Вызывает CARBON_PRECONDITION(m->patchBlendModel.NumPatches() > 0, "no identity model - first load model before nonrigid registration")
792 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
797 Объявляет — const Eigen::Matrix<T, 3, -1> previousVertices = m->CurrentDeformed();
799 Объявляет — std::vector<QRigidMotion<T>> qrms(source2target.size());
800 Цикл — for (int i = 0; i < int(qrms.size()); ++i)
803   Записывает в qrms[i] значение source2target[i].Matrix()
806 Вызывает m->patchBlendModelState.SetOptimizeScale(m_modelFittingConfig["optimizeScale"].template Value<bool>())
807 Объявляет — const T modelRegularization = m_modelFittingConfig["modelRegularization"].template Value<T>();
808 Объявляет — const T patchSmoothness = m_modelFittingConfig["patchSmoothness"].template Value<T>();
810 Вызывает Update2DLandmarkConfiguration(m_modelFittingConfig)
811 Вызывает Update3DLandmarkConfiguration(m_modelFittingConfig)
812 Вызывает UpdateLipClosureConfiguration(m_modelFittingConfig)
813 Вызывает UpdateIcpConfiguration(m_modelFittingConfig)
814 Вызывает UpdateIcpWeights(searchWeights)
816 Объявляет — const T lipClosureWeight = m_modelFittingConfig["lipClosureWeight"].template Value<T>();
818 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
819 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
820 Объявляет — const bool useLipClosure = !m->lipClosureConstraints.empty() && lipClosureWeight > T(0);
824 Объявляет — const int numModelParams = m->patchBlendModelState.NumParameters();
825 Объявляет — const int numTotalParameters = numModelParams + int(qrms.size()) * 6;
826 Объявляет — Eigen::Matrix<T, -1, -1> AtA(numTotalParameters, numTotalParameters);
827 Объявляет — Eigen::VectorX<T> Atb(numTotalParameters);
828 Объявляет — Eigen::Matrix<T, 3, -1> faceNormals;
830 Вызывает m->sourceMesh.CalculateVertexNormals(m->sourceMesh.Vertices(), faceNormals, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/false)
834 Если (useLipClosure)
836   Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
838     Объявляет — const Eigen::Transform<T, 3, Eigen::Affine> toFace(qrms[i].ToEigenTransform());
839     Вызывает m->lipClosureConstraints[i]->CalculateLipClosureData(m->CurrentDeformed(), faceNormals, Eigen::Transform<T, 3, Eigen::Affine>::Identity(), /*useLandmarks=*/true, toFace.inverse())
847 Объявляет — struct OptData { rt::LinearVertexModel<T> verticesModel; struct OptVertexConstraints { VertexConstraints<T, 3, 1> point2PointVertexConstraints; VertexConstraints<T, 1, 1> point2SurfaceVertexConstraints; VertexConstraints<T, 2, 3> landmarksVertexConstraints; VertexConstraints<T, 1, 3> curvesVertexConstraints; VertexConstraints<T, 1, 2> innerLipVertexConstraints; VertexConstraints<T, 3, 3> landmarksVertexConstraints3d; VertexConstraints<T, 2, 3> curvesVertexConstraints3d; VertexConstraints<T, 3, 1> lipClosureVertexConstraints; }; std::vector<OptVertexConstraints> constraints; OptData(size_t numFrames) : constraints(numFrames) {} void Clear() { for (size_t i = 0; i < constraints.size(); ++i) { constraints[i].point2PointVertexConstraints.Clear(); constraints[i].point2SurfaceVertexConstraints.Clear(); constraints[i].landmarksVertexConstraints.Clear(); constraints[i].curvesVertexConstraints.Clear(); constraints[i].innerLipVertexConstraints.Clear(); constraints[i].landmarksVertexConstraints3d.Clear(); constraints[i].curvesVertexConstraints3d.Clear(); constraints[i].lipClosureVertexConstraints.Clear(); } } } optData(qrms.size());
883 Вызывает optData.verticesModel.Create(previousVertices, Eigen::Matrix<T, -1, -1, Eigen::RowMajor>(previousVertices.size(), 0))
903 Цикл — for (int iter = 0; iter < numIterations; ++iter)
905   Вызывает AtA.setZero()
906   Вызывает Atb.setZero()
907   Вызывает optData.Clear()
908   Объявляет — Context<T> context;
909   Объявляет — const auto [stabilizedVertices, modelConstraints] = m->patchBlendModel.EvaluateVerticesAndConstraints(&context, m->patchBlendModelState, modelRegularization, patchSmoothness);
910   Объявляет — const SparseMatrix<T>& verticesModelJacobian = *(stabilizedVertices.Jacobian().AsSparseMatrix());
911   Вызывает optData.verticesModel.Create(stabilizedVertices.Matrix(), Eigen::Matrix<T, -1, -1, Eigen::RowMajor>(stabilizedVertices.Size(), 0))
914   Вызывает m->sourceMesh.CalculateVertexNormals(optData.verticesModel.Base(), faceNormals, VertexNormalComputationType::AreaWeighted, /*stableNormalize=*/false)
921   Объявляет — const auto diffData = modelConstraints.CostToDiffData();
922   Объявляет — const auto& J = *(diffData.Jacobian().AsSparseMatrix());
923   Вызывает ParallelAtALowerAdd(AtA, J, /*offset=*/0, m->globalThreadPool.get())
924   Обновляет Atb.segment(0, numModelParams) операцией += с -J.transpose() * diffData.Value()
927   Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
929     Вызывает m->icpConstraints[i]->SetupConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), faceNormals, optData.constraints[i].point2SurfaceVertexConstraints, optData.constraints[i].point2PointVertexConstraints)
934     Вызывает ApplyVertexConstraints(optData.constraints[i].point2PointVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
941     Вызывает ApplyVertexConstraints(optData.constraints[i].point2SurfaceVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
949     Если (use2dLandmarks)
951       Вызывает m->landmarkConstraints2d[i]->SetupLandmarkConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), &m->meshLandmarks, LandmarkConstraintsBase<T>::MeshType::Face, optData.constraints[i].landmarksVertexConstraints)
956       Вызывает m->landmarkConstraints2d[i]->SetupCurveConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), &m->meshLandmarks, LandmarkConstraintsBase<T>::MeshType::Face, optData.constraints[i].curvesVertexConstraints)
961       Вызывает m->landmarkConstraints2d[i]->SetupInnerLipConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), faceNormals, &m->meshLandmarks, optData.constraints[i].innerLipVertexConstraints)
966       Вызывает ApplyVertexConstraints(optData.constraints[i].landmarksVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
973       Вызывает ApplyVertexConstraints(optData.constraints[i].curvesVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
980       Вызывает ApplyVertexConstraints(optData.constraints[i].innerLipVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
989     Если (use3dLandmarks)
991       Вызывает m->landmarkConstraints3d[i]->SetupLandmarkConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), &m->meshLandmarks, LandmarkConstraintsBase<T>::MeshType::Face, optData.constraints[i].landmarksVertexConstraints3d)
996       Вызывает m->landmarkConstraints3d[i]->SetupCurveConstraints(qrms[i].ToEigenTransform(), optData.verticesModel.Base(), &m->meshLandmarks, LandmarkConstraintsBase<T>::MeshType::Face, optData.constraints[i].curvesVertexConstraints3d)
1001       Вызывает ApplyVertexConstraints(optData.constraints[i].landmarksVertexConstraints3d, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
1008       Вызывает ApplyVertexConstraints(optData.constraints[i].curvesVertexConstraints3d, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
1017     Если (useLipClosure)
1019       Вызывает m->lipClosureConstraints[i]->EvaluateLipClosure(optData.verticesModel.Base(), optData.constraints[i].lipClosureVertexConstraints)
1021       Вызывает ApplyVertexConstraints(optData.constraints[i].lipClosureVertexConstraints, optData.verticesModel, verticesModelJacobian, AtA, Atb, i, m->globalThreadPool.get())
1031   Объявляет — const Eigen::VectorX<T> dx = (AtA + Eigen::Matrix<T, -1, -1>::Identity(AtA.rows(), AtA.cols()) * T(0.01)).template selfadjointView<Eigen::Lower>().llt().solve(Atb);
1035   Объявляет — bool isFinite = true;
1036   Цикл — for (Eigen::Index i = 0; i < dx.size(); ++i)
1038     Обновляет isFinite операцией &= с std::isfinite(dx[i])
1040   Если (!isFinite)
1042     Вызывает LOG_WARNING("solve results in invalid values - abort")
1043     Выходит из ближайшего цикла или switch — break;
1047   Вызывает context.Update(dx.segment(0, numModelParams))
1048   Вызывает m->patchBlendModelState.BakeRotationLinearization()
1050   Цикл — for (size_t i = 0; i < qrms.size(); ++i)
1052     Объявляет — const int offset = numModelParams + 6 * int(i);
1053     Обновляет qrms[i].t операцией += с qrms[i].q._transformVector(dx.segment(offset + 3, 3))
1054     Записывает в qrms[i].q значение (qrms[i].q * Eigen::Quaternion<T>(1.0f, dx[offset + 0], dx[offset + 1], dx[offset + 2])).normalized()
1063 Объявляет — const Eigen::Matrix<T, 3, -1> newVertices = m->patchBlendModel.DeformedVertices(m->patchBlendModelState);
1064 Объявляет — const Affine<T, 3, 3> new2prev = Procrustes<T, 3>::AlignRigid(newVertices, previousVertices);
1065 Вызывает m->patchBlendModelState.TransformPatches(new2prev)
1066 Цикл — for (int i = 0; i < int(qrms.size()); ++i)
1068   Записывает в qrms[i] значение QRigidMotion<T>(qrms[i].ToEigenTransform().matrix() * new2prev.Inverse().Matrix())
1072 Вызывает m->sourceOffsets.setZero()
1073 Записывает в m->isIdentityFit значение true
1074 Вызывает m->UpdateDeformed()
1076 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms(qrms.size());
1077 Цикл — for (int i = 0; i < int(qrms.size()); ++i)
1079   Записывает в updatedTransforms[i] значение Affine<T, 3, 3>(qrms[i].ToEigenTransform().matrix())
1082 Возвращает updatedTransforms
```

<a id="sym-498471"></a>

## FaceFitting::RegisterNonRigid::OptData::OptData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 863 · function

```
FaceFitting::RegisterNonRigid::OptData::OptData(size_t numFrames)
```

AST · строки 863–865

```
864 Инициализирует — : constraints(numFrames)
865 Пустое тело функции.
```

<a id="sym-498472"></a>

## FaceFitting::RegisterNonRigid::OptData::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 867 · function

```
void FaceFitting::RegisterNonRigid::OptData::Clear()
```

AST · строки 867–880

```
869 Цикл — for (size_t i = 0; i < constraints.size(); ++i)
871   Вызывает constraints[i].point2PointVertexConstraints.Clear()
872   Вызывает constraints[i].point2SurfaceVertexConstraints.Clear()
873   Вызывает constraints[i].landmarksVertexConstraints.Clear()
874   Вызывает constraints[i].curvesVertexConstraints.Clear()
875   Вызывает constraints[i].innerLipVertexConstraints.Clear()
876   Вызывает constraints[i].landmarksVertexConstraints3d.Clear()
877   Вызывает constraints[i].curvesVertexConstraints3d.Clear()
878   Вызывает constraints[i].lipClosureVertexConstraints.Clear()
```

<a id="sym-498473"></a>

## FaceFitting::ResetFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1086 · function

```
void FaceFitting::ResetFine()
```

AST · строки 1086–1090

```
1088 Вызывает m->sourceOffsets.setZero()
1089 Вызывает m->UpdateDeformed()
```

<a id="sym-498474"></a>

## FaceFitting::RegisterFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1093 · function

```
std::vector<Affine<T,3,3>> FaceFitting::RegisterFine(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations)
```

AST · строки 1093–1358

```
1097 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
1098 Объявляет — std::vector<Eigen::VectorX<T>> knownCorrespondencesWeights;
1099 Если (!m->fixedCorrespondenceData.empty())
1101   Цикл — for (int i = 0; i < (int)m->fixedCorrespondenceData.size(); ++i)
1103     Вызывает knownCorrespondencesWeights.push_back(Eigen::VectorX<T>::Ones(m->fixedCorrespondenceData[i]->srcIDs.size()))
1107 Объявляет — std::vector<AffineVariable<QuaternionVariable<T>>> face2scanTransformVariables(source2target.size());
1108 Объявляет — const bool optimizePose = m_fineFittingConfig["optimizePose"].template Value<bool>();
1109 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
1111   Вызывает face2scanTransformVariables[i].SetAffine(source2target[i])
1112   Вызывает face2scanTransformVariables[i].MakeConstant(!optimizePose, !optimizePose)
1115 Объявляет — DeformationModelVertex<T> deformationModelVertex;
1116 Вызывает deformationModelVertex.SetMeshTopology(m->sourceMesh)
1117 Вызывает deformationModelVertex.SetRestVertices(m->CurrentBase())
1118 Вызывает deformationModelVertex.SetVertexOffsets(m->sourceOffsets)
1119 Вызывает deformationModelVertex.SetRigidTransformation(Affine<T, 3, 3>())
1120 Если (m_fineFittingConfig["fixVertices"].template Value<bool>())
1122   Вызывает deformationModelVertex.MakeVerticesConstant(m->fixedVertices)
1127 Объявляет — Configuration config = deformationModelVertex.GetConfiguration();
1128 Вызывает config["optimizePose"].Set(false)
1129 Записывает в config["vertexOffsetRegularization"] значение m_fineFittingConfig["vertexOffsetRegularization"]
1130 Записывает в config["projectiveStrain"] значение m_fineFittingConfig["projectiveStrain"]
1131 Записывает в config["greenStrain"] значение m_fineFittingConfig["greenStrain"]
1132 Записывает в config["quadraticBending"] значение m_fineFittingConfig["quadraticBending"]
1133 Записывает в config["dihedralBending"] значение m_fineFittingConfig["dihedralBending"]
1134 Записывает в config["vertexLaplacian"] значение m_fineFittingConfig["vertexLaplacian"]
1135 Вызывает deformationModelVertex.SetConfiguration(config)
1137 Вызывает Update2DLandmarkConfiguration(m_fineFittingConfig)
1138 Вызывает Update3DLandmarkConfiguration(m_fineFittingConfig)
1139 Вызывает UpdateLipClosureConfiguration(m_fineFittingConfig)
1140 Вызывает UpdateIcpConfiguration(m_fineFittingConfig)
1141 Вызывает UpdateIcpWeights(searchWeights)
1143 Вызывает m->modelFlowConstraints.SetFlowWeight(m_fineFittingConfig["modelFlowWeight"].template Value<T>())
1144 Вызывает m->uvFlowConstraints.SetFlowWeight(m_fineFittingConfig["uvFlowWeight"].template Value<T>())
1146 Объявляет — const T eyeballWeight = m_fineFittingConfig["eyeballWeight"].template Value<T>();
1147 Объявляет — Configuration eyeballConfig = m->leftEyeballConstraints.GetConfiguration();
1148 Вызывает eyeballConfig["eyeball"].Set(eyeballWeight)
1149 Вызывает m->leftEyeballConstraints.SetConfiguration(eyeballConfig)
1150 Вызывает m->rightEyeballConstraints.SetConfiguration(eyeballConfig)
1152 Объявляет — const T collisionWeight = m_fineFittingConfig["collisionWeight"].template Value<T>();
1153 Объявляет — const T lipClosureWeight = m_fineFittingConfig["lipClosureWeight"].template Value<T>();
1155 Объявляет — bool useInitialCorrespondences = true;
1156 Объявляет — bool firstCall = true;
1157 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
1158 Объявляет — Eigen::Matrix<T, 3, -1> baseVertices;
1159 Объявляет — const bool sampleScan = m_fineFittingConfig["sampleScan"].template Value<bool>();
1160 Объявляет — const bool useModelFlow = m_fineFittingConfig["useModelOpticalFlow"].template Value<bool>();
1161 Объявляет — const bool useUvFlow = m_fineFittingConfig["useUVOpticalFlow"].template Value<bool>();
1162 Объявляет — const bool useEyeballConstraint = m_fineFittingConfig["useEyeballConstraint"].template Value<bool>();
1163 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
1164 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
1165 Объявляет — const bool useLipClosure = !m->lipClosureConstraints.empty() && lipClosureWeight > T(0);
1167 Если (!use3dLandmarks && !use2dLandmarks)
1169   Вызывает LOG_WARNING("No landmark constraints set for fine face fitting.")
1172 Объявляет — std::vector<std::shared_ptr<const typename CollisionConstraints<T>::Data>> selfCollisionConstraintsData;
1173 Объявляет — std::vector<std::shared_ptr<const typename CollisionConstraints<T>::Data>> staticCollisionConstraintsData;
1175 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const auto [stabilizedVertices, _] = deformationModelVertex.EvaluateBothStabilizedAndTransformedVertices(context); std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices; for (auto& transformVar : face2scanTransformVariables) { DiffDataAffine<T, 3, 3> diffFace2ScanTransform = transformVar.EvaluateAffine(context); transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices)); } for (int i = 0; i < int(m->icpConstraints.size()); ++i) { if (!m->fixedCorrespondenceData.empty()) { if (m->fixedCorrespondenceData[i]) { DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices[i], m->fixedCorrespondenceData[i]->srcIDs); Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[i]->EvaluateTargetBCs(m->icpConstraints[i]->TargetMesh()->Vertices()); cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[i], T(1)),T(1)); } else { LOG_ERROR("No set correspondences for frame {}", i); } } else { if (context || firstCall) { if (useInitialCorrespondences) { currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed())); } else { currentMesh.SetVertices(transformedVertices[i].Matrix()); } currentMesh.CalculateVertexNormals(); if (context) { // when we use a Jacobian then we have an update step, and then we should not use the initial // correspondences useInitialCorrespondences = false; } m->icpConstraints[i]->SetupCorrespondences(currentMesh, sampleScan); } Cost<T> icpResidual = m->icpConstraints[i]->EvaluateICP(transformedVertices[i]); if (icpResidual.Size() > 0) { // resize the "energy of the ICP constraints" to be the same whether model or scan are sampled cost.Add(std::move(icpResidual), (T(1) / T(icpResidual.Size()) * T(96196)) / T(m->icpConstraints.size())); } } if (use2dLandmarks) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks) { cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (useLipClosure && (i == 0)) { if (context) { const Eigen::Transform<T, 3, Eigen::Affine> toFace(face2scanTransformVariables[i].Affine().Matrix()); m->lipClosureConstraints[i]->CalculateLipClosureData(currentMesh.Vertices(), currentMesh.VertexNormals(), Eigen::Transform<T, 3, Eigen::Affine>::Identity(), /*useLandmarks=*/true, toFace.inverse()); } VertexConstraints<T, 3, 1> vertexConstraints; m->lipClosureConstraints[i]->EvaluateLipClosure(currentMesh.Vertices(), vertexConstraints); if (context || (baseVertices.size() == 0)) { baseVertices = currentMesh.Vertices(); } cost.Add(ApplyVertexConstraints(transformedVertices[i], baseVertices, vertexConstraints), T(1), "lip closure"); } if (i == 0) { if (useModelFlow) { cost.Add(m->modelFlowConstraints.Evaluate(transformedVertices[i]), T(1)); } if (useUvFlow) { cost.Add(m->uvFlowConstraints.Evaluate(transformedVertices[i]), T(1)); } } } if (collisionWeight > 0) { if (context || firstCall) { selfCollisionConstraintsData.clear(); for (const auto& contraints : m->selfCollisionConstraints) { selfCollisionConstraintsData.push_back(contraints.CalculateCollisions(stabilizedVertices.Matrix(), stabilizedVertices.Matrix())); } staticCollisionConstraintsData.clear(); for (size_t j = 0; j < std::min(m->staticCollisionConstraints.size(), m->staticCollisionVertices.size()); ++j) { staticCollisionConstraintsData.push_back(m->staticCollisionConstraints[j].CalculateCollisions( stabilizedVertices.Matrix(), m-> staticCollisionVertices[j])); } } for (const auto& constraintsData : selfCollisionConstraintsData) { if (constraintsData) { cost.Add(constraintsData->Evaluate(stabilizedVertices, stabilizedVertices), collisionWeight); } } for (size_t j = 0; j < staticCollisionConstraintsData.size(); ++j) { if (staticCollisionConstraintsData[j]) { cost.Add(staticCollisionConstraintsData[j]->Evaluate(stabilizedVertices, m->staticCollisionVertices[j]), collisionWeight); } } } else { selfCollisionConstraintsData.clear(); staticCollisionConstraintsData.clear(); } if (useEyeballConstraint) { cost.Add(m->rightEyeballConstraints.EvaluateEyeballConstraints(stabilizedVertices), T(1)); cost.Add(m->leftEyeballConstraints.EvaluateEyeballConstraints(stabilizedVertices), T(1)); } cost.Add(deformationModelVertex.EvaluateModelConstraints(context), T(1)); firstCall = false; return cost.CostToDiffData(); };
1337 Объявляет — GaussNewtonSolver<T> solver;
1338 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
1339 Если (solver.Solve(evaluationFunction, numIterations))
1341   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
1342   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
1343   Записывает в m->sourceOffsets значение deformationModelVertex.VertexOffsets()
1344   Вызывает m->UpdateDeformed()
1346 Иначе
1348   Вызывает LOG_WARNING("could not solve optimization problem")
1351 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms(face2scanTransformVariables.size());
1352 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
1354   Записывает в updatedTransforms[i] значение face2scanTransformVariables[i].Affine()
1357 Возвращает updatedTransforms
```

<a id="sym-498475"></a>

## FaceFitting::RegisterFine::__anon2e1217db0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1176 · function

```
FaceFitting::RegisterFine::__anon2e1217db0302(Context<T>* context)
```

Лямбда AST · строки 1176–1335

```
1175 Захват лямбды — [&]
1177 Объявляет — Cost<T> cost;
1179 Объявляет — const auto [stabilizedVertices, _] = deformationModelVertex.EvaluateBothStabilizedAndTransformedVertices(context);
1180 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices;
1182 Перебор — for (auto& transformVar : face2scanTransformVariables)
1184   Объявляет — DiffDataAffine<T, 3, 3> diffFace2ScanTransform = transformVar.EvaluateAffine(context);
1185   Вызывает transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices))
1188 Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
1190   Если (!m->fixedCorrespondenceData.empty())
1192     Если (m->fixedCorrespondenceData[i])
1194       Объявляет — DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices[i], m->fixedCorrespondenceData[i]->srcIDs);
1195       Объявляет — Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[i]->EvaluateTargetBCs(m->icpConstraints[i]->TargetMesh()->Vertices());
1196       Вызывает cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[i], T(1)),T(1))
1201     Иначе
1203       Вызывает LOG_ERROR("No set correspondences for frame {}", i)
1206   Иначе
1208     Если (context || firstCall)
1210       Если (useInitialCorrespondences)
1212         Вызывает currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed()))
1214       Иначе
1216         Вызывает currentMesh.SetVertices(transformedVertices[i].Matrix())
1218       Вызывает currentMesh.CalculateVertexNormals()
1219       Если (context)
1223         Записывает в useInitialCorrespondences значение false
1226       Вызывает m->icpConstraints[i]->SetupCorrespondences(currentMesh, sampleScan)
1229     Объявляет — Cost<T> icpResidual = m->icpConstraints[i]->EvaluateICP(transformedVertices[i]);
1230     Если (icpResidual.Size() > 0)
1233       Вызывает cost.Add(std::move(icpResidual), (T(1) / T(icpResidual.Size()) * T(96196)) / T(m->icpConstraints.size()))
1237   Если (use2dLandmarks)
1239     Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
1241   Если (use3dLandmarks)
1243     Вызывает cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
1246   Если (useLipClosure && (i == 0))
1248     Если (context)
1250       Объявляет — const Eigen::Transform<T, 3, Eigen::Affine> toFace(face2scanTransformVariables[i].Affine().Matrix());
1251       Вызывает m->lipClosureConstraints[i]->CalculateLipClosureData(currentMesh.Vertices(), currentMesh.VertexNormals(), Eigen::Transform<T, 3, Eigen::Affine>::Identity(), /*useLandmarks=*/true, toFace.inverse())
1258     Объявляет — VertexConstraints<T, 3, 1> vertexConstraints;
1259     Вызывает m->lipClosureConstraints[i]->EvaluateLipClosure(currentMesh.Vertices(), vertexConstraints)
1260     Если (context || (baseVertices.size() == 0))
1262       Записывает в baseVertices значение currentMesh.Vertices()
1264     Вызывает cost.Add(ApplyVertexConstraints(transformedVertices[i], baseVertices, vertexConstraints), T(1), "lip closure")
1268   Если (i == 0)
1270     Если (useModelFlow)
1272       Вызывает cost.Add(m->modelFlowConstraints.Evaluate(transformedVertices[i]), T(1))
1275     Если (useUvFlow)
1277       Вызывает cost.Add(m->uvFlowConstraints.Evaluate(transformedVertices[i]), T(1))
1282 Если (collisionWeight > 0)
1284   Если (context || firstCall)
1286     Вызывает selfCollisionConstraintsData.clear()
1287     Перебор — for (const auto& contraints : m->selfCollisionConstraints)
1289       Вызывает selfCollisionConstraintsData.push_back(contraints.CalculateCollisions(stabilizedVertices.Matrix(), stabilizedVertices.Matrix()))
1292     Вызывает staticCollisionConstraintsData.clear()
1293     Цикл — for (size_t j = 0; j < std::min(m->staticCollisionConstraints.size(), m->staticCollisionVertices.size()); ++j)
1296       Вызывает staticCollisionConstraintsData.push_back(m->staticCollisionConstraints[j].CalculateCollisions( stabilizedVertices.Matrix(), m-> staticCollisionVertices[j]))
1302   Перебор — for (const auto& constraintsData : selfCollisionConstraintsData)
1304     Если (constraintsData)
1306       Вызывает cost.Add(constraintsData->Evaluate(stabilizedVertices, stabilizedVertices), collisionWeight)
1309   Цикл — for (size_t j = 0; j < staticCollisionConstraintsData.size(); ++j)
1311     Если (staticCollisionConstraintsData[j])
1313       Вызывает cost.Add(staticCollisionConstraintsData[j]->Evaluate(stabilizedVertices, m->staticCollisionVertices[j]), collisionWeight)
1318 Иначе
1320   Вызывает selfCollisionConstraintsData.clear()
1321   Вызывает staticCollisionConstraintsData.clear()
1324 Если (useEyeballConstraint)
1326   Вызывает cost.Add(m->rightEyeballConstraints.EvaluateEyeballConstraints(stabilizedVertices), T(1))
1327   Вызывает cost.Add(m->leftEyeballConstraints.EvaluateEyeballConstraints(stabilizedVertices), T(1))
1330 Вызывает cost.Add(deformationModelVertex.EvaluateModelConstraints(context), T(1))
1332 Записывает в firstCall значение false
1334 Возвращает cost.CostToDiffData()
```

<a id="sym-498476"></a>

## FaceFitting::CurrentDebugConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1361 · function

```
std::shared_ptr<const FaceFittingConstraintsDebugInfo<T>> FaceFitting::CurrentDebugConstraints(const Affine<T,3,3> & source2target,int scanFrame)
```

AST · строки 1361–1398

```
1364 Если (m->constraintsDebugInfo)
1366   Возвращает m->constraintsDebugInfo
1369 Если (scanFrame >= (int)m->icpConstraints.size())
1371   Возвращает m->constraintsDebugInfo
1374 Объявляет — Mesh<T> mesh = m->sourceMesh;
1375 Вызывает mesh.SetVertices(source2target.Transform(m->CurrentDeformed()))
1376 Вызывает mesh.CalculateVertexNormals()
1377 Объявляет — DiffDataMatrix<T, 3, -1> diffVertices(mesh.Vertices());
1379 Объявляет — std::shared_ptr<FaceFittingConstraintsDebugInfo<T>> constraintsDebugInfo = std::make_shared<FaceFittingConstraintsDebugInfo<T>>();
1381 Вызывает m->icpConstraints[scanFrame]->FindCorrespondences(mesh.Vertices(), mesh.VertexNormals(), constraintsDebugInfo->correspondences)
1383 Если (m->landmarkConstraints2d.size() > 0)
1385   Вызывает m->landmarkConstraints2d[scanFrame]->EvaluateLandmarks(diffVertices, LandmarkConstraints2D<T>::MeshType::Face, &constraintsDebugInfo->landmarkConstraints)
1388   Вызывает m->landmarkConstraints2d[scanFrame]->EvaluateCurves(diffVertices, LandmarkConstraints2D<T>::MeshType::Face, &constraintsDebugInfo->curveConstraints)
1391   Вызывает m->landmarkConstraints2d[scanFrame]->EvaluateInnerLips(diffVertices, mesh.VertexNormals(), &constraintsDebugInfo->lipConstraintsUpper, &constraintsDebugInfo->lipConstraintsLower)
1396 Записывает в m->constraintsDebugInfo значение constraintsDebugInfo
1397 Возвращает constraintsDebugInfo
```

<a id="sym-498477"></a>

## FaceFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1401 · function

```
void FaceFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

AST · строки 1401–1412

```
1403 Перебор — for (auto icpConstr : m->icpConstraints)
1405   Объявляет — Configuration currentConfig = icpConstr->GetConfiguration();
1406   Записывает в currentConfig["geometryWeight"] значение targetConfig["geometryWeight"]
1407   Записывает в currentConfig["point2point"] значение targetConfig["point2point"]
1408   Записывает в currentConfig["useDistanceThreshold"] значение targetConfig["useDistanceThreshold"]
1409   Записывает в currentConfig["minimumDistanceThreshold"] значение targetConfig["minimumDistanceThreshold"]
1410   Вызывает icpConstr->SetConfiguration(currentConfig)
```

<a id="sym-498478"></a>

## FaceFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1415 · function

```
void FaceFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 1415–1425

```
1417 Перебор — for (auto landmarkConstr : m->landmarkConstraints2d)
1419   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
1420   Записывает в currentConfig["landmarksWeight"] значение targetConfig["landmarksWeight"]
1421   Записывает в currentConfig["innerLipWeight"] значение targetConfig["innerLipWeight"]
1422   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
1423   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498479"></a>

## FaceFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1428 · function

```
void FaceFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

AST · строки 1428–1435

```
1430 Перебор — for (auto lipClosureConstr : m->lipClosureConstraints)
1432   Объявляет — const T weight = targetConfig["lipClosureWeight"].template Value<T>();
1433   Вызывает lipClosureConstr->Config()["lip closure weight"].Set(weight)
```

<a id="sym-498480"></a>

## FaceFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1438 · function

```
void FaceFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 1438–1448

```
1440 Перебор — for (auto landmarkConstr : m->landmarkConstraints3d)
1442   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
1443   Записывает в currentConfig["landmarksWeight"] значение targetConfig["3DlandmarksWeight"]
1444   Записывает в currentConfig["innerLipWeight"] значение targetConfig["innerLipWeight"]
1445   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
1446   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498481"></a>

## FaceFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FaceFitting.cpp, строка 1451 · function

```
void FaceFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

AST · строки 1451–1458

```
1453 Перебор — for (auto icp : m->icpConstraints)
1455   Вызывает icp->SetSourceWeights(weights)
1456   Вызывает icp->ClearPreviousCorrespondences()
```

<a id="sym-498482"></a>

## FittingInitializer::FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 22 · function

```
FittingInitializer::FittingInitializer()
```

AST · строки 22–22

```
22 Инициализирует — : m(new Private)
22 Пустое тело функции.
```

<a id="sym-498483"></a>

## FittingInitializer::~FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 23 · prototype

```
FittingInitializer::~FittingInitializer()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498484"></a>

## FittingInitializer::FittingInitializer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 24 · prototype

```
FittingInitializer::FittingInitializer(FittingInitializer && other)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498485"></a>

## FittingInitializer::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 25 · prototype

```
FittingInitializer<T> & FittingInitializer::operator =(FittingInitializer && other)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498486"></a>

## FittingInitializer::SetTargetLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 28 · function

```
void FittingInitializer::SetTargetLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

Выполняет присваивание m->targetLandmarks из landmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–30

```
29 Записывает в m->targetLandmarks значение landmarks
```

<a id="sym-498487"></a>

## FittingInitializer::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 33 · function

```
void FittingInitializer::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & meshes)
```

Выполняет присваивание m->scanMeshes из meshes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в m->scanMeshes значение meshes
```

<a id="sym-498488"></a>

## FittingInitializer::SetToScanTransforms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 36 · function

```
void FittingInitializer::SetToScanTransforms(const std::vector<Affine<T,3,3>> & transforms)
```

Выполняет присваивание m->headToScanTransforms из transforms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в m->headToScanTransforms значение transforms
```

<a id="sym-498489"></a>

## FittingInitializer::InitializeFace

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 39 · function

```
bool FittingInitializer::InitializeFace(std::vector<Affine<T,3,3>> & toScanTransform,std::vector<T> & toScanScale,const std::map<std::string,Eigen::Vector3<T>> & currentMeshLandmarks,bool withScale) const
```

AST · строки 39–93

```
45 Вызывает CARBON_ASSERT(toScanTransform.size() == m->targetLandmarks.size(), "initialize face inputs mismatch")
46 Вызывает CARBON_ASSERT(toScanTransform.size() == m->scanMeshes.size(), "initialize face inputs mismatch")
47 Вызывает CARBON_ASSERT(toScanTransform.size() == toScanScale.size(), "initialize face inputs mismatch")
49 Цикл — for (int i = 0; i < (int)m->targetLandmarks.size(); ++i)
52   Объявляет — const auto triangulatedLandmarks = TriangulateLandmarksViaAABB(m->targetLandmarks[i][0].second, m->targetLandmarks[i][0].first, *m->scanMeshes[i]);
56   Объявляет — std::vector<Eigen::Vector3<T>> srcPts;
57   Объявляет — std::vector<Eigen::Vector3<T>> targetPts;
58   Перебор — for (const auto& [landmarkName, srcPt] : currentMeshLandmarks)
60     Объявляет — auto targetIt = triangulatedLandmarks.find(landmarkName);
61     Если (targetIt != triangulatedLandmarks.end())
63       Если (targetIt->second.second)
65         Вызывает srcPts.push_back(srcPt)
66         Вызывает targetPts.push_back(targetIt->second.first)
70   Если (srcPts.size() < 3)
72     Вызывает LOG_INFO("cannot estimate the initial rigid alignment as there are not sufficient triangulated landmarks (only {})", srcPts.size())
73     Возвращает false
76   Объявляет — Eigen::Matrix<T, 3, -1> srcPtsMap = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)srcPts.data(), 3, srcPts.size());
77   Объявляет — Eigen::Matrix<T, 3, -1> targetPtsMap = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)targetPts.data(), 3, targetPts.size());
79   Если (withScale)
81     Объявляет — const auto [scale, transform] = Procrustes<T, 3>::AlignRigidAndScale(srcPtsMap, targetPtsMap);
82     Записывает в toScanTransform[i] значение transform
83     Записывает в toScanScale[i] значение scale
85   Иначе
87     Записывает в toScanTransform[i] значение Procrustes<T, 3>::AlignRigid(srcPtsMap, targetPtsMap)
88     Записывает в toScanScale[i] значение T(1)
92 Возвращает true
```

<a id="sym-498490"></a>

## FittingInitializer::InitializeTeeth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 96 · function

```
bool FittingInitializer::InitializeTeeth(Affine<T,3,3> & teethToHeadTransform,const std::map<std::string,Eigen::Vector3<T>> & currentMeshLandmarks,int frame) const
```

AST · строки 96–141

```
101 Объявляет — const auto triangulatedLandmarks = TriangulateLandmarksViaAABB(m->targetLandmarks[frame][0].second, m->targetLandmarks[frame][0].first, *m->scanMeshes[frame]);
104 Объявляет — const std::string toothLandmarkPrefix = "pt_tooth";
105 Объявляет — std::vector<Eigen::Vector3<T>> srcPts;
106 Объявляет — std::vector<Eigen::Vector3<T>> targetPts;
107 Перебор — for (const auto& [landmarkName, srcPt] : currentMeshLandmarks)
109   Если (landmarkName.find(toothLandmarkPrefix) != std::string::npos)
111     Объявляет — auto targetIt = triangulatedLandmarks.find(landmarkName);
112     Если (targetIt != triangulatedLandmarks.end())
114       Если (targetIt->second.second)
116         Вызывает srcPts.push_back(srcPt)
117         Вызывает targetPts.push_back(targetIt->second.first)
122 Если (srcPts.size() < 1)
124   Вызывает LOG_INFO("cannot initialize teeth rigid since there are no corresponding landmarks")
125   Возвращает false
128 Объявляет — Eigen::Matrix<T, 3, -1> srcPtsMap = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)srcPts.data(), 3, srcPts.size());
129 Объявляет — Eigen::Matrix<T, 3, -1> targetPtsMap = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)targetPts.data(), 3, targetPts.size());
132 Объявляет — Eigen::Matrix<T, 3, -1> teethTargetPtsTransformed = m->headToScanTransforms[frame].Inverse().Transform(targetPtsMap);
135 Объявляет — Affine<T, 3, 3> newTeethToMeshTransform;
136 Вызывает newTeethToMeshTransform.SetTranslation(teethTargetPtsTransformed.rowwise().mean() - srcPtsMap.rowwise().mean())
138 Записывает в teethToHeadTransform значение newTeethToMeshTransform
140 Возвращает true
```

<a id="sym-498491"></a>

## FittingInitializer::InitializeEyes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 144 · function

```
bool FittingInitializer::InitializeEyes(Affine<T,3,3> & leftEyeToHead,Affine<T,3,3> & rightEyeToHead,const std::map<std::string,std::vector<Eigen::Vector3<T>>> & leftCurves,const std::map<std::string,std::vector<Eigen::Vector3<T>>> & rightCurves,int frame) const
```

AST · строки 144–227

```
152 Объявляет — const auto triangulatedCurves = TriangulateCurvesViaAABB(m->targetLandmarks[frame][0].second, m->targetLandmarks[frame][0].first, *m->scanMeshes[frame]);
155 Объявляет — const auto curveNameLeft = "crv_iris_l";
156 Объявляет — const auto curveNameRight = "crv_iris_r";
158 Если (leftCurves.find(curveNameLeft) == leftCurves.end())
160   Вызывает LOG_INFO("No mesh curve {}.", curveNameLeft)
161   Возвращает false
163 Если (rightCurves.find(curveNameRight) == rightCurves.end())
165   Вызывает LOG_INFO("No mesh curve {}.", curveNameRight)
166   Возвращает false
169 Объявляет — const auto leftEyeMeshCurve = leftCurves.at(curveNameLeft);
170 Объявляет — const auto rightEyeMeshCurve = rightCurves.at(curveNameRight);
172 Объявляет — Eigen::Matrix<T, 3, -1> leftEyeMeshPts = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)leftEyeMeshCurve.data(), 3, leftEyeMeshCurve.size());
173 Объявляет — Eigen::Matrix<T, 3, -1> rightEyeMeshPts = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)rightEyeMeshCurve.data(), 3, rightEyeMeshCurve.size());
175 Если (triangulatedCurves.find(curveNameLeft) == triangulatedCurves.end())
177   Вызывает LOG_INFO("No target curve {}.", curveNameLeft)
178   Возвращает false
180 Если (triangulatedCurves.find(curveNameRight) == triangulatedCurves.end())
182   Вызывает LOG_INFO("No target curve {}.", curveNameRight)
183   Возвращает false
186 Объявляет — const auto [irisLeftTriangulated, irisLeftSuccess] = triangulatedCurves.at(curveNameLeft);
187 Объявляет — const auto [irisRightTriangulated, irisRightSuccess] = triangulatedCurves.at(curveNameRight);
189 Объявляет — std::vector<Eigen::Vector3f> leftIrisTargets, rightIrisTargets;
190 Цикл — for (int i = 0; i < (int)irisLeftSuccess.size(); ++i)
192   Если (irisLeftSuccess[i])
194     Вызывает leftIrisTargets.push_back(irisLeftTriangulated.col(i))
197 Цикл — for (int i = 0; i < (int)irisRightSuccess.size(); ++i)
199   Если (irisRightSuccess[i])
201     Вызывает rightIrisTargets.push_back(irisRightTriangulated.col(i))
205 Если ((leftIrisTargets.size() < 1) || (rightIrisTargets.size() < 1))
207   Вызывает LOG_INFO("cannot estimate initial translation for eyes as there are no sufficient triangulated landmarks.")
208   Возвращает false
211 Объявляет — Eigen::Matrix<T, 3, -1> leftEyeTargetPts = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)leftIrisTargets.data(), 3, leftIrisTargets.size());
212 Объявляет — Eigen::Matrix<T, 3, -1> rightEyeTargetPts = Eigen::Map<const Eigen::Matrix3X<T>>((const T*)rightIrisTargets.data(), 3, rightIrisTargets.size());
215 Объявляет — Eigen::Matrix<T, 3, -1> leftEyeTargetPtsTransformed = m->headToScanTransforms[frame].Inverse().Transform(leftEyeTargetPts);
216 Объявляет — Eigen::Matrix<T, 3, -1> rightEyeTargetPtsTransformed = m->headToScanTransforms[frame].Inverse().Transform(rightEyeTargetPts);
219 Объявляет — Affine<T, 3, 3> newLeftEyeToHead, newRightEyeToHead;
220 Вызывает newLeftEyeToHead.SetTranslation(leftEyeTargetPtsTransformed.rowwise().mean() - leftEyeMeshPts.rowwise().mean())
221 Вызывает newRightEyeToHead.SetTranslation(rightEyeTargetPtsTransformed.rowwise().mean() - rightEyeMeshPts.rowwise().mean())
223 Записывает в leftEyeToHead значение newLeftEyeToHead
224 Записывает в rightEyeToHead значение newRightEyeToHead
226 Возвращает true
```

<a id="sym-498492"></a>

## fitting_tools::FindClosestCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 234 · function

```
std::shared_ptr<const CorrespondenceData<T>> fitting_tools::FindClosestCorrespondences(const std::shared_ptr<const Mesh<T>> & src,const std::shared_ptr<const Mesh<T>> & tgt,const VertexWeights<T> & srcWeights)
```

AST · строки 234–260

```
238 Объявляет — std::shared_ptr<CorrespondenceData<T>> correspondenceData = std::make_shared<CorrespondenceData<T>>();
240 Если (!tgt->HasVertexNormals() || tgt->NumTriangles() == 0 || !src->HasVertexNormals())
242   Возвращает nullptr
245 Объявляет — const auto srcMask = srcWeights.NonzeroVertices();
247 Объявляет — TITAN_NAMESPACE::AABBTree<T> targetAabbTree(tgt->Vertices().transpose(), tgt->Triangles().transpose());
248 Перебор — for (int vID : srcMask)
250   Объявляет — auto [tID, bcWeights, dist] = targetAabbTree.getClosestPoint(src->Vertices().col(vID).transpose(), T(1e6));
251   Если (tID >= 0)
253     Объявляет — BarycentricCoordinates<T> bc(tgt->Triangles().col(tID), bcWeights.transpose());
254     Вызывает correspondenceData->srcIDs.push_back(vID)
255     Вызывает correspondenceData->targetBCs.push_back(bc)
259 Возвращает correspondenceData
```

<a id="sym-498493"></a>

## fitting_tools::CorrespondenceData::EvaluateTargetBCs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 263 · function

```
Eigen::Matrix<T,3,-1> fitting_tools::CorrespondenceData::EvaluateTargetBCs(const Eigen::Matrix<T,3,-1> & inputPoints) const
```

AST · строки 263–275

```
265 Объявляет — int numPoints = (int)targetBCs.size();
266 Объявляет — Eigen::Matrix<T, 3, -1> output = Eigen::Matrix<T, 3, -1>::Zero(3, numPoints);
268 Цикл — for (int i = 0; i < numPoints; ++i)
270   Объявляет — const auto point = targetBCs[i].template Evaluate<3>(inputPoints);
271   Записывает в output.col(i) значение point
274 Возвращает output
```

<a id="sym-498494"></a>

## fitting_tools::CorrespondenceData::LoadFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 278 · function

```
bool fitting_tools::CorrespondenceData::LoadFromJson(const JsonElement & json)
```

AST · строки 278–318

```
280 Если (json.Contains("metadata"))
281   Объявляет — int numPoints = json["metadata"]["numPoints"].Value<int>();
282   Вызывает targetBCs.resize(numPoints)
284 Иначе
286   Вызывает LOG_ERROR("Json element invalid for correspondence data.")
287   Возвращает false
290 Если (json.Contains("sourceIds"))
291   Записывает в srcIDs значение json["sourceIds"].Get<std::vector<int>>()
293 Иначе
295   Вызывает LOG_ERROR("Json element invalid for correspondence data.")
296   Возвращает false
299 Если (json.Contains("targetBCsIndices"))
301   Объявляет — std::vector<std::tuple<int, int, int>> localTargetBcsIndices = json["targetBCsIndices"].Get<std::vector<std::tuple<int, int, int>>>();
302   Объявляет — std::vector<std::tuple<T, T, T>> localTargetBcsWeights = json["targetBCsValues"].Get<std::vector<std::tuple<T, T, T>>>();
304   Цикл — for (int i = 0; i < (int)targetBCs.size(); ++i)
306     Объявляет — Eigen::Vector3i vertexIds = Eigen::Vector3i(std::get<0>(localTargetBcsIndices[i]), std::get<1>(localTargetBcsIndices[i]), std::get<2>(localTargetBcsIndices[i]));
307     Объявляет — Eigen::Vector3<T> vertexWeights = Eigen::Vector3<T>(std::get<0>(localTargetBcsWeights[i]), std::get<1>(localTargetBcsWeights[i]), std::get<2>(localTargetBcsWeights[i]));
308     Записывает в targetBCs[i] значение BarycentricCoordinates<float>(vertexIds, vertexWeights)
311 Иначе
313   Вызывает LOG_ERROR("Json element invalid for correspondence data.")
314   Возвращает false
317 Возвращает true
```

<a id="sym-498495"></a>

## fitting_tools::CorrespondenceData::SaveToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 321 · function

```
TITAN_NAMESPACE::JsonElement fitting_tools::CorrespondenceData::SaveToJson() const
```

AST · строки 321–348

```
323 Объявляет — JsonElement json(JsonElement::JsonType::Object);
324 Объявляет — JsonElement meta(JsonElement::JsonType::Object);
325 Вызывает meta.Insert("type", JsonElement("correspondences"))
326 Вызывает meta.Insert("numPoints", JsonElement((int)srcIDs.size()))
327 Вызывает json.Insert("metadata", std::move(meta))
329 Объявляет — JsonElement sourceIds(JsonElement::JsonType::Array);
330 Цикл — for (int i = 0; i < (int)srcIDs.size(); ++i)
331   Вызывает sourceIds.Append(JsonElement(srcIDs[i]))
334 Вызывает json.Insert("sourceIds", std::move(sourceIds))
336 Объявляет — JsonElement targetBCsIds(JsonElement::JsonType::Array);
337 Объявляет — JsonElement targetBCsValues(JsonElement::JsonType::Array);
339 Цикл — for (int i = 0; i < (int)targetBCs.size(); ++i)
340   Вызывает targetBCsIds.Append(JsonElement(std::tuple<int, int, int>(targetBCs[i].Indices()[0], targetBCs[i].Indices()[1], targetBCs[i].Indices()[2])))
341   Вызывает targetBCsValues.Append(JsonElement(std::tuple<T, T, T>(targetBCs[i].Weights()[0], targetBCs[i].Weights()[1], targetBCs[i].Weights()[2])))
344 Вызывает json.Insert("targetBCsIndices", std::move(targetBCsIds))
345 Вызывает json.Insert("targetBCsValues", std::move(targetBCsValues))
347 Возвращает json
```

<a id="sym-498496"></a>

## fitting_tools::FindClosestCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/FittingInitializer.cpp, строка 350 · prototype

```
std::shared_ptr fitting_tools::FindClosestCorrespondences(const std::shared_ptr<const Mesh<float>> & src,const std::shared_ptr<const Mesh<float>> & tgt,const VertexWeights<float> & srcWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-498497"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 17 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 17–26

```
23 Если (m1.rows() != m2.rows())
23   Возвращает false
24 Если (m1.cols() != m2.cols())
24   Возвращает false
25 Возвращает std::equal(m1.data(), m1.data() + m1.size(), m2.data())
```

<a id="sym-498498"></a>

## GeometryConstraints::GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 76 · function

```
GeometryConstraints::GeometryConstraints()
```

AST · строки 76–77

```
76 Инициализирует — : m(new Private)
77 Пустое тело функции.
```

<a id="sym-498499"></a>

## GeometryConstraints::~GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 79 · prototype

```
GeometryConstraints::~GeometryConstraints()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498500"></a>

## GeometryConstraints::GeometryConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 80 · prototype

```
GeometryConstraints::GeometryConstraints(GeometryConstraints && other)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498501"></a>

## GeometryConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 81 · prototype

```
GeometryConstraints<T> & GeometryConstraints::operator =(GeometryConstraints && other)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498502"></a>

## GeometryConstraints::TargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 84 · function

```
const std::shared_ptr<const Mesh<T>> GeometryConstraints::TargetMesh() const
```

AST · строки 84–87

```
86 Возвращает m->targetMesh
```

<a id="sym-498503"></a>

## GeometryConstraints::GetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 90 · function

```
const Configuration & GeometryConstraints::GetConfiguration() const
```

Границы Ctags · строки 90–93

```
92 Возвращает m->config
```

<a id="sym-498504"></a>

## GeometryConstraints::SetConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 96 · function

```
void GeometryConstraints::SetConfiguration(const Configuration & config,bool ignoreUnknownKeys)
```

Передаёт управление m->config.Set с аргументами config, ignoreUnknownKeys. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает m->config.Set(config, ignoreUnknownKeys)
```

<a id="sym-498505"></a>

## GeometryConstraints::SetSourceWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 99 · function

```
void GeometryConstraints::SetSourceWeights(const VertexWeights<T> & vertexWeights)
```

AST · строки 99–107

```
101 Если (!IsEqual(m->sourceWeights.Weights(), vertexWeights.Weights()))
103   Записывает в m->sourceWeights значение vertexWeights
104   Записывает в m->nonzeroSourceWeights значение vertexWeights.NonzeroVerticesAndWeights()
105   Вызывает ClearPreviousCorrespondences()
```

<a id="sym-498506"></a>

## GeometryConstraints::SetTargetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 110 · function

```
void GeometryConstraints::SetTargetMesh(const std::shared_ptr<const Mesh<T>> & targetMesh)
```

AST · строки 110–149

```
112 Если (targetMesh->NumQuads() > 0)
114   Вызывает CARBON_CRITICAL("target mesh needs to be triangulated")
116 Если (!targetMesh->HasVertexNormals())
118   Вызывает CARBON_CRITICAL("target mesh needs to contain vertex normals")
120 Если (m->targetMesh != targetMesh)
122   Записывает в m->targetMesh значение targetMesh
123   Вызывает ClearPreviousCorrespondences()
124   Записывает в m->aabbTree значение std::make_shared<TITAN_NAMESPACE::AABBTree<T>>(m->targetMesh->Vertices().transpose(), m->targetMesh->Triangles().transpose())
125   Записывает в m->kdTree значение std::make_shared<TITAN_NAMESPACE::KdTree<T>>(m->targetMesh->Vertices().transpose())
128   Объявляет — const T* vertexPtr = m->targetMesh->Vertices().data();
129   Цикл — for (int i = 0; i < m->targetMesh->NumVertices() * 3; ++i)
131     Если (!std::isfinite(vertexPtr[i]))
133       Вызывает CARBON_CRITICAL("mesh contains vertices that are not finite numbers")
136   Объявляет — const T* normalPtr = m->targetMesh->VertexNormals().data();
137   Цикл — for (int i = 0; i < m->targetMesh->NumVertices() * 3; ++i)
139     Если (!std::isfinite(normalPtr[i]))
141       Вызывает CARBON_CRITICAL("mesh contains normals that are not finite numbers")
143     Если (std::abs(normalPtr[i]) > T(1.1))
145       Вызывает CARBON_CRITICAL("mesh contains normals that are not finite numbers")
```

<a id="sym-498507"></a>

## GeometryConstraints::AddTargetDepthAndNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 152 · function

```
void GeometryConstraints::AddTargetDepthAndNormals(const std::shared_ptr<const DepthmapData<T>> & depthData)
```

Передаёт управление m->depthData.push_back с аргументами depthData. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает m->depthData.push_back(depthData)
```

<a id="sym-498508"></a>

## GeometryConstraints::SetTargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 155 · function

```
void GeometryConstraints::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

Выполняет присваивание m->targetWeights из targetWeights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в m->targetWeights значение targetWeights
```

<a id="sym-498509"></a>

## GeometryConstraints::ClearPreviousCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 158 · function

```
void GeometryConstraints::ClearPreviousCorrespondences()
```

AST с фрагментами · строки 158–162

```
160 Обновляет m->source2TargetCorrespondences операцией = typename с MeshCorrespondenceSearch<T>::Result()
161 Обновляет m->target2SourceCorrespondences операцией = typename с GeometryConstraints<T>::Private::Target2SourceCorrespondences()
```

<a id="sym-498510"></a>

## GeometryConstraints::HasCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 165 · function

```
bool GeometryConstraints::HasCorrespondences() const
```

AST · строки 165–168

```
167 Возвращает (m->source2TargetCorrespondences.srcIndices.size() > 0) || (m->target2SourceCorrespondences.srcBcs.size() > 0)
```

<a id="sym-498511"></a>

## GeometryConstraints::EvaluateICP

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 171 · function

```
Cost<T> GeometryConstraints::EvaluateICP(const DiffDataMatrix<T,3,-1> & vertices)
```

AST · строки 171–233

```
173 Объявляет — const T geometryWeight = m->config["geometryWeight"].template Value<T>();
174 Объявляет — const T point2pointWeight = m->config["point2point"].template Value<T>();
176 Объявляет — Cost<T> cost;
178 Если ((geometryWeight > 0) && (m->source2TargetCorrespondences.srcIndices.size() > 0))
180   Объявляет — const T point2surfaceWeight = std::max(T(0), T(1) - point2pointWeight);
182   Если (point2pointWeight > T(0))
185     Объявляет — DiffData<T> residual = PointPointConstraintFunction<T, 3>::Evaluate(vertices, m->source2TargetCorrespondences.srcIndices, m->source2TargetCorrespondences.targetVertices, m->source2TargetCorrespondences.weights, geometryWeight * point2pointWeight);
190     Вызывает cost.Add(std::move(residual), T(1))
192   Если (point2surfaceWeight > T(0))
195     Объявляет — DiffData<T> residual = PointSurfaceConstraintFunction<T, 3>::Evaluate(vertices, m->source2TargetCorrespondences.srcIndices, m->source2TargetCorrespondences.targetVertices, m->source2TargetCorrespondences.targetNormals, m->source2TargetCorrespondences.weights, geometryWeight * point2surfaceWeight);
201     Вызывает cost.Add(std::move(residual), T(1))
205 Если ((geometryWeight > 0) && (m->target2SourceCorrespondences.srcBcs.size() > 0))
207   Объявляет — const T point2surfaceWeight = std::max(T(0), T(1) - point2pointWeight);
209   Объявляет — const DiffDataMatrix<T, 3, -1> srcVertices = BarycentricCoordinatesFunction<T, 3>::Evaluate(vertices, m->target2SourceCorrespondences.srcBcs);
210   Если (point2pointWeight > T(0))
214     Объявляет — DiffData<T> residual = PointPointConstraintFunction<T, 3>::Evaluate(srcVertices, m->target2SourceCorrespondences.targetVertices, m->target2SourceCorrespondences.weights, geometryWeight * point2pointWeight);
218     Вызывает cost.Add(std::move(residual), T(1))
220   Если (point2surfaceWeight > T(0))
223     Объявляет — DiffData<T> residual = PointSurfaceConstraintFunction<T, 3>::Evaluate(srcVertices, m->target2SourceCorrespondences.targetVertices, m->target2SourceCorrespondences.targetNormals, m->target2SourceCorrespondences.weights, geometryWeight * point2surfaceWeight);
228     Вызывает cost.Add(std::move(residual), T(1))
232 Возвращает cost
```

<a id="sym-498512"></a>

## GeometryConstraints::SetupCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 236 · function

```
void GeometryConstraints::SetupCorrespondences(const Mesh<T> & sourceMesh,bool useTarget2Source)
```

AST · строки 236–247

```
238 Вызывает ClearPreviousCorrespondences()
239 Если (useTarget2Source)
241   Вызывает FindTarget2SourceCorrespondences(sourceMesh)
243 Иначе
245   Вызывает FindCorrespondences(sourceMesh.Vertices(), sourceMesh.VertexNormals(), m->source2TargetCorrespondences)
```

<a id="sym-498513"></a>

## GeometryConstraints::FindCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 250 · function

```
void GeometryConstraints::FindCorrespondences(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,typename MeshCorrespondenceSearch<T>::Result & correspondences) const
```

AST с фрагментами · строки 250–446

```
254 Если ((m->sourceWeights.NumVertices() > 0) && (m->sourceWeights.NumVertices() != int(vertices.cols())))
256   Вызывает CARBON_CRITICAL("correspondence search weights do not have the right size")
259 Обновляет correspondences операцией = typename с MeshCorrespondenceSearch<T>::Result()
261 Объявляет — const T normalIncompatibilityThreshold = m->config["normalIncompatibilityThreshold"].template Value<T>();
262 Объявляет — auto makeSquared = [](T val) { return val * val; };
265 Объявляет — const T squaredMinimumDistanceThreshold = makeSquared(m->config["minimumDistanceThreshold"].template Value<T>());
266 Объявляет — const T minimumDistanceThreshold = m->config["minimumDistanceThreshold"].template Value<T>();
267 Объявляет — const bool useDistanceTreshold = m->config["useDistanceThreshold"].template Value<bool>();
269 Если (m->targetMesh)
272   Объявляет — const bool useSourceSearchWeights = (m->sourceWeights.NumVertices() > 0);
274   Объявляет — const int numQueries = int(vertices.cols());
275   Объявляет — bool hasBadInput = false;
277   Объявляет — std::vector<BarycentricCoordinates<T>> bcs(numQueries);
278   Вызывает m->threadPool->AddTaskRangeAndWait(numQueries, [&](int start, int end) { // m->kdTree->Search(vertices.data() + 3 * start, end - start, indices.data() + start); for (int k = start; k < end; ++k) { auto [tID, bc, dist] = m->aabbTree->getClosestPoint(vertices.col(k).transpose(), T(1e9)); if (tID >= 0) { bcs[k] = BarycentricCoordinates<T>(m->targetMesh->Triangles().col(tID), bc.transpose()); } else { hasBadInput = true; } } })
294   Если (hasBadInput)
296     Вызывает CARBON_CRITICAL("ICP cannot collect correspondances, please check input data.")
299   Объявляет — const T normalIncompatibilityMultiplier = T(1.0) / std::max<T>(T(1e-6), (T(1) - normalIncompatibilityThreshold));
300   Вызывает correspondences.srcIndices.resize(numQueries)
301   Вызывает correspondences.targetVertices.resize(3, numQueries)
302   Вызывает correspondences.targetNormals.resize(3, numQueries)
303   Вызывает correspondences.weights.resize(numQueries)
304   Объявляет — T sum = 0;
305   Цикл — for (int i = 0; i < numQueries; i++)
307     Записывает в correspondences.srcIndices[i] значение i
308     Объявляет — const auto& bc = bcs[i];
311     Объявляет — const Eigen::Vector3<T>& targetNormal = bc.template Evaluate<3>(m->targetMesh->VertexNormals());
312     Объявляет — const Eigen::Vector3<T>& targetVertex = bc.template Evaluate<3>(m->targetMesh->Vertices());
313     Объявляет — const T normalCompatibilityWeight = std::max<T>(0, (normals.col(i).dot( targetNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
316     Объявляет — T weight = normalCompatibilityWeight * normalCompatibilityWeight;
317     Если (m->targetWeights.size() > 0)
319       Обновляет weight операцией *= с bc.template Evaluate<1>(m->targetWeights.transpose())[0]
321     Обновляет sum операцией += с targetNormal.norm()
322     Записывает в correspondences.targetVertices.col(i) значение targetVertex
323     Записывает в correspondences.targetNormals.col(i) значение targetNormal
324     Записывает в correspondences.weights[i] значение weight
325     Если (useSourceSearchWeights)
327       Обновляет correspondences.weights[i] операцией *= с m->sourceWeights.Weights()[i]
331   Если (useDistanceTreshold)
334     Объявляет — std::vector<T> squaredDistances;
335     Вызывает squaredDistances.reserve(correspondences.srcIndices.size())
336     Цикл — for (int i = 0; i < int(correspondences.srcIndices.size()); ++i)
338       Если (correspondences.weights[i] > 0)
340         Вызывает squaredDistances.push_back((vertices.col(i) - correspondences.targetVertices.col(i)).squaredNorm())
343     Если (squaredDistances.size() > 0)
345       Вызывает std::nth_element(squaredDistances.begin(), squaredDistances.begin() + squaredDistances.size() / 2, squaredDistances.end())
346       Объявляет — const T squaredDistanceTreshold = std::max<T>(squaredMinimumDistanceThreshold, T(2) * squaredDistances[squaredDistances.size() / 2]);
347       Цикл — for (int i = 0; i < int(correspondences.srcIndices.size()); ++i)
349         Объявляет — const T squaredDistance = (vertices.col(i) - correspondences.targetVertices.col(i)).squaredNorm();
350         Объявляет — const T distanceWeight = std::max<T>(T(0), (squaredDistanceTreshold - squaredDistance) / squaredDistanceTreshold);
351         Обновляет correspondences.weights[i] операцией *= с distanceWeight
358 Если (m->depthData.size() > 0)
360   Операция — struct Corr { int srcIndex; Eigen::Vector3<T> targetVertex; Eigen::Vector3<T> targetNormal; T targetWeight; T distance; }
368   Объявляет — std::vector<Corr> depthmapCorrespondences;
369   Вызывает depthmapCorrespondences.reserve(m->nonzeroSourceWeights.size() * m->depthData.size())
370   Объявляет — std::vector<T> distances;
371   Вызывает distances.reserve(m->nonzeroSourceWeights.size() * m->depthData.size())
373   Цикл — for (int i = 0; i < int(m->depthData.size()); ++i)
375     Объявляет — const Camera<T>& camera = m->depthData[i]->camera;
376     Перебор — for (auto&& [srcIndex, weight] : m->nonzeroSourceWeights)
378       Объявляет — const Eigen::Vector3<T> vertex = vertices.col(srcIndex);
379       Объявляет — const Eigen::Vector3<T> normal = normals.col(srcIndex);
380       Объявляет — const Eigen::Vector2<T> pix = camera.Project(vertex, /*withExtrinsics=*/true);
382       Объявляет — const int x = int(pix[0]);
383       Объявляет — const int y = int(pix[1]);
384       Объявляет — Eigen::Vector3<T> targetVertex = vertex;
385       Объявляет — Eigen::Vector3<T> targetNormal = normal;
386       Объявляет — T targetWeight = 0;
387       Объявляет — T distance = std::numeric_limits<T>::max();
388       Если ((x >= 0) && (x < camera.Width()) && (y >= 0) && (y < camera.Height()))
390         Объявляет — const int depthAndNormalIndex = y * camera.Width() + x;
391         Объявляет — const Eigen::Vector4<T> depthAndNormal = m->depthData[i]->depthAndNormals.col(depthAndNormalIndex);
392         Если (depthAndNormal[0] > 0)
394           Записывает в targetVertex значение camera.Unproject(Eigen::Vector2<T>(x, y) + Eigen::Vector2<T>(T(0.5), T(0.5)), depthAndNormal[0], /*withExtrinsics=*/true)
396           Записывает в targetNormal значение camera.Extrinsics().Linear().transpose() * depthAndNormal.tail(3)
397           Объявляет — const bool normalCompatible = (normal.dot(targetNormal) > normalIncompatibilityThreshold);
398           Если (normalCompatible)
400             Записывает в targetWeight значение weight
401             Записывает в distance значение (targetVertex - vertex).squaredNorm()
402             Вызывает distances.push_back(distance)
406       Вызывает depthmapCorrespondences.push_back(Corr{ srcIndex, targetVertex, targetNormal, targetWeight, distance })
410   Объявляет — T distanceThreshold = 0;
411   Если (useDistanceTreshold && (distances.size() > 0))
413     Вызывает std::nth_element(distances.begin(), distances.begin() + distances.size() / 2, distances.end())
414     Записывает в distanceThreshold значение std::max<T>(minimumDistanceThreshold, T(2) * distances[distances.size() / 2])
418   Объявляет — const int numPrevCorrespondences = int(correspondences.srcIndices.size());
419   Объявляет — const int numNewCorrespondences = int(depthmapCorrespondences.size());
420   Объявляет — typename MeshCorrespondenceSearch<T>::Result extendedResult;
421   Вызывает extendedResult.srcIndices.resize(numPrevCorrespondences + numNewCorrespondences)
422   Вызывает extendedResult.targetVertices.resize(3, numPrevCorrespondences + numNewCorrespondences)
423   Вызывает extendedResult.targetNormals.resize(3, numPrevCorrespondences + numNewCorrespondences)
424   Вызывает extendedResult.weights.resize(numPrevCorrespondences + numNewCorrespondences)
425   Если (numPrevCorrespondences > 0)
427     Записывает в extendedResult.srcIndices.head(numPrevCorrespondences) значение correspondences.srcIndices
428     Записывает в extendedResult.targetVertices.leftCols(numPrevCorrespondences) значение correspondences.targetVertices
429     Записывает в extendedResult.targetNormals.leftCols(numPrevCorrespondences) значение correspondences.targetNormals
430     Записывает в extendedResult.weights.head(numPrevCorrespondences) значение correspondences.weights
433   Цикл — for (int k = 0; k < int(depthmapCorrespondences.size()); ++k)
435     Записывает в extendedResult.srcIndices[numPrevCorrespondences + k] значение depthmapCorrespondences[k].srcIndex
436     Записывает в extendedResult.targetVertices.col(numPrevCorrespondences + k) значение depthmapCorrespondences[k].targetVertex
437     Записывает в extendedResult.targetNormals.col(numPrevCorrespondences + k) значение depthmapCorrespondences[k].targetNormal
438     Объявляет — const T distanceWeight = useDistanceTreshold ? std::max<T>(T(0), (distanceThreshold - depthmapCorrespondences[k].distance) / distanceThreshold) : T( 1);
440     Объявляет — const T weight = distanceWeight * distanceWeight * depthmapCorrespondences[k].targetWeight;
441     Записывает в extendedResult.weights[numPrevCorrespondences + k] значение weight
444   Записывает в correspondences значение extendedResult
```

<a id="sym-498514"></a>

## GeometryConstraints::FindCorrespondences::__anonef483c9b0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 262 · function

```
GeometryConstraints::FindCorrespondences::__anonef483c9b0102(T val)
```

Лямбда AST · строки 262–264

```
262 Захват лямбды — []
263 Возвращает val * val
```

<a id="sym-498515"></a>

## GeometryConstraints::FindCorrespondences::__anonef483c9b0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 278 · function

```
GeometryConstraints::FindCorrespondences::__anonef483c9b0202(int start, int end)
```

Лямбда AST · строки 278–292

```
278 Захват лямбды — [&]
280 Цикл — for (int k = start; k < end; ++k)
282   Объявляет — auto [tID, bc, dist] = m->aabbTree->getClosestPoint(vertices.col(k).transpose(), T(1e9));
283   Если (tID >= 0)
285     Записывает в bcs[k] значение BarycentricCoordinates<T>(m->targetMesh->Triangles().col(tID), bc.transpose())
287   Иначе
289     Записывает в hasBadInput значение true
```

<a id="sym-498516"></a>

## GeometryConstraints::FindTarget2SourceCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 449 · function

```
void GeometryConstraints::FindTarget2SourceCorrespondences(const Mesh<T> & sourceMesh)
```

AST · строки 449–519

```
451 Если (!m->targetMesh)
451   Завершает вызов без значения
453 Объявляет — const T normalIncompatibilityThreshold = m->config["normalIncompatibilityThreshold"].template Value<T>();
454 Объявляет — auto makeSquared = [](T val) { return val * val; };
457 Объявляет — const T squaredMinimumDistanceThreshold = makeSquared(m->config["minimumDistanceThreshold"].template Value<T>());
458 Объявляет — const bool useDistanceTreshold = m->config["useDistanceThreshold"].template Value<bool>();
460 Объявляет — TITAN_NAMESPACE::AABBTree<T> srcAabbTree(sourceMesh.Vertices().transpose(), sourceMesh.Triangles().transpose());
463 Объявляет — const int numQueries = m->targetMesh->NumVertices();
464 Объявляет — std::vector<BarycentricCoordinates<T>> bcs(numQueries);
465 Вызывает m->threadPool->AddTaskRangeAndWait(numQueries, [&](int start, int end){ for (int k = start; k < end; ++k) { auto [tID, bc, dist] = srcAabbTree.getClosestPoint(m->targetMesh->Vertices().col(k).transpose(), T(1e9)); bcs[k] = BarycentricCoordinates<T>(sourceMesh.Triangles().col(tID), bc.transpose()); } })
473 Объявляет — const T normalIncompatibilityMultiplier = T(1.0) / std::max<T>(T(1e-6), (T(1) - normalIncompatibilityThreshold));
475 Вызывает m->target2SourceCorrespondences.srcBcs.resize(numQueries)
476 Вызывает m->target2SourceCorrespondences.targetVertices.resize(3, numQueries)
477 Вызывает m->target2SourceCorrespondences.targetNormals.resize(3, numQueries)
478 Вызывает m->target2SourceCorrespondences.weights.resize(numQueries)
479 Цикл — for (int i = 0; i < numQueries; i++)
481   Объявляет — const Eigen::Vector3<T>& sourceNormal = bcs[i].template Evaluate<3>(sourceMesh.VertexNormals()).normalized();
483   Объявляет — const Eigen::Vector3<T>& targetNormal = m->targetMesh->VertexNormals().col(i);
484   Объявляет — const Eigen::Vector3<T>& targetVertex = m->targetMesh->Vertices().col(i);
485   Объявляет — const T normalCompatibilityWeight = std::max<T>(0, (targetNormal.dot(sourceNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
486   Объявляет — T weight = normalCompatibilityWeight * normalCompatibilityWeight;
487   Если (m->targetWeights.size() > 0)
487     Обновляет weight операцией *= с m->targetWeights[i]
488   Если (m->sourceWeights.Weights().size() > 0)
488     Обновляет weight операцией *= с bcs[i].template Evaluate<1>(m->sourceWeights.Weights().transpose())[0]
490   Записывает в m->target2SourceCorrespondences.srcBcs[i] значение bcs[i]
491   Записывает в m->target2SourceCorrespondences.targetVertices.col(i) значение targetVertex
492   Записывает в m->target2SourceCorrespondences.targetNormals.col(i) значение targetNormal
493   Записывает в m->target2SourceCorrespondences.weights[i] значение weight
496 Если (useDistanceTreshold)
499   Объявляет — std::vector<T> squaredDistances;
500   Вызывает squaredDistances.reserve(m->target2SourceCorrespondences.srcBcs.size())
501   Цикл — for (int i = 0; i < int(m->target2SourceCorrespondences.srcBcs.size()); ++i)
503     Если (m->target2SourceCorrespondences.weights[i] > 0)
505       Объявляет — const Eigen::Vector3<T>& sourceVertex = m->target2SourceCorrespondences.srcBcs[i].template Evaluate<3>(sourceMesh.Vertices());
506       Вызывает squaredDistances.push_back((sourceVertex - m->target2SourceCorrespondences.targetVertices.col(i)).squaredNorm())
509   Вызывает std::nth_element(squaredDistances.begin(), squaredDistances.begin() + squaredDistances.size() / 2, squaredDistances.end())
510   Объявляет — const T squaredMinimiumDistanceTreshold = std::max<T>(squaredMinimumDistanceThreshold, T(2) * squaredDistances[squaredDistances.size() / 2]);
511   Цикл — for (int i = 0; i < int(m->target2SourceCorrespondences.srcBcs.size()); ++i)
513     Объявляет — const Eigen::Vector3<T>& sourceVertex = m->target2SourceCorrespondences.srcBcs[i].template Evaluate<3>(sourceMesh.Vertices());
514     Объявляет — const T squaredDistance = (sourceVertex - m->target2SourceCorrespondences.targetVertices.col(i)).squaredNorm();
515     Объявляет — const T distanceWeight = std::max<T>(T(0), (squaredMinimiumDistanceTreshold - squaredDistance) / squaredMinimiumDistanceTreshold);
516     Обновляет m->target2SourceCorrespondences.weights[i] операцией *= с distanceWeight
```

<a id="sym-498517"></a>

## GeometryConstraints::FindTarget2SourceCorrespondences::__anonef483c9b0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 454 · function

```
GeometryConstraints::FindTarget2SourceCorrespondences::__anonef483c9b0302(T val)
```

Лямбда AST · строки 454–456

```
454 Захват лямбды — []
455 Возвращает val * val
```

<a id="sym-498518"></a>

## GeometryConstraints::FindTarget2SourceCorrespondences::__anonef483c9b0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 465 · function

```
GeometryConstraints::FindTarget2SourceCorrespondences::__anonef483c9b0402(int start, int end)
```

Лямбда AST · строки 465–471

```
465 Захват лямбды — [&]
466 Цикл — for (int k = start; k < end; ++k)
468   Объявляет — auto [tID, bc, dist] = srcAabbTree.getClosestPoint(m->targetMesh->Vertices().col(k).transpose(), T(1e9));
469   Записывает в bcs[k] значение BarycentricCoordinates<T>(sourceMesh.Triangles().col(tID), bc.transpose())
```

<a id="sym-498519"></a>

## GeometryConstraints::SetupConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/GeometryConstraints.cpp, строка 522 · function

```
void GeometryConstraints::SetupConstraints(const Eigen::Transform<T,3,Eigen::Affine> & rigidTransform,const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & normals,VertexConstraints<T,1,1> & point2SurfaceVertexConstraints,VertexConstraints<T,3,1> & point2PointVertexConstraints)
```

AST · строки 522–578

```
528 Объявляет — const T geometryWeight = m->config["geometryWeight"].template Value<T>();
529 Объявляет — const T point2pointWeight = m->config["point2point"].template Value<T>();
530 Объявляет — const T point2surfaceWeight = std::max(T(0), T(1) - point2pointWeight);
532 Если (geometryWeight > 0)
534   Объявляет — const Eigen::Matrix<T, 3, -1> transformedVertices = rigidTransform * vertices;
535   Объявляет — const Eigen::Matrix<T, 3, -1> transformedNormals = rigidTransform.linear() * normals;
536   Вызывает ClearPreviousCorrespondences()
537   Вызывает FindCorrespondences(transformedVertices, transformedNormals, m->source2TargetCorrespondences)
538   Объявляет — const typename MeshCorrespondenceSearch<T>::Result& correspondences = m->source2TargetCorrespondences;
540   Если (point2pointWeight > T(0))
542     Объявляет — const T combinedWeight = std::sqrt(geometryWeight * point2pointWeight);
543     Вызывает point2PointVertexConstraints.ResizeToFitAdditionalConstraints(correspondences.srcIndices.size())
544     Цикл — for (int i = 0; i < correspondences.srcIndices.size(); ++i)
546       Объявляет — const int vID = correspondences.srcIndices[i];
547       Объявляет — const Eigen::Vector3<T>& targetVertex = correspondences.targetVertices.col(i);
548       Объявляет — const T weight = correspondences.weights[i] * combinedWeight;
549       Если (weight > 0)
551         Объявляет — const Eigen::Matrix<T, 3, 3> drdV = weight * rigidTransform.linear();
552         Объявляет — const Eigen::Vector3<T> residual = weight * (transformedVertices.col(vID) - targetVertex);
553         Вызывает point2PointVertexConstraints.AddConstraint(vID, residual, drdV)
557   Если (point2surfaceWeight > T(0))
559     Объявляет — const T combinedWeight = std::sqrt(geometryWeight * point2surfaceWeight);
560     Вызывает point2SurfaceVertexConstraints.ResizeToFitAdditionalConstraints(correspondences.srcIndices.size())
561     Объявляет — const Eigen::Transform<T, 3, Eigen::Affine> rigidTransformInv = rigidTransform.inverse();
563     Цикл — for (int i = 0; i < correspondences.srcIndices.size(); ++i)
565       Объявляет — const int vID = correspondences.srcIndices[i];
566       Объявляет — const Eigen::Vector3<T>& targetVertex = correspondences.targetVertices.col(i);
567       Объявляет — const Eigen::Vector3<T>& targetNormal = correspondences.targetNormals.col(i);
568       Объявляет — const T weight = correspondences.weights[i] * combinedWeight;
569       Если (weight > 0)
571         Объявляет — const Eigen::Matrix<T, 1, 3> drdV = weight * rigidTransformInv.linear() * targetNormal;
572         Объявляет — const T residual = weight * targetNormal.dot(transformedVertices.col(vID) - targetVertex);
573         Вызывает point2SurfaceVertexConstraints.AddConstraint(vID, residual, drdV)
```

<a id="sym-498520"></a>

## IdentityModelFitting::Private::CurrentBase

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 58 · function

```
Eigen::Matrix<T,3,-1> IdentityModelFitting::Private::CurrentBase()
```

AST · строки 58–68

```
60 Если ((deformationModelIdentity.NumParameters() > 0) && isSourceIdentity)
62   Возвращает deformationModelIdentity.DeformedVertices()
64 Иначе
66   Возвращает sourceBase
```

<a id="sym-498521"></a>

## IdentityModelFitting::Private::UpdateDeformed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 71 · function

```
void IdentityModelFitting::Private::UpdateDeformed()
```

AST · строки 71–77

```
73 Если (sourceOffsets.cols() > 0)
75   Записывает в sourceDeformed значение CurrentBase() + sourceOffsets
```

<a id="sym-498522"></a>

## IdentityModelFitting::Private::CurrentDeformed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 79 · function

```
const Eigen::Matrix<T,3,-1> & IdentityModelFitting::Private::CurrentDeformed() const
```

Границы Ctags · строки 79–82

```
81 Возвращает sourceDeformed
```

<a id="sym-498523"></a>

## IdentityModelFitting::IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 91 · function

```
IdentityModelFitting::IdentityModelFitting()
```

AST · строки 91–92

```
91 Инициализирует — : m(new Private)
92 Пустое тело функции.
```

<a id="sym-498524"></a>

## IdentityModelFitting::~IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 94 · prototype

```
IdentityModelFitting::~IdentityModelFitting()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498525"></a>

## IdentityModelFitting::IdentityModelFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 95 · prototype

```
IdentityModelFitting::IdentityModelFitting(IdentityModelFitting && other)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498526"></a>

## IdentityModelFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 96 · prototype

```
IdentityModelFitting<T> & IdentityModelFitting::operator =(IdentityModelFitting && other)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498527"></a>

## IdentityModelFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 99 · function

```
void IdentityModelFitting::InitIcpConstraints(int numOfObservations)
```

AST · строки 99–110

```
101 Если (int(m->icpConstraints.size()) != numOfObservations)
103   Вызывает m->icpConstraints.resize(numOfObservations)
106 Цикл — for (int i = 0; i < numOfObservations; i++)
108   Записывает в m->icpConstraints[i] значение std::make_shared<GeometryConstraints<T>>()
```

<a id="sym-498528"></a>

## IdentityModelFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 113 · function

```
void IdentityModelFitting::Init2DLandmarksConstraints(int numOfObservations)
```

AST · строки 113–124

```
115 Если (int(m->landmarkConstraints2d.size()) != numOfObservations)
117   Вызывает m->landmarkConstraints2d.resize(numOfObservations)
120 Цикл — for (int i = 0; i < numOfObservations; i++)
122   Записывает в m->landmarkConstraints2d[i] значение std::make_shared<LandmarkConstraints2D<T>>()
```

<a id="sym-498529"></a>

## IdentityModelFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 127 · function

```
void IdentityModelFitting::Init3DLandmarksConstraints(int numOfObservations)
```

AST · строки 127–138

```
129 Если (int(m->landmarkConstraints3d.size()) != numOfObservations)
131   Вызывает m->landmarkConstraints3d.resize(numOfObservations)
134 Цикл — for (int i = 0; i < numOfObservations; i++)
136   Записывает в m->landmarkConstraints3d[i] значение std::make_shared<LandmarkConstraints3D<T>>()
```

<a id="sym-498530"></a>

## IdentityModelFitting::SetSourceMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 141 · function

```
void IdentityModelFitting::SetSourceMesh(const Mesh<T> & mesh)
```

AST · строки 141–152

```
143 Записывает в m->sourceMesh значение mesh
144 Вызывает m->sourceMesh.Triangulate()
145 Записывает в m->isSourceIdentity значение false
147 Записывает в m->sourceBase значение m->sourceMesh.Vertices()
148 Записывает в m->sourceOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, m->sourceMesh.NumVertices())
150 Вызывает m->deformationModelIdentity.ResetParameters()
151 Вызывает m->UpdateDeformed()
```

<a id="sym-498531"></a>

## IdentityModelFitting::LoadModel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 155 · function

```
void IdentityModelFitting::LoadModel(const std::string & identityModelFileOrString)
```

AST · строки 155–161

```
157 Вызывает m->deformationModelIdentity.LoadModel(identityModelFileOrString)
158 Записывает в m->isSourceIdentity значение true
159 Записывает в m->sourceOffsets значение Eigen::Matrix<T, 3, -1>::Zero(3, m->deformationModelIdentity.DeformedVertices().cols())
160 Вызывает m->UpdateDeformed()
```

<a id="sym-498532"></a>

## IdentityModelFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 164 · function

```
void IdentityModelFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

Выполняет присваивание m->meshLandmarks из meshLandmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в m->meshLandmarks значение meshLandmarks
```

<a id="sym-498533"></a>

## IdentityModelFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 167 · function

```
void IdentityModelFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights,bool alignedInputs)
```

AST · строки 167–182

```
171 Вызывает InitIcpConstraints(int(targetMeshes.size()))
172 Записывает в m->alignedInputs значение alignedInputs
174 Цикл — for (size_t i = 0; i < targetMeshes.size(); ++i)
176   Вызывает m->icpConstraints[i]->SetTargetMesh(targetMeshes[i])
177   Если (targetWeights.size() > 0)
179     Вызывает m->icpConstraints[i]->SetTargetWeights(targetWeights[i])
```

<a id="sym-498534"></a>

## IdentityModelFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 185 · function

```
void IdentityModelFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

AST · строки 185–196

```
187 Вызывает InitIcpConstraints(int(targetDepths.size()))
189 Цикл — for (size_t i = 0; i < targetDepths.size(); ++i)
191   Цикл — for (size_t j = 0; j < targetDepths[i].size(); ++j)
193     Вызывает m->icpConstraints[i]->AddTargetDepthAndNormals(targetDepths[i][j])
```

<a id="sym-498535"></a>

## IdentityModelFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 199 · function

```
void IdentityModelFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

AST · строки 199–208

```
201 Вызывает Init2DLandmarksConstraints(int(landmarks.size()))
203 Цикл — for (size_t i = 0; i < landmarks.size(); ++i)
205   Вызывает m->landmarkConstraints2d[i]->SetMeshLandmarks(m->meshLandmarks)
206   Вызывает m->landmarkConstraints2d[i]->SetTargetLandmarks(landmarks[i])
```

<a id="sym-498536"></a>

## IdentityModelFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 211 · function

```
void IdentityModelFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

AST · строки 211–220

```
213 Вызывает Init3DLandmarksConstraints(int(landmarks.size()))
215 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
217   Вызывает m->landmarkConstraints3d[i]->SetMeshLandmarks(m->meshLandmarks)
218   Вызывает m->landmarkConstraints3d[i]->SetTargetLandmarks(landmarks[i])
```

<a id="sym-498537"></a>

## IdentityModelFitting::SetCollisionMasks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 223 · function

```
void IdentityModelFitting::SetCollisionMasks(const VertexWeights<T> & maskSource,const VertexWeights<T> & maskTarget)
```

AST · строки 223–227

```
225 Вызывает m->collisionConstraints.SetSourceTopology(m->sourceMesh, maskSource.NonzeroVertices())
226 Вызывает m->collisionConstraints.SetTargetTopology(m->sourceMesh, maskTarget.NonzeroVertices())
```

<a id="sym-498538"></a>

## IdentityModelFitting::SetGlobalUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 230 · function

```
void IdentityModelFitting::SetGlobalUserDefinedLandmarkAndCurveWeights(const std::map<std::string,T> & userDefinedLandmarkAndCurveWeights)
```

AST · строки 230–241

```
233 Цикл — for (int i = 0; i < int(m->landmarkConstraints2d.size()); ++i)
235   Вызывает m->landmarkConstraints2d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights)
237 Цикл — for (int i = 0; i < int(m->landmarkConstraints3d.size()); ++i)
239   Вызывает m->landmarkConstraints3d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights)
```

<a id="sym-498539"></a>

## IdentityModelFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 244 · function

```
void IdentityModelFitting::SetPerInstanceUserDefinedLandmarkAndCurveWeights(const std::vector<std::map<std::string,T>> & userDefinedLandmarkAndCurveWeights)
```

AST · строки 244–260

```
247 Вызывает CARBON_ASSERT(m->landmarkConstraints2d.size() == userDefinedLandmarkAndCurveWeights.size(), "number of input weight instances does not align with number of landmark constraints")
249 Вызывает CARBON_ASSERT(m->landmarkConstraints3d.size() == userDefinedLandmarkAndCurveWeights.size(), "number of input weight instances does not align with number of landmark constraints")
252 Цикл — for (int i = 0; i < int(m->landmarkConstraints2d.size()); ++i)
254   Вызывает m->landmarkConstraints2d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights[i])
256 Цикл — for (int i = 0; i < int(m->landmarkConstraints3d.size()); ++i)
258   Вызывает m->landmarkConstraints3d[i]->SetUserDefinedLandmarkAndCurveWeights(userDefinedLandmarkAndCurveWeights[i])
```

<a id="sym-498540"></a>

## IdentityModelFitting::CurrentDeformedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 263 · function

```
const Eigen::Matrix<T,3,-1> & IdentityModelFitting::CurrentDeformedVertices() const
```

Возвращает результат m->CurrentDeformed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–266

```
265 Возвращает m->CurrentDeformed()
```

<a id="sym-498541"></a>

## IdentityModelFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 269 · function

```
Affine<T,3,3> IdentityModelFitting::RegisterRigid(const Affine<T,3,3> & source2target,const VertexWeights<T> & searchWeights,int numIterations,int scanFrame)
```

AST · строки 269–339

```
274 Вызывает CARBON_PRECONDITION(!source2target.HasScaling(), "the source2target transformation cannot contain any scaling component")
276 Объявляет — DeformationModelRigid<T> deformationModelRigid;
278 Вызывает deformationModelRigid.SetRigidTransformation(source2target)
279 Вызывает deformationModelRigid.SetVertices(m->CurrentDeformed())
280 Объявляет — Configuration currentConfig = deformationModelRigid.GetConfiguration();
281 Записывает в currentConfig["fixRotation"] значение m_rigidFittingConfig["fixRotation"]
282 Записывает в currentConfig["fixTranslation"] значение m_rigidFittingConfig["fixTranslation"]
283 Вызывает deformationModelRigid.SetConfiguration(currentConfig)
285 Вызывает UpdateIcpConfiguration(m_rigidFittingConfig)
286 Вызывает Update2DLandmarkConfiguration(m_rigidFittingConfig)
287 Вызывает Update3DLandmarkConfiguration(m_rigidFittingConfig)
288 Вызывает m->icpConstraints[scanFrame]->SetSourceWeights(searchWeights)
289 Вызывает m->icpConstraints[scanFrame]->ClearPreviousCorrespondences()
291 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
292 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
294 Если (!use3dLandmarks && !use2dLandmarks)
296   Вызывает LOG_WARNING("No landmark constraints set for rigid face fitting.")
299 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
301 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context); if (context || !m->icpConstraints[scanFrame]->HasCorrespondences()) { currentMesh.SetVertices(transformedVertices.Matrix()); currentMesh.CalculateVertexNormals(); } m->icpConstraints[scanFrame]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false); cost.Add(m->icpConstraints[scanFrame]->EvaluateICP(transformedVertices), T(1)); if (use2dLandmarks) { cost.Add(m->landmarkConstraints2d[scanFrame]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks) { cost.Add(m->landmarkConstraints3d[scanFrame]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1)); } return cost.CostToDiffData(); };
325 Объявляет — GaussNewtonSolver<T> solver;
327 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
328 Если (solver.Solve(evaluationFunction, numIterations))
330   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
331   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
334 Иначе
336   Вызывает LOG_WARNING("could not solve optimization problem")
338 Возвращает deformationModelRigid.RigidTransformation()
```

<a id="sym-498542"></a>

## IdentityModelFitting::RegisterRigid::__anon70e191470102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 301 · function

```
IdentityModelFitting::RegisterRigid::__anon70e191470102(Context<T>* context)
```

Лямбда AST · строки 301–323

```
301 Захват лямбды — [&]
302 Объявляет — Cost<T> cost;
304 Объявляет — const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context);
306 Если (context || !m->icpConstraints[scanFrame]->HasCorrespondences())
308   Вызывает currentMesh.SetVertices(transformedVertices.Matrix())
309   Вызывает currentMesh.CalculateVertexNormals()
311 Вызывает m->icpConstraints[scanFrame]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false)
312 Вызывает cost.Add(m->icpConstraints[scanFrame]->EvaluateICP(transformedVertices), T(1))
313 Если (use2dLandmarks)
315   Вызывает cost.Add(m->landmarkConstraints2d[scanFrame]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1))
317 Если (use3dLandmarks)
319   Вызывает cost.Add(m->landmarkConstraints3d[scanFrame]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1))
322 Возвращает cost.CostToDiffData()
```

<a id="sym-498543"></a>

## IdentityModelFitting::RegisterRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 342 · function

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterRigid(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations)
```

AST · строки 342–363

```
346 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
348 Объявляет — std::vector<Affine<T, 3, 3>> outSource2Target(source2target.size());
349 Если (m->alignedInputs)
351   Объявляет — auto src2Tgt = RegisterRigid(source2target[0], searchWeights[0], numIterations, 0);
352   Вызывает std::fill(outSource2Target.begin(), outSource2Target.end(), src2Tgt)
354 Иначе
356   Цикл — for (int frame = 0; frame < int(m->icpConstraints.size()); ++frame)
358     Записывает в outSource2Target[frame] значение RegisterRigid(source2target[frame], searchWeights[frame], numIterations, frame)
362 Возвращает outSource2Target
```

<a id="sym-498544"></a>

## IdentityModelFitting::ResetNonrigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 366 · function

```
void IdentityModelFitting::ResetNonrigid()
```

AST · строки 366–370

```
368 Вызывает m->deformationModelIdentity.ResetParameters()
369 Вызывает ResetFine()
```

<a id="sym-498545"></a>

## IdentityModelFitting::ResetFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 373 · function

```
void IdentityModelFitting::ResetFine()
```

AST · строки 373–377

```
375 Вызывает m->sourceOffsets.setZero()
376 Вызывает m->UpdateDeformed()
```

<a id="sym-498546"></a>

## IdentityModelFitting::RegisterNonRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 380 · function

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterNonRigid(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations)
```

AST · строки 380–498

```
384 Вызывает CARBON_PRECONDITION(m->deformationModelIdentity.NumParameters() > 0, "no identity model - first load model before nonrigid registration")
385 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
387 Записывает в m->isSourceIdentity значение true
388 Объявляет — std::vector<AffineVariable<QuaternionVariable<T>>> face2scanTransformVariables(source2target.size());
389 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
391   Вызывает face2scanTransformVariables[i].SetAffine(source2target[i])
392   Вызывает face2scanTransformVariables[i].MakeConstant(true, false)
395 Объявляет — Configuration config = m->deformationModelIdentity.GetConfiguration();
396 Вызывает config["optimizePose"].Set(false)
397 Записывает в config["modelRegularization"] значение m_modelFittingConfig["modelRegularization"]
398 Вызывает m->deformationModelIdentity.SetConfiguration(config)
400 Вызывает Update2DLandmarkConfiguration(m_modelFittingConfig)
401 Вызывает Update3DLandmarkConfiguration(m_modelFittingConfig)
402 Вызывает UpdateIcpConfiguration(m_modelFittingConfig)
403 Вызывает UpdateIcpWeights(searchWeights)
405 Объявляет — bool useInitialCorrespondences = true;
406 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
407 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
408 Объявляет — const bool useAllLandmarks = m_modelFittingConfig["useAllLandmarkConstraints"].template Value<bool>();
409 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
411 Если (!use3dLandmarks && !use2dLandmarks)
413   Вызывает LOG_WARNING("No landmark constraints set for identity model fitting.")
416 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataMatrix<T, 3, -1> stabilizedVertices = m->deformationModelIdentity.EvaluateVertices(context); std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices; DiffDataAffine<T, 3, 3> diffFace2ScanTransform; for (int i = 0; i < int(face2scanTransformVariables.size()); ++i) { if (m->alignedInputs && (i == 0)) { diffFace2ScanTransform = face2scanTransformVariables[0].EvaluateAffine(context); } if (!m->alignedInputs) { diffFace2ScanTransform = face2scanTransformVariables[i].EvaluateAffine(context); } transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices)); } for (int i = 0; i < int(m->icpConstraints.size()); ++i) { if (context || !m->icpConstraints[i]->HasCorrespondences()) { if (useInitialCorrespondences) { if (m->alignedInputs) { currentMesh.SetVertices(face2scanTransformVariables[0].Affine().Transform(m->CurrentDeformed())); } else { currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed())); } } else { currentMesh.SetVertices(transformedVertices[i].Matrix()); } currentMesh.CalculateVertexNormals(); if (context) { // when we use a Jacobian then we have an update step, and then we should not use the initial correspondences useInitialCorrespondences = false; } m->icpConstraints[i]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false); } cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i]), T(1)); if (use2dLandmarks && (useAllLandmarks || (i == 0))) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks && (useAllLandmarks || (i == 0))) { cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } } cost.Add(m->deformationModelIdentity.EvaluateModelConstraints(context), T(1)); return cost.CostToDiffData(); };
478 Объявляет — GaussNewtonSolver<T> solver;
479 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
480 Если (solver.Solve(evaluationFunction, numIterations))
482   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
483   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
484   Вызывает m->UpdateDeformed()
486 Иначе
488   Вызывает LOG_WARNING("could not solve optimization problem")
491 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms(face2scanTransformVariables.size());
492 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
494   Записывает в updatedTransforms[i] значение face2scanTransformVariables[i].Affine()
497 Возвращает updatedTransforms
```

<a id="sym-498547"></a>

## IdentityModelFitting::RegisterNonRigid::__anon70e191470202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 416 · function

```
IdentityModelFitting::RegisterNonRigid::__anon70e191470202(Context<T>* context)
```

Лямбда AST · строки 416–476

```
416 Захват лямбды — [&]
417 Объявляет — Cost<T> cost;
419 Объявляет — const DiffDataMatrix<T, 3, -1> stabilizedVertices = m->deformationModelIdentity.EvaluateVertices(context);
420 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices;
421 Объявляет — DiffDataAffine<T, 3, 3> diffFace2ScanTransform;
422 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
424   Если (m->alignedInputs && (i == 0))
426     Записывает в diffFace2ScanTransform значение face2scanTransformVariables[0].EvaluateAffine(context)
428   Если (!m->alignedInputs)
430     Записывает в diffFace2ScanTransform значение face2scanTransformVariables[i].EvaluateAffine(context)
432   Вызывает transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices))
435 Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
437   Если (context || !m->icpConstraints[i]->HasCorrespondences())
439     Если (useInitialCorrespondences)
441       Если (m->alignedInputs)
443         Вызывает currentMesh.SetVertices(face2scanTransformVariables[0].Affine().Transform(m->CurrentDeformed()))
445       Иначе
447         Вызывает currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed()))
450     Иначе
452       Вызывает currentMesh.SetVertices(transformedVertices[i].Matrix())
454     Вызывает currentMesh.CalculateVertexNormals()
455     Если (context)
458       Записывает в useInitialCorrespondences значение false
460     Вызывает m->icpConstraints[i]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false)
463   Вызывает cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i]), T(1))
464   Если (use2dLandmarks && (useAllLandmarks || (i == 0)))
466     Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
468   Если (use3dLandmarks && (useAllLandmarks || (i == 0)))
470     Вызывает cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
473 Вызывает cost.Add(m->deformationModelIdentity.EvaluateModelConstraints(context), T(1))
475 Возвращает cost.CostToDiffData()
```

<a id="sym-498548"></a>

## IdentityModelFitting::RegisterNonRigidAsset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 501 · function

```
Affine<T,3,3> IdentityModelFitting::RegisterNonRigidAsset(const std::vector<Affine<T,3,3>> & head2Scan,const Affine<T,3,3> & asset2Head,const std::vector<VertexWeights<T>> & searchWeights,int numIterations)
```

AST · строки 501–626

```
506 Вызывает CARBON_PRECONDITION(m->deformationModelIdentity.NumParameters() > 0, "no identity model - first load model before nonrigid registration")
507 Вызывает CARBON_ASSERT(m->icpConstraints.size() == head2Scan.size(), "number of targets does not match number of icp constraints")
509 Записывает в m->isSourceIdentity значение true
510 Объявляет — std::vector<DiffDataAffine<T, 3, 3>> head2ScanDiff;
512 Цикл — for (int i = 0; i < int(head2Scan.size()); ++i)
514   Вызывает head2ScanDiff.push_back(DiffDataAffine<T, 3, 3>(head2Scan[i].Matrix()))
517 Объявляет — AffineVariable<QuaternionVariable<T>> asset2HeadVariable;
518 Вызывает asset2HeadVariable.SetAffine(asset2Head)
519 Вызывает asset2HeadVariable.MakeConstant(true, false)
521 Объявляет — Configuration config = m->deformationModelIdentity.GetConfiguration();
522 Вызывает config["optimizePose"].Set(false)
523 Записывает в config["modelRegularization"] значение m_modelFittingConfig["modelRegularization"]
524 Вызывает m->deformationModelIdentity.SetConfiguration(config)
526 Вызывает Update2DLandmarkConfiguration(m_modelFittingConfig)
527 Вызывает Update3DLandmarkConfiguration(m_modelFittingConfig)
528 Вызывает UpdateIcpConfiguration(m_modelFittingConfig)
529 Вызывает UpdateIcpWeights(searchWeights)
531 Объявляет — bool useInitialCorrespondences = true;
532 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
533 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
534 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
536 Если (!use3dLandmarks && !use2dLandmarks)
538   Вызывает LOG_WARNING("No landmark constraints set for identity model fitting.")
541 Объявляет — GatherFunction<T> gather;
542 Объявляет — Eigen::VectorXi gatherIndices = Eigen::VectorXi::Zero(currentMesh.NumVertices());
543 Объявляет — Eigen::VectorX<T> vertexWeights = Eigen::VectorX<T>::Ones(currentMesh.NumVertices());
544 Цикл — for (int i = 0; i < currentMesh.NumVertices(); i++)
546   Записывает в gatherIndices[i] значение 3 * i + 2
549 Объявляет — Eigen::VectorX<T> depthValues = currentMesh.Vertices().row(2);
550 Объявляет — DiffData<T> diffTgtDepthValues(depthValues);
551 Объявляет — T depthReg = m_modelFittingConfig["depthRegularization"].template Value<T>();
553 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataMatrix<T, 3, -1> stabilizedVertices = m->deformationModelIdentity.EvaluateVertices(context); std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices; DiffDataAffine<T, 3, 3> diffTeethToHeadTransform = asset2HeadVariable.EvaluateAffine(context); DiffDataMatrix<T, 3, -1> diffVerticesInHeadSpace = diffTeethToHeadTransform.Transform(stabilizedVertices); for (int i = 0; i < int(head2ScanDiff.size()); ++i) { transformedVertices.push_back(head2ScanDiff[i].Transform(diffVerticesInHeadSpace)); } for (int i = 0; i < int(m->icpConstraints.size()); ++i) { if (context || !m->icpConstraints[i]->HasCorrespondences()) { if (useInitialCorrespondences) { const Affine<T, 3, 3> teeth2Scan = head2Scan[i] * asset2Head; currentMesh.SetVertices(teeth2Scan.Transform(m->CurrentDeformed())); } else { currentMesh.SetVertices(transformedVertices[i].Matrix()); } currentMesh.CalculateVertexNormals(); if (context) { // when we use a Jacobian then we have an update step, and then we should not use the initial correspondences useInitialCorrespondences = false; } m->icpConstraints[i]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false); } cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i]), T(1)); if (use2dLandmarks) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks) { cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } } cost.Add(m->deformationModelIdentity.EvaluateModelConstraints(context), T(1)); if (depthReg > 0) { const DiffDataMatrix<T, -1, 1> flatDiffVerticesInHeadSpace((int)currentMesh.NumVertices() * 3, 1, std::move(diffVerticesInHeadSpace)); const DiffData<T> diffCurrDepthValues = gather.Gather(flatDiffVerticesInHeadSpace, gatherIndices, 1); DiffData<T> depthResidual = diffCurrDepthValues - diffTgtDepthValues; cost.Add(std::move(depthResidual), depthReg); } return cost.CostToDiffData(); };
612 Объявляет — GaussNewtonSolver<T> solver;
613 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
614 Если (solver.Solve(evaluationFunction, numIterations))
616   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
617   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
618   Вызывает m->UpdateDeformed()
620 Иначе
622   Вызывает LOG_WARNING("could not solve optimization problem")
625 Возвращает asset2HeadVariable.Affine()
```

<a id="sym-498549"></a>

## IdentityModelFitting::RegisterNonRigidAsset::__anon70e191470302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 553 · function

```
IdentityModelFitting::RegisterNonRigidAsset::__anon70e191470302(Context<T>* context)
```

Лямбда AST · строки 553–610

```
553 Захват лямбды — [&]
554 Объявляет — Cost<T> cost;
556 Объявляет — const DiffDataMatrix<T, 3, -1> stabilizedVertices = m->deformationModelIdentity.EvaluateVertices(context);
557 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices;
558 Объявляет — DiffDataAffine<T, 3, 3> diffTeethToHeadTransform = asset2HeadVariable.EvaluateAffine(context);
559 Объявляет — DiffDataMatrix<T, 3, -1> diffVerticesInHeadSpace = diffTeethToHeadTransform.Transform(stabilizedVertices);
561 Цикл — for (int i = 0; i < int(head2ScanDiff.size()); ++i)
563   Вызывает transformedVertices.push_back(head2ScanDiff[i].Transform(diffVerticesInHeadSpace))
566 Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
568   Если (context || !m->icpConstraints[i]->HasCorrespondences())
570     Если (useInitialCorrespondences)
572       Объявляет — const Affine<T, 3, 3> teeth2Scan = head2Scan[i] * asset2Head;
573       Вызывает currentMesh.SetVertices(teeth2Scan.Transform(m->CurrentDeformed()))
575     Иначе
577       Вызывает currentMesh.SetVertices(transformedVertices[i].Matrix())
579     Вызывает currentMesh.CalculateVertexNormals()
580     Если (context)
583       Записывает в useInitialCorrespondences значение false
585     Вызывает m->icpConstraints[i]->SetupCorrespondences(currentMesh, /*useTarget2Source=*/false)
588   Вызывает cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i]), T(1))
589   Если (use2dLandmarks)
591     Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
593   Если (use3dLandmarks)
595     Вызывает cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
598 Вызывает cost.Add(m->deformationModelIdentity.EvaluateModelConstraints(context), T(1))
600 Если (depthReg > 0)
602   Объявляет — const DiffDataMatrix<T, -1, 1> flatDiffVerticesInHeadSpace((int)currentMesh.NumVertices() * 3, 1, std::move(diffVerticesInHeadSpace));
603   Объявляет — const DiffData<T> diffCurrDepthValues = gather.Gather(flatDiffVerticesInHeadSpace, gatherIndices, 1);
604   Объявляет — DiffData<T> depthResidual = diffCurrDepthValues - diffTgtDepthValues;
606   Вызывает cost.Add(std::move(depthResidual), depthReg)
609 Возвращает cost.CostToDiffData()
```

<a id="sym-498550"></a>

## IdentityModelFitting::RegisterFine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 629 · function

```
std::vector<Affine<T,3,3>> IdentityModelFitting::RegisterFine(const std::vector<Affine<T,3,3>> & source2target,const std::vector<VertexWeights<T>> & searchWeights,int numIterations)
```

AST · строки 629–783

```
633 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
635 Объявляет — std::vector<AffineVariable<QuaternionVariable<T>>> face2scanTransformVariables(source2target.size());
636 Объявляет — const bool optimizePose = m_fineFittingConfig["optimizePose"].template Value<bool>();
637 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
639   Вызывает face2scanTransformVariables[i].SetAffine(source2target[i])
640   Вызывает face2scanTransformVariables[i].MakeConstant(!optimizePose, !optimizePose)
643 Объявляет — DeformationModelVertex<T> deformationModelVertex;
644 Вызывает deformationModelVertex.SetMeshTopology(m->sourceMesh)
645 Вызывает deformationModelVertex.SetRestVertices(m->CurrentBase())
646 Вызывает deformationModelVertex.SetVertexOffsets(m->sourceOffsets)
647 Вызывает deformationModelVertex.SetRigidTransformation(Affine<T, 3, 3>())
650 Объявляет — Configuration config = deformationModelVertex.GetConfiguration();
651 Вызывает config["optimizePose"].Set(false)
652 Записывает в config["vertexOffsetRegularization"] значение m_fineFittingConfig["vertexOffsetRegularization"]
653 Записывает в config["projectiveStrain"] значение m_fineFittingConfig["projectiveStrain"]
654 Записывает в config["greenStrain"] значение m_fineFittingConfig["greenStrain"]
655 Записывает в config["quadraticBending"] значение m_fineFittingConfig["quadraticBending"]
656 Записывает в config["dihedralBending"] значение m_fineFittingConfig["dihedralBending"]
657 Записывает в config["vertexLaplacian"] значение m_fineFittingConfig["vertexLaplacian"]
658 Записывает в config["vertexOffsetRegularization"] значение m_fineFittingConfig["vertexOffsetRegularization"]
659 Вызывает deformationModelVertex.SetConfiguration(config)
661 Вызывает Update2DLandmarkConfiguration(m_fineFittingConfig)
662 Вызывает Update3DLandmarkConfiguration(m_fineFittingConfig)
663 Вызывает UpdateIcpConfiguration(m_fineFittingConfig)
664 Вызывает UpdateIcpWeights(searchWeights)
666 Объявляет — bool useInitialCorrespondences = true;
667 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
668 Объявляет — const bool sampleScan = m_fineFittingConfig["sampleScan"].template Value<bool>();
669 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
670 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
671 Объявляет — const float collisionWeight = m_fineFittingConfig["collisionWeight"].template Value<float>();
673 Если (!use3dLandmarks && !use2dLandmarks)
675   Вызывает LOG_WARNING("No landmark constraints set for fine id fitting.")
678 Объявляет — std::shared_ptr<const typename CollisionConstraints<T>::Data> collisionConstraintsData;
680 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const auto [stabilizedVertices, _] = deformationModelVertex.EvaluateBothStabilizedAndTransformedVertices(context); std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices; DiffDataAffine<T, 3, 3> diffFace2ScanTransform; for (int i = 0; i < int(face2scanTransformVariables.size()); ++i) { if (m->alignedInputs && (i == 0)) { diffFace2ScanTransform = face2scanTransformVariables[0].EvaluateAffine(context); } if (!m->alignedInputs) { diffFace2ScanTransform = face2scanTransformVariables[i].EvaluateAffine(context); } transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices)); } for (int i = 0; i < int(m->icpConstraints.size()); ++i) { if (context || !m->icpConstraints[i]->HasCorrespondences()) { if (useInitialCorrespondences) { if (m->alignedInputs) { currentMesh.SetVertices(face2scanTransformVariables[0].Affine().Transform(m->CurrentDeformed())); } else { currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed())); } } else { currentMesh.SetVertices(transformedVertices[i].Matrix()); } currentMesh.CalculateVertexNormals(); if (context) { // when we use a Jacobian then we have an update step, and then we should not use the initial correspondences useInitialCorrespondences = false; } if (collisionWeight > 0) { collisionConstraintsData = m->collisionConstraints.CalculateCollisions(currentMesh, currentMesh); } else { collisionConstraintsData.reset(); } m->icpConstraints[i]->SetupCorrespondences(currentMesh, sampleScan); } Cost<T> icpResidual = m->icpConstraints[i]->EvaluateICP(transformedVertices[i]); if (icpResidual.Size() > 0) { // resize the "energy of the ICP constraints" to be the same whether model or scan are sampled cost.Add(std::move(icpResidual), T(1) / T(icpResidual.Size()) * T(96196)); } if (use2dLandmarks && (i == 0)) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks) { cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if ((collisionWeight > 0) && (i == 0) && collisionConstraintsData) { cost.Add(collisionConstraintsData->Evaluate(transformedVertices[i], transformedVertices[i]), collisionWeight); } } cost.Add(deformationModelVertex.EvaluateModelConstraints(context), T(1)); return cost.CostToDiffData(); };
761 Объявляет — GaussNewtonSolver<T> solver;
763 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
764 Если (solver.Solve(evaluationFunction, numIterations))
766   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
767   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
768   Записывает в m->sourceOffsets значение deformationModelVertex.VertexOffsets()
769   Вызывает m->UpdateDeformed()
771 Иначе
773   Вызывает LOG_WARNING("could not solve optimization problem")
776 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms(face2scanTransformVariables.size());
777 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
779   Записывает в updatedTransforms[i] значение face2scanTransformVariables[i].Affine()
782 Возвращает updatedTransforms
```

<a id="sym-498551"></a>

## IdentityModelFitting::RegisterFine::__anon70e191470402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 680 · function

```
IdentityModelFitting::RegisterFine::__anon70e191470402(Context<T>* context)
```

Лямбда AST · строки 680–759

```
680 Захват лямбды — [&]
681 Объявляет — Cost<T> cost;
683 Объявляет — const auto [stabilizedVertices, _] = deformationModelVertex.EvaluateBothStabilizedAndTransformedVertices(context);
684 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices;
686 Объявляет — DiffDataAffine<T, 3, 3> diffFace2ScanTransform;
687 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
689   Если (m->alignedInputs && (i == 0))
691     Записывает в diffFace2ScanTransform значение face2scanTransformVariables[0].EvaluateAffine(context)
693   Если (!m->alignedInputs)
695     Записывает в diffFace2ScanTransform значение face2scanTransformVariables[i].EvaluateAffine(context)
697   Вызывает transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices))
700 Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
702   Если (context || !m->icpConstraints[i]->HasCorrespondences())
704     Если (useInitialCorrespondences)
706       Если (m->alignedInputs)
708         Вызывает currentMesh.SetVertices(face2scanTransformVariables[0].Affine().Transform(m->CurrentDeformed()))
710       Иначе
712         Вызывает currentMesh.SetVertices(face2scanTransformVariables[i].Affine().Transform(m->CurrentDeformed()))
715     Иначе
717       Вызывает currentMesh.SetVertices(transformedVertices[i].Matrix())
719     Вызывает currentMesh.CalculateVertexNormals()
720     Если (context)
723       Записывает в useInitialCorrespondences значение false
725     Если (collisionWeight > 0)
727       Записывает в collisionConstraintsData значение m->collisionConstraints.CalculateCollisions(currentMesh, currentMesh)
729     Иначе
731       Вызывает collisionConstraintsData.reset()
733     Вызывает m->icpConstraints[i]->SetupCorrespondences(currentMesh, sampleScan)
736   Объявляет — Cost<T> icpResidual = m->icpConstraints[i]->EvaluateICP(transformedVertices[i]);
737   Если (icpResidual.Size() > 0)
740     Вызывает cost.Add(std::move(icpResidual), T(1) / T(icpResidual.Size()) * T(96196))
743   Если (use2dLandmarks && (i == 0))
745     Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
747   Если (use3dLandmarks)
749     Вызывает cost.Add(m->landmarkConstraints3d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
751   Если ((collisionWeight > 0) && (i == 0) && collisionConstraintsData)
753     Вызывает cost.Add(collisionConstraintsData->Evaluate(transformedVertices[i], transformedVertices[i]), collisionWeight)
756 Вызывает cost.Add(deformationModelVertex.EvaluateModelConstraints(context), T(1))
758 Возвращает cost.CostToDiffData()
```

<a id="sym-498552"></a>

## IdentityModelFitting::CurrentMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 786 · function

```
const std::map<std::string,Eigen::Vector3<T>> IdentityModelFitting::CurrentMeshLandmarks() const
```

AST · строки 786–796

```
788 Объявляет — const auto currentVertices = m->CurrentDeformed();
789 Объявляет — std::map<std::string, Eigen::Vector3<T>> meshPositions;
791 Перебор — for (const auto& [landmarkName, bc] : m->meshLandmarks.LandmarksBarycentricCoordinates())
793   Вызывает meshPositions.emplace(landmarkName, bc.template Evaluate<3>(currentVertices))
795 Возвращает meshPositions
```

<a id="sym-498553"></a>

## IdentityModelFitting::CurrentMeshCurves

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 799 · function

```
const std::map<std::string,std::vector<Eigen::Vector3<T>>> IdentityModelFitting::CurrentMeshCurves() const
```

AST · строки 799–813

```
801 Объявляет — const auto currentVertices = m->CurrentDeformed();
802 Объявляет — std::map<std::string, std::vector<Eigen::Vector3<T>>> meshPositions;
803 Перебор — for (const auto& [curveName, bc] : m->meshLandmarks.MeshCurvesBarycentricCoordinates())
805   Объявляет — std::vector<Eigen::Vector3<T>> currentPoints;
806   Цикл — for (int i = 0; i < int(bc.size()); ++i)
808     Вызывает currentPoints.push_back(bc[i].template Evaluate<3>(currentVertices))
810   Вызывает meshPositions.emplace(curveName, currentPoints)
812 Возвращает meshPositions
```

<a id="sym-498554"></a>

## IdentityModelFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 816 · function

```
void IdentityModelFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

AST · строки 816–827

```
818 Перебор — for (auto icpConstr : m->icpConstraints)
820   Объявляет — Configuration currentConfig = icpConstr->GetConfiguration();
821   Записывает в currentConfig["geometryWeight"] значение targetConfig["geometryWeight"]
822   Записывает в currentConfig["point2point"] значение targetConfig["point2point"]
823   Записывает в currentConfig["useDistanceThreshold"] значение targetConfig["useDistanceThreshold"]
824   Записывает в currentConfig["minimumDistanceThreshold"] значение targetConfig["minimumDistanceThreshold"]
825   Вызывает icpConstr->SetConfiguration(currentConfig)
```

<a id="sym-498555"></a>

## IdentityModelFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 830 · function

```
void IdentityModelFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 830–839

```
832 Перебор — for (auto landmarkConstr : m->landmarkConstraints2d)
834   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
835   Записывает в currentConfig["landmarksWeight"] значение targetConfig["landmarksWeight"]
836   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
837   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498556"></a>

## IdentityModelFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 842 · function

```
void IdentityModelFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 842–851

```
844 Перебор — for (auto landmarkConstr : m->landmarkConstraints3d)
846   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
847   Записывает в currentConfig["landmarksWeight"] значение targetConfig["3DlandmarksWeight"]
848   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
849   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498557"></a>

## IdentityModelFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/IdentityModelFitting.cpp, строка 854 · function

```
void IdentityModelFitting::UpdateIcpWeights(const std::vector<VertexWeights<T>> & weights)
```

AST · строки 854–863

```
856 Объявляет — int i = 0;
857 Перебор — for (auto icp : m->icpConstraints)
859   Вызывает icp->SetSourceWeights(weights[i])
860   Вызывает icp->ClearPreviousCorrespondences()
861   Операция — ++i
```

<a id="sym-498558"></a>

## PcaRigFitting::PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 57 · function

```
PcaRigFitting::PcaRigFitting()
```

AST · строки 57–58

```
57 Инициализирует — : m(new Private)
58 Пустое тело функции.
```

<a id="sym-498559"></a>

## PcaRigFitting::~PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 60 · prototype

```
PcaRigFitting::~PcaRigFitting()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498560"></a>

## PcaRigFitting::PcaRigFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 61 · prototype

```
PcaRigFitting::PcaRigFitting(PcaRigFitting && other)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498561"></a>

## PcaRigFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 62 · prototype

```
PcaRigFitting<T> & PcaRigFitting::operator =(PcaRigFitting && other)
```

Явное объявление · строки 62–62

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498562"></a>

## PcaRigFitting::SetFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 65 · function

```
void PcaRigFitting::SetFlowConstraints(const std::map<std::string,std::shared_ptr<const FlowConstraintsData<T>>> & flowConstraintsData)
```

AST · строки 65–70

```
67 Вызывает m_pcaRigFittingConfig["useFlowConstraints"].Set(true)
68 Вызывает m->modelFlowConstraints.SetFlowData(flowConstraintsData)
69 Вызывает m->modelFlowConstraints.SetFlowWeight(m_pcaRigFittingConfig["flowWeight"].template Value<T>())
```

<a id="sym-498563"></a>

## PcaRigFitting::HasFlowConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 73 · function

```
bool PcaRigFitting::HasFlowConstraints() const
```

AST · строки 73–76

```
75 Возвращает m->modelFlowConstraints.FlowData().size() > 0
```

<a id="sym-498564"></a>

## PcaRigFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 79 · function

```
void PcaRigFitting::InitIcpConstraints(int numOfObservations)
```

AST · строки 79–90

```
81 Если (int(m->icpConstraints.size()) != numOfObservations)
83   Вызывает m->icpConstraints.resize(numOfObservations)
86 Цикл — for (int i = 0; i < numOfObservations; i++)
88   Записывает в m->icpConstraints[i] значение std::make_shared<ICPConstraints<T>>()
```

<a id="sym-498565"></a>

## PcaRigFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 93 · function

```
void PcaRigFitting::Init2DLandmarksConstraints(int numOfObservations)
```

AST · строки 93–111

```
95 Вызывает m->landmarkConstraints2d.clear()
96 Вызывает m->lipClosure.clear()
97 Вызывает m->lipClosureConstraints.clear()
99 Если (int(m->landmarkConstraints2d.size()) != numOfObservations)
101   Вызывает m->landmarkConstraints2d.resize(numOfObservations)
102   Вызывает m->lipClosure.resize(numOfObservations)
103   Вызывает m->lipClosureConstraints.resize(numOfObservations)
106 Цикл — for (int i = 0; i < numOfObservations; i++)
108   Записывает в m->landmarkConstraints2d[i] значение std::make_shared<LandmarkConstraints2D<T>>()
109   Записывает в m->lipClosureConstraints[i] значение std::make_shared<LipClosureConstraints<T>>()
```

<a id="sym-498566"></a>

## PcaRigFitting::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 114 · function

```
void PcaRigFitting::LoadRig(dna::Reader * reader)
```

AST · строки 114–121

```
116 Записывает в m->pcaFaceTracking значение std::make_shared<PCAFaceFitting>()
117 Вызывает m->pcaFaceTracking->LoadPCARig(reader)
118 Записывает в m->pcaCoeffs значение Eigen::VectorX<T> {}
119 Записывает в m->pcaCoeffsNeck значение Eigen::VectorX<T> {}
120 Вызывает m->pcaFaceTrackingStates.clear()
```

<a id="sym-498567"></a>

## PcaRigFitting::SaveRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 124 · function

```
void PcaRigFitting::SaveRig(dna::Writer * writer)
```

Передаёт управление m->pcaFaceTracking->SavePCARig с аргументами writer. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает m->pcaFaceTracking->SavePCARig(writer)
```

<a id="sym-498568"></a>

## PcaRigFitting::IsRigLoaded

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 127 · function

```
bool PcaRigFitting::IsRigLoaded() const
```

Выбирает возвращаемое выражение по условию m->pcaFaceTracking. При истинном условии вычисляется true, при ложном — false.

AST · строки 127–127

```
127 Возвращает m->pcaFaceTracking ? true : false
```

<a id="sym-498569"></a>

## PcaRigFitting::HasNeckPCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 130 · function

```
bool PcaRigFitting::HasNeckPCA() const
```

AST · строки 130–130

```
130 Возвращает m->pcaFaceTracking ? (m->pcaFaceTracking->GetPCARig().neckPCA.NumPCAModes() > 0) : false
```

<a id="sym-498570"></a>

## PcaRigFitting::GetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 133 · function

```
rt::PCARig PcaRigFitting::GetRig()
```

AST · строки 133–137

```
135 Вызывает CARBON_ASSERT(m->pcaFaceTracking, "PCA rig not loaded.")
136 Возвращает m->pcaFaceTracking->GetPCARig()
```

<a id="sym-498571"></a>

## PcaRigFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 140 · function

```
void PcaRigFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

AST · строки 140–144

```
142 Записывает в m->maskUpperLip значение maskUpperLip
143 Записывает в m->maskLowerLip значение maskLowerLip
```

<a id="sym-498572"></a>

## PcaRigFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 147 · function

```
void PcaRigFitting::SetMeshLandmarks(const MeshLandmarks<T> & headMeshLandmarks,const MeshLandmarks<T> & teethMeshLandmarks,const MeshLandmarks<T> & eyeLeftMeshLandmarks,const MeshLandmarks<T> & eyeRightMeshLandmarks)
```

AST · строки 147–156

```
152 Записывает в m->headMeshLandmarks значение headMeshLandmarks
153 Записывает в m->teethMeshLandmarks значение teethMeshLandmarks
154 Записывает в m->eyeLeftMeshLandmarks значение eyeLeftMeshLandmarks
155 Записывает в m->eyeRightMeshLandmarks значение eyeRightMeshLandmarks
```

<a id="sym-498573"></a>

## PcaRigFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 159 · function

```
void PcaRigFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

AST · строки 159–170

```
161 Вызывает InitIcpConstraints(int(targetDepths.size()))
163 Цикл — for (size_t i = 0; i < targetDepths.size(); ++i)
165   Цикл — for (size_t j = 0; j < targetDepths[i].size(); ++j)
167     Вызывает m->icpConstraints[i]->AddTargetDepthAndNormals(targetDepths[i][j])
```

<a id="sym-498574"></a>

## PcaRigFitting::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 173 · function

```
void PcaRigFitting::SetTopology(const Mesh<T> & topology)
```

AST · строки 173–178

```
175 Записывает в m->topology значение topology
176 Записывает в m->triangulatedTopology значение topology
177 Вызывает m->triangulatedTopology.Triangulate()
```

<a id="sym-498575"></a>

## PcaRigFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 181 · function

```
void PcaRigFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

AST · строки 181–193

```
183 Вызывает InitIcpConstraints(int(targetMeshes.size()))
185 Цикл — for (int i = 0; i < int(targetMeshes.size()); ++i)
187   Вызывает m->icpConstraints[i]->SetTargetMesh(*targetMeshes[i])
188   Если (targetWeights.size() > 0)
190     Вызывает m->icpConstraints[i]->SetTargetWeights(targetWeights[i])
```

<a id="sym-498576"></a>

## PcaRigFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 196 · function

```
void PcaRigFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

AST · строки 196–219

```
198 Вызывает Init2DLandmarksConstraints(int(landmarks.size()))
200 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
202   Вызывает m->landmarkConstraints2d[i]->SetMeshLandmarks(m->headMeshLandmarks)
203   Вызывает m->landmarkConstraints2d[i]->SetTargetLandmarks(landmarks[i])
205   Перебор — for (const auto& [landmarkInstance, camera] : landmarks[i])
207     Вызывает m->lipClosure[i].Add(landmarkInstance, camera)
209   Если (m->lipClosure[i].Valid())
211     Вызывает m->lipClosureConstraints[i]->SetTopology(m->topology, m->maskUpperLip.NonzeroVertices(), m->headMeshLandmarks.InnerUpperLipContourLines(), m->maskLowerLip.NonzeroVertices(), m->headMeshLandmarks.InnerLowerLipContourLines())
216     Вызывает m->lipClosureConstraints[i]->SetLipClosure(m->lipClosure[i])
```

<a id="sym-498577"></a>

## PcaRigFitting::SetCurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 222 · function

```
void PcaRigFitting::SetCurrentVertices(const Eigen::Matrix<T,3,-1> & headVertices)
```

AST · строки 222–239

```
224 Если ((int)headVertices.cols() != m->topology.NumVertices())
226   Вызывает CARBON_CRITICAL("Invalid number of vertices")
229 Объявляет — const auto& pcaRig = m->pcaFaceTracking->GetPCARig();
230 Объявляет — rt::HeadVertexState<float> state;
231 Записывает в state.faceVertices значение headVertices
232 Обновляет state.faceVertices.colwise() операцией += с pcaRig.offset
233 Записывает в m->pcaCoeffs значение pcaRig.Project(state, m->pcaCoeffs)
234 Если (pcaRig.NumCoeffsNeck() > 0)
236   Объявляет — rt::HeadVertexState<float> pcaState = pcaRig.EvaluatePCARig(m->pcaCoeffs);
237   Записывает в m->pcaCoeffsNeck значение pcaRig.ProjectNeck(state, pcaState, m->pcaCoeffsNeck)
```

<a id="sym-498578"></a>

## PcaRigFitting::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 242 · function

```
Eigen::Matrix<T,3,-1> PcaRigFitting::CurrentVertices(const int meshId)
```

AST · строки 242–250

```
244 Вызывает CARBON_ASSERT(meshId < 4, "mesh id out of scope")
245 Если (meshId < 4)
247   Возвращает m->currentDeformed[meshId]
249 Возвращает Eigen::Matrix<T, 3, -1>{}
```

<a id="sym-498579"></a>

## PcaRigFitting::RegisterPcaRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 253 · function

```
std::vector<Affine<T,3,3>> PcaRigFitting::RegisterPcaRig(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & faceSearchWeights,const VertexWeights<T> & neckSearchWeights,int numIterations)
```

AST · строки 253–399

```
258 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
260 Вызывает Update2DLandmarkConfiguration(m_pcaRigFittingConfig)
261 Вызывает UpdateLipClosureConfiguration(m_pcaRigFittingConfig)
262 Вызывает UpdateIcpConfiguration(m_pcaRigFittingConfig)
263 Вызывает UpdateIcpWeights(faceSearchWeights)
265 Вызывает m->pcaFaceTracking->LoadFaceMeshLandmarks(m->headMeshLandmarks)
266 Вызывает m->pcaFaceTracking->LoadEyeLeftMeshLandmarks(m->eyeLeftMeshLandmarks)
267 Вызывает m->pcaFaceTracking->LoadEyeRightMeshLandmarks(m->eyeRightMeshLandmarks)
268 Вызывает m->pcaFaceTracking->LoadTeethMeshLandmarks(m->teethMeshLandmarks)
270 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
272 Если (!use2dLandmarks)
274   Вызывает LOG_WARNING("No landmark constraints set for pca rig fitting.")
277 Объявляет — Mesh<T> currentMesh = m->triangulatedTopology;
279 Объявляет — PCAFaceFitting::Settings settings;
280 Записывает в settings.iterations значение numIterations
281 Записывает в settings.pcaRegularization значение m_pcaRigFittingConfig["regularization"].template Value<float>()
282 Записывает в settings.withRigid значение m_pcaRigFittingConfig["optimizePose"].template Value<bool>()
283 Записывает в settings.pcaVelocityRegularization значение m_pcaRigFittingConfig["velocity"].template Value<float>()
284 Записывает в settings.pcaAccelerationRegularization значение m_pcaRigFittingConfig["acceleration"].template Value<float>()
286 Объявляет — const bool withFlow = m_pcaRigFittingConfig["useFlowConstraints"].template Value<bool>();
288 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms = source2target;
289 Объявляет — std::vector<Eigen::VectorXf> pcaCoeffsPrevFrames;
291 Если (m->pcaCoeffs.size() != m->pcaFaceTracking->GetPCARig().NumCoeffs())
293   Записывает в m->pcaCoeffs значение Eigen::VectorXf::Zero(m->pcaFaceTracking->GetPCARig().NumCoeffs())
296 Если (m->pcaCoeffsNeck.size() != m->pcaFaceTracking->GetPCARig().NumCoeffsNeck())
298   Записывает в m->pcaCoeffsNeck значение Eigen::VectorXf::Zero(m->pcaFaceTracking->GetPCARig().NumCoeffsNeck())
301 Объявляет — Affine<float, 3, 3> rigid = source2target[0] * m->pcaFaceTracking->PCARigToMesh();
302 Объявляет — std::vector<DepthmapConstraints> depthmapConstraints;
303 Объявляет — std::vector<FlowConstraints<T>*> flowConstraints;
304 Если (withFlow)
306   Вызывает flowConstraints.push_back(&m->modelFlowConstraints)
309 Вызывает m->pcaFaceTracking->FitPCAData(m->triangulatedTopology, depthmapConstraints, m->icpConstraints[0].get(), m->landmarkConstraints2d[0].get(), flowConstraints, nullptr, m->lipClosureConstraints[0].get(), rigid, m->pcaCoeffs, pcaCoeffsPrevFrames, settings, m->pcaFaceTrackingStates)
322 Записывает в updatedTransforms[0] значение rigid * m->pcaFaceTracking->PCARigToMesh().Inverse()
324 Объявляет — const Eigen::Matrix3Xf facePCAVertices = m->pcaFaceTracking->GetPCARig().facePCA.EvaluateLinearized(m->pcaCoeffs, rt::LinearVertexModel<float>::EvaluationMode::STATIC);
326 Записывает в m->currentDeformed[0] значение m->pcaFaceTracking->PCARigToMesh().Transform(facePCAVertices)
327 Записывает в m->currentDeformed[1] значение m->pcaFaceTracking->PCARigToMesh().Transform(m->pcaFaceTracking->GetPCARig().teethPCA.EvaluateLinearized(m->pcaCoeffs, rt::LinearVertexModel<float>::EvaluationMode:: STATIC))
331 Записывает в m->currentDeformed[2] значение m->pcaFaceTracking->PCARigToMesh().Transform(m->pcaFaceTracking->GetPCARig().eyeLeftTransformPCA.EvaluateVertices(m->pcaCoeffs, rt::LinearVertexModel<float>:: EvaluationMode::STATIC))
335 Записывает в m->currentDeformed[3] значение m->pcaFaceTracking->PCARigToMesh().Transform(m->pcaFaceTracking->GetPCARig().eyeRightTransformPCA.EvaluateVertices(m->pcaCoeffs, rt::LinearVertexModel<float>:: EvaluationMode::STATIC))
340 Объявляет — DeformationModelRigid<T> deformationModelRigid;
341 Вызывает deformationModelRigid.SetVertices(m->currentDeformed[0])
343 Цикл — for (int i = 1; i < (int)source2target.size(); ++i)
345   Вызывает deformationModelRigid.SetRigidTransformation(source2target[i])
347   Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context); if (context || !m->icpConstraints[i]->HasCorrespondences()) { currentMesh.SetVertices(transformedVertices.Matrix()); currentMesh.CalculateVertexNormals(); } m->icpConstraints[i]->SetupCorrespondences(currentMesh.Vertices(), currentMesh.VertexNormals()); cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices), T(1)); if (use2dLandmarks) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1)); } return cost.CostToDiffData(); };
367   Объявляет — GaussNewtonSolver<T> solver;
368   Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
369   Если (solver.Solve(evaluationFunction, numIterations))
371     Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
372     Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
375   Иначе
377     Вызывает LOG_WARNING("could not solve optimization problem")
380   Записывает в updatedTransforms[i] значение deformationModelRigid.RigidTransformation()
383 Если (m->pcaFaceTracking->GetPCARig().NumCoeffsNeck() > 0 && neckSearchWeights.NumVertices() == (int)facePCAVertices.cols())
385   Записывает в settings.pcaRegularization значение m_pcaRigFittingConfig["neckRegularization"].template Value<float>()
386   Вызывает UpdateIcpWeights(neckSearchWeights)
387   Вызывает m->pcaFaceTracking->FitPCADataNeck(currentMesh, depthmapConstraints, m->icpConstraints[0].get(), flowConstraints, nullptr, rigid, facePCAVertices, m->pcaCoeffsNeck, {}, settings, m->pcaFaceTrackingStates)
394   Объявляет — Eigen::Matrix3Xf neckPCAVertices = m->pcaFaceTracking->GetPCARig().neckPCA.EvaluateLinearized(m->pcaCoeffsNeck, rt::LinearVertexModel<float>::EvaluationMode::STATIC);
395   Записывает в m->currentDeformed[0] значение m->pcaFaceTracking->PCARigToMesh().Transform(facePCAVertices + neckPCAVertices)
398 Возвращает updatedTransforms
```

<a id="sym-498580"></a>

## PcaRigFitting::RegisterPcaRig::__anone1d76b410102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 347 · function

```
PcaRigFitting::RegisterPcaRig::__anone1d76b410102(Context<T>* context)
```

Лямбда AST · строки 347–365

```
347 Захват лямбды — [&]
348 Объявляет — Cost<T> cost;
350 Объявляет — const DiffDataMatrix<T, 3, -1> transformedVertices = deformationModelRigid.EvaluateVertices(context);
352 Если (context || !m->icpConstraints[i]->HasCorrespondences())
354   Вызывает currentMesh.SetVertices(transformedVertices.Matrix())
355   Вызывает currentMesh.CalculateVertexNormals()
357 Вызывает m->icpConstraints[i]->SetupCorrespondences(currentMesh.Vertices(), currentMesh.VertexNormals())
358 Вызывает cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices), T(1))
359 Если (use2dLandmarks)
361   Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices, currentMesh.VertexNormals()), T(1))
364 Возвращает cost.CostToDiffData()
```

<a id="sym-498581"></a>

## PcaRigFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 402 · function

```
void PcaRigFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

AST · строки 402–413

```
404 Перебор — for (auto icpConstr : m->icpConstraints)
406   Объявляет — Configuration currentConfig = icpConstr->GetConfiguration();
407   Записывает в currentConfig["geometryWeight"] значение targetConfig["geometryWeight"]
408   Записывает в currentConfig["point2point"] значение targetConfig["point2point"]
409   Записывает в currentConfig["useDistanceThreshold"] значение targetConfig["useDistanceThreshold"]
410   Записывает в currentConfig["minimumDistanceThreshold"] значение targetConfig["minimumDistanceThreshold"]
411   Вызывает icpConstr->SetConfiguration(currentConfig)
```

<a id="sym-498582"></a>

## PcaRigFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 416 · function

```
void PcaRigFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 416–426

```
418 Перебор — for (auto landmarkConstr : m->landmarkConstraints2d)
420   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
421   Записывает в currentConfig["landmarksWeight"] значение targetConfig["landmarksWeight"]
422   Записывает в currentConfig["innerLipWeight"] значение targetConfig["innerLipWeight"]
423   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
424   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498583"></a>

## PcaRigFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 429 · function

```
void PcaRigFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

AST · строки 429–436

```
431 Перебор — for (auto lipClosureConstr : m->lipClosureConstraints)
433   Объявляет — const T weight = targetConfig["lipClosureWeight"].template Value<T>();
434   Вызывает lipClosureConstr->Config()["lip closure weight"].Set(weight)
```

<a id="sym-498584"></a>

## PcaRigFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/PcaFittingWrapper.cpp, строка 439 · function

```
void PcaRigFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

AST · строки 439–446

```
441 Перебор — for (auto icp : m->icpConstraints)
443   Вызывает icp->ClearPreviousCorrespondences()
444   Вызывает icp->SetCorrespondenceSearchVertexWeights(weights)
```

<a id="sym-498585"></a>

## RigLogicFitting::RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 65 · function

```
RigLogicFitting::RigLogicFitting()
```

AST · строки 65–66

```
65 Инициализирует — : m(new Private)
66 Пустое тело функции.
```

<a id="sym-498586"></a>

## RigLogicFitting::~RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 68 · prototype

```
RigLogicFitting::~RigLogicFitting()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498587"></a>

## RigLogicFitting::RigLogicFitting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 69 · prototype

```
RigLogicFitting::RigLogicFitting(RigLogicFitting && other)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498588"></a>

## RigLogicFitting::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 70 · prototype

```
RigLogicFitting<T> & RigLogicFitting::operator =(RigLogicFitting && other)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498589"></a>

## RigLogicFitting::InitIcpConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 74 · function

```
void RigLogicFitting::InitIcpConstraints(int numOfObservations)
```

AST · строки 74–85

```
76 Если (int(m->icpConstraints.size()) != numOfObservations)
78   Вызывает m->icpConstraints.resize(numOfObservations)
81 Цикл — for (int i = 0; i < numOfObservations; i++)
83   Записывает в m->icpConstraints[i] значение std::make_shared<ICPConstraints<T>>()
```

<a id="sym-498590"></a>

## RigLogicFitting::Init2DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 88 · function

```
void RigLogicFitting::Init2DLandmarksConstraints(int numOfObservations)
```

AST · строки 88–106

```
90 Вызывает m->landmarkConstraints2d.clear()
91 Вызывает m->lipClosure.clear()
92 Вызывает m->lipClosureConstraints.clear()
94 Если (int(m->landmarkConstraints2d.size()) != numOfObservations)
96   Вызывает m->landmarkConstraints2d.resize(numOfObservations)
97   Вызывает m->lipClosure.resize(numOfObservations)
98   Вызывает m->lipClosureConstraints.resize(numOfObservations)
101 Цикл — for (int i = 0; i < numOfObservations; i++)
103   Записывает в m->landmarkConstraints2d[i] значение std::make_shared<LandmarkConstraints2D<T>>()
104   Записывает в m->lipClosureConstraints[i] значение std::make_shared<LipClosureConstraints<T>>()
```

<a id="sym-498591"></a>

## RigLogicFitting::Init3DLandmarksConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 109 · function

```
void RigLogicFitting::Init3DLandmarksConstraints(int numOfObservations)
```

AST · строки 109–122

```
111 Вызывает m->landmarkConstraints3d.clear()
113 Если (int(m->landmarkConstraints3d.size()) != numOfObservations)
115   Вызывает m->landmarkConstraints3d.resize(numOfObservations)
118 Цикл — for (int i = 0; i < numOfObservations; i++)
120   Записывает в m->landmarkConstraints3d[i] значение std::make_shared<LandmarkConstraints3D<T>>()
```

<a id="sym-498592"></a>

## RigLogicFitting::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 125 · function

```
void RigLogicFitting::LoadRig(dna::Reader * dnaRig)
```

AST · строки 125–133

```
127 Объявляет — std::shared_ptr<Rig<T>> rig = std::make_shared<Rig<T>>();
128 Если (!rig->LoadRig(dnaRig))
130   Вызывает CARBON_CRITICAL("Unable to initialize rig logic from loaded dna.")
132 Вызывает SetRig(rig)
```

<a id="sym-498593"></a>

## RigLogicFitting::SetFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 136 · function

```
void RigLogicFitting::SetFixedCorrespondenceData(const std::vector<std::shared_ptr<const fitting_tools::CorrespondenceData<T>>> & correspondenceData)
```

Выполняет присваивание m->fixedCorrespondenceData из correspondenceData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в m->fixedCorrespondenceData значение correspondenceData
```

<a id="sym-498594"></a>

## RigLogicFitting::ClearFixedCorrespondeceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 142 · function

```
void RigLogicFitting::ClearFixedCorrespondeceData()
```

Передаёт управление m->fixedCorrespondenceData.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает m->fixedCorrespondenceData.clear()
```

<a id="sym-498595"></a>

## RigLogicFitting::HasFixedCorrespondenceData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 148 · function

```
bool RigLogicFitting::HasFixedCorrespondenceData() const
```

AST · строки 148–151

```
150 Возвращает !m->fixedCorrespondenceData.empty()
```

<a id="sym-498596"></a>

## RigLogicFitting::SetInnerLipInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 154 · function

```
void RigLogicFitting::SetInnerLipInterfaceVertices(const VertexWeights<T> & maskUpperLip,const VertexWeights<T> & maskLowerLip)
```

AST · строки 154–160

```
156 Записывает в m->maskUpperLip значение maskUpperLip
157 Записывает в m->maskLowerLip значение maskLowerLip
158 Вызывает m->lipCollisionConstraints.SetSourceTopology(m->sourceMesh, m->maskUpperLip.NonzeroVertices())
159 Вызывает m->lipCollisionConstraints.SetTargetTopology(m->sourceMesh, m->maskLowerLip.NonzeroVertices())
```

<a id="sym-498597"></a>

## RigLogicFitting::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 163 · function

```
void RigLogicFitting::SetRig(const std::shared_ptr<const Rig<T>> & rig)
```

AST · строки 163–173

```
165 Если (rig != m->deformationModelRigLogic.GetRig())
167   Записывает в m->deformationModelRigLogic значение DeformationModelRigLogic<T>()
168   Вызывает m->deformationModelRigLogic.SetRig(rig)
169   Записывает в m->sourceMesh значение rig->GetRigGeometry()->GetMesh(0)
170   Вызывает m->sourceMesh.Triangulate()
171   Вызывает m->sourceMesh.CalculateVertexNormals()
```

<a id="sym-498598"></a>

## RigLogicFitting::SetMeshLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 176 · function

```
void RigLogicFitting::SetMeshLandmarks(const MeshLandmarks<T> & meshLandmarks)
```

Выполняет присваивание m->meshLandmarks из meshLandmarks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в m->meshLandmarks значение meshLandmarks
```

<a id="sym-498599"></a>

## RigLogicFitting::SetTargetDepths

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 179 · function

```
void RigLogicFitting::SetTargetDepths(const std::vector<std::vector<std::shared_ptr<const DepthmapData<T>>>> & targetDepths)
```

AST · строки 179–190

```
181 Вызывает InitIcpConstraints(int(targetDepths.size()))
183 Цикл — for (size_t i = 0; i < targetDepths.size(); ++i)
185   Цикл — for (size_t j = 0; j < targetDepths[i].size(); ++j)
187     Вызывает m->icpConstraints[i]->AddTargetDepthAndNormals(targetDepths[i][j])
```

<a id="sym-498600"></a>

## RigLogicFitting::SetTargetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 193 · function

```
void RigLogicFitting::SetTargetMeshes(const std::vector<std::shared_ptr<const Mesh<T>>> & targetMeshes,const std::vector<Eigen::VectorX<T>> & targetWeights)
```

AST · строки 193–206

```
195 Вызывает InitIcpConstraints(int(targetMeshes.size()))
196 Записывает в m->targetMeshes значение targetMeshes
198 Цикл — for (int i = 0; i < int(targetMeshes.size()); ++i)
200   Вызывает m->icpConstraints[i]->SetTargetMesh(*targetMeshes[i])
201   Если (targetWeights.size() > 0)
203     Вызывает m->icpConstraints[i]->SetTargetWeights(targetWeights[i])
```

<a id="sym-498601"></a>

## RigLogicFitting::SetGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 209 · function

```
void RigLogicFitting::SetGuiControls(const Eigen::VectorX<T> & currentControls)
```

Передаёт управление m->deformationModelRigLogic.SetGuiControls с аргументами currentControls. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает m->deformationModelRigLogic.SetGuiControls(currentControls)
```

<a id="sym-498602"></a>

## RigLogicFitting::SetTarget2DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 212 · function

```
void RigLogicFitting::SetTarget2DLandmarks(const std::vector<std::vector<std::pair<LandmarkInstance<T,2>,Camera<T>>>> & landmarks)
```

AST · строки 212–235

```
214 Вызывает Init2DLandmarksConstraints(int(landmarks.size()))
216 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
218   Вызывает m->landmarkConstraints2d[i]->SetMeshLandmarks(m->meshLandmarks)
219   Вызывает m->landmarkConstraints2d[i]->SetTargetLandmarks(landmarks[i])
221   Перебор — for (const auto& [landmarkInstance, camera] : landmarks[i])
223     Вызывает m->lipClosure[i].Add(landmarkInstance, camera)
225   Если (m->lipClosure[i].Valid())
227     Вызывает m->lipClosureConstraints[i]->SetTopology(m->sourceMesh, m->maskUpperLip.NonzeroVertices(), m->meshLandmarks.InnerUpperLipContourLines(), m->maskLowerLip.NonzeroVertices(), m->meshLandmarks.InnerLowerLipContourLines())
232     Вызывает m->lipClosureConstraints[i]->SetLipClosure(m->lipClosure[i])
```

<a id="sym-498603"></a>

## RigLogicFitting::SetTarget3DLandmarks

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 238 · function

```
void RigLogicFitting::SetTarget3DLandmarks(const std::vector<LandmarkInstance<T,3>> & landmarks)
```

AST · строки 238–247

```
240 Вызывает Init3DLandmarksConstraints(int(landmarks.size()))
242 Цикл — for (int i = 0; i < int(landmarks.size()); ++i)
244   Вызывает m->landmarkConstraints3d[i]->SetMeshLandmarks(m->meshLandmarks)
245   Вызывает m->landmarkConstraints3d[i]->SetTargetLandmarks(landmarks[i])
```

<a id="sym-498604"></a>

## RigLogicFitting::CurrentGuiControls

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 250 · function

```
Eigen::VectorX<T> RigLogicFitting::CurrentGuiControls() const
```

Возвращает результат m->deformationModelRigLogic.GuiControls без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает m->deformationModelRigLogic.GuiControls()
```

<a id="sym-498605"></a>

## RigLogicFitting::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 256 · function

```
Eigen::Matrix<T,3,-1> RigLogicFitting::CurrentVertices(const int meshId)
```

Возвращает результат m->deformationModelRigLogic.DeformedVertices с аргументами meshId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает m->deformationModelRigLogic.DeformedVertices(meshId)
```

<a id="sym-498606"></a>

## RigLogicFitting::RegisterRigLogic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 259 · function

```
std::vector<Affine<T,3,3>> RigLogicFitting::RegisterRigLogic(const std::vector<Affine<T,3,3>> & source2target,const VertexWeights<T> & searchWeights,int numIterations)
```

AST · строки 259–418

```
263 Вызывает CARBON_ASSERT(m->icpConstraints.size() == source2target.size(), "number of targets does not match number of icp constraints")
264 Объявляет — std::vector<Eigen::VectorX<T>> knownCorrespondencesWeights;
265 Если (!m->fixedCorrespondenceData.empty())
267   Цикл — for (int i = 0; i < (int)m->fixedCorrespondenceData.size(); ++i)
269     Вызывает knownCorrespondencesWeights.push_back(Eigen::VectorX<T>::Ones(m->fixedCorrespondenceData[i]->srcIDs.size()))
273 Объявляет — const bool optimizePose = m_rigLogicFittingConfig["optimizePose"].template Value<bool>();
274 Объявляет — std::vector<AffineVariable<QuaternionVariable<T>>> face2scanTransformVariables(source2target.size());
275 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
277   Вызывает face2scanTransformVariables[i].SetAffine(source2target[i])
278   Вызывает face2scanTransformVariables[i].MakeConstant(!optimizePose, !optimizePose)
281 Вызывает Update2DLandmarkConfiguration(m_rigLogicFittingConfig)
282 Вызывает Update3DLandmarkConfiguration(m_rigLogicFittingConfig)
283 Объявляет — const T landmarksWeights3D = m_rigLogicFittingConfig["3DlandmarksWeight"].template Value<T>();
285 Вызывает UpdateLipClosureConfiguration(m_rigLogicFittingConfig)
286 Вызывает UpdateIcpConfiguration(m_rigLogicFittingConfig)
287 Вызывает UpdateIcpWeights(searchWeights)
289 Объявляет — const T lipClosureWeight = m_rigLogicFittingConfig["lipClosureWeight"].template Value<T>();
291 Объявляет — const bool use3dLandmarks = !m->landmarkConstraints3d.empty();
292 Объявляет — const bool use2dLandmarks = !m->landmarkConstraints2d.empty();
293 Объявляет — const bool useLipClosure = !m->lipClosureConstraints.empty() && lipClosureWeight > T(0);
295 Если (!use3dLandmarks && !use2dLandmarks)
297   Вызывает LOG_WARNING("No landmark constraints set for riglogic fitting.")
300 Объявляет — Mesh<T> currentMesh = m->sourceMesh;
301 Объявляет — Eigen::Matrix<T, 3, -1> baseVertices;
302 Объявляет — const T collisionWeight = m_rigLogicFittingConfig["collisionWeight"].template Value<T>();
304 Объявляет — typename RigGeometry<T>::State state;
306 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; m->deformationModelRigLogic.EvaluateVertices(context, /*lod=*/0, /*meshIndices=*/{ 0 }, /*withRigid=*/false, state); const DiffDataMatrix<T, 3, -1>& stabilizedVerticesTmp = state.Vertices().front(); // rig logic evaluation outputs a dense jacobian, but subsequent jacobian operations assume it to be spare, hence we convert the jacobian directly // to // a sparse jacobian std::shared_ptr<SparseJacobian<T>> sparseJacobian; if (stabilizedVerticesTmp.HasJacobian()) { const auto& jac = stabilizedVerticesTmp.Jacobian(); sparseJacobian = std::make_shared<SparseJacobian<T>>(jac.AsSparseMatrix(), jac.StartCol()); } DiffDataMatrix<T, 3, -1> stabilizedVertices(stabilizedVerticesTmp.Matrix(), sparseJacobian); std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices; for (auto& transformVar : face2scanTransformVariables) { DiffDataAffine<T, 3, 3> diffFace2ScanTransform = transformVar.EvaluateAffine(context); transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices)); } for (int i = 0; i < int(m->icpConstraints.size()); ++i) { if (!m->fixedCorrespondenceData.empty()) { if (m->fixedCorrespondenceData[i]) { DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices[i], m->fixedCorrespondenceData[i]->srcIDs); Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[i]->EvaluateTargetBCs(m->targetMeshes[i]->Vertices()); cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[i], T(1)), T(1)); } else { LOG_ERROR("No set correspondences for frame {}", i); } } else { currentMesh.SetVertices(transformedVertices[i].Matrix()); currentMesh.CalculateVertexNormals(); cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i], currentMesh.VertexNormals(), /*searchCorrespondences=*/bool(context)), T(1)); } if (use2dLandmarks) { cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1)); } if (use3dLandmarks) { cost.Add(m->landmarkConstraints3d[i]->EvaluateLandmarks(transformedVertices[i]), landmarksWeights3D); } if (useLipClosure && m->lipClosureConstraints[i]->ValidLipClosure()) { if (context) { const Eigen::Transform<T, 3, Eigen::Affine> toFace(face2scanTransformVariables[i].Affine().Matrix()); m->lipClosureConstraints[i]->CalculateLipClosureData(currentMesh.Vertices(), currentMesh.VertexNormals(), Eigen::Transform<T, 3, Eigen::Affine>::Identity(), /*useLandmarks=*/true, toFace.inverse()); } VertexConstraints<T, 3, 4> vertexConstraints; m->lipClosureConstraints[i]->EvaluateLipClosure(currentMesh.Vertices(), vertexConstraints); if (context || (baseVertices.size() == 0)) { baseVertices = currentMesh.Vertices(); } cost.Add(ApplyVertexConstraints(transformedVertices[i], baseVertices, vertexConstraints), T(1), "lip closure"); } } if (collisionWeight > T(0)) { auto collisionConstraintsData = m->lipCollisionConstraints.CalculateCollisions(stabilizedVertices.Matrix(), stabilizedVertices.Matrix()); cost.Add(collisionConstraintsData->Evaluate(stabilizedVertices, stabilizedVertices), collisionWeight); } cost.Add(m->deformationModelRigLogic.EvaluateModelConstraints(context), T(1)); return cost.CostToDiffData(); };
393 Объявляет — T l1reg = m_rigLogicFittingConfig["l1regularization"].template Value<T>();
395 Объявляет — BoundedCoordinateDescentSolverSettings<T> settings;
396 Записывает в settings.l1reg значение l1reg
397 Записывает в settings.iterations значение numIterations
398 Объявляет — const T startEnergy = BoundedCoordinateDescentSolver<T>::Evaluate(evaluationFunction, { m->deformationModelRigLogic.SolveControlVariable() }, settings);
399 Объявляет — Context<T> context;
400 Объявляет — auto threadPool = TaskThreadPool::GlobalInstance(false);
401 Если (BoundedCoordinateDescentSolver<T>::Solve(evaluationFunction, context, { m->deformationModelRigLogic.SolveControlVariable() }, settings, threadPool.get()))
403   Объявляет — const T finalEnergy = BoundedCoordinateDescentSolver<T>::Evaluate(evaluationFunction, { m->deformationModelRigLogic.SolveControlVariable() }, settings);
404   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
406 Иначе
408   Вызывает LOG_WARNING("could not solve optimization problem")
411 Объявляет — std::vector<Affine<T, 3, 3>> updatedTransforms(face2scanTransformVariables.size());
412 Цикл — for (int i = 0; i < int(face2scanTransformVariables.size()); ++i)
414   Записывает в updatedTransforms[i] значение face2scanTransformVariables[i].Affine()
417 Возвращает updatedTransforms
```

<a id="sym-498607"></a>

## RigLogicFitting::RegisterRigLogic::__anon6fb2445c0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 306 · function

```
RigLogicFitting::RegisterRigLogic::__anon6fb2445c0102(Context<T>* context)
```

Лямбда AST · строки 306–391

```
306 Захват лямбды — [&]
307 Объявляет — Cost<T> cost;
309 Вызывает m->deformationModelRigLogic.EvaluateVertices(context, /*lod=*/0, /*meshIndices=*/{ 0 }, /*withRigid=*/false, state)
310 Объявляет — const DiffDataMatrix<T, 3, -1>& stabilizedVerticesTmp = state.Vertices().front();
314 Объявляет — std::shared_ptr<SparseJacobian<T>> sparseJacobian;
315 Если (stabilizedVerticesTmp.HasJacobian())
317   Объявляет — const auto& jac = stabilizedVerticesTmp.Jacobian();
318   Записывает в sparseJacobian значение std::make_shared<SparseJacobian<T>>(jac.AsSparseMatrix(), jac.StartCol())
320 Объявляет — DiffDataMatrix<T, 3, -1> stabilizedVertices(stabilizedVerticesTmp.Matrix(), sparseJacobian);
321 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> transformedVertices;
323 Перебор — for (auto& transformVar : face2scanTransformVariables)
325   Объявляет — DiffDataAffine<T, 3, 3> diffFace2ScanTransform = transformVar.EvaluateAffine(context);
326   Вызывает transformedVertices.push_back(diffFace2ScanTransform.Transform(stabilizedVertices))
328 Цикл — for (int i = 0; i < int(m->icpConstraints.size()); ++i)
330   Если (!m->fixedCorrespondenceData.empty())
332     Если (m->fixedCorrespondenceData[i])
334       Объявляет — DiffDataMatrix<T, 3, -1> srcCorrespondences = GatherFunction<T>::template GatherColumns<3, -1, -1>(transformedVertices[i], m->fixedCorrespondenceData[i]->srcIDs);
335       Объявляет — Eigen::Matrix<T, 3, -1> tgtCorrespondences = m->fixedCorrespondenceData[i]->EvaluateTargetBCs(m->targetMeshes[i]->Vertices());
336       Вызывает cost.Add(PointPointConstraintFunction<T, 3>::Evaluate(srcCorrespondences, tgtCorrespondences, knownCorrespondencesWeights[i], T(1)), T(1))
341     Иначе
343       Вызывает LOG_ERROR("No set correspondences for frame {}", i)
346   Иначе
348     Вызывает currentMesh.SetVertices(transformedVertices[i].Matrix())
349     Вызывает currentMesh.CalculateVertexNormals()
350     Вызывает cost.Add(m->icpConstraints[i]->EvaluateICP(transformedVertices[i], currentMesh.VertexNormals(), /*searchCorrespondences=*/bool(context)), T(1))
353   Если (use2dLandmarks)
355     Вызывает cost.Add(m->landmarkConstraints2d[i]->Evaluate(transformedVertices[i], currentMesh.VertexNormals()), T(1))
357   Если (use3dLandmarks)
359     Вызывает cost.Add(m->landmarkConstraints3d[i]->EvaluateLandmarks(transformedVertices[i]), landmarksWeights3D)
361   Если (useLipClosure && m->lipClosureConstraints[i]->ValidLipClosure())
363     Если (context)
365       Объявляет — const Eigen::Transform<T, 3, Eigen::Affine> toFace(face2scanTransformVariables[i].Affine().Matrix());
366       Вызывает m->lipClosureConstraints[i]->CalculateLipClosureData(currentMesh.Vertices(), currentMesh.VertexNormals(), Eigen::Transform<T, 3, Eigen::Affine>::Identity(), /*useLandmarks=*/true, toFace.inverse())
372     Объявляет — VertexConstraints<T, 3, 4> vertexConstraints;
373     Вызывает m->lipClosureConstraints[i]->EvaluateLipClosure(currentMesh.Vertices(), vertexConstraints)
374     Если (context || (baseVertices.size() == 0))
376       Записывает в baseVertices значение currentMesh.Vertices()
378     Вызывает cost.Add(ApplyVertexConstraints(transformedVertices[i], baseVertices, vertexConstraints), T(1), "lip closure")
382 Если (collisionWeight > T(0))
384   Объявляет — auto collisionConstraintsData = m->lipCollisionConstraints.CalculateCollisions(stabilizedVertices.Matrix(), stabilizedVertices.Matrix());
385   Вызывает cost.Add(collisionConstraintsData->Evaluate(stabilizedVertices, stabilizedVertices), collisionWeight)
388 Вызывает cost.Add(m->deformationModelRigLogic.EvaluateModelConstraints(context), T(1))
390 Возвращает cost.CostToDiffData()
```

<a id="sym-498608"></a>

## RigLogicFitting::UpdateIcpConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 421 · function

```
void RigLogicFitting::UpdateIcpConfiguration(const Configuration & targetConfig)
```

AST · строки 421–432

```
423 Перебор — for (auto icpConstr : m->icpConstraints)
425   Объявляет — Configuration currentConfig = icpConstr->GetConfiguration();
426   Записывает в currentConfig["geometryWeight"] значение targetConfig["geometryWeight"]
427   Записывает в currentConfig["point2point"] значение targetConfig["point2point"]
428   Записывает в currentConfig["useDistanceThreshold"] значение targetConfig["useDistanceThreshold"]
429   Записывает в currentConfig["minimumDistanceThreshold"] значение targetConfig["minimumDistanceThreshold"]
430   Вызывает icpConstr->SetConfiguration(currentConfig)
```

<a id="sym-498609"></a>

## RigLogicFitting::Update2DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 435 · function

```
void RigLogicFitting::Update2DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 435–445

```
437 Перебор — for (auto landmarkConstr : m->landmarkConstraints2d)
439   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
440   Записывает в currentConfig["landmarksWeight"] значение targetConfig["landmarksWeight"]
441   Записывает в currentConfig["innerLipWeight"] значение targetConfig["innerLipWeight"]
442   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
443   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498610"></a>

## RigLogicFitting::Update3DLandmarkConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 448 · function

```
void RigLogicFitting::Update3DLandmarkConfiguration(const Configuration & targetConfig)
```

AST · строки 448–458

```
450 Перебор — for (auto landmarkConstr : m->landmarkConstraints3d)
452   Объявляет — Configuration currentConfig = landmarkConstr->GetConfiguration();
453   Записывает в currentConfig["landmarksWeight"] значение targetConfig["3DlandmarksWeight"]
454   Записывает в currentConfig["innerLipWeight"] значение targetConfig["innerLipWeight"]
455   Записывает в currentConfig["curveResampling"] значение targetConfig["curveResampling"]
456   Вызывает landmarkConstr->SetConfiguration(currentConfig)
```

<a id="sym-498611"></a>

## RigLogicFitting::UpdateLipClosureConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 461 · function

```
void RigLogicFitting::UpdateLipClosureConfiguration(const Configuration & targetConfig)
```

AST · строки 461–468

```
463 Перебор — for (auto lipClosureConstr : m->lipClosureConstraints)
465   Объявляет — const T weight = targetConfig["lipClosureWeight"].template Value<T>();
466   Вызывает lipClosureConstr->Config()["lip closure weight"].Set(weight)
```

<a id="sym-498612"></a>

## RigLogicFitting::UpdateIcpWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/RigLogicFitting.cpp, строка 471 · function

```
void RigLogicFitting::UpdateIcpWeights(const VertexWeights<T> & weights)
```

AST · строки 471–478

```
473 Перебор — for (auto icp : m->icpConstraints)
475   Вызывает icp->ClearPreviousCorrespondences()
476   Вызывает icp->SetCorrespondenceSearchVertexWeights(weights)
```

<a id="sym-498613"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TargetLandmarksHandler.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE) const
```

Границы Ctags · строки 9–67

```
16 Вызывает CARBON_ASSERT(targetLandmarks.size() > 0, "target landmarks container is empty.")
18 Объявляет — const int numOfObs = static_cast<int>(targetLandmarks.size());
19 Объявляет — std::vector<std::map<std::string, T>> outputWeigths(numOfObs);
21 Записывает в outputWeigths[0] значение currentGlobalLandmarkWeights
24 Цикл — for (size_t i = 1; i < targetLandmarks.size(); i++)
26   Цикл — for (size_t j = 0; j < targetLandmarks[i].size(); j++)
28     Объявляет — LandmarkInstance<T, 2> currentLandmarkInstance = targetLandmarks[i][j].first;
29     Объявляет — const auto configurationCurrent = currentLandmarkInstance.GetLandmarkConfiguration();
31     Объявляет — LandmarkInstance<T, 2> landmarkInstanceObs0 = targetLandmarks[0][j].first;
32     Объявляет — const auto configurationObs0 = landmarkInstanceObs0.GetLandmarkConfiguration();
34     Перебор — for (const auto& [name, _] : configurationCurrent->CurvesMapping())
36       Если (outputWeigths[i].find(name) == outputWeigths[i].end())
38         Если (!configurationObs0->HasCurve(name))
40           Записывает в outputWeigths[i][name] значение 1.0f
42         Иначе
44           Записывает в outputWeigths[i][name] значение 0.0f
49     Перебор — for (const auto& [name, _] : configurationCurrent->LandmarkMapping())
51       Если (outputWeigths[i].find(name) == outputWeigths[i].end())
53         Если (!configurationObs0->HasLandmark(name))
55           Записывает в outputWeigths[i][name] значение 1.0f
57         Иначе
59           Записывает в outputWeigths[i][name] значение 0.0f
66 Возвращает outputWeigths
```

<a id="sym-498614"></a>

## MaskLandmarksToAvoidAmbiguity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TargetLandmarksHandler.cpp, строка 69 · prototype

```
const std::vector MaskLandmarksToAvoidAmbiguity(const std::map<std::string,float> & currentGlobalLandmarkWeights,const std::vector<std::vector<std::pair<LandmarkInstance<float,2>,Camera<float>>>> & targetLandmarks)
```

Реализация для этой записи пока не установлена.

<a id="sym-498615"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 23 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 23–83

```
35 Вызывает triangles.clear()
36 Вызывает barycentrics.clear()
37 Вызывает passedTeethVertices.clear()
38 Вызывает deltas.clear()
40 Объявляет — Mesh<T> headMesh = refHeadMesh;
41 Объявляет — Mesh<T> teethMesh = refTeethMesh;
42 Вызывает headMesh.CalculateVertexNormals()
43 Вызывает teethMesh.CalculateVertexNormals()
45 Объявляет — TITAN_NAMESPACE::AABBTree<T> aabbTree(headMesh.Vertices().transpose(), headMesh.Triangles().transpose());
47 Объявляет — const std::vector<int> vertIds = interfaceVertices.NonzeroVertices();
48 Объявляет — const Eigen::Matrix<T, 3, -1> teethVertices = teethMesh.Vertices();
49 Объявляет — const Eigen::Matrix<T, 3, -1> teethNormals = teethMesh.VertexNormals();
51 Цикл — for (size_t i = 0; i < vertIds.size(); ++i)
53   Объявляет — const Eigen::Vector3<T> query = teethVertices.col(vertIds[i]);
54   Объявляет — int triangleIndex;
55   Объявляет — Eigen::Vector3<T> barycentric;
57   Если (useClosestPoint)
59     Объявляет — const auto [tId, bc, dist] = aabbTree.getClosestPoint(query.transpose(), T(1e9));
60     Записывает в triangleIndex значение (int)tId
61     Записывает в barycentric значение bc.transpose()
63   Иначе
65     Объявляет — const Eigen::Vector3<T> direction = teethNormals.col(vertIds[i]);
66     Объявляет — const auto [tId, bc, dist] = aabbTree.intersectRay(query.transpose(), direction.transpose());
67     Записывает в triangleIndex значение (int)tId
68     Записывает в barycentric значение bc.transpose()
71   Если (triangleIndex == -1)
73     Переходит к следующей итерации — continue;
75   Вызывает passedTeethVertices.push_back(vertIds[i])
76   Вызывает triangles.push_back(headMesh.Triangles().col(triangleIndex))
77   Вызывает barycentrics.push_back(barycentric)
79   Объявляет — const BarycentricCoordinates<T> bcOut(headMesh.Triangles().col(triangleIndex), barycentric);
80   Объявляет — const Eigen::Vector3<T> headIntersectionPoint = bcOut.template Evaluate<3>(headMesh.Vertices());
81   Вызывает deltas.push_back(headIntersectionPoint - query)
```

<a id="sym-498616"></a>

## CollectTargets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 86 · function

```
void CollectTargets(const std::shared_ptr<Rig<T>> & refRig,const std::shared_ptr<Rig<T>> & tgtRig,const VertexWeights<T> & interfaceVertices,const std::vector<Eigen::VectorX<T>> & perExprControls,std::vector<Eigen::Matrix3X<T>> & targetDeltas,std::vector<Eigen::Matrix3X<T>> & targetHeadVertices,std::vector<Eigen::Matrix3X<T>> & targetTeethVertices,bool useClosestPoint=false)
```

AST · строки 86–143

```
95 Вызывает targetHeadVertices.clear()
96 Вызывает targetTeethVertices.clear()
97 Вызывает targetDeltas.clear()
99 Объявляет — Mesh<T> headMesh = refRig->GetRigGeometry()->GetMesh(0);
100 Вызывает headMesh.Triangulate()
101 Объявляет — Mesh<T> teethMesh = refRig->GetRigGeometry()->GetMesh(1);
102 Вызывает teethMesh.Triangulate()
104 Цикл — for (size_t i = 0; i < perExprControls.size(); ++i)
106   Объявляет — const std::vector<Eigen::Matrix<T, 3, -1>> referentRigState = refRig->EvaluateVertices(perExprControls[i], /*lod=*/0, /*meshIndices=*/{ 0, 1 });
107   Объявляет — const std::vector<Eigen::Matrix<T, 3, -1>> targetRigState = tgtRig->EvaluateVertices(perExprControls[i], /*lod=*/0, /*meshIndices=*/{ 0, 1 });
109   Вызывает headMesh.SetVertices(referentRigState[0])
110   Вызывает teethMesh.SetVertices(referentRigState[1])
112   Объявляет — std::vector<Eigen::Vector3i> triangles;
113   Объявляет — std::vector<Eigen::Vector3<T>> barycentrics;
114   Объявляет — std::vector<Eigen::Vector3<T>> deltas;
115   Объявляет — std::vector<int> passedTeethVertices;
117   Вызывает CalculateCorrespondanceFromReferent<T>(headMesh, teethMesh, interfaceVertices, triangles, barycentrics, passedTeethVertices, deltas, /*closestPoint=*/useClosestPoint)
125   Объявляет — Eigen::Matrix3X<T> outputDeltas = Eigen::Matrix3X<T>::Zero(3, triangles.size());
126   Объявляет — Eigen::Matrix3X<T> outputTeethVertices = Eigen::Matrix3X<T>::Zero(3, triangles.size());
127   Объявляет — Eigen::Matrix3X<T> outputHeadVertices = Eigen::Matrix3X<T>::Zero(3, triangles.size());
129   Цикл — for (size_t j = 0; j < triangles.size(); ++j)
131     Записывает в outputDeltas.col(j) значение deltas[j]
133     Объявляет — const BarycentricCoordinates<T> bcOut(triangles[j], barycentrics[j]);
134     Объявляет — const Eigen::Vector3<T> headIntersectionPoint = bcOut.template Evaluate<3>(targetRigState[0]);
135     Записывает в outputHeadVertices.col(j) значение headIntersectionPoint
136     Записывает в outputTeethVertices.col(j) значение targetRigState[1].col(passedTeethVertices[j])
139   Вызывает targetDeltas.push_back(outputDeltas)
140   Вызывает targetHeadVertices.push_back(outputHeadVertices)
141   Вызывает targetTeethVertices.push_back(outputTeethVertices)
```

<a id="sym-498617"></a>

## TeethAlignment::TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 160 · function

```
TeethAlignment::TeethAlignment()
```

AST · строки 160–161

```
160 Инициализирует — : m(new Private)
161 Пустое тело функции.
```

<a id="sym-498618"></a>

## TeethAlignment::~TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 163 · prototype

```
TeethAlignment::~TeethAlignment()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498619"></a>

## TeethAlignment::TeethAlignment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 164 · prototype

```
TeethAlignment::TeethAlignment(TeethAlignment && other)
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498620"></a>

## TeethAlignment::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 165 · prototype

```
TeethAlignment<T> & TeethAlignment::operator =(TeethAlignment && other)
```

Явное объявление · строки 165–165

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498621"></a>

## TeethAlignment::SetRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 168 · function

```
void TeethAlignment::SetRig(const std::shared_ptr<Rig<T>> & referentRig,const std::shared_ptr<Rig<T>> & targetRig)
```

AST · строки 168–172

```
170 Записывает в m->referentRig значение referentRig
171 Записывает в m->targetRig значение targetRig
```

<a id="sym-498622"></a>

## TeethAlignment::LoadRig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 175 · function

```
void TeethAlignment::LoadRig(dna::Reader * dnaReferentRig,dna::Reader * dnaTargetRig)
```

AST · строки 175–188

```
177 Объявляет — auto referentRig = std::make_shared<Rig<T>>();
178 Если (!referentRig->LoadRig(dnaReferentRig))
180   Вызывает CARBON_CRITICAL("Unable to initialize rig logic from loaded dna.")
182 Объявляет — auto targetRig = std::make_shared<Rig<T>>();
183 Если (!targetRig->LoadRig(dnaTargetRig))
185   Вызывает CARBON_CRITICAL("Unable to initialize rig logic from loaded dna.")
187 Вызывает SetRig(referentRig, targetRig)
```

<a id="sym-498623"></a>

## TeethAlignment::CheckControlsConfig

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 191 · function

```
bool TeethAlignment::CheckControlsConfig(const std::string & configFilenameOrData)
```

AST · строки 191–201

```
193 Объявляет — const bool isFileBased = FileExists(configFilenameOrData);
194 Объявляет — const TITAN_NAMESPACE::JsonElement configJson = TITAN_NAMESPACE::ReadJson(isFileBased ? TITAN_NAMESPACE::ReadFile(configFilenameOrData) : configFilenameOrData);
195 Объявляет — std::vector<std::map<std::string, float>> loadedJsonResult;
196 Если (!configJson.Contains("targets"))
198   Возвращает false
200 Возвращает true
```

<a id="sym-498624"></a>

## TeethAlignment::LoadControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 204 · function

```
void TeethAlignment::LoadControlsToEvaluate(const std::string & configFilenameOrData)
```

AST · строки 204–220

```
206 Объявляет — const bool isFileBased = FileExists(configFilenameOrData);
207 Объявляет — const TITAN_NAMESPACE::JsonElement configJson = TITAN_NAMESPACE::ReadJson(isFileBased ? TITAN_NAMESPACE::ReadFile(configFilenameOrData) : configFilenameOrData);
208 Объявляет — std::vector<std::map<std::string, float>> loadedJsonResult;
209 Если (!configJson.Contains("targets"))
211   Вызывает CARBON_CRITICAL("json controls file invalid.")
213 Объявляет — const int numTargets = (int)configJson["targets"].Array().size();
214 Цикл — for (int i = 0; i < numTargets; ++i)
216   Объявляет — const auto currentControlMap = configJson["targets"][i].Get<std::map<std::string, float>>();
217   Вызывает loadedJsonResult.push_back(currentControlMap)
219 Вызывает SetControlsToEvaluate(loadedJsonResult)
```

<a id="sym-498625"></a>

## TeethAlignment::SetControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 223 · function

```
void TeethAlignment::SetControlsToEvaluate(const std::vector<Eigen::VectorX<T>> & controls)
```

Выполняет присваивание m->controlsToEvaluate из controls. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в m->controlsToEvaluate значение controls
```

<a id="sym-498626"></a>

## TeethAlignment::SetControlsToEvaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 226 · function

```
void TeethAlignment::SetControlsToEvaluate(const std::vector<std::map<std::string,float>> & controls)
```

AST · строки 226–252

```
228 Вызывает CARBON_ASSERT(m->referentRig, "referent rig not loaded")
229 Вызывает CARBON_ASSERT(m->targetRig, "target rig not loaded")
231 Объявляет — std::vector<Eigen::VectorX<T>> controlsVector;
232 Объявляет — const int numGuiControls = m->targetRig->GetRigLogic()->NumGUIControls();
233 Объявляет — const std::vector<std::string> guiControlNames = m->targetRig->GetGuiControlNames();
235 Цикл — for (size_t expr = 0; expr < controls.size(); expr++)
237   Объявляет — Eigen::VectorX<T> exprControls = Eigen::VectorX<T>::Zero(numGuiControls);
238   Перебор — for (const auto& [controlName, controlValue] : controls[expr])
240     Цикл — for (int i = 0; i < numGuiControls; i++)
242       Если (controlName == guiControlNames[i])
244         Записывает в exprControls[i] значение controlValue
248   Вызывает controlsVector.push_back(exprControls)
251 Записывает в m->controlsToEvaluate значение controlsVector
```

<a id="sym-498627"></a>

## TeethAlignment::CurrentVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 255 · function

```
const Eigen::Matrix<T,3,-1> TeethAlignment::CurrentVertices() const
```

AST · строки 255–258

```
257 Возвращает m->targetRig->GetRigGeometry()->GetMesh(1).Vertices()
```

<a id="sym-498628"></a>

## TeethAlignment::SetInterfaceVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 261 · function

```
void TeethAlignment::SetInterfaceVertices(const VertexWeights<T> & mask)
```

Выполняет присваивание m->teethInterfaceVertices из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–261

```
261 Записывает в m->teethInterfaceVertices значение mask
```

<a id="sym-498629"></a>

## TeethAlignment::Align

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 264 · function

```
std::pair<T,Affine<T,3,3>> TeethAlignment::Align(const Affine<T,3,3> & inAffine,T inScale,int numIterations)
```

AST · строки 264–374

```
266 Вызывает CARBON_ASSERT(m->referentRig, "referent rig not loaded")
267 Вызывает CARBON_ASSERT(m->targetRig, "target rig not loaded")
268 Вызывает CARBON_ASSERT(!m->controlsToEvaluate.empty(), "controls to evaluate not set")
270 Объявляет — AffineVariable<QuaternionVariable<T>> affineVariable;
271 Объявляет — VectorVariable<T> scaleVariable = VectorVariable<T>(1);
272 Вызывает scaleVariable.Set(Eigen::Vector<T, 1>(inScale))
274 Объявляет — const bool fixTranslation = m_teethPlacementConfig["fixTranslation"].template Value<bool>();
275 Объявляет — const bool fixRotation = m_teethPlacementConfig["fixRotation"].template Value<bool>();
276 Объявляет — const bool fixScale = m_teethPlacementConfig["fixScale"].template Value<bool>();
277 Объявляет — const bool useClosestPoint = m_teethPlacementConfig["useClosestPoint"].template Value<bool>();
278 Объявляет — const T p2pWeight = m_teethPlacementConfig["geometryWeight"].template Value<T>();
279 Вызывает affineVariable.MakeConstant(fixRotation, fixTranslation)
281 Если (fixScale)
283   Вызывает scaleVariable.MakeConstant()
286 Объявляет — std::vector<Eigen::Matrix<T, 3, -1>> targetDeltas;
287 Объявляет — std::vector<Eigen::Matrix<T, 3, -1>> targetHeadVertices;
288 Объявляет — std::vector<Eigen::Matrix<T, 3, -1>> targetTeethVertices;
289 Объявляет — std::vector<Eigen::VectorX<T>> weights;
291 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> diffTargetHeadVertices;
292 Объявляет — std::vector<DiffDataMatrix<T, 3, -1>> diffTargetTeethVertices;
294 Вызывает CollectTargets<T>(m->referentRig, m->targetRig, m->teethInterfaceVertices, m->controlsToEvaluate, targetDeltas, targetHeadVertices, targetTeethVertices, useClosestPoint)
303 Объявляет — Affine<T, 3, 3> newAffine = inAffine;
304 Вызывает newAffine.SetTranslation(newAffine.Translation() * scaleVariable.Value()[0])
306 Объявляет — Eigen::Vector3<T> centerOfGravity = targetTeethVertices[0].rowwise().mean();
307 Вызывает affineVariable.SetAffine(Affine<T, 3, 3>::FromTranslation(-centerOfGravity) * newAffine * Affine<T, 3, 3>::FromTranslation(scaleVariable.Value()[0] * centerOfGravity))
311 Цикл — for (size_t i = 0; i < targetHeadVertices.size(); ++i)
313   Вызывает diffTargetHeadVertices.push_back(DiffDataMatrix<T, 3, -1>(targetHeadVertices[i]))
314   Вызывает diffTargetTeethVertices.push_back(DiffDataMatrix<T, 3, -1>(targetTeethVertices[i]))
315   Вызывает weights.push_back(Eigen::VectorX<T>::Ones(targetHeadVertices[i].cols()))
318 Объявляет — const DiffDataAffine<T, 3, 3> diffToCenterOfGravity(Affine<T, 3, 3>::FromTranslation(-centerOfGravity));
319 Объявляет — const DiffDataAffine<T, 3, 3> diffFromCenterOfGravity(Affine<T, 3, 3>::FromTranslation(centerOfGravity));
321 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; const DiffDataAffine<T, 3, 3> diffAffine = affineVariable.EvaluateAffine(context); const DiffDataMatrix<T, 1, 1> scaleMatrix = DiffDataMatrix<T, 1, 1>(scaleVariable.Evaluate(context)); for (size_t i = 0; i < targetHeadVertices.size(); ++i) { DiffDataMatrix<T, 3, -1> centeredVertices = diffToCenterOfGravity.Transform(diffTargetTeethVertices[i]); const DiffDataMatrix<T, 1, -1> centeredFlattenedVertices = DiffDataMatrix<T, 1, -1>(1, (int)(3 * targetTeethVertices[i].cols()), (DiffData<T>(std::move(centeredVertices.Value()), centeredVertices.JacobianPtr()))); DiffDataMatrix<T, 1, -1> scaledAndCenteredFlattenedVertices = MatrixMultiplyFunction<T>::DenseMatrixMatrixMultiply(scaleMatrix, centeredFlattenedVertices); const DiffDataMatrix<T, 3, -1> scaledAndCenteredVertices = DiffDataMatrix<T, 3, -1>(3, (int)(targetTeethVertices[i].cols()), std::move(scaledAndCenteredFlattenedVertices)); const DiffDataAffine<T, 3, 3> diffAffineComp = diffFromCenterOfGravity.Multiply(diffAffine); const DiffDataMatrix<T, 3, -1> transformedTeethVertices = diffAffineComp.Transform(scaledAndCenteredVertices); const DiffDataMatrix<T, 3, -1> interfaceDelta = diffTargetHeadVertices[i] - transformedTeethVertices; DiffData<T> residual = PointPointConstraintFunction<T, 3>::Evaluate(interfaceDelta, targetDeltas[i], weights[i], T(1)); cost.Add(std::move(residual), p2pWeight); } return cost.CostToDiffData(); };
355 Объявляет — GaussNewtonSolver<T> solver;
356 Объявляет — const T startEnergy = evaluationFunction(nullptr).Value().squaredNorm();
357 Если (solver.Solve(evaluationFunction, numIterations))
359   Объявляет — const T finalEnergy = evaluationFunction(nullptr).Value().squaredNorm();
360   Вызывает LOG_INFO("energy changed from {} to {}", startEnergy, finalEnergy)
362 Иначе
364   Вызывает LOG_ERROR("could not solve optimization problem")
367 Объявляет — const T scaleVal = scaleVariable.Value()[0];
368 Объявляет — Affine<T, 3, 3> affineVal = Affine<T, 3, 3>::FromTranslation(centerOfGravity) * affineVariable.Affine() * Affine<T, 3, 3>::FromTranslation( scaleVal * (-centerOfGravity));
371 Вызывает affineVal.SetTranslation(affineVal.Translation() * (T(1) / scaleVal))
373 Возвращает std::pair<T, Affine<T, 3, 3>>(scaleVal, affineVal)
```

<a id="sym-498630"></a>

## TeethAlignment::Align::__anonae3cf0b00102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/conformer/src/TeethAlignment.cpp, строка 321 · function

```
TeethAlignment::Align::__anonae3cf0b00102(Context<T>* context)
```

Лямбда AST · строки 321–353

```
321 Захват лямбды — [&]
322 Объявляет — Cost<T> cost;
324 Объявляет — const DiffDataAffine<T, 3, 3> diffAffine = affineVariable.EvaluateAffine(context);
325 Объявляет — const DiffDataMatrix<T, 1, 1> scaleMatrix = DiffDataMatrix<T, 1, 1>(scaleVariable.Evaluate(context));
327 Цикл — for (size_t i = 0; i < targetHeadVertices.size(); ++i)
329   Объявляет — DiffDataMatrix<T, 3, -1> centeredVertices = diffToCenterOfGravity.Transform(diffTargetTeethVertices[i]);
330   Объявляет — const DiffDataMatrix<T, 1, -1> centeredFlattenedVertices = DiffDataMatrix<T, 1, -1>(1, (int)(3 * targetTeethVertices[i].cols()), (DiffData<T>(std::move(centeredVertices.Value()), centeredVertices.JacobianPtr())));
334   Объявляет — DiffDataMatrix<T, 1, -1> scaledAndCenteredFlattenedVertices = MatrixMultiplyFunction<T>::DenseMatrixMatrixMultiply(scaleMatrix, centeredFlattenedVertices);
336   Объявляет — const DiffDataMatrix<T, 3, -1> scaledAndCenteredVertices = DiffDataMatrix<T, 3, -1>(3, (int)(targetTeethVertices[i].cols()), std::move(scaledAndCenteredFlattenedVertices));
340   Объявляет — const DiffDataAffine<T, 3, 3> diffAffineComp = diffFromCenterOfGravity.Multiply(diffAffine);
341   Объявляет — const DiffDataMatrix<T, 3, -1> transformedTeethVertices = diffAffineComp.Transform(scaledAndCenteredVertices);
342   Объявляет — const DiffDataMatrix<T, 3, -1> interfaceDelta = diffTargetHeadVertices[i] - transformedTeethVertices;
344   Объявляет — DiffData<T> residual = PointPointConstraintFunction<T, 3>::Evaluate(interfaceDelta, targetDeltas[i], weights[i], T(1));
349   Вызывает cost.Add(std::move(residual), p2pWeight)
352 Возвращает cost.CostToDiffData()
```

<a id="sym-498631"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 25 · prototype

```
BlockJacobian::BlockJacobian()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498632"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 31 · prototype

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const SparseMatrixType> & sparseMatrix,int startCol)
```

Комментарий исходника

```
@brief Create a block jacobian with a sparse matrix of size [rows, cols].
       The block jacobian then has size [rows, cols].
       @p startCol should be the first non-zero column of the sparse matrix.
```

<a id="sym-498633"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 33 · prototype

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const DenseMatrixType> & denseMatrix,int startCol)
```

[Разбор связанной реализации](symbols-0500.md#sym-499777)

Комментарий исходника

```
! Create a block jacobian with a dense matrix of size [rows, cols]. The block jacobian then has size [rows, startCol + cols]
```

<a id="sym-498634"></a>

## BlockJacobian::~BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 34 · prototype

```
BlockJacobian::~BlockJacobian()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498635"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 35 · prototype

```
BlockJacobian::BlockJacobian(BlockJacobian &&)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498636"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 36 · prototype

```
BlockJacobian::BlockJacobian(const BlockJacobian &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498637"></a>

## BlockJacobian::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 37 · prototype

```
BlockJacobian & BlockJacobian::operator =(BlockJacobian &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498638"></a>

## BlockJacobian::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 38 · prototype

```
BlockJacobian & BlockJacobian::operator =(const BlockJacobian &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498639"></a>

## BlockJacobian::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 41 · prototype

```
int BlockJacobian::Rows() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499778)

Комментарий исходника

```
! @returns the number of rows of the Jacobian matrix
```

<a id="sym-498640"></a>

## BlockJacobian::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 44 · prototype

```
int BlockJacobian::Cols() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499779)

Комментарий исходника

```
! @returns the number of columns of the Jacobian matrix
```

<a id="sym-498641"></a>

## BlockJacobian::StartCol

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 47 · prototype

```
int BlockJacobian::StartCol() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499780)

Комментарий исходника

```
! @returns the first non-zero column of the Jacobian matrix
```

<a id="sym-498642"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 50 · prototype

```
int BlockJacobian::NonZeros() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499781)

Комментарий исходника

```
! @returns the total number of non zeros
```

<a id="sym-498643"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 53 · prototype

```
int BlockJacobian::NonZeros(int r) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499782)

Комментарий исходника

```
! @returns the number of non zeros for row @p r
```

<a id="sym-498644"></a>

## BlockJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 56 · prototype

```
std::shared_ptr<const SparseMatrixType> BlockJacobian::AsSparseMatrix() const
```

Комментарий исходника

```
! @returns the block jacobian as a sparse matrix of size [Rows(), Cols()]
```

<a id="sym-498645"></a>

## BlockJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 59 · prototype

```
void BlockJacobian::CopyToDenseMatrix(Eigen::Ref<DenseMatrixType> dense) const
```

Комментарий исходника

```
! Copies the block jacobian to dense matrix @p dense (of size [Rows(), Cols() - StartCol()])
```

<a id="sym-498646"></a>

## BlockJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 61 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Premultiply(const SparseMatrixType & sparseMat) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498647"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 63 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Add(const BlockJacobian<T> & other) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 256](symbols-0500.md#sym-499787)

<a id="sym-498648"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 64 · function

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Add(const std::shared_ptr<const BlockJacobian<T>> & other) const
```

Возвращает результат Add с аргументами *other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Add(*other)
```

<a id="sym-498649"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 66 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Subtract(const BlockJacobian<T> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498650"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 67 · function

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Subtract(const std::shared_ptr<const BlockJacobian<T>> & other) const
```

Возвращает результат Subtract с аргументами *other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Subtract(*other)
```

<a id="sym-498651"></a>

## BlockJacobian::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 69 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Scale(T scale) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498652"></a>

## BlockJacobian::RowGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 71 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498653"></a>

## BlockJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 73 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498654"></a>

## BlockJacobian::Repeat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 75 · prototype

```
std::shared_ptr<const BlockJacobian> BlockJacobian::Repeat(int N) const
```

Реализация для этой записи пока не установлена.

<a id="sym-498655"></a>

## BlockJacobian::Row

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 77 · prototype

```
Eigen::SparseVector<T> BlockJacobian::Row(int row) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499792)

<a id="sym-498656"></a>

## BlockJacobian::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 80 · prototype

```
void BlockJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499793)

Комментарий исходника

```
! result += scale * Jacobian() * vec
```

<a id="sym-498657"></a>

## BlockJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 83 · prototype

```
void BlockJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499794)

Комментарий исходника

```
! result += scale * Jacobian().transpose() * vec
```

<a id="sym-498658"></a>

## BlockJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 86 · prototype

```
void BlockJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499795)

Комментарий исходника

```
! JtJ += scale * Jacobian().transpose() * Jacobian()
```

<a id="sym-498659"></a>

## BlockJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BlockJacobian.h, строка 89 · prototype

```
void BlockJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499796)

Комментарий исходника

```
! JtJ += scale * Jacobian().transpose() * Jacobian()
```

<a id="sym-498660"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 19 · function

```
BoundedVectorVariable::BoundedVectorVariable(int size)
```

AST · строки 19–23

```
19 Инициализирует — : VectorVariable<T>(size), m_enforceBounds(true)
21 Вызывает SetUnbounded()
22 Вызывает SetRegularizationScaling(Eigen::VectorX<T>::Ones(size))
```

<a id="sym-498661"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 25 · function

```
BoundedVectorVariable::BoundedVectorVariable(const Vector<T> & vector)
```

AST · строки 25–29

```
25 Инициализирует — : VectorVariable<T>(vector), m_enforceBounds(true)
27 Вызывает SetUnbounded()
28 Вызывает SetRegularizationScaling(Eigen::VectorX<T>::Ones(vector.size()))
```

<a id="sym-498662"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 31 · prototype

```
BoundedVectorVariable::BoundedVectorVariable(BoundedVectorVariable && other)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498663"></a>

## BoundedVectorVariable::BoundedVectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 32 · prototype

```
BoundedVectorVariable::BoundedVectorVariable(const BoundedVectorVariable & other)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498664"></a>

## BoundedVectorVariable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 33 · prototype

```
BoundedVectorVariable & BoundedVectorVariable::operator =(BoundedVectorVariable && other)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498665"></a>

## BoundedVectorVariable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 34 · prototype

```
BoundedVectorVariable & BoundedVectorVariable::operator =(const BoundedVectorVariable & other)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498666"></a>

## BoundedVectorVariable::EnforceBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 39 · function

```
void BoundedVectorVariable::EnforceBounds(bool enforce)
```

AST · строки 39–47

```
41 Записывает в m_enforceBounds значение enforce
42 Если (m_enforceBounds)
45   Вызывает this->Set(this->Value())
```

<a id="sym-498667"></a>

## BoundedVectorVariable::BoundsAreEnforced

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 50 · function

```
bool BoundedVectorVariable::BoundsAreEnforced() const
```

AST · строки 50–50

```
50 Возвращает m_enforceBounds
```

<a id="sym-498668"></a>

## BoundedVectorVariable::Bounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 52 · function

```
const Eigen::Matrix<T,2,-1> BoundedVectorVariable::Bounds() const
```

AST · строки 52–52

```
52 Возвращает m_bounds
```

<a id="sym-498669"></a>

## BoundedVectorVariable::SetBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 54 · function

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

<a id="sym-498670"></a>

## BoundedVectorVariable::SetBounds

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 68 · function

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

<a id="sym-498671"></a>

## BoundedVectorVariable::SetRegularizationScaling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 82 · function

```
void BoundedVectorVariable::SetRegularizationScaling(const Eigen::VectorX<T> & regularizationScaling)
```

AST · строки 82–89

```
84 Если ((int)regularizationScaling.size() != this->Size())
86   Вызывает CARBON_CRITICAL("regularization scaling does not match variable size: {} instead of {}", regularizationScaling.size(), this->Size())
88 Записывает в m_regularizationScaling значение regularizationScaling
```

<a id="sym-498672"></a>

## BoundedVectorVariable::RegularizationScaling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 91 · function

```
const Eigen::VectorX<T> & BoundedVectorVariable::RegularizationScaling() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_regularizationScaling
```

<a id="sym-498673"></a>

## BoundedVectorVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 95 · function

```
void BoundedVectorVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 95–104

```
97 Если (m_enforceBounds)
99   Цикл — for (int i = 0; i < this->Size(); i++)
101     Записывает в value[i] значение clamp<T>(value[i], m_bounds(0, i), m_bounds(1, i))
```

<a id="sym-498674"></a>

## BoundedVectorVariable::SetUnbounded

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/BoundedVectorVariable.h, строка 107 · function

```
void BoundedVectorVariable::SetUnbounded()
```

AST · строки 107–112

```
109 Вызывает m_bounds.resize(2, this->Size())
110 Вызывает m_bounds.row(0).setConstant(std::numeric_limits<T>::lowest())
111 Вызывает m_bounds.row(1).setConstant(std::numeric_limits<T>::max())
```

<a id="sym-498675"></a>

## Context::Context

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 48 · function

```
Context::Context()
```

AST · строки 48–48

```
48 Инициализирует — : m_valueSize(0), m_updateSize(0), m_variableMap()
48 Пустое тело функции.
```

<a id="sym-498676"></a>

## Context::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 50 · function

```
void Context::Clear()
```

AST · строки 50–55

```
52 Записывает в m_valueSize значение 0
53 Записывает в m_updateSize значение 0
54 Вызывает m_variableMap.clear()
```

<a id="sym-498677"></a>

## Context::Next

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 57 · function

```
void Context::Next()
```

AST · строки 57–63

```
59 Перебор — for (auto& keyValue: m_variableMap)
61   Записывает в keyValue.second.queries значение 0
```

<a id="sym-498678"></a>

## Context::Map

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 65 · function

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

<a id="sym-498679"></a>

## Context::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 110 · function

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

<a id="sym-498680"></a>

## Context::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 129 · function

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

<a id="sym-498681"></a>

## Context::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 144 · function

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

<a id="sym-498682"></a>

## Context::Variables

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 162 · function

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

<a id="sym-498683"></a>

## Context::ValueSize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 173 · function

```
int Context::ValueSize() const
```

AST · строки 173–173

```
173 Возвращает m_valueSize
```

<a id="sym-498684"></a>

## Context::UpdateSize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 174 · function

```
int Context::UpdateSize() const
```

AST · строки 174–174

```
174 Возвращает m_updateSize
```

<a id="sym-498685"></a>

## Context::GetVariableInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 177 · function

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

<a id="sym-498686"></a>

## Context::LocalToGlobalJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Context.h, строка 191 · function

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

<a id="sym-498687"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 20 · prototype

```
Cost::Cost()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498688"></a>

## Cost::~Cost

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 21 · prototype

```
Cost::~Cost()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498689"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 22 · prototype

```
Cost::Cost(Cost &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498690"></a>

## Cost::Cost

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 23 · prototype

```
Cost::Cost(const Cost &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498691"></a>

## Cost::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 24 · prototype

```
Cost & Cost::operator =(Cost &&)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498692"></a>

## Cost::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 25 · prototype

```
Cost & Cost::operator =(const Cost &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498693"></a>

## Cost::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 35 · function

```
void Cost::Add(DiffData<T> && fx,T weight,const std::string & name=std::string (),bool average=false)
```

AST · строки 35–42

```
37 Если ((fx.Size() > 0) && (weight > 0))
39   Записывает в weight значение average ? weight / T(fx.Size()) : weight
40   Вызывает m_costTerms.push_back({ weight, std::move(fx), name })
```

<a id="sym-498694"></a>

## Cost::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 51 · function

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

<a id="sym-498695"></a>

## Cost::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 63 · prototype

```
Eigen::VectorX<T> Cost::Value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-498696"></a>

## Cost::CostToDiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 65 · prototype

```
DiffData<T> Cost::CostToDiffData() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499798)

<a id="sym-498697"></a>

## Cost::NumTerms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 67 · function

```
int Cost::NumTerms() const
```

AST · строки 67–67

```
67 Возвращает static_cast<int>(m_costTerms.size())
```

<a id="sym-498698"></a>

## Cost::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 69 · function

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

<a id="sym-498699"></a>

## Cost::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 79 · function

```
int Cost::Rows() const
```

Возвращает результат Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Size()
```

<a id="sym-498700"></a>

## Cost::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 82 · prototype

```
int Cost::Cols() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499800)

Комментарий исходника

```
! @returns the number of columns of the Jacobian. @pre HasJacobian() is True.
```

<a id="sym-498701"></a>

## Cost::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 85 · prototype

```
void Cost::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499801)

Комментарий исходника

```
! result += scale * cost.Jacobian() * vec
```

<a id="sym-498702"></a>

## Cost::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 88 · prototype

```
void Cost::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499802)

Комментарий исходника

```
! result += scale * cost.Jacobian().transpose() * vec
```

<a id="sym-498703"></a>

## Cost::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 91 · prototype

```
void Cost::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499803)

Комментарий исходника

```
! Calculates JtJ of the cost term and accumulates it into JtJ with additional scaling @p scale.
```

<a id="sym-498704"></a>

## Cost::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 94 · prototype

```
void Cost::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499804)

Комментарий исходника

```
! Calculates sparse JtJ of the cost term and accumulates it as triplets with additional scaling @p scale.
```

<a id="sym-498705"></a>

## Cost::HasJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Cost.h, строка 97 · prototype

```
bool Cost::HasJacobian() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499799)

Комментарий исходника

```
! @returns True if all cost terms have a Jacobian.
```

<a id="sym-498706"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 20 · function

```
DiffData::DiffData(Vector<T> && value,JacobianConstPtr<T> && jacobian)
```

AST · строки 20–23

```
20 Инициализирует — : m_value(std::move(value)), m_jacobian(std::move(jacobian))
22 Вызывает SanityCheck()
```

<a id="sym-498707"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 25 · function

```
DiffData::DiffData(Vector<T> && value,const JacobianConstPtr<T> & jacobian)
```

AST · строки 25–28

```
25 Инициализирует — : m_value(std::move(value)), m_jacobian(jacobian)
27 Вызывает SanityCheck()
```

<a id="sym-498708"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 30 · function

```
DiffData::DiffData(Vector<T> && value)
```

AST · строки 30–30

```
30 Инициализирует — : DiffData(std::move(value), JacobianConstPtr<T>())
30 Пустое тело функции.
```

<a id="sym-498709"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 32 · function

```
DiffData::DiffData(const Vector<T> & value,const JacobianConstPtr<T> & jacobian)
```

AST · строки 32–35

```
32 Инициализирует — : m_value(value), m_jacobian(jacobian)
34 Вызывает SanityCheck()
```

<a id="sym-498710"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 37 · function

```
DiffData::DiffData(const Vector<T> & value)
```

AST · строки 37–37

```
37 Инициализирует — : DiffData(value, JacobianConstPtr<T>())
37 Пустое тело функции.
```

<a id="sym-498711"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 40 · function

```
DiffData::DiffData(const T * values,int size)
```

AST · строки 40–40

```
40 Инициализирует — : DiffData(Eigen::Map<const Vector<T>>(values, size))
40 Пустое тело функции.
```

<a id="sym-498712"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 41 · function

```
DiffData::DiffData(const T * values,int size,const JacobianConstPtr<T> & jacobian)
```

AST · строки 41–41

```
41 Инициализирует — : DiffData(Eigen::Map<const Vector<T>>(values, size), jacobian)
41 Пустое тело функции.
```

<a id="sym-498713"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 45 · function

```
DiffData::DiffData(const Eigen::Matrix<S,R,C> & mat)
```

AST · строки 45–45

```
45 Инициализирует — : DiffData((const T*)mat.data(), (int)mat.size())
45 Пустое тело функции.
```

<a id="sym-498714"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 49 · function

```
DiffData::DiffData(const Eigen::Matrix<S,R,C> & mat,const JacobianConstPtr<T> & jacobian)
```

AST · строки 49–49

```
49 Инициализирует — : DiffData((const T*)mat.data(), (int)mat.size(), jacobian)
49 Пустое тело функции.
```

<a id="sym-498715"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 51 · prototype

```
DiffData::DiffData(const DiffData &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-498716"></a>

## DiffData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 52 · prototype

```
DiffData & DiffData::operator =(const DiffData &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-498717"></a>

## DiffData::DiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 53 · prototype

```
DiffData::DiffData(DiffData &&)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498718"></a>

## DiffData::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 54 · prototype

```
DiffData & DiffData::operator =(DiffData &&)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498719"></a>

## DiffData::SanityCheck

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 56 · function

```
void DiffData::SanityCheck() const
```

AST · строки 56–62

```
58 Если (m_jacobian)
60   Вызывает CARBON_PRECONDITION(m_jacobian->Rows() == int(m_value.size()), "jacobian needs to match value vector size")
```

<a id="sym-498720"></a>

## DiffData::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 65 · function

```
DiffData<T> DiffData::Clone() const
```

AST · строки 65–65

```
65 Возвращает DiffData<T>(Value(), m_jacobian)
```

<a id="sym-498721"></a>

## DiffData::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 67 · function

```
int DiffData::Size() const
```

AST · строки 67–67

```
67 Возвращает int(Value().size())
```

<a id="sym-498722"></a>

## DiffData::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 68 · function

```
const Vector<T> & DiffData::Value() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_value
```

<a id="sym-498723"></a>

## DiffData::HasJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 70 · function

```
bool DiffData::HasJacobian() const
```

AST · строки 70–70

```
70 Возвращает bool(m_jacobian.get())
```

<a id="sym-498724"></a>

## DiffData::JacobianPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 71 · function

```
const JacobianConstPtr<T> & DiffData::JacobianPtr() const
```

Границы Ctags · строки 71–71

```
71 Возвращает m_jacobian
```

<a id="sym-498725"></a>

## DiffData::Jacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 72 · function

```
const TITAN_NAMESPACE::Jacobian<T> & DiffData::Jacobian() const
```

Границы Ctags · строки 72–72

```
72 Возвращает *m_jacobian
```

<a id="sym-498726"></a>

## DiffData::SetJacobianPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 74 · function

```
void DiffData::SetJacobianPtr(const JacobianConstPtr<T> & jacobian)
```

Выполняет присваивание m_jacobian из jacobian. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в m_jacobian значение jacobian
```

<a id="sym-498727"></a>

## DiffData::MutableValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 80 · function

```
Vector<T> & DiffData::MutableValue()
```

Границы Ctags · строки 80–80

```
80 Возвращает m_value
```

<a id="sym-498728"></a>

## DiffData::MutableJacobianPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 85 · function

```
JacobianConstPtr<T> & DiffData::MutableJacobianPtr()
```

Границы Ctags · строки 85–85

```
85 Возвращает m_jacobian
```

<a id="sym-498729"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffData.h, строка 94 · function

```
DiffData<T> operator *(const SparseMatrix<T> & A,const DiffData<T> & x)
```

AST · строки 94–98

```
96 Вызывает CARBON_PRECONDITION((int)A.cols() == x.Size(), "mismatch of dimensions: {} vs {}", A.cols(), x.Size())
97 Возвращает DiffData<T>(A * x.Value(), x.HasJacobian() ? x.Jacobian().Premultiply(A) : nullptr)
```

<a id="sym-498730"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 21 · function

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

<a id="sym-498731"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 31 · function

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

<a id="sym-498732"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 42 · function

```
DiffDataMatrix::DiffDataMatrix(const Eigen::Matrix<T,R,C> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 42–45

```
45 Инициализирует — : DiffDataMatrix(DiffData<T>(mat.data(), int(mat.size()), jacobian))
45 Пустое тело функции.
```

<a id="sym-498733"></a>

## DiffDataMatrix::DiffDataMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 48 · function

```
DiffDataMatrix::DiffDataMatrix(const Eigen::Matrix<T,R,C> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 48–51

```
51 Инициализирует — : DiffDataMatrix(int(mat.rows()), int(mat.cols()), DiffData<T>(mat.data(), int(mat.size()), jacobian))
51 Пустое тело функции.
```

<a id="sym-498734"></a>

## DiffDataMatrix::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 53 · function

```
int DiffDataMatrix::Rows() const
```

AST · строки 53–53

```
53 Возвращает m_rows
```

<a id="sym-498735"></a>

## DiffDataMatrix::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 54 · function

```
int DiffDataMatrix::Cols() const
```

AST · строки 54–54

```
54 Возвращает m_cols
```

<a id="sym-498736"></a>

## DiffDataMatrix::Matrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 57 · function

```
Eigen::Map<const Eigen::Matrix<T,R,C>> DiffDataMatrix::Matrix() const
```

AST · строки 57–60

```
59 Возвращает Eigen::Map<const Eigen::Matrix<T, R, C>>(this->Value().data(), Rows(), Cols())
```

<a id="sym-498737"></a>

## DiffDataMatrix::MutableMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 66 · function

```
Eigen::Map<Eigen::Matrix<T,R,C>> DiffDataMatrix::MutableMatrix()
```

AST · строки 66–66

```
66 Возвращает Eigen::Map<Eigen::Matrix<T, R, C>>(this->MutableValue().data(), Rows(), Cols())
```

<a id="sym-498738"></a>

## DiffDataMatrix::Multiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 70 · function

```
DiffDataMatrix<T,R,C2> DiffDataMatrix::Multiply(const DiffDataMatrix<T,C,C2> & B) const
```

AST · строки 70–74

```
72 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
73 Возвращает multiplyFunction.DenseMatrixMatrixMultiply(*this, B)
```

<a id="sym-498739"></a>

## DiffDataMatrix::Multiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataMatrix.h, строка 77 · function

```
DiffData<T> DiffDataMatrix::Multiply(const DiffData<T> & b) const
```

AST · строки 77–81

```
79 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
80 Возвращает multiplyFunction.DenseMatrixVectorMultiply(*this, b)
```

<a id="sym-498740"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 27 · function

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

<a id="sym-498741"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 43 · function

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

<a id="sym-498742"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 62 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(DiffData<T> && o,const SparseMatrix<T> & mat,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 62–67

```
65 Инициализирует — : DiffDataSparseMatrix(std::move(o), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
67 Пустое тело функции.
```

<a id="sym-498743"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 73 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(DiffData<T> && o,const SparseMatrix<T> & mat,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 73–80

```
76 Инициализирует — : DiffDataSparseMatrix(int(mat.rows()), int(mat.cols()), std::move(o), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
80 Пустое тело функции.
```

<a id="sym-498744"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 83 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(const SparseMatrix<T> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 83–88

```
86 Инициализирует — : DiffDataSparseMatrix(DiffData<T>(mat.valuePtr(), int(mat.nonZeros()), jacobian), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
88 Пустое тело функции.
```

<a id="sym-498745"></a>

## DiffDataSparseMatrix::DiffDataSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 91 · function

```
DiffDataSparseMatrix::DiffDataSparseMatrix(const SparseMatrix<T> & mat,const JacobianConstPtr<T> & jacobian=nullptr,typename std::enable_if<TMP &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 91–98

```
94 Инициализирует — : DiffDataSparseMatrix(int(mat.rows()), int(mat.cols()), DiffData<T>(mat.valuePtr(),int(mat.nonZeros()), jacobian), Eigen::Map<const Eigen::VectorX<int>>(mat.outerIndexPtr(), mat.outerSize() + 1), Eigen::Map<const Eigen::VectorX<int>>(mat.innerIndexPtr(), mat.nonZeros()))
98 Пустое тело функции.
```

<a id="sym-498746"></a>

## DiffDataSparseMatrix::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 101 · function

```
int DiffDataSparseMatrix::Rows() const
```

AST · строки 101–101

```
101 Возвращает m_rows
```

<a id="sym-498747"></a>

## DiffDataSparseMatrix::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 102 · function

```
int DiffDataSparseMatrix::Cols() const
```

AST · строки 102–102

```
102 Возвращает m_cols
```

<a id="sym-498748"></a>

## DiffDataSparseMatrix::OuterIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 104 · function

```
const Eigen::VectorX<int> & DiffDataSparseMatrix::OuterIndices() const
```

Границы Ctags · строки 104–104

```
104 Возвращает m_outerIndices
```

<a id="sym-498749"></a>

## DiffDataSparseMatrix::InnerIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 105 · function

```
const Eigen::VectorX<int> & DiffDataSparseMatrix::InnerIndices() const
```

Границы Ctags · строки 105–105

```
105 Возвращает m_innerIndices
```

<a id="sym-498750"></a>

## DiffDataSparseMatrix::Matrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 108 · function

```
Eigen::Map<const SparseMatrix<T>> DiffDataSparseMatrix::Matrix() const
```

AST · строки 108–111

```
110 Возвращает Eigen::Map<const SparseMatrix<T>>(Rows(), Cols(), this->Size(), m_outerIndices.data(), m_innerIndices.data(), this->Value().data())
```

<a id="sym-498751"></a>

## DiffDataSparseMatrix::MutableMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 117 · function

```
Eigen::Map<SparseMatrix<T>> DiffDataSparseMatrix::MutableMatrix()
```

AST · строки 117–120

```
119 Возвращает Eigen::Map<SparseMatrix<T>>(Rows(), Cols(), this->Size(), m_outerIndices.data(), m_innerIndices.data(), this->Value().data())
```

<a id="sym-498752"></a>

## DiffDataSparseMatrix::Multiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffDataSparseMatrix.h, строка 123 · function

```
DiffData<T> DiffDataSparseMatrix::Multiply(const DiffData<T> & b) const
```

AST · строки 123–127

```
125 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
126 Возвращает multiplyFunction.SparseMatrixVectorMultiply(*this, b)
```

<a id="sym-498753"></a>

## DiffScalar::DiffScalar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 24 · function

```
DiffScalar::DiffScalar(const T value,const Eigen::SparseVector<T> & jacobian)
```

AST · строки 24–25

```
24 Инициализирует — : m_value(value), m_jacobian(jacobian)
25 Пустое тело функции.
```

<a id="sym-498754"></a>

## DiffScalar::DiffScalar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 27 · function

```
DiffScalar::DiffScalar(const T value)
```

AST · строки 27–27

```
27 Инициализирует — : m_value(value), m_jacobian()
27 Пустое тело функции.
```

<a id="sym-498755"></a>

## DiffScalar::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 29 · function

```
const T DiffScalar::Value() const
```

AST · строки 29–29

```
29 Возвращает m_value
```

<a id="sym-498756"></a>

## DiffScalar::HasJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 31 · function

```
bool DiffScalar::HasJacobian() const
```

AST · строки 31–31

```
31 Возвращает (m_jacobian.size() > 0)
```

<a id="sym-498757"></a>

## DiffScalar::Jacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 32 · function

```
const Eigen::SparseVector<T> & DiffScalar::Jacobian() const
```

Границы Ctags · строки 32–32

```
32 Возвращает m_jacobian
```

<a id="sym-498758"></a>

## ExtractScalar

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 41 · function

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

<a id="sym-498759"></a>

## AssembleDiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 53 · function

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

<a id="sym-498760"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 100 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f)
```

AST · строки 100–102

```
101 Возвращает f
```

<a id="sym-498761"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 106 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f)
```

AST · строки 106–108

```
107 Возвращает DiffScalar<T>(-f.Value(), -f.Jacobian())
```

<a id="sym-498762"></a>

## AutoResizeAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 111 · function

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

<a id="sym-498763"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 146 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 146–148

```
147 Возвращает DiffScalar<T>(f.Value() + g.Value(), AutoResizeAdd<T>(f.Jacobian(), g.Jacobian()))
```

<a id="sym-498764"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 152 · function

```
DiffScalar<T> operator +(const DiffScalar<T> & f,T s)
```

AST · строки 152–154

```
153 Возвращает DiffScalar<T>(f.Value() + s, f.Jacobian())
```

<a id="sym-498765"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 158 · function

```
DiffScalar<T> operator +(T s,const DiffScalar<T> & f)
```

AST · строки 158–160

```
159 Возвращает DiffScalar<T>(f.Value() + s, f.Jacobian())
```

<a id="sym-498766"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 164 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 164–166

```
165 Возвращает f + (-g)
```

<a id="sym-498767"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 170 · function

```
DiffScalar<T> operator -(const DiffScalar<T> & f,T s)
```

AST · строки 170–172

```
171 Возвращает DiffScalar<T>(f.Value() - s, f.Jacobian())
```

<a id="sym-498768"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 176 · function

```
DiffScalar<T> operator -(T s,const DiffScalar<T> & f)
```

AST · строки 176–178

```
177 Возвращает DiffScalar<T>(s - f.Value() , -f.Jacobian())
```

<a id="sym-498769"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 182 · function

```
DiffScalar<T> operator *(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 182–184

```
183 Возвращает DiffScalar<T>(f.Value() * g.Value(), AutoResizeAdd<T>(f.Value() * g.Jacobian(), f.Jacobian() * g.Value()))
```

<a id="sym-498770"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 188 · function

```
DiffScalar<T> operator *(const DiffScalar<T> & f,T s)
```

AST · строки 188–190

```
189 Возвращает DiffScalar<T>(f.Value() * s, f.Jacobian() * s)
```

<a id="sym-498771"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 194 · function

```
DiffScalar<T> operator *(T s,const DiffScalar<T> & f)
```

AST · строки 194–196

```
195 Возвращает DiffScalar<T>(f.Value() * s, f.Jacobian() * s)
```

<a id="sym-498772"></a>

## operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 200 · function

```
DiffScalar<T> operator /(const DiffScalar<T> & f,const DiffScalar<T> & g)
```

AST · строки 200–204

```
201 Объявляет — const T invG = T(1) / g.Value();
202 Объявляет — const T fdivG = f.Value() * invG;
203 Возвращает DiffScalar<T>(fdivG, AutoResizeAdd<T>(f.Jacobian(), - fdivG * g.Jacobian()) * invG)
```

<a id="sym-498773"></a>

## operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 208 · function

```
DiffScalar<T> operator /(const DiffScalar<T> & f,T s)
```

AST · строки 208–211

```
209 Объявляет — const T invS = T(1) / s;
210 Возвращает DiffScalar<T>(f.Value() * invS, f.Jacobian() * invS)
```

<a id="sym-498774"></a>

## operator /

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 215 · function

```
DiffScalar<T> operator /(T s,const DiffScalar<T> & f)
```

AST · строки 215–218

```
216 Объявляет — const T invF = T(1) / f.Value();
217 Возвращает DiffScalar<T>(s * invF, - invF * invF * s * f.Jacobian())
```

<a id="sym-498775"></a>

## max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 222 · function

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

<a id="sym-498776"></a>

## max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 233 · function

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

<a id="sym-498777"></a>

## max

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 242 · function

```
DiffScalar<T> max(const DiffScalar<T> & f,T s)
```

Возвращает результат max с аргументами s, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает max(s, f)
```

<a id="sym-498778"></a>

## min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 246 · function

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

<a id="sym-498779"></a>

## min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 257 · function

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

<a id="sym-498780"></a>

## min

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 266 · function

```
DiffScalar<T> min(const DiffScalar<T> & f,T s)
```

Возвращает результат min с аргументами s, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает min(s, f)
```

<a id="sym-498781"></a>

## clamp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/DiffScalar.h, строка 270 · function

```
DiffScalar<T> clamp(const DiffScalar<T> & f,T a,T b)
```

AST · строки 270–272

```
271 Возвращает max<T>(a, min<T>(b, f))
```

<a id="sym-498782"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 30 · function

```
MatrixVariable::MatrixVariable(typename std::enable_if<std::is_same<U,T>::value && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 30–31

```
31 Инициализирует — : MatrixVariable(/*updateDimension=*/R* C)
31 Пустое тело функции.
```

<a id="sym-498783"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 35 · function

```
MatrixVariable::MatrixVariable(int rows,int cols,typename std::enable_if<std::is_same<U,T>::value &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 35–36

```
36 Инициализирует — : MatrixVariable(rows, cols, /*updateDimension=*/rows* cols)
36 Пустое тело функции.
```

<a id="sym-498784"></a>

## MatrixVariable::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 38 · function

```
int MatrixVariable::Rows() const
```

Возвращает результат dimInfo.Rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает dimInfo.Rows()
```

<a id="sym-498785"></a>

## MatrixVariable::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 39 · function

```
int MatrixVariable::Cols() const
```

Возвращает результат dimInfo.Cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает dimInfo.Cols()
```

<a id="sym-498786"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 42 · function

```
void MatrixVariable::SetMatrix(const Eigen::Matrix<T,R,C> & M)
```

Передаёт управление SetMatrix с аргументами M, /*projectToManifold*/true. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает SetMatrix(M, /*projectToManifold*/true)
```

<a id="sym-498787"></a>

## MatrixVariable::Matrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 48 · function

```
Eigen::Map<const Eigen::Matrix<T,R,C>> MatrixVariable::Matrix() const
```

AST · строки 48–51

```
50 Возвращает Eigen::Map<const Eigen::Matrix<T, R, C>>(this->Value().data(), Rows(), Cols())
```

<a id="sym-498788"></a>

## MatrixVariable::EvaluateMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 54 · function

```
DiffDataMatrix<T,R,C> MatrixVariable::EvaluateMatrix(Context<T> * context=nullptr)
```

AST · строки 54–54

```
54 Возвращает DiffDataMatrix<T, R, C>(Rows(), Cols(), this->Evaluate(context))
```

<a id="sym-498789"></a>

## MatrixVariable::SetIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 57 · function

```
void MatrixVariable::SetIdentity()
```

AST · строки 57–57

```
57 Вызывает SetMatrix(Eigen::Matrix<T, R, C>::Identity(Rows(), Cols()))
```

<a id="sym-498790"></a>

## MatrixVariable::SetRandom

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 60 · function

```
void MatrixVariable::SetRandom()
```

AST · строки 60–60

```
60 Вызывает SetMatrix(Eigen::Matrix<T, R, C>::Random(Rows(), Cols()))
```

<a id="sym-498791"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 65 · function

```
MatrixVariable::MatrixVariable(int updateDimension,typename std::enable_if<std::is_same<U,T>::value && ((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 65–66

```
66 Инициализирует — : VectorVariable<T>(R * C, updateDimension), dimInfo(R, C)
66 Пустое тело функции.
```

<a id="sym-498792"></a>

## MatrixVariable::MatrixVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 70 · function

```
MatrixVariable::MatrixVariable(int rows,int cols,int updateDimension,typename std::enable_if<std::is_same<U,T>::value &&!((R>=0)&& (C>=0))>::type * =0)
```

AST · строки 70–71

```
71 Инициализирует — : VectorVariable<T>(rows * cols, updateDimension), dimInfo(rows, cols)
71 Пустое тело функции.
```

<a id="sym-498793"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 77 · function

```
void MatrixVariable::SetMatrix(const Eigen::Matrix<T,R,C> & M,bool projectToManifold)
```

AST · строки 77–77

```
77 Вызывает this->SetValue(M.data(), M.size(), projectToManifold)
```

<a id="sym-498794"></a>

## MatrixVariable::SetMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 80 · function

```
void MatrixVariable::SetMatrix(const Eigen::Map<const Eigen::Matrix<T,R,C>> & M,bool projectToManifold)
```

AST · строки 80–80

```
80 Вызывает this->SetValue(M.data(), M.size(), projectToManifold)
```

<a id="sym-498795"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 95 · function

```
internal::DimInfo::DimInfo(int,int)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-498796"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 96 · function

```
int internal::DimInfo::Rows()
```

AST · строки 96–96

```
96 Возвращает R
```

<a id="sym-498797"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 97 · function

```
int internal::DimInfo::Cols()
```

AST · строки 97–97

```
97 Возвращает C
```

<a id="sym-498798"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 104 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 104–108

```
104 Инициализирует — : cols(cols)
106 Вызывает CARBON_PRECONDITION(rows == R, "invalid row size {}", rows)
107 Вызывает CARBON_PRECONDITION(cols >= 0, "invalid column size {}", cols)
```

<a id="sym-498799"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 110 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 110–110

```
110 Возвращает R
```

<a id="sym-498800"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 111 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 111–111

```
111 Возвращает cols
```

<a id="sym-498801"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 121 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 121–125

```
121 Инициализирует — : rows(rows)
123 Вызывает CARBON_PRECONDITION(rows >= 0, "invalid row size {}", rows)
124 Вызывает CARBON_PRECONDITION(cols == C, "invalid column size {}", cols)
```

<a id="sym-498802"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 127 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 127–127

```
127 Возвращает rows
```

<a id="sym-498803"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 128 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 128–128

```
128 Возвращает C
```

<a id="sym-498804"></a>

## internal::DimInfo::DimInfo

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 138 · function

```
internal::DimInfo::DimInfo(int rows,int cols)
```

AST · строки 138–141

```
138 Инициализирует — : rows(rows), cols(cols)
140 Вызывает CARBON_PRECONDITION(rows >= 0 && cols >= 0, "invalid row and column sizes {}x{}", rows, cols)
```

<a id="sym-498805"></a>

## internal::DimInfo::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 143 · function

```
int internal::DimInfo::Rows() const
```

AST · строки 143–143

```
143 Возвращает rows
```

<a id="sym-498806"></a>

## internal::DimInfo::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/MatrixVariable.h, строка 144 · function

```
int internal::DimInfo::Cols() const
```

AST · строки 144–144

```
144 Возвращает cols
```

<a id="sym-498807"></a>

## PatternCheck::checkAndUpdatePattern

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/PatternCheck.h, строка 18 · function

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

<a id="sym-498808"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/RobustLoss.h, строка 11 · function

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

<a id="sym-498809"></a>

## smoothL1

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/RobustLoss.h, строка 80 · function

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

<a id="sym-498810"></a>

## generalizedCharbonnier

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/RobustLoss.h, строка 163 · function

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

<a id="sym-498811"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 19 · function

```
Variable::Variable(const Vector<T> & vector)
```

AST · строки 19–25

```
20 Инициализирует — : m_outputDimension(int(vector.size())) , m_updateDimension(int(vector.size())) , m_constant(false) , m_value(vector) , m_cachedLocalJacobian()
25 Пустое тело функции.
```

<a id="sym-498812"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 27 · function

```
Variable::Variable(int outputDimension,int updateDimension)
```

AST · строки 27–33

```
28 Инициализирует — : m_outputDimension(outputDimension) , m_updateDimension(updateDimension) , m_constant(false) , m_value(Vector<T>::Zero(m_outputDimension)) , m_cachedLocalJacobian()
33 Пустое тело функции.
```

<a id="sym-498813"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 35 · function

```
Variable::Variable(int outputDimension)
```

AST · строки 35–37

```
36 Инициализирует — : Variable(outputDimension, outputDimension)
37 Пустое тело функции.
```

<a id="sym-498814"></a>

## Variable::~Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 39 · prototype

```
Variable::~Variable()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498815"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 42 · prototype

```
Variable::Variable(Variable &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498816"></a>

## Variable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 43 · prototype

```
Variable & Variable::operator =(Variable &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498817"></a>

## Variable::OutputDimension

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 45 · function

```
int Variable::OutputDimension() const
```

AST · строки 45–45

```
45 Возвращает m_outputDimension
```

<a id="sym-498818"></a>

## Variable::UpdateDimension

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 46 · function

```
int Variable::UpdateDimension() const
```

AST · строки 46–46

```
46 Возвращает m_updateDimension
```

<a id="sym-498819"></a>

## Variable::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 47 · function

```
int Variable::Size() const
```

Возвращает результат OutputDimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает OutputDimension()
```

<a id="sym-498820"></a>

## Variable::MakeConstant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 49 · function

```
void Variable::MakeConstant()
```

Выполняет присваивание m_constant из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в m_constant значение true
```

<a id="sym-498821"></a>

## Variable::MakeMutable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 51 · function

```
void Variable::MakeMutable()
```

Выполняет присваивание m_constant из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в m_constant значение false
```

<a id="sym-498822"></a>

## Variable::IsConstant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 53 · function

```
bool Variable::IsConstant() const
```

AST · строки 53–53

```
53 Возвращает m_constant
```

<a id="sym-498823"></a>

## Variable::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 55 · function

```
const Vector<T> & Variable::Value() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_value
```

<a id="sym-498824"></a>

## Variable::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 57 · function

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

<a id="sym-498825"></a>

## Variable::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 75 · prototype

```
void Variable::Set(const Vector<T> & value)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-498826"></a>

## Variable::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 78 · prototype

```
void Variable::Update(const Vector<T> & dx)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-498827"></a>

## Variable::RealJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 81 · prototype

```
bool Variable::RealJacobian()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-498828"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 84 · function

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

<a id="sym-498829"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 98 · function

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

<a id="sym-498830"></a>

## Variable::InvalidateCachedJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 110 · function

```
void Variable::InvalidateCachedJacobian()
```

Передаёт управление m_cachedLocalJacobian.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-498831"></a>

## Variable::Variable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 112 · function

```
Variable::Variable(const Variable & other)
```

AST · строки 112–118

```
113 Инициализирует — : m_outputDimension(other.m_outputDimension) , m_updateDimension(other.m_updateDimension) , m_constant(other.m_constant) , m_value(other.m_value) , m_cachedLocalJacobian()
118 Пустое тело функции.
```

<a id="sym-498832"></a>

## Variable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 120 · function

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

<a id="sym-498833"></a>

## Variable::GlobalJacobianMatrixPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 134 · function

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

<a id="sym-498834"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 154 · function

```
void Variable::SetValue(Vector<T> && value)
```

AST · строки 154–159

```
156 Вызывает CARBON_PRECONDITION(value.size() == OutputDimension(), "size of vector needs to match the output dimension of the variable")
157 Записывает в m_value значение std::move(value)
158 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-498835"></a>

## Variable::SetValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 161 · function

```
void Variable::SetValue(const Vector<T> & value)
```

AST · строки 161–166

```
163 Вызывает CARBON_PRECONDITION(value.size() == OutputDimension(), "size of vector needs to match the output dimension of the variable")
164 Записывает в m_value значение value
165 Вызывает m_cachedLocalJacobian.reset()
```

<a id="sym-498836"></a>

## Variable::LocalJacobianMatrixPtr

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 168 · function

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

<a id="sym-498837"></a>

## Variable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 178 · prototype

```
SparseMatrixConstPtr<T> Variable::CalculateLocalJacobianMatrix()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-498838"></a>

## Variable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/Variable.h, строка 181 · prototype

```
void Variable::ProjectToManifold(Vector<T> & value)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-498839"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 15 · function

```
VectorVariable::VectorVariable(int size)
```

AST · строки 15–15

```
15 Инициализирует — : Variable<T>(size)
15 Пустое тело функции.
```

<a id="sym-498840"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 16 · function

```
VectorVariable::VectorVariable(const Vector<T> & vector)
```

AST · строки 16–16

```
16 Инициализирует — : Variable<T>(vector)
16 Пустое тело функции.
```

<a id="sym-498841"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 17 · prototype

```
VectorVariable::VectorVariable(VectorVariable && other)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498842"></a>

## VectorVariable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 18 · prototype

```
VectorVariable & VectorVariable::operator =(VectorVariable && other)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498843"></a>

## VectorVariable::SetZero

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 20 · function

```
void VectorVariable::SetZero()
```

AST · строки 20–20

```
20 Вызывает this->Set(Vector<T>::Zero(this->OutputDimension()))
```

<a id="sym-498844"></a>

## VectorVariable::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 22 · function

```
void VectorVariable::Set(const Vector<T> & value)
```

AST · строки 22–27

```
24 Вызывает CARBON_PRECONDITION(value.size() == this->OutputDimension(), "size of x needs to match the output dimension of the VectorVariable")
26 Вызывает this->SetValue(value.data(), value.size(), /*projectToManifold*/true)
```

<a id="sym-498845"></a>

## VectorVariable::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 29 · function

```
void VectorVariable::Update(const Vector<T> & dx)
```

AST · строки 29–33

```
31 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "size of dx needs to match the update dimension of the VectorVariable")
32 Вызывает Set(this->Value() + dx)
```

<a id="sym-498846"></a>

## VectorVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 35 · function

```
bool VectorVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-498847"></a>

## VectorVariable::MakeMutable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 41 · function

```
void VectorVariable::MakeMutable()
```

AST · строки 41–45

```
43 Вызывает Variable<T>::MakeMutable()
44 Вызывает m_constantIndices.clear()
```

<a id="sym-498848"></a>

## VectorVariable::MakeIndividualIndicesConstant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 48 · function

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

<a id="sym-498849"></a>

## VectorVariable::ConstantIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 62 · function

```
const std::vector<int> & VectorVariable::ConstantIndices() const
```

Границы Ctags · строки 62–62

```
62 Возвращает m_constantIndices
```

<a id="sym-498850"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 66 · function

```
VectorVariable::VectorVariable(int size,int updateDimension)
```

AST · строки 66–66

```
66 Инициализирует — : Variable<T>(size, updateDimension)
66 Пустое тело функции.
```

<a id="sym-498851"></a>

## VectorVariable::VectorVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 68 · prototype

```
VectorVariable::VectorVariable(const VectorVariable & other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498852"></a>

## VectorVariable::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 69 · prototype

```
VectorVariable & VectorVariable::operator =(const VectorVariable &)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498853"></a>

## VectorVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 72 · function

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

<a id="sym-498854"></a>

## VectorVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VectorVariable.h, строка 103 · function

```
void VectorVariable::ProjectToManifold(Vector<T> &)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-498855"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 18 · function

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

<a id="sym-498856"></a>

## CARBON_NAMESPACE_BEGIN::__anon72850c1b0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 32 · function

```
CARBON_NAMESPACE_BEGIN::__anon72850c1b0102(int start, int end)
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

<a id="sym-498857"></a>

## VertexOptimization::NumUnknowns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 84 · function

```
int VertexOptimization::NumUnknowns() const
```

AST · строки 84–84

```
84 Возвращает (int)Jtb.size()
```

<a id="sym-498858"></a>

## VertexOptimization::NumVariableVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 85 · function

```
int VertexOptimization::NumVariableVertices() const
```

AST · строки 85–85

```
85 Возвращает NumUnknowns() / 3
```

<a id="sym-498859"></a>

## VertexOptimization::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 86 · function

```
int VertexOptimization::NumVertices() const
```

AST · строки 86–86

```
86 Возвращает numVertices
```

<a id="sym-498860"></a>

## VertexOptimization::HasFixedVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 87 · function

```
bool VertexOptimization::HasFixedVertices() const
```

AST · строки 87–87

```
87 Возвращает (NumVariableVertices() != NumVertices())
```

<a id="sym-498861"></a>

## VertexOptimization::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 89 · function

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

<a id="sym-498862"></a>

## VertexOptimization::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 109 · function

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

<a id="sym-498863"></a>

## VertexOptimization::Setup

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 153 · function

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

<a id="sym-498864"></a>

## VertexOptimization::AddConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 272 · function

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

<a id="sym-498865"></a>

## VertexOptimization::Rhs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 313 · function

```
const Eigen::VectorX<T> & VertexOptimization::Rhs() const
```

Границы Ctags · строки 313–313

```
313 Возвращает Jtb
```

<a id="sym-498866"></a>

## VertexOptimization::DiagonalPreconditioner

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 315 · function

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

<a id="sym-498867"></a>

## VertexOptimization::NumSegments

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 350 · function

```
int VertexOptimization::NumSegments() const
```

AST · строки 350–350

```
350 Возвращает 2
```

<a id="sym-498868"></a>

## VertexOptimization::MatrixMultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 352 · function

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

<a id="sym-498869"></a>

## VertexOptimization::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/VertexOptimization.h, строка 378 · function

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

<a id="sym-498870"></a>

## AddFunction::AddFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AddFunction.h, строка 19 · function

```
AddFunction::AddFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-498871"></a>

## AddFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AddFunction.h, строка 21 · function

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

<a id="sym-498872"></a>

## AddFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AddFunction.h, строка 43 · function

```
DiffDataMatrix<T,R,C> AddFunction::Evaluate(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b) const
```

AST · строки 43–48

```
45 Вызывает CARBON_PRECONDITION(a.Rows() == b.Rows(), "dimensions need to match for DiffData addition")
46 Вызывает CARBON_PRECONDITION(a.Cols() == b.Cols(), "dimensions need to match for DiffData addition")
47 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), Evaluate((const DiffData<T>&)a, (const DiffData<T>&)b))
```

<a id="sym-498873"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AddFunction.h, строка 52 · function

```
DiffData<T> operator +(const DiffData<T> & a,const DiffData<T> & b)
```

AST · строки 52–52

```
52 Возвращает AddFunction<T>().Evaluate(a, b)
```

<a id="sym-498874"></a>

## operator +

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AddFunction.h, строка 55 · function

```
DiffDataMatrix<T,R,C> operator +(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b)
```

AST · строки 55–55

```
55 Возвращает AddFunction<T>().Evaluate(a, b)
```

<a id="sym-498875"></a>

## AxisConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/AxisConstraintFunction.h, строка 18 · function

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

<a id="sym-498876"></a>

## BarycentricCoordinatesFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 26 · function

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

<a id="sym-498877"></a>

## BarycentricCoordinatesFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 66 · function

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

<a id="sym-498878"></a>

## BarycentricCoordinatesFunctionExt::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/BarycentricCoordinatesFunction.h, строка 118 · function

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

<a id="sym-498879"></a>

## BarycentricPointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/BarycentricPointPointConstraintFunction.h, строка 20 · function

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

<a id="sym-498880"></a>

## ColwiseAddFunction::ColwiseAddFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ColwiseAddFunction.h, строка 18 · function

```
ColwiseAddFunction::ColwiseAddFunction()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-498881"></a>

## ColwiseAddFunction::colwiseAddFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ColwiseAddFunction.h, строка 21 · function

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

<a id="sym-498882"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 11 · function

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

<a id="sym-498883"></a>

## DualQuaternionNormalizeDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 103 · function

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

<a id="sym-498884"></a>

## DualQuaternionVectorTransformDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 140 · function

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

<a id="sym-498885"></a>

## DualQuaternionVectorTransformDiff_2

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 166 · function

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

<a id="sym-498886"></a>

## DualQuaternionShapeTransformDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 224 · function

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

<a id="sym-498887"></a>

## DualQuaternionQuatConjugateDiff

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/DualQuaternionFunctions.h, строка 293 · function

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

<a id="sym-498888"></a>

## GatherFunction::GatherFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/GatherFunction.h, строка 21 · function

```
GatherFunction::GatherFunction()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-498889"></a>

## GatherFunction::Gather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/GatherFunction.h, строка 23 · function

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

<a id="sym-498890"></a>

## GatherFunction::GatherColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/GatherFunction.h, строка 49 · function

```
DiffDataMatrix<T,R,C1> GatherFunction::GatherColumns(const DiffDataMatrix<T,R,C2> & a,const Eigen::VectorX<int> & colIndices)
```

AST · строки 49–56

```
51 Если (C1 > 0)
53   Вызывает CARBON_PRECONDITION(int(colIndices.size()) == C1, "for a fixed size of output columns the input indices need to match")
55 Возвращает DiffDataMatrix<T, R, C1>(a.Rows(), int(colIndices.size()), Gather(a, colIndices, a.Rows()))
```

<a id="sym-498891"></a>

## GatherFunction::GatherColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/GatherFunction.h, строка 59 · function

```
DiffDataMatrix<T,R,C1> GatherFunction::GatherColumns(const DiffDataMatrix<T,R,C2> & a,const std::vector<int> & colIndices)
```

AST · строки 59–62

```
61 Возвращает GatherColumns<R, C1, C2>(a, Eigen::Map<const Eigen::VectorXi>(colIndices.data(), colIndices.size()))
```

<a id="sym-498892"></a>

## LengthConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/LengthConstraintFunction.h, строка 20 · function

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

<a id="sym-498893"></a>

## LengthConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/LengthConstraintFunction.h, строка 85 · function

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

<a id="sym-498894"></a>

## MatrixMultiplyFunction::MatrixMultiplyFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 20 · function

```
MatrixMultiplyFunction::MatrixMultiplyFunction()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-498895"></a>

## MatrixMultiplyFunction::DenseMatrixMatrixMultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 23 · function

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

<a id="sym-498896"></a>

## MatrixMultiplyFunction::DenseMatrixVectorMultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 96 · function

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

<a id="sym-498897"></a>

## MatrixMultiplyFunction::SparseMatrixVectorMultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/MatrixMultiplyFunction.h, строка 108 · function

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

<a id="sym-498898"></a>

## PointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointPointConstraintFunction.h, строка 19 · function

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

<a id="sym-498899"></a>

## PointPointConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointPointConstraintFunction.h, строка 69 · function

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

<a id="sym-498900"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 18 · function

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

<a id="sym-498901"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 55 · function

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

<a id="sym-498902"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 74 · function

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

<a id="sym-498903"></a>

## PointSurfaceConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/PointSurfaceConstraintFunction.h, строка 111 · function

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

<a id="sym-498904"></a>

## ProjectionConstraintFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ProjectionConstraintFunction.h, строка 18 · function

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

<a id="sym-498905"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/RigidityConstraintFunction.h, строка 9 · function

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

<a id="sym-498906"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 10 · function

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

<a id="sym-498907"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 26 · function

```
DiffData<T> operator *(const T scale,const DiffData<T> & a)
```

AST · строки 26–26

```
26 Возвращает a * scale
```

<a id="sym-498908"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 29 · function

```
DiffDataMatrix<T,R,C> operator *(const DiffDataMatrix<T,R,C> & a,const T scale)
```

AST · строки 29–32

```
31 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), ((DiffData<T>)a) * scale)
```

<a id="sym-498909"></a>

## operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScaleFunction.h, строка 35 · function

```
DiffDataMatrix<T,R,C> operator *(const T scale,const DiffDataMatrix<T,R,C> & a)
```

AST · строки 35–35

```
35 Возвращает a * scale
```

<a id="sym-498910"></a>

## ScatterFunction::ScatterFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 19 · function

```
ScatterFunction::ScatterFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-498911"></a>

## ScatterFunction::Scatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 21 · function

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

<a id="sym-498912"></a>

## ScatterFunction::ScatterColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/ScatterFunction.h, строка 46 · function

```
DiffDataMatrix<T,R,C1> ScatterFunction::ScatterColumns(const DiffDataMatrix<T,R,C2> & a,int outputCols,const Eigen::VectorX<int> & colIndices)
```

AST · строки 46–53

```
48 Если (C1 > 0)
50   Вызывает CARBON_PRECONDITION(outputCols == C1, "for fixed size scatter output the number of outputs needs to match the number of scatter indices")
52 Возвращает DiffDataMatrix<T, R, C1>(a.Rows(), outputCols, Scatter(a, a.Rows() * outputCols, colIndices, a.Rows()))
```

<a id="sym-498913"></a>

## SubtractFunction::SubtractFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 19 · function

```
SubtractFunction::SubtractFunction()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-498914"></a>

## SubtractFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 21 · function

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

<a id="sym-498915"></a>

## SubtractFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 44 · function

```
DiffDataMatrix<T,R,C> SubtractFunction::Evaluate(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b) const
```

AST · строки 44–49

```
46 Вызывает CARBON_PRECONDITION(a.Rows() == b.Rows(), "dimensions need to match for DiffData subtraction")
47 Вызывает CARBON_PRECONDITION(a.Cols() == b.Cols(), "dimensions need to match for DiffData subtraction")
48 Возвращает DiffDataMatrix<T, R, C>(a.Rows(), a.Cols(), Evaluate((const DiffData<T>&)a, (const DiffData<T>&)(b)))
```

<a id="sym-498916"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 54 · function

```
DiffData<T> operator -(const DiffData<T> & a,const DiffData<T> & b)
```

AST · строки 54–54

```
54 Возвращает SubtractFunction<T>().Evaluate(a, b)
```

<a id="sym-498917"></a>

## operator -

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/SubtractFunction.h, строка 57 · function

```
DiffDataMatrix<T,R,C> operator -(const DiffDataMatrix<T,R,C> & a,const DiffDataMatrix<T,R,C> & b)
```

AST · строки 57–57

```
57 Возвращает SubtractFunction<T>().Evaluate(a, b)
```

<a id="sym-498918"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/VertexConstraintsFunction.h, строка 10 · function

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

<a id="sym-498919"></a>

## WeightedSumFunction::WeightedSumFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/WeightedSumFunction.h, строка 18 · function

```
WeightedSumFunction::WeightedSumFunction()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-498920"></a>

## WeightedSumFunction::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/functions/WeightedSumFunction.h, строка 20 · function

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

<a id="sym-498921"></a>

## Affine::Affine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 37 · function

```
Affine::Affine()
```

Передаёт управление m_affineMatrix.setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает m_affineMatrix.setIdentity()
```

<a id="sym-498922"></a>

## Affine::Affine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 42 · function

```
Affine::Affine(const Eigen::Matrix<T,R+1,C+1> & mat)
```

AST · строки 42–43

```
42 Инициализирует — : m_affineMatrix(mat)
43 Пустое тело функции.
```

<a id="sym-498923"></a>

## Affine::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 45 · function

```
Affine & Affine::operator =(const Eigen::Matrix<T,R+1,C+1> & mat)
```

Границы Ctags · строки 45–49

```
47 Записывает в m_affineMatrix значение mat
48 Возвращает *this
```

<a id="sym-498924"></a>

## Affine::SetLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 51 · function

```
void Affine::SetLinear(const Eigen::Matrix<T,R,C> & linear)
```

AST · строки 51–51

```
51 Записывает в m_affineMatrix.template topLeftCorner<R, C>() значение linear
```

<a id="sym-498925"></a>

## Affine::Linear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 52 · function

```
Eigen::Matrix<T,R,C> Affine::Linear() const
```

AST · строки 52–52

```
52 Возвращает m_affineMatrix.template topLeftCorner<R, C>()
```

<a id="sym-498926"></a>

## Affine::SetTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 54 · function

```
void Affine::SetTranslation(const Eigen::Vector<T,R> & translation)
```

AST · строки 54–54

```
54 Записывает в m_affineMatrix.template topRightCorner<R, 1>() значение translation
```

<a id="sym-498927"></a>

## Affine::Translation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 55 · function

```
Eigen::Vector<T,R> Affine::Translation() const
```

AST · строки 55–55

```
55 Возвращает m_affineMatrix.template topRightCorner<R, 1>()
```

<a id="sym-498928"></a>

## Affine::Matrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 57 · function

```
const Eigen::Matrix<T,R+1,C+1> & Affine::Matrix() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_affineMatrix
```

<a id="sym-498929"></a>

## Affine::SetMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 59 · function

```
void Affine::SetMatrix(const Eigen::Matrix<T,R+1,C+1> & mat)
```

Выполняет присваивание m_affineMatrix из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в m_affineMatrix значение mat
```

<a id="sym-498930"></a>

## Affine::FromTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 61 · function

```
Affine Affine::FromTranslation(const Eigen::Vector<T,R> & translation)
```

AST · строки 61–66

```
63 Объявляет — Affine aff;
64 Вызывает aff.SetTranslation(translation)
65 Возвращает aff
```

<a id="sym-498931"></a>

## Affine::FromLinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 68 · function

```
Affine Affine::FromLinear(const Eigen::Matrix<T,R,C> & linear)
```

AST · строки 68–73

```
70 Объявляет — Affine aff;
71 Вызывает aff.SetLinear(linear)
72 Возвращает aff
```

<a id="sym-498932"></a>

## Affine::FromEulerXYZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 75 · function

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

<a id="sym-498933"></a>

## Affine::Transform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 90 · function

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

<a id="sym-498934"></a>

## Affine::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 102 · function

```
Affine Affine::operator *(const Affine & aff) const
```

AST · строки 102–105

```
104 Возвращает Affine(Matrix() * aff.Matrix())
```

<a id="sym-498935"></a>

## Affine::SetIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 107 · function

```
void Affine::SetIdentity()
```

Передаёт управление m_affineMatrix.setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает m_affineMatrix.setIdentity()
```

<a id="sym-498936"></a>

## Affine::Inverse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 109 · function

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

<a id="sym-498937"></a>

## Affine::HasScaling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Affine.h, строка 119 · function

```
bool Affine::HasScaling(const T eps=T (1e-4)) const
```

AST · строки 119–122

```
121 Возвращает (fabs(Linear().norm() - std::sqrt(T(3))) > eps)
```

<a id="sym-498938"></a>

## AffineVariable::AffineVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 27 · function

```
AffineVariable::AffineVariable()
```

AST · строки 27–31

```
29 Вызывает m_linearTransformationVariable.SetIdentity()
30 Вызывает m_translationVariable.SetZero()
```

<a id="sym-498939"></a>

## AffineVariable::EvaluateAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 33 · function

```
DiffDataAffine<T,R,C> AffineVariable::EvaluateAffine(Context<T> * context)
```

AST · строки 33–39

```
36 Объявляет — DiffDataMatrix<T, R, C> rot = m_linearTransformationVariable.EvaluateMatrix(context);
37 Объявляет — DiffDataMatrix<T, R, 1> t = m_translationVariable.EvaluateMatrix(context);
38 Возвращает DiffDataAffine<T, R, C>(std::move(rot), std::move(t))
```

<a id="sym-498940"></a>

## AffineVariable::SetAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 41 · function

```
void AffineVariable::SetAffine(const::TITAN_NAMESPACE::Affine<T,R,C> & A)
```

AST · строки 41–45

```
43 Вызывает m_linearTransformationVariable.SetMatrix(A.Linear())
44 Вызывает m_translationVariable.SetMatrix(A.Translation())
```

<a id="sym-498941"></a>

## AffineVariable::Affine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 47 · function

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

<a id="sym-498942"></a>

## AffineVariable::Random

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 59 · function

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

<a id="sym-498943"></a>

## AffineVariable::MakeConstant

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 69 · function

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

<a id="sym-498944"></a>

## AffineVariable::LinearVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 90 · function

```
LinearTransformationVariable & AffineVariable::LinearVariable()
```

Границы Ctags · строки 90–90

```
90 Возвращает m_linearTransformationVariable
```

<a id="sym-498945"></a>

## AffineVariable::TranslationVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/AffineVariable.h, строка 91 · function

```
MatrixVariable<T,R,1> & AffineVariable::TranslationVariable()
```

Границы Ctags · строки 91–91

```
91 Возвращает m_translationVariable
```

<a id="sym-498946"></a>

## BarycentricCoordinates::BarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 25 · function

```
BarycentricCoordinates::BarycentricCoordinates()
```

AST · строки 25–29

```
27 Вызывает m_indices.setZero()
28 Вызывает m_weights.setZero()
```

<a id="sym-498947"></a>

## BarycentricCoordinates::BarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 31 · function

```
BarycentricCoordinates::BarycentricCoordinates(const Eigen::Vector<int,C> & indices,const Eigen::Vector<T,C> & weights)
```

AST · строки 31–34

```
32 Инициализирует — : m_indices(indices) , m_weights(weights)
34 Пустое тело функции.
```

<a id="sym-498948"></a>

## BarycentricCoordinates::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 37 · function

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

<a id="sym-498949"></a>

## BarycentricCoordinates::Index

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 47 · function

```
int BarycentricCoordinates::Index(int i) const
```

Возвращает результат индексирования m_indices значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_indices.

AST · строки 47–50

```
49 Возвращает m_indices[i]
```

<a id="sym-498950"></a>

## BarycentricCoordinates::Weight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 52 · function

```
T BarycentricCoordinates::Weight(int i) const
```

Возвращает результат индексирования m_weights значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_weights.

AST · строки 52–55

```
54 Возвращает m_weights[i]
```

<a id="sym-498951"></a>

## BarycentricCoordinates::Indices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 57 · function

```
const Eigen::Vector<int,C> & BarycentricCoordinates::Indices() const
```

Границы Ctags · строки 57–60

```
59 Возвращает m_indices
```

<a id="sym-498952"></a>

## BarycentricCoordinates::Weights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 62 · function

```
const Eigen::Vector<T,C> & BarycentricCoordinates::Weights() const
```

Границы Ctags · строки 62–65

```
64 Возвращает m_weights
```

<a id="sym-498953"></a>

## BarycentricCoordinates::SingleVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 67 · function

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

<a id="sym-498954"></a>

## BarycentricCoordinates::operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 81 · function

```
bool BarycentricCoordinates::operator ==(const BarycentricCoordinates & other) const
```

AST · строки 81–84

```
83 Возвращает (m_indices == other.m_indices) && (m_weights == other.m_weights)
```

<a id="sym-498955"></a>

## BarycentricCoordinates::ComputeBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 87 · prototype

```
Eigen::Vector<T,C> BarycentricCoordinates::ComputeBarycentricCoordinates(const Eigen::Vector<T,3> & p,const Eigen::Vector<int,C> & indices,const Eigen::Matrix<T,3,-1> & vertices)
```

Комментарий исходника

```
! Computes barycentric coordinates of point 'p' w.r.t. a triangle/tet:
```

<a id="sym-498956"></a>

## BarycentricCoordinates::Nonnegative

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 91 · function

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

<a id="sym-498957"></a>

## BarycentricCoordinatesExt::BarycentricCoordinatesExt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 117 · function

```
BarycentricCoordinatesExt::BarycentricCoordinatesExt()
```

AST · строки 117–120

```
117 Инициализирует — : BarycentricCoordinates<T, C>()
119 Записывает в m_triangle значение 0
```

<a id="sym-498958"></a>

## BarycentricCoordinatesExt::BarycentricCoordinatesExt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 122 · function

```
BarycentricCoordinatesExt::BarycentricCoordinatesExt(const Eigen::Vector<int,C> & indices,const Eigen::Vector<T,C> & weights,const int triangle)
```

AST · строки 122–125

```
122 Инициализирует — : BarycentricCoordinates<T, C>(indices, weights)
124 Записывает в m_triangle значение triangle
```

<a id="sym-498959"></a>

## BarycentricCoordinatesExt::Triangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 127 · function

```
int BarycentricCoordinatesExt::Triangle() const
```

AST · строки 127–129

```
128 Возвращает m_triangle
```

<a id="sym-498960"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 137 · function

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

<a id="sym-498961"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 147 · function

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

<a id="sym-498962"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricCoordinates.h, строка 165 · function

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

<a id="sym-498963"></a>

## BarycentricEmbedding::BarycentricEmbedding

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 25 · prototype

```
BarycentricEmbedding::BarycentricEmbedding()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498964"></a>

## BarycentricEmbedding::BarycentricEmbedding

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 26 · prototype

```
BarycentricEmbedding::BarycentricEmbedding(const BarycentricEmbedding & o)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498965"></a>

## BarycentricEmbedding::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 27 · prototype

```
BarycentricEmbedding & BarycentricEmbedding::operator =(const BarycentricEmbedding & o)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-498966"></a>

## BarycentricEmbedding::GetBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 29 · function

```
const std::vector<BarycentricCoordinates<T,4>> & BarycentricEmbedding::GetBarycentricCoordinates() const
```

Границы Ctags · строки 29–32

```
31 Возвращает m_barycentricCoordinates
```

<a id="sym-498967"></a>

## BarycentricEmbedding::SetBarycentricEmbedding

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 35 · prototype

```
void BarycentricEmbedding::SetBarycentricEmbedding(const Eigen::Matrix<T,3,-1> & points,const TetMesh<T> & tetMesh)
```

Комментарий исходника

```
! Computes and sets embedding of 'points' in a 'tetMesh':
```

<a id="sym-498968"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 38 · prototype

```
void BarycentricEmbedding::Serialize(std::string fname) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499837)

Комментарий исходника

```
! Saves m_barycentricCoordinates to a file:
```

<a id="sym-498969"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 39 · prototype

```
void BarycentricEmbedding::Serialize(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499838)

<a id="sym-498970"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 42 · prototype

```
void BarycentricEmbedding::Deserialize(std::string fname)
```

[Разбор связанной реализации](symbols-0500.md#sym-499839)

Комментарий исходника

```
! Sets m_barycentricCoordinates loaded from a file:
```

<a id="sym-498971"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 43 · prototype

```
void BarycentricEmbedding::Deserialize(const JsonElement & json)
```

[Разбор связанной реализации](symbols-0500.md#sym-499840)

<a id="sym-498972"></a>

## BarycentricEmbedding::allAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 46 · function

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

<a id="sym-498973"></a>

## BarycentricEmbedding::minimalBarycentricCoordinate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/BarycentricEmbedding.h, строка 55 · function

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

<a id="sym-498974"></a>

## Camera::Camera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 37 · function

```
Camera::Camera()
```

AST · строки 37–42

```
38 Инициализирует — : m_intrinsics(Eigen::Matrix<T, 3, 3>::Identity()) , m_extrinsics() , m_width(0) , m_height(0)
42 Пустое тело функции.
```

<a id="sym-498975"></a>

## Camera::~Camera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 44 · prototype

```
Camera::~Camera()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-498976"></a>

## Camera::Width

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 46 · function

```
int Camera::Width() const
```

AST · строки 46–46

```
46 Возвращает m_width
```

<a id="sym-498977"></a>

## Camera::SetWidth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 47 · function

```
void Camera::SetWidth(int width)
```

Выполняет присваивание m_width из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в m_width значение width
```

<a id="sym-498978"></a>

## Camera::Height

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 49 · function

```
int Camera::Height() const
```

AST · строки 49–49

```
49 Возвращает m_height
```

<a id="sym-498979"></a>

## Camera::SetHeight

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 50 · function

```
void Camera::SetHeight(int height)
```

Выполняет присваивание m_height из height. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в m_height значение height
```

<a id="sym-498980"></a>

## Camera::Label

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 52 · function

```
const std::string & Camera::Label() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_label
```

<a id="sym-498981"></a>

## Camera::SetLabel

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 53 · function

```
void Camera::SetLabel(const std::string & label)
```

Выполняет присваивание m_label из label. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в m_label значение label
```

<a id="sym-498982"></a>

## Camera::Intrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 55 · function

```
const Eigen::Matrix<T,3,3> & Camera::Intrinsics() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_intrinsics
```

<a id="sym-498983"></a>

## Camera::SetIntrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 56 · function

```
void Camera::SetIntrinsics(const Eigen::Matrix<T,3,3> & intrinsics)
```

AST · строки 56–63

```
58 Если ((intrinsics(1, 0) != 0) || (intrinsics(2, 0) != 0) || (intrinsics(2, 1) != 0) || (intrinsics(2, 2) != 1))
60   Вызывает CARBON_CRITICAL("invalid intrinsics - needs to be an upper triangular matrix with m(2,2) == 1")
62 Записывает в m_intrinsics значение intrinsics
```

<a id="sym-498984"></a>

## Camera::Extrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 65 · function

```
const Affine<T,3,3> & Camera::Extrinsics() const
```

Границы Ctags · строки 65–65

```
65 Возвращает m_extrinsics
```

<a id="sym-498985"></a>

## Camera::SetExtrinsics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 66 · function

```
void Camera::SetExtrinsics(const Affine<T,3,3> & extrinsics)
```

Выполняет присваивание m_extrinsics из extrinsics. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в m_extrinsics значение extrinsics
```

<a id="sym-498986"></a>

## Camera::Origin

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 69 · function

```
const Eigen::Vector3<T> Camera::Origin() const
```

AST · строки 69–69

```
69 Возвращает -m_extrinsics.Linear().transpose() * m_extrinsics.Translation()
```

<a id="sym-498987"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 72 · function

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

<a id="sym-498988"></a>

## Camera::ToImagePlane

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 91 · function

```
Eigen::Vector3<T> Camera::ToImagePlane(const Eigen::Vector2<T> & pix) const
```

AST · строки 91–96

```
93 Объявляет — const T y = (pix[1] - m_intrinsics(1, 2)) / m_intrinsics(1, 1);
94 Объявляет — const T x = (pix[0] - m_intrinsics(0, 2) - y * m_intrinsics(0, 1)) / m_intrinsics(0, 0);
95 Возвращает Eigen::Vector3<T>(x, y, 1)
```

<a id="sym-498989"></a>

## Camera::Unproject

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 99 · function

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

<a id="sym-498990"></a>

## Camera::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 113 · function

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

<a id="sym-498991"></a>

## Camera::RenderingProjectionMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 147 · function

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

<a id="sym-498992"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 168 · function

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

<a id="sym-498993"></a>

## Camera::Project

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 220 · function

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

<a id="sym-498994"></a>

## Camera::serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 232 · function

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

<a id="sym-498995"></a>

## Camera::deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 244 · function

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

<a id="sym-498996"></a>

## Camera::deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Camera.h, строка 258 · function

```
bool Camera::deserialize(const std::vector<T> & data)
```

AST · строки 258–266

```
260 Если (data.size() != 27)
262   Возвращает false
265 Возвращает deserialize(data.data())
```

<a id="sym-498997"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 11 · function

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

<a id="sym-498998"></a>

## CameraFromHorizontalFOV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 37 · function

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

<a id="sym-498999"></a>

## LookAt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 59 · function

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

<a id="sym-499000"></a>

## CreateImagePlane

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CameraHelpers.h, строка 83 · function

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

